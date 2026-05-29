use once_cell::sync::Lazy;
use tokio::runtime::{Builder, Runtime};

// ========================
// Global Tokio runtime
// ========================
pub(crate) static RUNTIME: Lazy<Runtime> = Lazy::new(|| {
    Builder::new_multi_thread()
        .enable_all()
        .worker_threads(4)
        .thread_name("ninja-ffi-runtime")
        .build()
        .expect("failed to build tokio runtime")
});
