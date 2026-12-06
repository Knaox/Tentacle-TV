//! Un contexte OpenGL SANS FENÊTRE, par EGL — là où mpv rend l'image de l'API de rendu : la
//! plateforme « device » (`EGL_EXT_platform_device` : NVIDIA comme Mesa) sur la carte de la page
//! (`device.rs`), sinon « surfaceless » (Mesa). Ni X11 ni Wayland : le contexte ne dessine dans
//! aucune fenêtre, il rend dans une texture que l'on relit (`texture.rs`).
//!
//! libEGL est chargée à l'exécution (glvnd, présente partout où il y a un pilote graphique). Son
//! affichage reste initialisé jusqu'à la fin du processus : jamais `eglTerminate` (un autre contexte
//! EGL du processus — le repli OpenGL de GPUI — pourrait partager l'affichage).

use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

use super::device::{self, DeviceInfo};

type Display = *mut c_void;
type Context = *mut c_void;
type Config = *mut c_void;
type Device = *mut c_void;

type QueryDevices = unsafe extern "C" fn(i32, *mut Device, *mut i32) -> u32;
type QueryDeviceString = unsafe extern "C" fn(Device, i32) -> *const c_char;

const EGL_NONE: i32 = 0x3038;
const EGL_VENDOR: i32 = 0x3053;
const EGL_EXTENSIONS: i32 = 0x3055;
const EGL_RENDERER_EXT: i32 = 0x335F;
const EGL_PLATFORM_DEVICE_EXT: u32 = 0x313F;
const EGL_PLATFORM_SURFACELESS_MESA: u32 = 0x31DD;
const EGL_OPENGL_API: u32 = 0x30A2;
const EGL_OPENGL_ES_API: u32 = 0x30A0;
const EGL_RENDERABLE_TYPE: i32 = 0x3040;
const EGL_OPENGL_BIT: i32 = 0x0008;
const EGL_OPENGL_ES3_BIT: i32 = 0x0040;
const EGL_CONTEXT_MAJOR_VERSION: i32 = 0x3098;
const EGL_CONTEXT_MINOR_VERSION: i32 = 0x30FB;
const EGL_CONTEXT_OPENGL_PROFILE_MASK: i32 = 0x30FD;

/// Les fonctions d'EGL, résolues une fois.
pub(super) struct Egl {
    _lib: libloading::Library,
    pub(super) get_proc_address: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    get_platform_display: unsafe extern "C" fn(u32, *mut c_void, *const isize) -> Display,
    initialize: unsafe extern "C" fn(Display, *mut i32, *mut i32) -> u32,
    bind_api: unsafe extern "C" fn(u32) -> u32,
    choose_config: unsafe extern "C" fn(Display, *const i32, *mut Config, i32, *mut i32) -> u32,
    create_context: unsafe extern "C" fn(Display, Config, Context, *const i32) -> Context,
    destroy_context: unsafe extern "C" fn(Display, Context) -> u32,
    pub(super) make_current: unsafe extern "C" fn(Display, *mut c_void, *mut c_void, Context) -> u32,
    get_error: unsafe extern "C" fn() -> i32,
    query_devices: Option<QueryDevices>,
    query_device_string: Option<QueryDeviceString>,
}

/// L'affichage EGL du processus (la carte choisie) et ce qu'il dit de lui.
pub(super) struct Shared {
    pub(super) egl: Egl,
    pub(super) display: Display,
    pub(super) label: String,
}

// SAFETY : un `EGLDisplay` est un identifiant de processus, sûr entre fils (EGL 1.5) ; les
// contextes, eux, ne sont courants que sur le fil de rendu qui les crée.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

static SHARED: OnceLock<Result<Shared, String>> = OnceLock::new();

/// L'affichage EGL du processus, ouvert au premier lecteur ; `Err` : pas d'OpenGL sans fenêtre ici
/// (le lecteur rendra alors en logiciel).
pub(super) fn shared() -> Result<&'static Shared, String> {
    SHARED.get_or_init(open).as_ref().map_err(Clone::clone)
}

/// `get_proc_address` pour mpv : les fonctions OpenGL du contexte courant.
pub(crate) unsafe extern "C" fn mpv_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    match shared() {
        // SAFETY : `name` est une chaîne C de mpv ; EGL résout aussi les fonctions du cœur d'OpenGL
        // (EGL 1.5 / `EGL_KHR_get_all_proc_addresses`).
        Ok(shared) => unsafe { (shared.egl.get_proc_address)(name) },
        Err(_) => std::ptr::null_mut(),
    }
}

fn load() -> Result<Egl, String> {
    // SAFETY : libEGL (glvnd) n'a pas de constructeur à effet de bord.
    let lib = unsafe { libloading::Library::new("libEGL.so.1") }.map_err(|_| "libEGL absente".to_owned())?;
    macro_rules! sym {
        ($name:literal) => {
            // SAFETY : la signature est celle d'`egl.h` (EGL 1.5).
            *unsafe { lib.get(concat!($name, "\0").as_bytes()) }.map_err(|_| format!("EGL sans {}", $name))?
        };
    }
    let get_proc_address: unsafe extern "C" fn(*const c_char) -> *mut c_void = sym!("eglGetProcAddress");
    // SAFETY : les extensions de client, résolues par EGL lui-même (glvnd les sert toutes).
    let ext = |name: &CStr| unsafe { get_proc_address(name.as_ptr()) };
    let (devices, device_string) = (ext(c"eglQueryDevicesEXT"), ext(c"eglQueryDeviceStringEXT"));
    Ok(Egl {
        get_proc_address,
        get_platform_display: sym!("eglGetPlatformDisplay"),
        initialize: sym!("eglInitialize"),
        bind_api: sym!("eglBindAPI"),
        choose_config: sym!("eglChooseConfig"),
        create_context: sym!("eglCreateContext"),
        destroy_context: sym!("eglDestroyContext"),
        make_current: sym!("eglMakeCurrent"),
        get_error: sym!("eglGetError"),
        // SAFETY : pointeurs rendus par `eglGetProcAddress` pour ces noms exacts (EGL_EXT_device_*).
        query_devices: (!devices.is_null())
            .then(|| unsafe { std::mem::transmute::<*mut c_void, QueryDevices>(devices) }),
        query_device_string: (!device_string.is_null())
            .then(|| unsafe { std::mem::transmute::<*mut c_void, QueryDeviceString>(device_string) }),
        _lib: lib,
    })
}

/// Ce qu'EGL dit d'un périphérique (`EGL_EXT_device_query`, `EGL_EXT_device_query_name`).
fn describe(egl: &Egl, dev: Device) -> DeviceInfo {
    let text = |what: i32| -> String {
        let Some(query) = egl.query_device_string else {
            return String::new();
        };
        // SAFETY : `dev` vient d'`eglQueryDevicesEXT` ; la chaîne rendue est tenue par EGL.
        let p = unsafe { query(dev, what) };
        if p.is_null() {
            return String::new();
        }
        // SAFETY : chaîne C terminée, valide tant que l'affichage l'est.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    };
    let (extensions, vendor) = (text(EGL_EXTENSIONS), text(EGL_VENDOR));
    DeviceInfo {
        software: extensions.contains("EGL_MESA_device_software"),
        nvidia: extensions.contains("EGL_NV_device_cuda") || vendor.contains("NVIDIA"),
        renderer: text(EGL_RENDERER_EXT),
    }
}

fn open() -> Result<Shared, String> {
    let egl = load()?;
    let card = crate::video::gpu_choice::card();
    let mut candidates: Vec<(u32, Device, String)> = Vec::new();
    if let Some(query) = egl.query_devices {
        let mut devices = [std::ptr::null_mut(); 16];
        let mut count = 0;
        // SAFETY : tableau de 16 places, `count` ≤ 16 au retour.
        unsafe { query(16, devices.as_mut_ptr(), &mut count) };
        let found = &devices[..count.clamp(0, 16) as usize];
        let infos: Vec<DeviceInfo> = found.iter().map(|&dev| describe(&egl, dev)).collect();
        for index in device::ranked(&infos, card) {
            candidates.push((EGL_PLATFORM_DEVICE_EXT, found[index], infos[index].label()));
        }
    }
    candidates.push((
        EGL_PLATFORM_SURFACELESS_MESA,
        std::ptr::null_mut(),
        "surfaceless".to_owned(),
    ));
    for (platform, native, label) in candidates {
        let attrs = [EGL_NONE as isize];
        // SAFETY : plateforme et périphérique d'EGL ; liste d'attributs terminée par `EGL_NONE`.
        let display = unsafe { (egl.get_platform_display)(platform, native, attrs.as_ptr()) };
        let (mut major, mut minor) = (0, 0);
        // SAFETY : l'affichage vient d'être obtenu.
        if display.is_null() || unsafe { (egl.initialize)(display, &mut major, &mut minor) } == 0 {
            continue;
        }
        let label = format!("EGL {major}.{minor} · {label}");
        return Ok(Shared { egl, display, label });
    }
    Err("aucun affichage EGL sans fenêtre".to_owned())
}

/// Un contexte OpenGL COURANT sur le fil qui l'a créé (le fil de rendu), et rien d'autre.
pub(super) struct Current {
    shared: &'static Shared,
    context: Context,
    /// OpenGL ES (repli quand le cœur d'OpenGL 3.2 manque), dit au diagnostic.
    pub(super) gles: bool,
}

impl Current {
    /// OpenGL 3.2 (profil cœur), sinon OpenGL ES 3 ; laissé COURANT sur ce fil.
    pub(super) fn create() -> Result<Self, String> {
        let shared = shared()?;
        let egl = &shared.egl;
        let tries: [(u32, i32, &[i32]); 2] = [
            (
                EGL_OPENGL_API,
                EGL_OPENGL_BIT,
                &[
                    EGL_CONTEXT_MAJOR_VERSION,
                    3,
                    EGL_CONTEXT_MINOR_VERSION,
                    2,
                    EGL_CONTEXT_OPENGL_PROFILE_MASK,
                    1,
                    EGL_NONE,
                ],
            ),
            (
                EGL_OPENGL_ES_API,
                EGL_OPENGL_ES3_BIT,
                &[EGL_CONTEXT_MAJOR_VERSION, 3, EGL_NONE],
            ),
        ];
        for (api, bit, attributes) in tries {
            // SAFETY : affichage initialisé ; listes d'attributs terminées par `EGL_NONE`.
            unsafe {
                if (egl.bind_api)(api) == 0 {
                    continue;
                }
                let wanted = [EGL_RENDERABLE_TYPE, bit, EGL_NONE];
                let (mut config, mut count) = (std::ptr::null_mut(), 0);
                (egl.choose_config)(shared.display, wanted.as_ptr(), &mut config, 1, &mut count);
                // Sans configuration (`EGL_KHR_no_config_context`) : aucune surface n'en a besoin.
                let config = if count > 0 { config } else { std::ptr::null_mut() };
                let context = (egl.create_context)(shared.display, config, std::ptr::null_mut(), attributes.as_ptr());
                if context.is_null() {
                    continue;
                }
                // Sans surface (`EGL_KHR_surfaceless_context`) : l'image va dans notre texture.
                let none = std::ptr::null_mut();
                if (egl.make_current)(shared.display, none, none, context) == 0 {
                    (egl.destroy_context)(shared.display, context);
                    continue;
                }
                return Ok(Self {
                    shared,
                    context,
                    gles: api == EGL_OPENGL_ES_API,
                });
            }
        }
        // SAFETY : sans argument.
        let code = unsafe { (egl.get_error)() };
        Err(format!("contexte OpenGL refusé par EGL (0x{code:x})"))
    }

    pub(super) fn label(&self) -> &str {
        &self.shared.label
    }

    /// Une fonction OpenGL du contexte courant (`None` : absente).
    pub(super) fn proc(&self, name: &CStr) -> Option<*mut c_void> {
        // SAFETY : nom C terminé.
        let p = unsafe { (self.shared.egl.get_proc_address)(name.as_ptr()) };
        (!p.is_null()).then_some(p)
    }
}

impl Drop for Current {
    fn drop(&mut self) {
        let none = std::ptr::null_mut();
        // SAFETY : le contexte est courant sur ce fil (le fil de rendu le crée et le détruit).
        unsafe {
            (self.shared.egl.make_current)(self.shared.display, none, none, none);
            (self.shared.egl.destroy_context)(self.shared.display, self.context);
        }
    }
}
