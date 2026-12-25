use std::io::{self, ErrorKind};

use tokio::io::{AsyncRead, AsyncReadExt as _};

pub const LONGEST: usize = 64 * 1024 * 1024;
const HEAD: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: u8,
    pub body: Vec<u8>,
}

fn too_long() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "a frame is too long")
}

impl Frame {
    pub fn new(kind: u8, parts: &[&[u8]]) -> Self {
        Self {
            kind,
            body: parts.concat(),
        }
    }

    pub fn bytes(&self) -> io::Result<Vec<u8>> {
        if self.body.len() > LONGEST {
            return Err(too_long());
        }
        let length = u32::try_from(self.body.len()).map_err(|_| too_long())?;
        let mut all = Vec::with_capacity(HEAD + self.body.len());
        all.extend_from_slice(&length.to_be_bytes());
        all.push(self.kind);
        all.extend_from_slice(&self.body);
        Ok(all)
    }

    pub async fn read(from: &mut (impl AsyncRead + Unpin)) -> io::Result<Option<Self>> {
        let mut head = [0; HEAD];
        match from.read_exact(&mut head).await {
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            other => other?,
        };
        let [a, b, c, d, kind] = head;
        let length = usize::try_from(u32::from_be_bytes([a, b, c, d])).unwrap_or(usize::MAX);
        if length > LONGEST {
            return Err(too_long());
        }
        let mut body = vec![0; length];
        from.read_exact(&mut body).await?;
        Ok(Some(Self { kind, body }))
    }
}
