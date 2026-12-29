//! Handler backends: how a routed tool call reaches real work.
//!
//! Two backends ship with the crate:
//!
//! * [`NativeBackend`] — a bounded pool of reusable child processes speaking
//!   one framed JSON line per request. A registration may reserve a separate
//!   control session so cancellation-class tools never queue behind slow
//!   ordinary calls. Accepted work carries no internal deadline — a viable
//!   request runs to completion and only a real transport failure ends it.
//! * [`InProcessBackend`] — the embedding host's own handler, a trait-object
//!   call performed in the dispatcher's process.

mod discovery;
mod in_process;
mod native;

pub use in_process::InProcessBackend;
pub use native::{NativeBackend, NativeSpec, REQUEST_PLACEHOLDER};

// A natural exit may race a timeout. Recheck before treating a kill error
// as a failure, and never block Drop waiting on a child we could not stop.
fn terminate_and_reap(child: &mut std::process::Child) {
    if let Ok(Some(_)) = child.try_wait() {
        return;
    }
    if child.kill().is_err() {
        if !matches!(child.try_wait(), Ok(Some(_))) {
            crate::lifecycle::cleanup_diagnostic("backend termination failed");
        }
        return;
    }
    if child.wait().is_err() {
        crate::lifecycle::cleanup_diagnostic("backend reap failed");
    }
}
