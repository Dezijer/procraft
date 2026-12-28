// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream recovery/verification code; see LICENSE-FORK.md.
//! The desktop gallery's export worker must come back through its normal error path, even
//! when a device or renderer unwinds, so its caller can dismiss the progress card.

pub(crate) fn gallery_attempt<T>(
    write: impl FnOnce() -> Result<T, String>,
    closed: impl FnOnce(),
) -> Result<T, String> {
    let panic_error =
        |panic: Box<dyn std::any::Any + Send>| format!("it stopped: {}", procraft_gpu::panic_message(panic.as_ref()));
    let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(write))
        .map_err(panic_error)
        .and_then(|r| r);
    // On cancellation or an unwind, let go of the session tracked by the card's Cancel.
    // Dropping that last handle can itself enter the graphics backend.
    let released = std::panic::catch_unwind(std::panic::AssertUnwindSafe(closed)).map_err(panic_error);
    written.and_then(|value| released.map(|()| value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::panic)]
    fn a_gallery_renderer_panic_ends_the_worker_as_an_error_and_releases_the_session() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        let closed = Arc::new(AtomicBool::new(false));
        let ended = Arc::new(AtomicBool::new(false));
        let worker = {
            let closed = Arc::clone(&closed);
            let ended = Arc::clone(&ended);
            std::thread::spawn(move || {
                // A deterministic unwind at the renderer boundary, not a claim about a particular
                // display driver. A worker that unwinds past this point leaves the card running.
                let result = gallery_attempt::<()>(
                    || panic!("graphics device stopped during gallery export"),
                    || closed.store(true, Ordering::SeqCst),
                );
                ended.store(result.is_err(), Ordering::SeqCst);
                result
            })
        };
        let result = worker
            .join()
            .expect("the gallery worker returned a result, not a panic");
        assert!(result.unwrap_err().contains("graphics device stopped"));
        assert!(closed.load(Ordering::SeqCst), "session retained after device failure");
        assert!(ended.load(Ordering::SeqCst), "no error result to end the export card");
    }

    #[test]
    #[allow(clippy::panic)]
    fn failure_while_releasing_the_graphics_session_also_ends_the_export() {
        let result = gallery_attempt(|| Ok(()), || panic!("graphics session release failed"));
        assert!(result.unwrap_err().contains("graphics session release failed"));
    }

    #[test]
    fn successful_and_failed_gallery_exports_still_close_once_and_keep_their_results() {
        use std::cell::Cell;
        let closes = Cell::new(0);
        let closed = || closes.set(closes.get() + 1);
        assert_eq!(gallery_attempt(|| Ok(42), closed), Ok(42));
        assert_eq!(closes.get(), 1);
        assert_eq!(
            gallery_attempt::<()>(|| Err("out of space".into()), closed),
            Err("out of space".into())
        );
        assert_eq!(closes.get(), 2);
    }
}
