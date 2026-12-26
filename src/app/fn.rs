use super::*;

/// Maps a browser DOM `KeyboardEvent.key` and physical `code` string into an `euv::KeyCode`.
///
/// # Arguments
///
/// - `&str` - Browser `KeyboardEvent.key` value.
/// - `&str` - Browser physical `KeyboardEvent.code` value.
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
fn web_map_dom_key(key: &str, code_str: &str) -> KeyCode {
    match code_str {
        "KeyW" => return KeyCode::Character('w'),
        "KeyA" => return KeyCode::Character('a'),
        "KeyS" => return KeyCode::Character('s'),
        "KeyD" => return KeyCode::Character('d'),
        "KeyE" => return KeyCode::Character('e'),
        "KeyF" => return KeyCode::Character('f'),
        "KeyH" => return KeyCode::Character('h'),
        "KeyM" => return KeyCode::Character('m'),
        "KeyQ" => return KeyCode::Character('q'),
        "KeyR" => return KeyCode::Character('r'),
        "KeyT" => return KeyCode::Character('t'),
        "KeyG" => return KeyCode::Character('g'),
        "KeyN" => return KeyCode::Character('n'),
        "KeyP" => return KeyCode::Character('p'),
        "KeyU" => return KeyCode::Character('u'),
        "KeyV" => return KeyCode::Character('v'),
        "KeyC" => return KeyCode::Character('c'),
        "Space" => return KeyCode::Space,
        _ => {}
    }
    match key {
        "Enter" => KeyCode::Enter,
        "Backspace" => KeyCode::Backspace,
        "Delete" => KeyCode::Delete,
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        " " => KeyCode::Space,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        other if other.chars().count() == 1 => other
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
        _ => KeyCode::Unknown,
    }
}

/// Drains all queued WebAssembly multi-touch pointer events accumulated since the previous simulation tick.
///
/// # Returns
///
/// - `Vec<TouchPointerEvent>` - Ordered multi-touch pointer events for the active frame.
pub(crate) fn drain_web_touch_events() -> Vec<TouchPointerEvent> {
    WEB_TOUCH_EVENTS.with(|slot: &RefCell<Vec<TouchPointerEvent>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            take(&mut *guard)
        } else {
            Vec::new()
        }
    })
}

/// Returns the monotonically increasing WebGL context-restoration epoch counter.
///
/// # Returns
///
/// - `u32` - Number of `webglcontextrestored` recoveries observed in this session.
pub(crate) fn web_gl_context_restored_epoch() -> u32 {
    WEB_GL_CONTEXT_RESTORED_EPOCH.with(Cell::get)
}

/// Enqueues a normalized multi-touch contact event for `TouchController::poll_with_pointers`.
///
/// # Arguments
///
/// - `TouchPointerEvent` - Pointer event carrying browser `pointerId`, phase, and logical position.
fn web_push_touch_event(ev: TouchPointerEvent) {
    WEB_TOUCH_EVENTS.with(|slot: &RefCell<Vec<TouchPointerEvent>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            if guard.len() >= 128 {
                guard.clear();
            }
            guard.push(ev);
        }
    });
}

/// Computes the normalized positive `euv` pointer identifier from a typed DOM `PointerEvent`.
///
/// # Arguments
///
/// - `&PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `u64` - Stable positive pointer identifier.
fn web_pointer_id(ev: &PointerEvent) -> u64 {
    i64::from(ev.pointer_id()).unsigned_abs().saturating_add(1)
}

/// Computes the canvas-local logical position from a typed DOM `PointerEvent`.
///
/// # Arguments
///
/// - `&PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `Point` - Logical canvas-local coordinates.
fn web_pointer_pos(ev: &PointerEvent) -> Point {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_VIEWPORT_RECT.with(Cell::get);
    let pos_x: f32 = (f64::from(ev.client_x()) - left) as f32;
    let pos_y: f32 = (f64::from(ev.client_y()) - top) as f32;
    Point::new(pos_x, pos_y)
}

/// Converts a typed DOM `PointerEvent` into an `euv::WindowEvent` using cached canvas metrics.
///
/// # Arguments
///
/// - `WindowId` - Target `euv` window identifier.
/// - `&PointerEvent` - Browser DOM pointer event.
/// - `u8` - Event kind (`0` move, `1` down, `2` up).
///
/// # Returns
///
/// - `WindowEvent` - Normalized cross-platform pointer window event.
fn web_pointer_window_event(wid: WindowId, ev: &PointerEvent, kind: u8) -> WindowEvent {
    let pos: Point = web_pointer_pos(ev);
    let pid: u64 = web_pointer_id(ev);
    let ptype: String = ev.pointer_type();
    let device: PointerDevice = if ptype == WEB_PTR_TYPE_TOUCH {
        PointerDevice::Touch
    } else if ptype == WEB_PTR_TYPE_PEN {
        PointerDevice::Stylus
    } else {
        PointerDevice::Mouse
    };
    let pressed: bool = match kind {
        1 => true,
        2 => false,
        _ => ev.buttons() != 0 || device == PointerDevice::Touch,
    };
    let pressure: f32 = if pressed { 1.0 } else { 0.0 };
    let mods: Modifiers =
        Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
    let btn: PointerButton = match ev.button() {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    };
    match kind {
        1 => WindowEvent::PointerDown(
            wid,
            euv::PointerEvent::new(pid, device, pos, btn, pressure, mods),
        ),
        2 => WindowEvent::PointerUp(
            wid,
            euv::PointerEvent::new(pid, device, pos, btn, pressure, mods),
        ),
        _ => WindowEvent::PointerMove(
            wid,
            euv::PointerEvent::new(pid, device, pos, btn, pressure, mods),
        ),
    }
}

/// Reads the live browser CSS viewport preferring `visualViewport` (when not pinch-zoomed) and `documentElement.clientWidth/Height`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, bool, f32)` - `(css_w, css_h, offset_left, offset_top, matches_layout, dpr)`.
fn web_read_viewport_geometry(win: &Window, doc: &Document) -> (f64, f64, f64, f64, bool, f32) {
    let dpr_raw: f64 = win.device_pixel_ratio();
    let dpr: f32 = if dpr_raw.is_finite() && dpr_raw > 0.0 {
        ViewportMetrics::clamp_scale(dpr_raw as f32).clamp(0.5, 4.0)
    } else {
        1.0
    };
    let (layout_w, layout_h): (f64, f64) = if let Some(root) = doc.document_element() {
        let cw: f64 = f64::from(root.client_width());
        let ch: f64 = f64::from(root.client_height());
        if cw >= 64.0 && ch >= 64.0 {
            (cw, ch)
        } else {
            let iw: f64 = win
                .inner_width()
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|w: &f64| w.is_finite() && *w >= 64.0)
                .unwrap_or(f64::from(APP_WINDOW_WIDTH));
            let ih: f64 = win
                .inner_height()
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|h: &f64| h.is_finite() && *h >= 64.0)
                .unwrap_or(f64::from(APP_WINDOW_HEIGHT));
            (iw, ih)
        }
    } else {
        let iw: f64 = win
            .inner_width()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|w: &f64| w.is_finite() && *w >= 64.0)
            .unwrap_or(f64::from(APP_WINDOW_WIDTH));
        let ih: f64 = win
            .inner_height()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|h: &f64| h.is_finite() && *h >= 64.0)
            .unwrap_or(f64::from(APP_WINDOW_HEIGHT));
        (iw, ih)
    };
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|val: &f64| val.is_finite() && *val > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0);
            if let (Some(width_val), Some(height_val)) = (vw, vh) {
                let offset_left: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_LEFT))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let offset_top: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_TOP))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let matches_layout: bool = offset_left.abs() <= 0.5
                    && offset_top.abs() <= 0.5
                    && (width_val - layout_w).abs() <= 1.5
                    && (height_val - layout_h).abs() <= 1.5;
                return (
                    width_val,
                    height_val,
                    offset_left,
                    offset_top,
                    matches_layout,
                    dpr,
                );
            }
        }
    }
    (layout_w, layout_h, 0.0, 0.0, true, dpr)
}

/// Synchronizes `<canvas>` CSS bounds, physical backing store dimensions, `App` viewport, and safe-area insets.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
/// - `&HtmlCanvasElement` - Mounted `<canvas>` element.
fn web_sync_canvas_viewport(win: &Window, doc: &Document, canvas: &HtmlCanvasElement) {
    let (css_w, css_h, off_left, off_top, matches_layout, dpr): (f64, f64, f64, f64, bool, f32) =
        web_read_viewport_geometry(win, doc);
    let next_style: String = if matches_layout {
        WEB_CANVAS_FULL_STYLE.to_string()
    } else {
        format!(
            "position:fixed;left:{off_left:.2}px;top:{off_top:.2}px;width:{css_w:.2}px;height:{css_h:.2}px;{WEB_CANVAS_COMMON_STYLE_TAIL}"
        )
    };
    let should_apply_style: bool = WEB_CANVAS_LAST_STYLE.with(|slot: &RefCell<String>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            if *guard == next_style {
                false
            } else {
                *guard = next_style.clone();
                true
            }
        } else {
            true
        }
    });
    if should_apply_style {
        let _: Result<(), JsValue> = canvas.set_attribute(WEB_ATTR_STYLE, &next_style);
    }
    let rect: DomRect = canvas.get_bounding_client_rect();
    let left: f64 = if rect.left().is_finite() {
        rect.left()
    } else {
        off_left
    };
    let top: f64 = if rect.top().is_finite() {
        rect.top()
    } else {
        off_top
    };
    WEB_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((left, top, css_w, css_h, dpr));
    });
    let metrics: ViewportMetrics = ViewportMetrics::from_logical(css_w, css_h, dpr);
    let phys_w: u32 = metrics.get_physical_width();
    let phys_h: u32 = metrics.get_physical_height();
    if canvas.width() != phys_w {
        canvas.set_width(phys_w);
    }
    if canvas.height() != phys_h {
        canvas.set_height(phys_h);
    }
    let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    WEB_MINECRAFT_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
            if current != measured {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, measured));
            }
        }
    });
}

/// Schedules the retained `requestAnimationFrame` callback on `win`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
fn web_request_next_frame(win: &Window) {
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallbackSlot| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(callback) = guard.as_ref()
        {
            let func: &Function = callback.as_ref().unchecked_ref();
            drop(win.request_animation_frame(func));
        }
    });
}

/// Dispatches a `WindowEvent` built from `wid` into the active WebAssembly `App`.
///
/// # Arguments
///
/// - `F` - Closure constructing the `WindowEvent` for the active window ID.
fn web_dispatch_window_event<F>(build: F)
where
    F: FnOnce(WindowId) -> WindowEvent,
{
    WEB_MINECRAFT_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(build(wid));
        }
    });
}

/// Automatically boots EuvCraft on WebAssembly and wires browser canvas, multi-touch pointer, viewport, and rAF events.
#[wasm_bindgen(start)]
pub fn euv_minecraft_web_boot() {
    let Some(win): Option<Window> = window() else {
        return;
    };
    let Some(doc): Option<Document> = win.document() else {
        return;
    };
    let (init_w, init_h, _, _, _, init_dpr): (f64, f64, f64, f64, bool, f32) =
        web_read_viewport_geometry(&win, &doc);
    WEB_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((0.0, 0.0, init_w, init_h, init_dpr));
    });
    let mut config: AppConfig = EuvCraftApp::build_config_for(false, false);
    config.get_mut_window().set_size(
        init_w.round().max(64.0) as u32,
        init_h.round().max(64.0) as u32,
    );
    let Ok(mut app) = App::new(config) else {
        return;
    };
    let mut scene: MinecraftScene = MinecraftScene::create_with_mobile(false, false);
    if let Ok(loc_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_LOCATION))
        && let Ok(search_val) = Reflect::get(&loc_val, &JsValue::from_str(WEB_PROP_SEARCH))
        && let Some(search_str) = search_val.as_string()
        && let Some(pos) = search_str.find(WEB_QUERY_SHOWCASE)
    {
        let rest: &str = &search_str[pos + WEB_QUERY_SHOWCASE.len()..];
        let preset: &str = rest.split('&').next().unwrap_or("");
        if !preset.is_empty() {
            scene.apply_showcase_preset(preset);
        }
    }
    scene.set_last_vp_w(init_w.max(64.0) as f32);
    scene.set_last_vp_h(init_h.max(64.0) as f32);
    scene.bind_safe_area_signal(app.safe_area_signal());
    let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
    app.attach_game_host(host.clone());
    let viewport_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Paint::Background(Color::rgb(12, 16, 22))
    };
    app.mount(move || host.mount_viewport(viewport_style));
    let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS) else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    canvas.set_tab_index(0);
    WEB_MINECRAFT_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(app);
        }
    });
    web_sync_canvas_viewport(&win, &doc, &canvas);
    let on_ctx_menu: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |ev: Event| {
        ev.prevent_default();
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_CONTEXT_MENU,
        on_ctx_menu.as_ref().unchecked_ref(),
    ));
    on_ctx_menu.forget();
    let on_move: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                web_push_touch_event(TouchPointerEvent::new(
                    web_pointer_id(&ev),
                    TouchPointerPhase::Move,
                    web_pointer_pos(&ev),
                ));
            }
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 0));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_MOVE,
        on_move.as_ref().unchecked_ref(),
    ));
    on_move.forget();
    let canvas_down: HtmlCanvasElement = canvas.clone();
    let on_down: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            drop(canvas_down.set_pointer_capture(ev.pointer_id()));
            drop(canvas_down.focus());
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                web_push_touch_event(TouchPointerEvent::new(
                    web_pointer_id(&ev),
                    TouchPointerPhase::Down,
                    web_pointer_pos(&ev),
                ));
            }
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 1));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_DOWN,
        on_down.as_ref().unchecked_ref(),
    ));
    on_down.forget();
    let canvas_up: HtmlCanvasElement = canvas.clone();
    let on_up: Closure<dyn FnMut(PointerEvent)> = Closure::wrap(Box::new(move |ev: PointerEvent| {
        ev.stop_propagation();
        if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
            web_push_touch_event(TouchPointerEvent::new(
                web_pointer_id(&ev),
                TouchPointerPhase::Up,
                web_pointer_pos(&ev),
            ));
        }
        web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 2));
        drop(canvas_up.release_pointer_capture(ev.pointer_id()));
    })
        as Box<dyn FnMut(PointerEvent)>);
    drop(
        canvas
            .add_event_listener_with_callback(WEB_EVENT_POINTER_UP, on_up.as_ref().unchecked_ref()),
    );
    on_up.forget();
    let canvas_cancel: HtmlCanvasElement = canvas.clone();
    let on_cancel: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            ev.stop_propagation();
            let pid: u64 = web_pointer_id(&ev);
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                web_push_touch_event(TouchPointerEvent::new(
                    pid,
                    TouchPointerPhase::Cancel,
                    web_pointer_pos(&ev),
                ));
            }
            web_dispatch_window_event(|wid: WindowId| WindowEvent::PointerCancel(wid, pid));
            drop(canvas_cancel.release_pointer_capture(ev.pointer_id()));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_LOST_POINTER_CAPTURE,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_win_up: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                web_push_touch_event(TouchPointerEvent::new(
                    web_pointer_id(&ev),
                    TouchPointerPhase::Up,
                    web_pointer_pos(&ev),
                ));
            }
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 2));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_UP,
        on_win_up.as_ref().unchecked_ref(),
    ));
    on_win_up.forget();
    let on_win_cancel: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            let pid: u64 = web_pointer_id(&ev);
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                web_push_touch_event(TouchPointerEvent::new(
                    pid,
                    TouchPointerPhase::Cancel,
                    web_pointer_pos(&ev),
                ));
            }
            web_dispatch_window_event(|wid: WindowId| WindowEvent::PointerCancel(wid, pid));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_win_cancel.as_ref().unchecked_ref(),
    ));
    on_win_cancel.forget();
    let on_blur: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |_: Event| {
        web_push_touch_event(TouchPointerEvent::new(
            0,
            TouchPointerPhase::CancelAll,
            Point::new(0.0, 0.0),
        ));
        web_dispatch_window_event(|wid: WindowId| WindowEvent::Focused(wid, false));
    }) as Box<dyn FnMut(Event)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_BLUR, on_blur.as_ref().unchecked_ref()));
    on_blur.forget();
    let on_gl_lost: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |ev: Event| {
        ev.prevent_default();
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_LOST,
        on_gl_lost.as_ref().unchecked_ref(),
    ));
    on_gl_lost.forget();
    let on_gl_restored: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |_: Event| {
        WEB_GL_CONTEXT_RESTORED_EPOCH.with(|cell: &Cell<u32>| {
            cell.set(cell.get().wrapping_add(1));
        });
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_RESTORED,
        on_gl_restored.as_ref().unchecked_ref(),
    ));
    on_gl_restored.forget();
    let on_wheel: Closure<dyn FnMut(WheelEvent)> = Closure::wrap(Box::new(move |ev: WheelEvent| {
        ev.prevent_default();
        let dx: f32 = ev.delta_x() as f32;
        let dy: f32 = ev.delta_y() as f32;
        web_dispatch_window_event(|wid: WindowId| WindowEvent::Scroll(wid, Point::new(dx, dy)));
    })
        as Box<dyn FnMut(WheelEvent)>);
    drop(
        canvas.add_event_listener_with_callback(WEB_EVENT_WHEEL, on_wheel.as_ref().unchecked_ref()),
    );
    on_wheel.forget();
    let on_key_down: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key: String = ev.key();
            let code_str: String = ev.code();
            let mapped: KeyCode = web_map_dom_key(&key, &code_str);
            if matches!(
                mapped,
                KeyCode::Space
                    | KeyCode::ArrowUp
                    | KeyCode::ArrowDown
                    | KeyCode::ArrowLeft
                    | KeyCode::ArrowRight
                    | KeyCode::Tab
            ) {
                ev.prevent_default();
            }
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            let repeat: bool = ev.repeat();
            web_dispatch_window_event(|wid: WindowId| {
                WindowEvent::KeyDown(wid, KeyEvent::new(mapped, mods, repeat))
            });
            if !mods.get_ctrl() && !mods.get_meta() && key.chars().count() == 1 {
                web_dispatch_window_event(|wid: WindowId| WindowEvent::TextInput(wid, key));
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_KEY_DOWN,
        on_key_down.as_ref().unchecked_ref(),
    ));
    on_key_down.forget();
    let on_key_up: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key: String = ev.key();
            let code_str: String = ev.code();
            let mapped: KeyCode = web_map_dom_key(&key, &code_str);
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            web_dispatch_window_event(|wid: WindowId| {
                WindowEvent::KeyUp(wid, KeyEvent::new(mapped, mods, false))
            });
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_KEY_UP, on_key_up.as_ref().unchecked_ref()),
    );
    on_key_up.forget();
    let win_resize: Window = win.clone();
    let doc_resize: Document = doc.clone();
    let canvas_resize: HtmlCanvasElement = canvas.clone();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_sync_canvas_viewport(&win_resize, &doc_resize, &canvas_resize);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_RESIZE, on_resize.as_ref().unchecked_ref()),
    );
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_ORIENTATION_CHANGE,
        on_resize.as_ref().unchecked_ref(),
    ));
    if let Ok(screen_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        && !screen_val.is_null()
        && !screen_val.is_undefined()
        && let Ok(orient_val) = Reflect::get(&screen_val, &JsValue::from_str(WEB_PROP_ORIENTATION))
        && let Ok(orient_target) = orient_val.dyn_into::<EventTarget>()
    {
        drop(orient_target.add_event_listener_with_callback(
            WEB_EVENT_CHANGE,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    if let Ok(vv_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && let Ok(vv_target) = vv_val.dyn_into::<EventTarget>()
    {
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_resize.as_ref().unchecked_ref(),
        ));
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_SCROLL,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    on_resize.forget();
    let win_raf: Window = win.clone();
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallbackSlot| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(Closure::wrap(Box::new(move |ts_ms: f64| {
                let prev_ms: f64 = WEB_RAF_LAST_TS.with(|cell: &Cell<f64>| cell.replace(ts_ms));
                let dt_secs: f32 = if prev_ms > 0.0 {
                    (((ts_ms - prev_ms) * 0.001) as f32).clamp(1.0 / 240.0, 0.05)
                } else {
                    FIXED_STEP_SECS
                };
                WEB_MINECRAFT_APP.with(|app_slot: &RefCell<Option<App>>| {
                    if let Ok(mut app_guard) = app_slot.try_borrow_mut()
                        && let Some(app_ref) = app_guard.as_mut()
                    {
                        let _: Result<FrameStats, PlatformError> = app_ref.step_game_frame(dt_secs);
                    }
                });
                web_request_next_frame(&win_raf);
            }) as Box<dyn FnMut(f64)>));
        }
    });
    web_request_next_frame(&win);
}
