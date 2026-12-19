use super::*;

#[cfg(target_arch = "wasm32")]
pub(crate) type WebRafCallbackSlot = RefCell<Option<Closure<dyn FnMut(f64)>>>;
