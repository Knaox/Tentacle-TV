//! L'API de rendu OPENGL de libmpv (`render_gl.h`) — Mac INTEL seulement.
//!
//! La libmpv d'Intel est construite SANS Vulkan ni MoltenVK (`packaging/macos/deps/mac-x86_64.sh`,
//! le « macvk » chauffait les Mac Intel) : la sortie `gpu-next` + contexte `moltenvk` d'Apple Silicon
//! n'y existe pas — mpv lisait le film, le son partait, et l'image restait NOIRE (TestFlight 1.50.0,
//! 01/12). Le montage d'Intel est celui de l'app Electron (`docs/MACOS-FENETRE-VIDEO.md`) : mpv rend
//! dans un contexte OpenGL à nous (profil 3.2 core, RGBA 8 bits, renderer classique), VideoToolbox
//! sans copie par `CGLTexImageIOSurface2D`. Le contexte CGL naît ici ; la couche qui l'affiche est
//! `video/surface/macos_gl_layer.rs`. Le contexte de rendu de mpv naît AVANT `vo=libmpv` (contexte
//! OpenGL COURANT : mpv y lit les extensions) et meurt AVANT la destruction du cœur (mpv l'attend).
//! Repris du bureau d'avant (Blitz, `Tentacle-Coeur` 7976afad7), oublié au passage à GPUI.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::core::MpvCore;
use super::ffi::{self, Api};

const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;
const MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME: c_int = 12;

#[repr(C)]
struct OpenGlInitParams {
    get_proc_address: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>,
    get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
struct OpenGlFbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    internal_format: c_int,
}

pub type CglContext = *mut c_void;
pub type CglPixelFormat = *mut c_void;

#[link(name = "OpenGL", kind = "framework")]
unsafe extern "C" {
    fn CGLChoosePixelFormat(attribs: *const c_int, pix: *mut CglPixelFormat, npix: *mut c_int) -> c_int;
    fn CGLCreateContext(pix: CglPixelFormat, share: CglContext, ctx: *mut CglContext) -> c_int;
    fn CGLSetCurrentContext(ctx: CglContext) -> c_int;
    fn CGLLockContext(ctx: CglContext) -> c_int;
    fn CGLUnlockContext(ctx: CglContext) -> c_int;
    fn CGLRetainContext(ctx: CglContext) -> CglContext;
    fn CGLReleaseContext(ctx: CglContext);
    fn CGLRetainPixelFormat(pix: CglPixelFormat) -> CglPixelFormat;
    fn CGLReleasePixelFormat(pix: CglPixelFormat);
    fn glGetIntegerv(pname: u32, data: *mut c_int);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(mask: u32);
    fn glFlush();
}

unsafe extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// `RTLD_DEFAULT` de macOS (`<dlfcn.h>` : `((void *) -2)`).
const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

const GL_VIEWPORT: u32 = 0x0BA2;
const GL_DRAW_FRAMEBUFFER_BINDING: u32 = 0x8CA6;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;

/// Le format de pixels de la chaîne Electron : accéléré, RGBA 8 bits, 3.2 core, sans profondeur
/// ni flottant (aucune plage étendue à servir). `AllowOfflineRenderers` et la bascule automatique
/// GARDENT le GPU intégré d'un MacBook Pro à deux GPU (Apple QA1734).
const PIXEL_FORMAT: [c_int; 11] = [
    73,  // kCGLPFAAccelerated
    96,  // kCGLPFAAllowOfflineRenderers
    101, // kCGLPFASupportsAutomaticGraphicsSwitching
    8, 24, // kCGLPFAColorSize
    11, 8, // kCGLPFAAlphaSize (⚠️ 11 est l'alpha, pas la profondeur)
    99, 0x3200, // kCGLPFAOpenGLProfile, kCGLOGLPVersion_3_2_Core
    0, 0,
];

unsafe extern "C" fn proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY : le cadre OpenGL est lié à l'exécutable (bloc `#[link]` ci-dessus) : ses symboles
    // sont visibles de partout ; `name` est une chaîne C de mpv.
    unsafe { dlsym(RTLD_DEFAULT, name) }
}

extern "C" fn on_update(data: *mut c_void) {
    // SAFETY : `data` est l'`AtomicBool` retenu par le rendu (libéré après le contexte).
    let dirty = unsafe { &*(data as *const AtomicBool) };
    dirty.store(true, Ordering::Release);
}

/// Le contexte OpenGL de la vidéo et son format (retenus ; relâchés au `Drop`).
pub struct GlContext {
    pub context: CglContext,
    pub format: CglPixelFormat,
}

// SAFETY : des poignées CGL, comptées par référence ; chaque usage se fait sous verrou.
unsafe impl Send for GlContext {}
unsafe impl Sync for GlContext {}

impl GlContext {
    pub fn create() -> Option<Self> {
        let (mut format, mut count) = (std::ptr::null_mut(), 0);
        // SAFETY : liste d'attributs terminée par 0.
        unsafe { CGLChoosePixelFormat(PIXEL_FORMAT.as_ptr(), &mut format, &mut count) };
        if format.is_null() {
            eprintln!("[lecteur] OpenGL : format de pixels refusé");
            return None;
        }
        let mut context = std::ptr::null_mut();
        // SAFETY : format valide, aucun contexte partagé.
        if unsafe { CGLCreateContext(format, std::ptr::null_mut(), &mut context) } != 0 || context.is_null() {
            // SAFETY : le format vient d'être créé, il n'a pas d'autre propriétaire.
            unsafe { CGLReleasePixelFormat(format) };
            eprintln!("[lecteur] OpenGL : contexte refusé");
            return None;
        }
        Some(Self { context, format })
    }

    /// Une référence de plus, rendue à la couche (`copyCGL…`), qui la relâche elle-même.
    pub fn retain_format(&self) -> CglPixelFormat {
        // SAFETY : format vivant (retenu par `self`).
        unsafe { CGLRetainPixelFormat(self.format) }
    }

    pub fn retain_context(&self) -> CglContext {
        // SAFETY : contexte vivant (retenu par `self`).
        unsafe { CGLRetainContext(self.context) }
    }
}

impl Drop for GlContext {
    fn drop(&mut self) {
        // SAFETY : les deux références prises à la création.
        unsafe {
            CGLReleaseContext(self.context);
            CGLReleasePixelFormat(self.format);
        }
    }
}

/// Le contexte de rendu de mpv, lié à un `GlContext`.
pub struct GlRender {
    api: &'static Api,
    ctx: *mut ffi::mpv_render_context,
    dirty: Arc<AtomicBool>,
    /// Le contexte OpenGL, retenu : courant pendant la libération (exigence de mpv).
    gl: CglContext,
}

// SAFETY : mpv permet le rendu depuis n'importe quel fil, jamais deux à la fois — la couche
// (`macos_gl_layer.rs`) tient le rendu sous un verrou.
unsafe impl Send for GlRender {}

impl GlRender {
    pub fn create(core: &MpvCore, gl: &GlContext) -> Option<Self> {
        let api = ffi::api().ok()?;
        // SAFETY : contexte vivant ; rendu courant le temps de la création (mpv y lit ses extensions).
        unsafe { CGLSetCurrentContext(gl.context) };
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
        // SAFETY : signatures de `render.h` ; `params` se termine par `INVALID`.
        let r = unsafe { (api.render_create)(&mut ctx, core.handle(), params.as_mut_ptr()) };
        // SAFETY : plus aucun contexte courant sur ce fil (celui de l'interface).
        unsafe { CGLSetCurrentContext(std::ptr::null_mut()) };
        if r < 0 || ctx.is_null() {
            // SAFETY : mpv rend une chaîne statique pour tout code d'erreur.
            let why = unsafe { CStr::from_ptr((api.error_string)(r)) };
            eprintln!(
                "[lecteur] OpenGL : contexte de rendu de mpv refusé ({})",
                why.to_string_lossy()
            );
            return None;
        }
        let dirty = Arc::new(AtomicBool::new(true));
        let data = Arc::as_ptr(&dirty) as *mut c_void;
        // SAFETY : le contexte vient de naître ; `dirty` vit jusqu'après `render_free`.
        unsafe { (api.render_set_update_callback)(ctx, Some(on_update), data) };
        // SAFETY : contexte vivant ; relâché au `Drop`.
        let gl = unsafe { CGLRetainContext(gl.context) };
        Some(Self { api, ctx, dirty, gl })
    }

    /// Une image nouvelle attend d'être dessinée (lu par la couche à chaque rafraîchissement).
    pub fn wants_draw(&self) -> bool {
        self.dirty.load(Ordering::Acquire)
    }

    /// Dessine l'image courante dans le tampon que la couche a rendu courant (le contexte CGL de
    /// la couche est courant sur ce fil), à la taille de sa fenêtre d'affichage.
    pub fn draw(&self) {
        // Le réveil est lu (mpv l'exige) ; l'image courante se dessine dans tous les cas : la
        // couche redemande aussi un dessin quand elle change de taille.
        self.dirty.store(false, Ordering::Release);
        // SAFETY : contexte vivant, un seul fil à la fois (verrou de la couche).
        unsafe { (self.api.render_update)(self.ctx) };
        let (mut fbo, mut viewport) = (0, [0; 4]);
        // SAFETY : un contexte OpenGL est courant (celui que Core Animation vient de lier).
        unsafe {
            glGetIntegerv(GL_DRAW_FRAMEBUFFER_BINDING, &mut fbo);
            glGetIntegerv(GL_VIEWPORT, viewport.as_mut_ptr());
        }
        let mut target = OpenGlFbo {
            fbo,
            w: viewport[2].max(1),
            h: viewport[3].max(1),
            internal_format: 0,
        };
        // mpv dessine l'origine en HAUT, OpenGL l'attend en BAS.
        let mut flip: c_int = 1;
        // Core Animation cadence déjà le dessin à l'écran (couche asynchrone) : mpv ne doit pas
        // ATTENDRE l'heure de l'image dans ce rappel — il tiendrait le fil qui dessine jusqu'à une
        // image entière (`render.h` : à couper quand l'appelant se cale lui-même sur l'écran).
        let mut block: c_int = 0;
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
                kind: MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME,
                data: (&mut block as *mut c_int).cast(),
            },
            ffi::mpv_render_param {
                kind: ffi::MPV_RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        // SAFETY : `params` se termine par `INVALID` ; le tampon lié est celui de la couche.
        unsafe {
            (self.api.render_render)(self.ctx, params.as_mut_ptr());
            glFlush();
        }
    }
}

/// Sans contexte de rendu (lecteur fermé, couche montrée avant la lecture) : du noir.
pub fn clear_black() {
    // SAFETY : appelé depuis le dessin de la couche, contexte courant.
    unsafe {
        glClearColor(0.0, 0.0, 0.0, 1.0);
        glClear(GL_COLOR_BUFFER_BIT);
        glFlush();
    }
}

impl Drop for GlRender {
    fn drop(&mut self) {
        // D'abord le contexte (plus de rappel), puis l'`AtomicBool` (retenu par `self.dirty`) ;
        // le contexte OpenGL COURANT pendant la libération (mpv y détruit ses textures).
        // Verrouillé : Core Animation se sert du même contexte sur son fil.
        // SAFETY : contexte de rendu et contexte OpenGL vivants, retenus par `self`.
        unsafe {
            CGLLockContext(self.gl);
            CGLSetCurrentContext(self.gl);
            (self.api.render_free)(self.ctx);
            CGLSetCurrentContext(std::ptr::null_mut());
            CGLUnlockContext(self.gl);
            CGLReleaseContext(self.gl);
        }
    }
}
