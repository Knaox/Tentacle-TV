//! Mac INTEL : la couche vidéo OpenGL — une `CAOpenGLLayer` À NOUS, rangée dans la couche racine de
//! notre vue hôte (`macos.rs`), SOUS la vue de GPUI : la même place que la `CAMetalLayer` d'Apple
//! Silicon (`macos_layer.rs`). mpv y rend par l'API OpenGL (`mpv/render_gl.rs`).
//!
//! La couche est ASYNCHRONE tant qu'elle se montre : Core Animation lui demande à chaque
//! rafraîchissement si elle a une image (`canDraw…`, une lecture atomique), et ne dessine que si
//! mpv en a donné une. Cachée, elle ne demande plus rien. Reprise du bureau d'avant (Blitz).

// OpenGL et `CAOpenGLLayer` sont dépréciés par Apple, mais présents jusqu'à macOS 26 : c'est le
// montage voulu pour Intel (`mpv/render_gl.rs`), pas un oubli.
#![allow(deprecated)]

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::encode::{Encode, Encoding};
use objc2::rc::Retained;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::NSObject;
use objc2_quartz_core::{CALayer, CAOpenGLLayer};

use super::super::mpv::{CglContext, CglPixelFormat, GlContext, GlRender, MpvCore, clear_black};

/// `CGLContextObj`, `CGLPixelFormatObj`, `const CVTimeStamp *` tels que le runtime les décrit.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct ContextPtr(CglContext);
#[repr(transparent)]
#[derive(Clone, Copy)]
struct FormatPtr(CglPixelFormat);
#[repr(transparent)]
#[derive(Clone, Copy)]
struct TimeStampPtr(*const c_void);
// SAFETY : des pointeurs ; les structures pointées se comparent par leur nom (champs omis).
unsafe impl Encode for ContextPtr {
    const ENCODING: Encoding = Encoding::Pointer(&Encoding::Struct("_CGLContextObject", &[]));
}
unsafe impl Encode for FormatPtr {
    const ENCODING: Encoding = Encoding::Pointer(&Encoding::Struct("_CGLPixelFormatObject", &[]));
}
unsafe impl Encode for TimeStampPtr {
    const ENCODING: Encoding = Encoding::Pointer(&Encoding::Struct("?", &[]));
}

pub struct GlLayerState {
    gl: GlContext,
    render: Mutex<Option<GlRender>>,
    /// Un dessin est dû sans image neuve (taille changée, couche montrée, PiP).
    redraw: AtomicBool,
}

define_class!(
    // SAFETY : CAOpenGLLayer se sous-classe ; l'état est protégé (verrou, atomique).
    #[unsafe(super(CAOpenGLLayer, CALayer, NSObject))]
    #[name = "TentacleGpuiGlVideoLayer"]
    #[ivars = GlLayerState]
    pub struct GlVideoLayer;

    impl GlVideoLayer {
        #[unsafe(method(copyCGLPixelFormatForDisplayMask:))]
        fn copy_pixel_format(&self, _mask: u32) -> FormatPtr {
            FormatPtr(self.ivars().gl.retain_format())
        }

        // Le contexte de la couche EST celui où mpv a créé son rendu (ses textures y vivent).
        #[unsafe(method(copyCGLContextForPixelFormat:))]
        fn copy_context(&self, _format: FormatPtr) -> ContextPtr {
            ContextPtr(self.ivars().gl.retain_context())
        }

        #[unsafe(method(canDrawInCGLContext:pixelFormat:forLayerTime:displayTime:))]
        fn can_draw(&self, _ctx: ContextPtr, _format: FormatPtr, _time: f64, _ts: TimeStampPtr) -> bool {
            let state = self.ivars();
            state.redraw.load(Ordering::Acquire)
                || state.render.try_lock().is_ok_and(|r| r.as_ref().is_some_and(GlRender::wants_draw))
        }

        // Core Animation a rendu le contexte courant et lié SON tampon : mpv y dessine.
        #[unsafe(method(drawInCGLContext:pixelFormat:forLayerTime:displayTime:))]
        fn draw(&self, _ctx: ContextPtr, _format: FormatPtr, _time: f64, _ts: TimeStampPtr) {
            let state = self.ivars();
            state.redraw.store(false, Ordering::Release);
            match state.render.lock().as_deref() {
                Ok(Some(render)) => {
                    render.draw();
                    super::macos_layer::note_gl_frame();
                }
                _ => clear_black(),
            }
        }
    }
);

impl GlVideoLayer {
    pub fn create(gl: GlContext) -> Retained<Self> {
        let this = Self::alloc().set_ivars(GlLayerState {
            gl,
            render: Mutex::new(None),
            redraw: AtomicBool::new(true),
        });
        let layer: Retained<Self> = unsafe { msg_send![super(this), init] };
        layer.setOpaque(true);
        layer.setNeedsDisplayOnBoundsChange(true);
        layer.setAnchorPoint(objc2_core_foundation::CGPoint::new(0.0, 0.0));
        layer
    }

    /// Un dessin est dû même sans image neuve de mpv.
    pub fn redraw(&self) {
        self.ivars().redraw.store(true, Ordering::Release);
    }

    /// Montrée : Core Animation la sonde à chaque rafraîchissement ; cachée : plus rien.
    pub fn set_live(&self, live: bool) {
        if live {
            self.redraw();
        }
        self.setAsynchronous(live);
    }

    /// Le rendu de mpv naît dans le contexte de la couche (avant `vo=libmpv`).
    pub fn attach(&self, core: &MpvCore) -> bool {
        let Some(render) = GlRender::create(core, &self.ivars().gl) else {
            return false;
        };
        if let Ok(mut slot) = self.ivars().render.lock() {
            *slot = Some(render);
        }
        self.redraw();
        true
    }

    /// Plus de dessin demandé, puis le rendu de mpv libéré (sous le verrou : jamais pendant un
    /// dessin), AVANT la destruction du cœur.
    pub fn detach(&self) {
        self.setAsynchronous(false);
        if let Ok(mut slot) = self.ivars().render.lock() {
            slot.take();
        }
    }
}
