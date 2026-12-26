use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc;

use crate::frame::{Line, Lines};
use crate::speech::{Answer, Heard, answering, asking, heard, telling};

const MOST_WAITING: usize = 16;
const MOST_NOISE: u32 = 10;

#[derive(Debug)]
pub(crate) enum Word {
    Heard(Heard),
    Babbles,
}

pub(crate) struct Link {
    says: Option<mpsc::UnboundedSender<String>>,
    asked: u64,
}

impl Link {
    pub(crate) fn over(
        reads: impl AsyncRead + Send + Unpin + 'static,
        writes: impl AsyncWrite + Send + Unpin + 'static,
    ) -> (Self, mpsc::Receiver<Word>) {
        let (says, said) = mpsc::unbounded_channel();
        let (tells, told) = mpsc::channel(MOST_WAITING);
        tokio::spawn(writes_down(writes, said));
        tokio::spawn(listens(reads, tells));
        let link = Self {
            says: Some(says),
            asked: 0,
        };
        (link, told)
    }

    fn says(&self, line: String) {
        if let Some(says) = &self.says {
            let _ = says.send(line);
        }
    }

    pub(crate) fn asks(&mut self, method: &str, about: &Value) -> u64 {
        self.asked += 1;
        self.says(asking(self.asked, method, about));
        self.asked
    }

    pub(crate) fn tells(&self, method: &str, about: &Value) {
        self.says(telling(method, about));
    }

    pub(crate) fn answers(&self, id: &Value, answer: Answer) {
        self.says(answering(id, answer));
    }

    pub(crate) fn hangs_up(&mut self) {
        self.says = None;
    }
}

async fn writes_down(
    mut writes: impl AsyncWrite + Unpin,
    mut said: mpsc::UnboundedReceiver<String>,
) {
    while let Some(mut line) = said.recv().await {
        line.push('\n');
        let written = async {
            writes.write_all(line.as_bytes()).await?;
            writes.flush().await
        };
        if written.await.is_err() {
            return;
        }
    }
}

async fn listens(reads: impl AsyncRead + Unpin, tells: mpsc::Sender<Word>) {
    let mut lines = Lines::of(reads);
    let mut noise = 0;
    while let Ok(Some(line)) = lines.next().await {
        let word = match &line {
            Line::Whole(line) if line.trim_ascii().is_empty() => continue,
            Line::Whole(line) => heard(line).map(Word::Heard),
            Line::TooLong => None,
        };
        drop(line);
        noise = match word {
            Some(_) => 0,
            None => noise + 1,
        };
        if word.is_none() {
            tracing::debug!(noise, "an agent printed a line that is not of the protocol");
        }
        let babbles = (noise == MOST_NOISE).then_some(Word::Babbles);
        if let Some(word) = word.or(babbles)
            && tells.send(word).await.is_err()
        {
            return;
        }
    }
}
