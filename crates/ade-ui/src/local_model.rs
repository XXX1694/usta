use std::future::Future;

use ade_small::{Door, Job, Line, runs_low};
use tokio::sync::oneshot;

pub(crate) fn away_from_the_window<T: Send + 'static>(
    work: impl Future<Output = Option<T>> + Send + 'static,
) -> oneshot::Receiver<Option<T>> {
    let (tell, told) = oneshot::channel();
    let begun = std::thread::Builder::new()
        .name("usta-small".to_owned())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let done = runtime.ok().and_then(|runtime| runtime.block_on(work));
            drop(tell.send(done));
        });
    if let Err(error) = begun {
        tracing::warn!(%error, "a small job has no thread");
    }
    told
}

pub(crate) async fn done(line: Line, door: Door, model: String, job: Job) -> Option<String> {
    let _turn = line.turn().await?;
    if runs_low().await || !door.is_open().await {
        return None;
    }
    match door.ask(&model, &job).await {
        Ok(told) => Some(told),
        Err(error) => {
            tracing::info!(%error, "the local model did not help this time");
            None
        }
    }
}
