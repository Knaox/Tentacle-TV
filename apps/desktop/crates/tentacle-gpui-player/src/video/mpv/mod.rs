//! La liaison à libmpv : l'API client chargée à l'exécution (`ffi.rs`), ses valeurs (`node.rs`),
//! un cœur asynchrone et son fil d'évènements (`core.rs`), le rendu en mémoire (`render_sw.rs` :
//! les aperçus). Sans règle. Reprise telle quelle du bureau d'avant.

pub(crate) mod clock;
mod core;
mod events;
pub(crate) mod ffi;
mod heaps;
mod node;
// Mac Intel : l'API de rendu OpenGL (sa libmpv n'a ni Vulkan ni MoltenVK).
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
mod render_gl;
mod render_sw;
pub(crate) mod seek_guard;
pub(crate) mod trace;

pub use core::{CoreError, EndReason, MpvCore, MpvEvent};
pub use node::Node;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub use render_gl::{CglContext, CglPixelFormat, GlContext, GlRender, clear_black};
pub use render_sw::SwRender;
