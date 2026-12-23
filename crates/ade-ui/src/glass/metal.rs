use std::ptr::NonNull;

use ade_devices::live::{Memory, Picture, Pixels, Turn};
use anyhow::{Context as _, Result, anyhow, ensure};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_core_video::CVPixelBufferGetIOSurface;
use objc2_foundation::NSString;
use objc2_io_surface::IOSurfaceRef;
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandEncoder, MTLCommandQueue,
    MTLComputeCommandEncoder, MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice,
    MTLLibrary, MTLPixelFormat, MTLResourceOptions, MTLSize, MTLStorageMode, MTLTexture,
    MTLTextureDescriptor, MTLTextureUsage,
};

use super::buffer::{Buffer, Pool};
use super::filter::Taps;

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Pipeline = Retained<ProtocolObject<dyn MTLComputePipelineState>>;
type Shared = Retained<ProtocolObject<dyn MTLBuffer>>;
type Encoder = ProtocolObject<dyn MTLComputeCommandEncoder>;
type Commands = ProtocolObject<dyn MTLCommandBuffer>;

pub(super) const ROW_ALIGNMENT: usize = 16;
const LARGEST_SIDE: u32 = 16_384;
const BGRA: u32 = u32::from_be_bytes(*b"BGRA");
const GROUP: MTLSize = MTLSize {
    width: 32,
    height: 8,
    depth: 1,
};

#[repr(C)]
struct Uniforms {
    count: u32,
    turn: u32,
    shown: [u32; 2],
}

struct Pass {
    count: u32,
    first: Shared,
    weights: Shared,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Shape {
    from: (u32, u32),
    to: (u32, u32),
}

pub(super) struct Plan {
    shape: Shape,
    across: Pass,
    down: Pass,
    middle: Texture,
    pool: Pool,
}

pub(super) struct Engine {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    across: Pipeline,
    down: Pipeline,
}

pub(super) struct Job<'a> {
    pub picture: &'a Picture,
    pub plan: &'a Plan,
    pub into: Buffer,
}

fn sides(size: (u32, u32)) -> (usize, usize) {
    (size.0 as usize, size.1 as usize)
}

fn swapped(size: (u32, u32), turn: Turn) -> (u32, u32) {
    if turn.is_sideways() {
        (size.1, size.0)
    } else {
        size
    }
}

impl Engine {
    pub(super) fn new() -> Result<Self> {
        let device = MTLCreateSystemDefaultDevice().context("this Mac gives no Metal device")?;
        let source = NSString::from_str(include_str!("shaders.metal"));
        let library = device
            .newLibraryWithSource_options_error(&source, None)
            .map_err(|error| anyhow!("the shader does not compile: {error}"))?;
        let pipeline = |name: &str| -> Result<Pipeline> {
            let function = library
                .newFunctionWithName(&NSString::from_str(name))
                .with_context(|| format!("the shader has no {name}"))?;
            device
                .newComputePipelineStateWithFunction_error(&function)
                .map_err(|error| anyhow!("no pipeline for {name}: {error}"))
        };
        Ok(Self {
            across: pipeline("across")?,
            down: pipeline("down")?,
            queue: device.newCommandQueue().context("no Metal queue")?,
            device,
        })
    }

    pub(super) fn plan(
        &self,
        known: Option<Plan>,
        picture: &Picture,
        shown: (u32, u32),
    ) -> Result<Plan> {
        let shape = Shape {
            from: picture.size,
            to: swapped(shown, picture.turn),
        };
        if let Some(known) = known.filter(|known| known.shape == shape) {
            return Ok(known);
        }
        let (from, to) = (sides(shape.from), sides(shape.to));
        let usual = |side: u32| side > 0 && side <= LARGEST_SIDE;
        ensure!(
            [shape.from.0, shape.from.1, shape.to.0 * 2, shape.to.1 * 2]
                .into_iter()
                .all(usual),
            "a picture of an impossible size, {from:?} to {to:?}"
        );
        let descriptor = described(MTLPixelFormat::RGBA16Float, (to.0, from.1));
        descriptor.setUsage(MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite);
        descriptor.setStorageMode(MTLStorageMode::Private);
        Ok(Plan {
            shape,
            across: self.pass(&Taps::between(from.0, to.0))?,
            down: self.pass(&Taps::between(from.1, to.1))?,
            middle: self
                .device
                .newTextureWithDescriptor(&descriptor)
                .context("no texture between the passes")?,
            pool: Pool::of(shown.0 as usize * 2, shown.1 as usize * 2)?,
        })
    }

    pub(super) fn draw(&self, jobs: &[Job<'_>]) -> Vec<Result<(), String>> {
        if jobs.is_empty() {
            return Vec::new();
        }
        autoreleasepool(|_| {
            let Some(commands) = self.queue.commandBuffer() else {
                return vec![Err("no command buffer".to_owned()); jobs.len()];
            };
            let mut drawn: Vec<Result<(), String>> = jobs
                .iter()
                .map(|job| self.encode(&commands, job).map_err(|why| why.to_string()))
                .collect();
            commands.commit();
            commands.waitUntilCompleted();
            if commands.status() != MTLCommandBufferStatus::Completed {
                let why = format!("the GPU did not finish a picture: {:?}", commands.error());
                for one in drawn.iter_mut().filter(|one| one.is_ok()) {
                    *one = Err(why.clone());
                }
            }
            drawn
        })
    }

    fn encode(&self, commands: &Commands, job: &Job<'_>) -> Result<()> {
        let from = self.source(job.picture)?;
        let surface =
            CVPixelBufferGetIOSurface(Some(job.into.raw())).context("the buffer has no surface")?;
        let shown = job.picture_size();
        let bright = (shown.0 * 2, shown.1 * 2);
        let bright = self.target(&surface, 0, MTLPixelFormat::R8Unorm, bright)?;
        let tint = self.target(&surface, 1, MTLPixelFormat::RG8Unorm, shown)?;
        let encoder = commands
            .computeCommandEncoder()
            .context("no compute encoder")?;
        let to = sides(job.plan.shape.to);
        let uniforms = Uniforms {
            count: job.plan.across.count,
            turn: 0,
            shown: [0, 0],
        };
        encoder.setComputePipelineState(&self.across);
        bind(
            &encoder,
            &[&from, &job.plan.middle],
            &job.plan.across,
            &uniforms,
        );
        dispatch(&encoder, (to.0, job.plan.shape.from.1 as usize));
        let uniforms = Uniforms {
            count: job.plan.down.count,
            turn: turns(job.picture.turn),
            shown: [shown.0 as u32, shown.1 as u32],
        };
        encoder.setComputePipelineState(&self.down);
        let textures = [&job.plan.middle, &bright, &tint];
        bind(&encoder, &textures, &job.plan.down, &uniforms);
        dispatch(&encoder, to);
        encoder.endEncoding();
        Ok(())
    }

    fn pass(&self, taps: &Taps) -> Result<Pass> {
        Ok(Pass {
            count: u32::try_from(taps.count)?,
            first: self.shared(&taps.first)?,
            weights: self.shared(&taps.weights)?,
        })
    }

    fn shared<T>(&self, values: &[T]) -> Result<Shared> {
        let start = NonNull::from(values).cast();
        unsafe {
            self.device.newBufferWithBytes_length_options(
                start,
                size_of_val(values),
                MTLResourceOptions::StorageModeShared,
            )
        }
        .context("no memory for the filter")
    }

    fn source(&self, picture: &Picture) -> Result<Texture> {
        match &picture.pixels {
            Pixels::Bgra(surface) => {
                let format = MTLPixelFormat::BGRA8Unorm;
                let size = sides(picture.size);
                ensure!(
                    surface.0.pixel_format() == BGRA,
                    "the device draws in another format: {:#x}",
                    surface.0.pixel_format()
                );
                ensure!(
                    size.0 <= surface.0.width() && size.1 <= surface.0.height(),
                    "the picture is larger than its surface"
                );
                self.on_surface(&surface.0, 0, format, size, true)
            }
            Pixels::Rgba { memory, stride } => {
                let (width, height) = sides(picture.size);
                ensure!(
                    *stride >= width * 4 && memory.bytes().len() >= stride * height,
                    "the picture is larger than its memory"
                );
                if stride.is_multiple_of(ROW_ALIGNMENT) {
                    return self.on_memory(memory, *stride, picture.size);
                }
                let rows = memory.bytes()[..stride * height].chunks(*stride);
                self.on_copied_rows(rows, picture.size)
            }
            Pixels::Encoded(_) => Err(anyhow!("an encoded picture reached the GPU")),
        }
    }

    fn target(
        &self,
        surface: &IOSurfaceRef,
        plane: usize,
        format: MTLPixelFormat,
        size: (usize, usize),
    ) -> Result<Texture> {
        self.on_surface(surface, plane, format, size, false)
    }

    fn on_surface(
        &self,
        surface: &IOSurfaceRef,
        plane: usize,
        format: MTLPixelFormat,
        size: (usize, usize),
        only_read: bool,
    ) -> Result<Texture> {
        let descriptor = described(format, size);
        descriptor.setUsage(if only_read {
            MTLTextureUsage::ShaderRead
        } else {
            MTLTextureUsage::ShaderWrite
        });
        self.device
            .newTextureWithDescriptor_iosurface_plane(&descriptor, surface, plane)
            .context("Metal cannot look at the surface")
    }

    fn on_memory(&self, memory: &Memory, stride: usize, size: (u32, u32)) -> Result<Texture> {
        let buffer = unsafe {
            self.device
                .newBufferWithBytesNoCopy_length_options_deallocator(
                    memory.start().cast(),
                    memory.whole_pages(),
                    MTLResourceOptions::StorageModeShared,
                    None,
                )
        }
        .context("Metal cannot look at the memory of the picture")?;
        Self::on_buffer(&buffer, stride, size)
    }

    fn on_copied_rows<'a>(
        &self,
        rows: impl Iterator<Item = &'a [u8]>,
        size: (u32, u32),
    ) -> Result<Texture> {
        let (width, height) = sides(size);
        let stride = (width * 4).next_multiple_of(ROW_ALIGNMENT);
        let buffer = self
            .device
            .newBufferWithLength_options(stride * height, MTLResourceOptions::StorageModeShared)
            .context("no memory for the rows of the picture")?;
        let start = buffer.contents().cast::<u8>();
        for (at, row) in rows.take(height).enumerate() {
            unsafe {
                start
                    .add(at * stride)
                    .copy_from_nonoverlapping(NonNull::from(row).cast(), width * 4);
            }
        }
        Self::on_buffer(&buffer, stride, size)
    }

    fn on_buffer(buffer: &Shared, stride: usize, size: (u32, u32)) -> Result<Texture> {
        let descriptor = described(MTLPixelFormat::RGBA8Unorm, sides(size));
        descriptor.setUsage(MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Shared);
        buffer
            .newTextureWithDescriptor_offset_bytesPerRow(&descriptor, 0, stride)
            .context("Metal cannot read the rows of the picture")
    }
}

impl Plan {
    pub(super) fn buffer(&self) -> Option<Buffer> {
        self.pool.take()
    }
}

impl Job<'_> {
    fn picture_size(&self) -> (usize, usize) {
        sides(swapped(self.plan.shape.to, self.picture.turn))
    }
}

fn turns(turn: Turn) -> u32 {
    match turn {
        Turn::Upright => 0,
        Turn::Quarter => 1,
        Turn::Half => 2,
        Turn::ThreeQuarters => 3,
    }
}

fn described(format: MTLPixelFormat, size: (usize, usize)) -> Retained<MTLTextureDescriptor> {
    let descriptor = MTLTextureDescriptor::new();
    unsafe {
        descriptor.setWidth(size.0);
        descriptor.setHeight(size.1);
    }
    descriptor.setPixelFormat(format);
    descriptor
}

fn bind(encoder: &Encoder, textures: &[&Texture], pass: &Pass, uniforms: &Uniforms) {
    for (at, texture) in textures.iter().enumerate() {
        unsafe { encoder.setTexture_atIndex(Some(texture), at) };
    }
    unsafe {
        encoder.setBytes_length_atIndex(NonNull::from(uniforms).cast(), size_of::<Uniforms>(), 0);
        encoder.setBuffer_offset_atIndex(Some(&pass.first), 0, 1);
        encoder.setBuffer_offset_atIndex(Some(&pass.weights), 0, 2);
    }
}

fn dispatch(encoder: &Encoder, grid: (usize, usize)) {
    let grid = MTLSize {
        width: grid.0,
        height: grid.1,
        depth: 1,
    };
    encoder.dispatchThreads_threadsPerThreadgroup(grid, GROUP);
}
