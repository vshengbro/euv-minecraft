use super::*;

thread_local! {
    pub(crate) static WEB_MINECRAFT_APP: RefCell<Option<App>> = const { RefCell::new(None) };
    pub(crate) static WEB_RAF_CALLBACK: WebRafCallbackSlot = const { RefCell::new(None) };
    pub(crate) static WEB_RAF_LAST_TS: Cell<f64> = const { Cell::new(0.0) };
    pub(crate) static WEB_VIEWPORT_RECT: Cell<(f64, f64, f64, f64, f32)> =
        const { Cell::new((0.0, 0.0, 1280.0, 720.0, 1.0)) };
    pub(crate) static WEB_CANVAS_LAST_STYLE: RefCell<String> = const { RefCell::new(String::new()) };
    pub(crate) static WEB_TOUCH_EVENTS: RefCell<Vec<TouchPointerEvent>> =
        const { RefCell::new(Vec::new()) };
    pub(crate) static WEB_GL_CONTEXT_RESTORED_EPOCH: Cell<u32> = const { Cell::new(0) };
}
