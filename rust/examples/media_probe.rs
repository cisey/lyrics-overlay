#![forbid(unsafe_code)]
//! Diagnostic only: run interactively on Windows with a supported player open.
#[cfg(windows)]
#[tokio::main(flavor = "current_thread")]
async fn main() {
    use lyrics_overlay_core::media::{windows::poll, MediaEvent};
    let (tx, mut rx) = tokio::sync::watch::channel(MediaEvent::NoSession);
    let worker = tokio::spawn(poll(tx));
    for _ in 0..20 {
        if tokio::time::timeout(std::time::Duration::from_secs(8), rx.changed())
            .await
            .is_err()
        {
            eprintln!("No media update within 8 seconds");
            break;
        }
        println!("{:?}", *rx.borrow_and_update());
    }
    worker.abort();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Media probe requires Windows 10/11.");
}
