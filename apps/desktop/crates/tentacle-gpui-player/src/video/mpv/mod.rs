//! La liaison à libmpv : l'API client chargée à l'exécution (`ffi.rs`), ses valeurs (`node.rs`),
//! un cœur asynchrone et son fil d'évènements (`core.rs`), le rendu en mémoire (`render_sw.rs` :
//! les aperçus ; `render_fbo.rs` : la vidéo sous X11). Sans règle. Reprise telle quelle du bureau d'avant.

pub(crate) mod clock;
mod core;
mod events;
pub(crate) mod ffi;
pub(crate) mod heaps;
#[cfg(target_os = "linux")]
mod linux_probe;
mod node;
// Mac Intel : l'API de rendu OpenGL (sa libmpv n'a ni Vulkan ni MoltenVK).
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
mod render_gl;
// Linux, X11 : l'API de rendu OpenGL dans une texture à nous (`surface/linux_render.rs`).
#[cfg(target_os = "linux")]
mod render_fbo;
mod render_sw;
pub(crate) mod seek_guard;
mod shot;
pub(crate) mod trace;

pub use core::{CoreError, EndReason, MpvCore, MpvEvent};
#[cfg(target_os = "linux")]
pub(crate) use linux_probe::knows_wlhostvk;
pub use node::Node;
#[cfg(target_os = "linux")]
pub use render_fbo::{FboRender, RawCore};
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub use render_gl::{CglContext, CglPixelFormat, GlContext, GlRender, clear_black};
pub use render_sw::SwRender;
pub use shot::Shot;
