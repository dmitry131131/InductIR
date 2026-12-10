use crate::budget::Budget;
use anyhow::Result;
use std::thread;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use z3::{Config, Context, ContextHandle, with_z3_config};

// Each call owns a fresh context so its resource counter and interrupts are local.
pub(crate) async fn run<T: Send + Sync + 'static>(
    budget: Budget,
    solve: impl FnOnce() -> Result<T> + Send + Sync + 'static,
) -> Result<Option<T>> {
    if budget.remaining().is_some_and(|d| d.is_zero()) {
        return Ok(None);
    }

    let (cancellation, active) = oneshot::channel::<()>();

    let job = spawn_blocking(move || {
        let remaining = budget.remaining();

        if remaining.is_some_and(|d| d.is_zero()) || cancellation.is_closed() {
            return Ok(None);
        }

        let mut config = Config::new();

        if let Some(limit) = remaining {
            config.set_timeout_msec(limit.as_millis().clamp(1, u32::MAX.into()) as u64);
        }

        config.set_param_value("rlimit", &budget.rlimit.to_string());

        with_z3_config(&config, move || {
            let context = Context::thread_local();
            let interrupt = context.handle();
            let runtime = Handle::current();
            let (finished, done) = oneshot::channel::<()>();

            thread::scope(|scope| {
                scope.spawn(move || watch_cancellation(runtime, cancellation, done, interrupt));

                // Wake the watcher on return or unwind before leaving the scope.
                let _finished = finished;
                solve().map(Some)
            })
        })
    });

    let result = match budget.remaining() {
        Some(limit) => timeout(limit, job).await,
        None => Ok(job.await),
    };

    drop(active);

    match result {
        Ok(joined) => joined?,
        Err(_) => Ok(None),
    }
}

fn watch_cancellation(
    runtime: Handle,
    mut cancellation: oneshot::Sender<()>,
    mut done: oneshot::Receiver<()>,
    interrupt: ContextHandle<'_>,
) {
    let cancelled = runtime.block_on(async {
        tokio::select! {
            _ = cancellation.closed() => true,
            _ = &mut done => false,
        }
    });

    if cancelled {
        // An interrupt during parsing can precede entry into check/query.
        // Repeat until the call returns, including during runtime shutdown.
        while done.try_recv() == Err(oneshot::error::TryRecvError::Empty) {
            interrupt.interrupt();
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;
    use z3::{SatResult, Solver};

    #[tokio::test]
    async fn dropping_the_future_interrupts_its_native_check() {
        let (ready, prepared) = oneshot::channel();
        let (resume, gate) = oneshot::channel();
        let (finished, result) = oneshot::channel();
        let budget = Budget::new(Duration::from_secs(5), 0);

        let task = tokio::spawn(run(budget, move || {
            // Sixteen distinct integers cannot fit in fifteen slots.
            let solver = Solver::new();
            let mut formula = String::new();
            let mut names = Vec::new();

            for i in 0..16 {
                let name = format!("x{i}");
                writeln!(formula, "(declare-const {name} Int)")?;
                writeln!(formula, "(assert (and (>= {name} 0) (< {name} 15)))")?;
                names.push(name);
            }

            writeln!(formula, "(assert (distinct {}))", names.join(" "))?;
            solver.load_smtlib2(formula)?;
            ready.send(()).unwrap();
            gate.blocking_recv()?;
            finished.send(solver.check()).unwrap();
            Ok(())
        }));

        prepared.await.unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        resume.send(()).unwrap();
        let answer = timeout(Duration::from_secs(2), result)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(answer, SatResult::Unknown);
    }
}
