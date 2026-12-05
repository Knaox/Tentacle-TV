//! Linux : l'API de rendu OPENGL de libmpv (`render_gl.h`) dans une TEXTURE à nous — la vidéo
//! sous X11 (`video/surface/linux_render.rs`), où une libmpv LGPL n'a aucune sortie à elle (le
//! code X11 de mpv est GPL : `docs/LINUX-FENETRE-VIDEO.md`). mpv rend dans le contexte OpenGL SANS
//! FENÊTRE du fil de rendu (EGL, `linux_render/egl.rs`), qui relit l'image ; GPUI la peint.
//!
//! Le contexte de rendu naît sur le fil qui tient le contexte OpenGL COURANT (mpv y lit ses
//! extensions), AVANT `vo=libmpv`, et meurt sur ce même fil, contexte courant, AVANT la destruction
//! du cœur (mpv l'attend : `render.h`).

use std::ffi::{CStr, c_char, c_int, c_void};

use super::ffi::{self, Api};

const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;
/// `GL_RGBA8` : le format de la texture (`linux_render/texture.rs`) ; mpv en déduit sa profondeur
/// de tramage (8 bits) et y écrit un alpha opaque.
const GL_RGBA8: c_int = 0x8058;

/// `get_proc_address` de `render_gl.h` : les fonctions OpenGL du contexte courant.
pub type ProcAddress = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;

#[repr(C)]
struct OpenGlInitParams {
    get_proc_address: Option<ProcAddress>,
    get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
struct OpenGlFbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    internal_format: c_int,
}

/// Le `mpv_handle*` d'un cœur, passé au fil de rendu : l'API client se sert de n'importe quel fil,
/// et le cœur vit plus longtemps que le rendu (`VideoSurface::release_core` attend le fil).
pub struct RawCore(*mut ffi::mpv_handle);

// SAFETY : un `mpv_handle*` s'emploie depuis n'importe quel fil (client.h).
unsafe impl Send for RawCore {}

impl RawCore {
    pub fn of(core: &super::MpvCore) -> Self {
        Self(core.handle())
    }
}

/// Le rappel « une image attend » : appelé depuis un fil de mpv, il ne fait que RÉVEILLER.
type Wake = Box<dyn Fn() + Send + Sync>;

extern "C" fn on_update(data: *mut c_void) {
    // SAFETY : `data` est le `Wake` retenu par `FboRender`, libéré APRÈS le contexte.
    let wake = unsafe { &*(data as *const Wake) };
    wake();
}

pub struct FboRender {
    api: &'static Api,
    ctx: *mut ffi::mpv_render_context,
    wake: *mut Wake,
}

// SAFETY : un contexte de rendu s'emploie depuis n'importe quel fil, un seul à la fois (render.h) ;
// le fil de rendu de la surface en est le seul utilisateur.
unsafe impl Send for FboRender {}

impl FboRender {
    /// Le contexte OpenGL doit être COURANT sur ce fil.
    pub fn create(
        core: &RawCore,
        proc_address: ProcAddress,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let api = ffi::api().map_err(|_| "libmpv absente".to_owned())?;
        let mut api_type = *b"opengl\0";
        let mut init = OpenGlInitParams {
            get_proc_address: Some(proc_address),
            get_proc_address_ctx: std::ptr::null_mut(),
        };
        let mut params = [
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_API_TYPE,
                data: api_type.as_mut_ptr().cast(),
            },
            ffi::mpv_render_param {
                kind: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
                data: (&mut init as *mut OpenGlInitParams).cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        let mut ctx = std::ptr::null_mut();
        // SAFETY : signatures de `render.h` ; `params` se termine par `INVALID` ; le cœur est vivant.
        let r = unsafe { (api.render_create)(&mut ctx, core.0, params.as_mut_ptr()) };
        if r < 0 || ctx.is_null() {
            // SAFETY : mpv rend une chaîne statique pour tout code d'erreur.
            let why = unsafe { CStr::from_ptr((api.error_string)(r)) };
            return Err(format!("rendu OpenGL de mpv refusé ({})", why.to_string_lossy()));
        }
        let wake: *mut Wake = Box::into_raw(Box::new(Box::new(wake)));
        // SAFETY : le contexte vient de naître ; `wake` vit jusqu'à `drop`.
        unsafe { (api.render_set_update_callback)(ctx, Some(on_update), wake.cast()) };
        Ok(Self { api, ctx, wake })
    }

    /// Une image nouvelle attend-elle d'être rendue ? (À lire à chaque réveil : mpv l'exige.)
    pub fn has_frame(&self) -> bool {
        // SAFETY : contexte vivant, un seul fil.
        let flags = unsafe { (self.api.render_update)(self.ctx) };
        flags & ffi::MPV_RENDER_UPDATE_FRAME != 0
    }

    /// Rend l'image courante dans le tampon `fbo` (`width × height`), origine EN HAUT dans la
    /// mémoire relue (la relecture d'OpenGL part du bas : mpv ne retourne donc pas l'image). mpv
    /// attend l'heure de l'image avant de rendre : c'est ce qui cadence la vidéo.
    pub fn render(&self, fbo: u32, width: u32, height: u32) -> bool {
        let mut target = OpenGlFbo {
            fbo: fbo as c_int,
            w: width as c_int,
            h: height as c_int,
            internal_format: GL_RGBA8,
        };
        let mut flip: c_int = 0;
        let mut params = [
            ffi::mpv_render_param {
                kind: MPV_RENDER_PARAM_OPENGL_FBO,
                data: (&mut target as *mut OpenGlFbo).cast(),
            },
            ffi::mpv_render_param {
                kind: MPV_RENDER_PARAM_FLIP_Y,
                data: (&mut flip as *mut c_int).cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        // SAFETY : `params` se termine par `INVALID` ; le contexte OpenGL est courant sur ce fil.
        unsafe { (self.api.render_render)(self.ctx, params.as_mut_ptr()) >= 0 }
    }
}

impl Drop for FboRender {
    fn drop(&mut self) {
        // SAFETY : d'abord le contexte (plus de rappel après son retour ; le contexte OpenGL est
        // courant : mpv y détruit ses textures), puis le rappel.
        unsafe {
            (self.api.render_free)(self.ctx);
            drop(Box::from_raw(self.wake));
        }
    }
}
