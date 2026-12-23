use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const LOOK: Duration = Duration::from_millis(5);

pub(crate) fn joined<T>(work: JoinHandle<T>, patience: Duration) -> Option<T> {
    let deadline = Instant::now() + patience;
    while !work.is_finished() {
        if Instant::now() >= deadline {
            return None;
        }
        thread::sleep(LOOK);
    }
    work.join().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_reads_a_pipe_that_never_ends_is_left() {
        let (reads, writes) = std::io::pipe().unwrap();
        let read = |mut reads: std::io::PipeReader| {
            thread::spawn(move || std::io::Read::read(&mut reads, &mut [0; 8]).ok())
        };
        let waits = read(reads.try_clone().unwrap());
        assert_eq!(joined(waits, Duration::from_millis(100)), None);
        drop(writes);
        assert_eq!(joined(read(reads), Duration::from_secs(20)), Some(Some(0)));
    }
}
