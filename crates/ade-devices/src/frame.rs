#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameFormat {
    Jpeg,
    Png,
}

impl FrameFormat {
    pub fn mime(self) -> &'static str {
        match self {
            FrameFormat::Jpeg => "image/jpeg",
            FrameFormat::Png => "image/png",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub format: FrameFormat,
    pub bytes: Vec<u8>,
}

impl Frame {
    pub fn png(bytes: Vec<u8>) -> Self {
        Self {
            format: FrameFormat::Png,
            bytes,
        }
    }

    pub fn jpeg(bytes: Vec<u8>) -> Self {
        Self {
            format: FrameFormat::Jpeg,
            bytes,
        }
    }
}
