//! What the commands that wait for something run on: one thread, until their
//! work is over or somebody ends the program.

use std::{future, io};

use dardo_kernel::job::unless;
use tokio::runtime::{Builder, LocalOptions};
use tokio::signal;
#[cfg(unix)]
use tokio::signal::unix::SignalKind;

/// `None`: somebody ended it. What the work left in files or other programs
/// is gone by then.
pub fn run<T>(work: impl Future<Output = T>) -> io::Result<Option<T>> {
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build_local(LocalOptions::default())?;
    let done = runtime.block_on(unless(told_to_stop(), work));
    // A blocking call may go on for a while, and nobody needs it now.
    runtime.shutdown_background();
    Ok(done.ok())
}

async fn told_to_stop() {
    let _ = unless(ended(), signal::ctrl_c()).await;
}

/// By another program, or with the terminal that it runs in.
#[cfg(unix)]
async fn ended() {
    let closed = async {
        match outlives_the_terminal() {
            true => future::pending().await,
            false => signalled(SignalKind::hangup()).await,
        }
    };
    let _ = unless(signalled(SignalKind::terminate()), closed).await;
}

#[cfg(unix)]
async fn signalled(kind: SignalKind) {
    match signal::unix::signal(kind) {
        Ok(mut signals) => {
            signals.recv().await;
        }
        Err(_) => future::pending().await,
    }
}

/// With the window that it runs in. Windows gives it five seconds then.
#[cfg(windows)]
async fn ended() {
    match signal::windows::ctrl_close() {
        Ok(mut closed) => {
            closed.recv().await;
        }
        Err(_) => future::pending().await,
    }
}

/// Somebody started it with `nohup`.
#[cfg(unix)]
fn outlives_the_terminal() -> bool {
    let mut now = std::mem::MaybeUninit::uninit();
    // SAFETY: there is nothing to set, and so it only writes what is set now.
    unsafe {
        libc::sigaction(libc::SIGHUP, std::ptr::null(), now.as_mut_ptr()) == 0
            && now.assume_init().sa_sigaction == libc::SIG_IGN
    }
}
