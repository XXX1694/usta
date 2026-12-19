use ade_core::{BusRecv, BusSubscription};
use gpui_kit::{Context, Task};

const BATCH_LIMIT: usize = 512;

pub(crate) fn pump<T: 'static>(
    mut subscription: BusSubscription,
    cx: &mut Context<T>,
    receive: impl Fn(&mut T, Vec<BusRecv>, &mut Context<T>) + 'static,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let mut batch = vec![subscription.recv().await];
            while batch.len() < BATCH_LIMIT && !is_closed(&batch) {
                match subscription.try_recv() {
                    Some(next) => batch.push(next),
                    None => break,
                }
            }
            let closed = is_closed(&batch);
            let delivered = this.update(cx, |target, cx| receive(target, batch, cx));
            if closed || delivered.is_err() {
                break;
            }
        }
    })
}

fn is_closed(batch: &[BusRecv]) -> bool {
    matches!(batch.last(), Some(BusRecv::Closed))
}
