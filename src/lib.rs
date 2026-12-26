//! euv-minecraft
//!
//! Photorealistic 512x512 multi-material PBR infinite voxel sandbox built with euv.

mod app;
mod atmosphere;
mod audio;
mod avatar;
mod block;
mod input;
mod material;
mod mesh;
mod mob;
mod physics;
mod player;
mod render;
mod rpg;
mod scene;
mod storage;
mod ui;
mod vfx;
mod world;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use app::*;
pub use atmosphere::*;
pub use block::*;
pub use material::*;
pub use mesh::*;
pub use mob::*;
pub use physics::*;
pub use player::*;
pub use render::*;
pub use rpg::*;
pub use scene::*;
pub use storage::*;
pub use ui::*;
pub use vfx::*;
pub use world::*;

pub(crate) use {audio::*, avatar::*, input::*};

#[cfg(target_arch = "wasm32")]
use std::cell::{Cell, RefCell};
use std::{
    any::Any,
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::{PI, TAU},
    mem::{swap, take},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env::args,
    num::NonZeroUsize,
    process::exit,
    sync::MutexGuard,
    thread::{Scope, ScopedJoinHandle, available_parallelism, scope, spawn},
    time::Instant,
};
#[cfg(target_os = "macos")]
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
};

use euv::{
    AlphaMode3D, App, AppConfig, AppMode, Color, DirectGpuScenePass, FlexFactor, FrameStats,
    GameEngineHost, GameRenderContext, GameScene, GpuMaterialData3D, GpuPackedLocalLight,
    GpuPbrDrawBatch, GpuPbrInstance3D, GpuPbrMeshBuffer, GpuPbrScenePass, GpuTextureMipUpload,
    HeadlessPlatform, ImageBuffer, InputState, KeyCode, KeyValueStore, Length,
    PBR_PSO_VARIANT_ALPHA_BLEND, PBR_PSO_VARIANT_OPAQUE, PlatformBackend, PlatformError,
    PlatformKind, Point, PointerButton, PresentMode, PrincipledMaterial3D, QuantizedVertex3D, Rect,
    RenderBufferPool, RenderConfig, RenderMode, SafeAreaInsets, Signal, Size, Style, TextureSlot3D,
    style,
};
#[cfg(test)]
use euv::{
    DamageRegion, Framebuffer, GraphicsBackend, LayoutEngine, LayoutStats, PlatformCapabilities,
    Renderer, SceneHandle, SceneTree,
};
#[cfg(target_arch = "wasm32")]
use euv::{
    KeyEvent, Modifiers, PointerDevice, ViewportMetrics, WebPlatform, WindowEvent, WindowId,
};
#[cfg(target_arch = "wasm32")]
use js_sys::{Function, Reflect};
use lombok_macros::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Document, DomRect, Event, EventTarget, HtmlCanvasElement, KeyboardEvent, PointerEvent,
    WheelEvent, Window, window,
};
