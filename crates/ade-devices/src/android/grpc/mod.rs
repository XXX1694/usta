mod message;

use std::io;
use std::time::Duration;

use bytes::{Buf, BufMut, Bytes, BytesMut};
use h2::client::{ResponseFuture, SendRequest};
use h2::{RecvStream, SendStream};
use http::{HeaderMap, Request, Response};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub(super) use message::{Fields, Message, Value, floats_in};

use super::door::Door;
use crate::error::DeviceError;

const WINDOW: u32 = 64 << 20;
const LARGEST_FRAME: u32 = (16 << 20) - 1;
const PREFIX: usize = 5;
const PATIENCE: Duration = Duration::from_secs(5);
const UNKNOWN: u32 = 2;

#[derive(Debug, thiserror::Error)]
pub(super) enum Fault {
    #[error("the emulator refused with status {code}: {text}")]
    Refused { code: u32, text: String },
    #[error("the emulator does not answer: {0}")]
    Silent(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl From<Fault> for DeviceError {
    fn from(fault: Fault) -> Self {
        DeviceError::Failed {
            program: "the emulator".to_owned(),
            detail: fault.to_string(),
        }
    }
}

impl From<h2::Error> for Fault {
    fn from(error: h2::Error) -> Self {
        Fault::Silent(error.to_string())
    }
}

impl From<http::Error> for Fault {
    fn from(error: http::Error) -> Self {
        Fault::Silent(error.to_string())
    }
}

#[derive(Clone)]
pub(super) struct Channel {
    sender: SendRequest<Bytes>,
    door: Door,
}

pub(super) struct Incoming {
    body: RecvStream,
    gathered: BytesMut,
}

enum Reply {
    Awaited(ResponseFuture),
    Heard(Incoming),
}

pub(super) struct Outgoing {
    body: SendStream<Bytes>,
    reply: Reply,
}

pub(super) async fn in_time<T>(
    work: impl Future<Output = Result<T, Fault>>,
    patience: Duration,
) -> Result<T, Fault> {
    timeout(patience, work)
        .await
        .unwrap_or_else(|_| Err(Fault::Silent("no answer in time".to_owned())))
}

impl Channel {
    pub(super) async fn open(door: &Door) -> Result<Self, Fault> {
        in_time(Self::shake_hands(door), PATIENCE).await
    }

    async fn shake_hands(door: &Door) -> Result<Self, Fault> {
        let socket = TcpStream::connect(("127.0.0.1", door.port)).await?;
        socket.set_nodelay(true)?;
        let (sender, connection) = h2::client::Builder::new()
            .initial_window_size(WINDOW)
            .initial_connection_window_size(WINDOW)
            .max_frame_size(LARGEST_FRAME)
            .handshake(socket)
            .await?;
        tokio::spawn(async move {
            if let Err(ended) = connection.await {
                tracing::debug!(%ended, "the connection to an emulator ended");
            }
        });
        Ok(Self {
            sender,
            door: door.clone(),
        })
    }

    pub(super) async fn call(&self, method: &str, message: Vec<u8>) -> Result<Bytes, Fault> {
        in_time(
            async {
                let mut answer = self.listen(method, message).await?;
                Ok(answer.next().await?.unwrap_or_default())
            },
            PATIENCE,
        )
        .await
    }

    pub(super) async fn listen(&self, method: &str, message: Vec<u8>) -> Result<Incoming, Fault> {
        let (response, mut body) = self.start(method).await?;
        body.send_data(framed(&message), true)?;
        Incoming::of(response.await?)
    }

    pub(super) async fn speak(&self, method: &str) -> Result<Outgoing, Fault> {
        let (response, body) = in_time(self.start(method), PATIENCE).await?;
        Ok(Outgoing {
            body,
            reply: Reply::Awaited(response),
        })
    }

    async fn start(&self, method: &str) -> Result<(ResponseFuture, SendStream<Bytes>), Fault> {
        let mut request = Request::post(format!("http://127.0.0.1:{}/{method}", self.door.port))
            .header("content-type", "application/grpc")
            .header("te", "trailers");
        if let Some(pass) = self.door.pass()? {
            request = request.header("authorization", pass);
        }
        let mut sender = self.sender.clone().ready().await?;
        Ok(sender.send_request(request.body(())?, false)?)
    }
}

impl Incoming {
    fn of(response: Response<RecvStream>) -> Result<Self, Fault> {
        if !response.status().is_success() {
            return Err(Fault::Silent(format!("http {}", response.status())));
        }
        refusal(response.headers())?;
        Ok(Self {
            body: response.into_body(),
            gathered: BytesMut::new(),
        })
    }

    pub(super) async fn next(&mut self) -> Result<Option<Bytes>, Fault> {
        loop {
            if let Some(message) = self.complete()? {
                return Ok(Some(message));
            }
            if let Some(chunk) = self.body.data().await {
                let chunk = chunk?;
                self.body.flow_control().release_capacity(chunk.len())?;
                self.gathered.extend_from_slice(&chunk);
                continue;
            }
            if let Some(trailers) = self.body.trailers().await? {
                refusal(&trailers)?;
            }
            return Ok(None);
        }
    }

    fn complete(&mut self) -> Result<Option<Bytes>, Fault> {
        let Some([packed, length @ ..]) = self.gathered.first_chunk::<PREFIX>().copied() else {
            return Ok(None);
        };
        if packed != 0 {
            return Err(Fault::Silent("a packed message".to_owned()));
        }
        let length = u32::from_be_bytes(length) as usize;
        if self.gathered.len() < PREFIX + length {
            return Ok(None);
        }
        self.gathered.advance(PREFIX);
        Ok(Some(self.gathered.split_to(length).freeze()))
    }
}

impl Outgoing {
    pub(super) fn send(&mut self, message: &[u8]) -> Result<(), Fault> {
        Ok(self.body.send_data(framed(message), false)?)
    }

    pub(super) async fn ended(&mut self) -> Fault {
        loop {
            match &mut self.reply {
                Reply::Awaited(response) => {
                    let heard = match response.await {
                        Ok(response) => Incoming::of(response),
                        Err(error) => Err(error.into()),
                    };
                    match heard {
                        Ok(incoming) => self.reply = Reply::Heard(incoming),
                        Err(fault) => return fault,
                    }
                }
                Reply::Heard(incoming) => match incoming.next().await {
                    Ok(Some(_)) => {}
                    Ok(None) => return Fault::Silent("the hand was let go".to_owned()),
                    Err(fault) => return fault,
                },
            }
        }
    }

    pub(super) async fn finish(mut self) {
        if self.body.send_data(Bytes::new(), true).is_ok() {
            let _ = timeout(PATIENCE, self.ended()).await;
        }
    }
}

fn framed(message: &[u8]) -> Bytes {
    let mut framed = BytesMut::with_capacity(PREFIX + message.len());
    framed.put_u8(0);
    framed.put_u32(message.len() as u32);
    framed.put_slice(message);
    framed.freeze()
}

fn refusal(headers: &HeaderMap) -> Result<(), Fault> {
    let said = |name: &str| {
        headers
            .get(name)
            .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
    };
    match said("grpc-status") {
        None => Ok(()),
        Some(code) if code == "0" => Ok(()),
        Some(code) => Err(Fault::Refused {
            code: code.parse().unwrap_or(UNKNOWN),
            text: said("grpc-message").unwrap_or_default(),
        }),
    }
}
