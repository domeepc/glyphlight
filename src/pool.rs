//! The threads that light is traced on: one for each core, kept for good.
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Mutex};

/// Work lent to a thread of the pool, and where it says it has finished.
type Job = (&'static (dyn Fn() + Sync), Sender<()>);

/// A thread for each core but the caller's, kept for good: starting threads every frame made the
/// NVIDIA driver on Windows stall for a tenth of a second at a time.
static WORKERS: LazyLock<Vec<Sender<Job>>> = LazyLock::new(|| {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let worker = |_| {
        let (tx, rx) = channel::<Job>();
        std::thread::spawn(move || {
            for (job, done) in rx {
                job();
                let _ = done.send(());
            }
        });
        tx
    };
    (1..cores).map(worker).collect()
});

/// Fills `out`, `run` items at a time, over all cores. `work` must not call this itself: it would
/// wait for the very thread it runs on.
pub(super) fn bands<T: Send>(out: &mut [T], run: usize, work: impl Fn(usize, &mut [T]) + Sync) {
    if out.len() <= run {
        // Not worth waking anyone for.
        if !out.is_empty() {
            work(0, out);
        }
        return;
    }
    let next = Mutex::new(out.chunks_mut(run).enumerate());
    let job = || {
        loop {
            let Some((i, run)) = next.lock().unwrap().next() else { break };
            work(i, run)
        }
    };
    let job: &(dyn Fn() + Sync) = &job;
    // SAFETY: only the lifetime changes. No worker touches `job` after it has answered or dropped
    // its `done`, and this function neither returns nor unwinds before every one of them has.
    let lent = unsafe { std::mem::transmute::<&(dyn Fn() + Sync), &'static (dyn Fn() + Sync)>(job) };
    let (done, finished) = channel();
    let sent = WORKERS.iter().filter(|w| w.send((lent, done.clone())).is_ok()).count();
    drop(done);
    let own = catch_unwind(AssertUnwindSafe(job));
    // A worker that panics drops its `done` unanswered, so this ends, one short.
    let answered = finished.iter().count();
    if let Err(panic) = own {
        resume_unwind(panic);
    }
    assert_eq!(answered, sent, "a tracing thread panicked");
}

/// What `work` makes of each `run` of `items`, in their order, over all cores, by `bands`.
pub(super) fn gathered<T: Sync, R: Send>(items: &[T], run: usize, work: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let mut out: Vec<Option<R>> = items.chunks(run).map(|_| None).collect();
    bands(&mut out, 1, |i, out| out[0] = Some(work(&items[i * run..items.len().min((i + 1) * run)])));
    out.into_iter().flatten().collect()
}

/// How many threads `bands` works on.
pub fn cores() -> usize {
    WORKERS.len() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_threads_gather_comes_in_order_with_nothing_left_out() {
        let items: Vec<u32> = (0..1003).collect();
        assert_eq!(gathered(&items, 10, |run| run.to_vec()).concat(), items);
        assert!(gathered(&[0u32; 0], 10, |run| run.len()).is_empty());
    }

    #[test]
    fn bands_fill_every_row_once_each_time() {
        let mut rows = vec![0; 1000];
        for call in 1..=50 {
            bands(&mut rows, 7, |i, run| {
                for (k, row) in run.iter_mut().enumerate() {
                    *row += i * 7 + k;
                }
            });
            assert!(rows.iter().enumerate().all(|(n, &r)| r == n * call));
        }
    }
}
