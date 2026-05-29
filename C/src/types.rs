use ninja::manager::ShurikenManager;
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

// ========================
// Opaque types
// ========================
#[repr(C)]
pub struct NinjaManagerOpaque {
    _private: [u8; 0],
}

pub(crate) struct ManagerBox(pub Arc<AsyncMutex<ShurikenManager>>);
