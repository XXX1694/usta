use std::ffi::c_void;
use std::io::{stdin, stdout};
use std::ptr;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use std::{process, slice, thread};

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchQueueAttr, DispatchRetained};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_av_foundation::{
    AVAuthorizationStatus, AVCaptureConnection, AVCaptureDevice, AVCaptureDeviceInput,
    AVCaptureOutput, AVCaptureSession, AVCaptureVideoDataOutput,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVMediaTypeMuxed, AVMediaTypeVideo,
};
use objc2_core_foundation::{CFRetained, CFRunLoop, CFRunLoopRunResult, kCFRunLoopDefaultMode};
use objc2_core_media::CMSampleBuffer;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_32BGRA,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString};

use super::choice::{self, Seen};
use super::serve::{Access, Camera, Rates, hears, serve as serves};
use super::shot::Shot;
use crate::error::DeviceError;

const SYSTEM: u32 = 1;
const ALLOW_SCREENS: u32 = u32::from_be_bytes(*b"yes ");
const EVERYWHERE: u32 = u32::from_be_bytes(*b"glob");
const TURN: Duration = Duration::from_millis(250);
const WORKER: &str = "usta-iphone-camera";
const QUEUE: &str = "dev.usta.iphone";

#[repr(C)]
struct Address {
    selector: u32,
    scope: u32,
    element: u32,
}

#[link(name = "CoreMediaIO", kind = "framework")]
unsafe extern "C" {
    fn CMIOObjectSetPropertyData(
        object: u32,
        address: *const Address,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        data: *const c_void,
    ) -> i32;
}

fn allows_screens() -> Result<(), DeviceError> {
    let address = Address {
        selector: ALLOW_SCREENS,
        scope: EVERYWHERE,
        element: 0,
    };
    let yes: u32 = 1;
    let refused = unsafe {
        CMIOObjectSetPropertyData(
            SYSTEM,
            &address,
            0,
            ptr::null(),
            size_of::<u32>() as u32,
            ptr::from_ref(&yes).cast(),
        )
    };
    match refused {
        0 => Ok(()),
        code => Err(DeviceError::Refused(format!(
            "macOS did not open the screens of iPhones: {code}"
        ))),
    }
}

pub(super) fn serve(udid: &str, name: &str) -> Result<(), DeviceError> {
    allows_screens()?;
    let (tell, asked) = channel();
    thread::spawn(move || hears(stdin().lock(), &tell));
    let (udid, name) = (udid.to_owned(), name.to_owned());
    thread::Builder::new()
        .name(WORKER.to_owned())
        .spawn(move || {
            let mut iphone = Iphone::new(udid, name);
            let served = serves(&mut iphone, &asked, stdout().lock(), Rates::default());
            process::exit(i32::from(served.is_err()));
        })?;
    loop {
        let mode = unsafe { kCFRunLoopDefaultMode };
        let turned = CFRunLoop::run_in_mode(mode, TURN.as_secs_f64(), false);
        if turned == CFRunLoopRunResult::Finished {
            thread::sleep(TURN);
        }
    }
}

struct Sample(CFRetained<CMSampleBuffer>);

unsafe impl Send for Sample {}

type Newest = Arc<Mutex<Option<Sample>>>;

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Newest]
    struct Receiver;

    unsafe impl NSObjectProtocol for Receiver {}

    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for Receiver {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn receives(&self, _: &AVCaptureOutput, sample: &CMSampleBuffer, _: &AVCaptureConnection) {
            let sample = unsafe { CFRetained::retain(ptr::NonNull::from(sample)) };
            let mut newest = self.ivars().lock().unwrap_or_else(PoisonError::into_inner);
            *newest = Some(Sample(sample));
        }
    }
);

struct Running {
    device: Retained<AVCaptureDevice>,
    session: Retained<AVCaptureSession>,
    output: Retained<AVCaptureVideoDataOutput>,
    newest: Newest,
    _receiver: Retained<Receiver>,
    _queue: DispatchRetained<DispatchQueue>,
}

impl Drop for Running {
    fn drop(&mut self) {
        unsafe {
            self.session.stopRunning();
            self.output.setSampleBufferDelegate_queue(None, None);
        }
    }
}

struct Iphone {
    udid: String,
    name: String,
    has_asked: bool,
    found: Option<Retained<AVCaptureDevice>>,
    running: Option<Running>,
}

#[expect(deprecated)]
fn devices() -> Vec<Retained<AVCaptureDevice>> {
    let Some(muxed) = (unsafe { AVMediaTypeMuxed }) else {
        return Vec::new();
    };
    unsafe { AVCaptureDevice::devicesWithMediaType(muxed) }.to_vec()
}

fn seen(devices: &[Retained<AVCaptureDevice>]) -> Vec<Seen> {
    let one = |device: &Retained<AVCaptureDevice>| Seen {
        id: unsafe { device.uniqueID() }.to_string(),
        name: unsafe { device.localizedName() }.to_string(),
    };
    devices.iter().map(one).collect()
}

impl Iphone {
    fn new(udid: String, name: String) -> Self {
        Self {
            udid,
            name,
            has_asked: false,
            found: None,
            running: None,
        }
    }
}

fn in_bgra(output: &AVCaptureVideoDataOutput) {
    let key = ptr::from_ref(unsafe { kCVPixelBufferPixelFormatTypeKey }).cast::<NSString>();
    let key = unsafe { &*key };
    let format = NSNumber::new_u32(kCVPixelFormatType_32BGRA);
    let format: &AnyObject = &format;
    let settings = NSDictionary::from_slices(&[key], &[format]);
    unsafe { output.setVideoSettings(Some(&settings)) };
}

fn started(device: Retained<AVCaptureDevice>) -> Result<Running, String> {
    let input = unsafe { AVCaptureDeviceInput::deviceInputWithDevice_error(&device) };
    let input = input.map_err(|error| error.localizedDescription().to_string())?;
    let session = unsafe { AVCaptureSession::new() };
    let output = unsafe { AVCaptureVideoDataOutput::new() };
    in_bgra(&output);
    let queue = DispatchQueue::new(QUEUE, DispatchQueueAttr::SERIAL);
    let newest = Newest::default();
    let receiver = Receiver::alloc().set_ivars(Arc::clone(&newest));
    let receiver: Retained<Receiver> = unsafe { msg_send![super(receiver), init] };
    let running = Running {
        device,
        session,
        output,
        newest,
        _receiver: receiver.clone(),
        _queue: queue.clone(),
    };
    let (session, output) = (&running.session, &running.output);
    unsafe {
        output.setAlwaysDiscardsLateVideoFrames(true);
        let receiver = ProtocolObject::from_ref(&*receiver);
        output.setSampleBufferDelegate_queue(Some(receiver), Some(&queue));
        if !session.canAddInput(&input) || !session.canAddOutput(output) {
            return Err("the capture takes no iPhone".to_owned());
        }
        session.beginConfiguration();
        session.addInput(&input);
        session.addOutput(output);
        session.commitConfiguration();
        session.startRunning();
        if !session.isRunning() {
            return Err("the capture did not start".to_owned());
        }
    }
    Ok(running)
}

fn shot_of(pixels: &CVPixelBuffer) -> Result<Shot, String> {
    let format = CVPixelBufferGetPixelFormatType(pixels);
    if format != kCVPixelFormatType_32BGRA {
        return Err(format!("the picture has the format {format:#x}"));
    }
    let only_reads = CVPixelBufferLockFlags::ReadOnly;
    if unsafe { CVPixelBufferLockBaseAddress(pixels, only_reads) } != 0 {
        return Err("the picture is locked".to_owned());
    }
    let (width, height) = (
        CVPixelBufferGetWidth(pixels),
        CVPixelBufferGetHeight(pixels),
    );
    let stride = CVPixelBufferGetBytesPerRow(pixels);
    let start = CVPixelBufferGetBaseAddress(pixels).cast::<u8>();
    let shot = if start.is_null() {
        Err("the picture has no memory".to_owned())
    } else {
        let rows = unsafe { slice::from_raw_parts(start, stride * height) };
        let side = |side: usize| u32::try_from(side).unwrap_or(u32::MAX);
        let size = (side(width), side(height));
        Shot::of_bgra(rows, stride, size).map_err(|error| error.to_string())
    };
    unsafe { CVPixelBufferUnlockBaseAddress(pixels, only_reads) };
    shot
}

impl Camera for Iphone {
    fn access(&mut self) -> Access {
        let Some(video) = (unsafe { AVMediaTypeVideo }) else {
            return Access::Refused;
        };
        let status = unsafe { AVCaptureDevice::authorizationStatusForMediaType(video) };
        if status == AVAuthorizationStatus::Authorized {
            return Access::Allowed;
        }
        if status != AVAuthorizationStatus::NotDetermined {
            return Access::Refused;
        }
        if !self.has_asked {
            self.has_asked = true;
            let answered = RcBlock::new(|_: Bool| {});
            unsafe {
                AVCaptureDevice::requestAccessForMediaType_completionHandler(video, &answered);
            }
        }
        Access::Asks
    }

    fn finds(&mut self) -> bool {
        autoreleasepool(|_| {
            let devices = devices();
            let at = choice::which(&seen(&devices), &self.udid, &self.name);
            self.found = at.and_then(|at| devices.into_iter().nth(at));
            self.found.is_some()
        })
    }

    fn sees(&self) -> String {
        autoreleasepool(|_| choice::told(&seen(&devices())))
    }

    fn starts(&mut self) -> Result<(), String> {
        let device = self.found.take().ok_or("there is no iPhone")?;
        self.running = Some(autoreleasepool(|_| started(device))?);
        Ok(())
    }

    fn is_here(&self) -> bool {
        self.running.as_ref().is_some_and(|running| unsafe {
            running.device.isConnected() && running.session.isRunning()
        })
    }

    fn newest(&mut self) -> Option<Shot> {
        let running = self.running.as_ref()?;
        let newest = &running.newest;
        let Sample(sample) = newest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()?;
        let pixels = unsafe { sample.image_buffer() }?;
        shot_of(&pixels).inspect_err(|why| eprintln!("{why}")).ok()
    }

    fn rests(&mut self) {
        self.found = None;
        autoreleasepool(|_| self.running = None);
    }
}
