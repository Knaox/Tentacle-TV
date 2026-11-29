//! L'API de rendu LOGICIELLE de libmpv (`render.h`, type `sw`) : mpv rend chaque image en mémoire,
//! à la taille demandée — les APERÇUS (l'image est ensuite peinte par GPUI, dans le cadre de la
//! carte). Le contexte naît AVANT `vo=libmpv` et meurt AVANT la destruction du cœur (mpv l'attend).

use std::ffi::{c_int, c_void};

use super::core::MpvCore;
use super::ffi::{self, Api};

/// Le rappel « une image attend » : appelé depuis un fil de mpv, il ne fait que RÉVEILLER.
type Wake = Box<dyn Fn() + Send + Sync>;

pub struct SwRender {
    api: &'static Api,
    ctx: *mut ffi::mpv_render_context,
    /// Retenu tant que le contexte vit (le rappel le lit).
    wake: *mut Wake,
}

// SAFETY : un contexte de rendu s'emploie depuis n'importe quel fil, un seul à la fois (render.h) ;
// le fil de rendu de l'aperçu en est le seul utilisateur après sa création.
unsafe impl Send for SwRender {}

extern "C" fn on_update(data: *mut c_void) {
    // SAFETY : `data` est le `Wake` retenu par `SwRender`, libéré APRÈS le contexte.
    let wake = unsafe { &*(data as *const Wake) };
    wake();
}

impl SwRender {
    pub fn create(core: &MpvCore, wake: impl Fn() + Send + Sync + 'static) -> Option<Self> {
        let api = ffi::api().ok()?;
        let mut api_type = *b"sw\0";
        let mut params = [
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_API_TYPE,
                data: api_type.as_mut_ptr().cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        let mut ctx = std::ptr::null_mut();
        // SAFETY : signatures de `render.h` ; `params` se termine par `INVALID`.
        let r = unsafe { (api.render_create)(&mut ctx, core.handle(), params.as_mut_ptr()) };
        if r < 0 || ctx.is_null() {
            return None;
        }
        let wake: *mut Wake = Box::into_raw(Box::new(Box::new(wake)));
        // SAFETY : le contexte vient de naître ; `wake` vit jusqu'à `drop`.
        unsafe { (api.render_set_update_callback)(ctx, Some(on_update), wake.cast()) };
        Some(Self { api, ctx, wake })
    }

    /// Une image nouvelle attend-elle d'être rendue ?
    pub fn has_frame(&self) -> bool {
        // SAFETY : contexte vivant, un seul fil.
        let flags = unsafe { (self.api.render_update)(self.ctx) };
        flags & ffi::MPV_RENDER_UPDATE_FRAME != 0
    }

    /// Rend l'image courante en `bgr0` (4 octets par pixel, le 4e indéfini) dans `pixels`.
    pub fn render(&self, width: u32, height: u32, pixels: &mut [u8]) -> bool {
        let mut size: [c_int; 2] = [width as c_int, height as c_int];
        let mut format = *b"bgr0\0";
        let mut stride = width as usize * 4;
        if pixels.len() < stride * height as usize {
            return false;
        }
        let mut params = [
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_SW_SIZE,
                data: size.as_mut_ptr().cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_SW_FORMAT,
                data: format.as_mut_ptr().cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_SW_STRIDE,
                data: (&mut stride as *mut usize).cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_SW_POINTER,
                data: pixels.as_mut_ptr().cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        // SAFETY : `pixels` couvre `stride × height` (vérifié ci-dessus).
        unsafe { (self.api.render_render)(self.ctx, params.as_mut_ptr()) >= 0 }
    }
}

impl Drop for SwRender {
    fn drop(&mut self) {
        // SAFETY : d'abord le contexte (plus de rappel après son retour), puis le rappel.
        unsafe {
            (self.api.render_free)(self.ctx);
            drop(Box::from_raw(self.wake));
        }
    }
}
