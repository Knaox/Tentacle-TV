//! L'API client de libmpv (`client.h`), le strict nécessaire, CHARGÉE À L'EXÉCUTION : le bureau
//! se construit, se vérifie et se teste sans libmpv (Windows et Linux compris) ; sans elle, le
//! lecteur dit `EngineFailed` et l'app continue. Les valeurs des énumérations sont celles de
//! `client.h` (API 2.x) — jamais renumérotées.

#![allow(non_camel_case_types, dead_code)]

use std::ffi::{c_char, c_double, c_int, c_ulong, c_void};
use std::path::PathBuf;
use std::sync::OnceLock;

#[repr(C)]
pub struct mpv_handle {
    _private: [u8; 0],
}

pub type mpv_format = c_int;
pub const MPV_FORMAT_NONE: mpv_format = 0;
pub const MPV_FORMAT_STRING: mpv_format = 1;
pub const MPV_FORMAT_FLAG: mpv_format = 3;
pub const MPV_FORMAT_INT64: mpv_format = 4;
pub const MPV_FORMAT_DOUBLE: mpv_format = 5;
pub const MPV_FORMAT_NODE: mpv_format = 6;
pub const MPV_FORMAT_NODE_ARRAY: mpv_format = 7;
pub const MPV_FORMAT_NODE_MAP: mpv_format = 8;
pub const MPV_FORMAT_BYTE_ARRAY: mpv_format = 9;

pub type mpv_event_id = c_int;
pub const MPV_EVENT_NONE: mpv_event_id = 0;
pub const MPV_EVENT_SHUTDOWN: mpv_event_id = 1;
pub const MPV_EVENT_SET_PROPERTY_REPLY: mpv_event_id = 4;
pub const MPV_EVENT_COMMAND_REPLY: mpv_event_id = 5;
pub const MPV_EVENT_START_FILE: mpv_event_id = 6;
pub const MPV_EVENT_END_FILE: mpv_event_id = 7;
pub const MPV_EVENT_FILE_LOADED: mpv_event_id = 8;
pub const MPV_EVENT_VIDEO_RECONFIG: mpv_event_id = 17;
pub const MPV_EVENT_SEEK: mpv_event_id = 20;
pub const MPV_EVENT_PLAYBACK_RESTART: mpv_event_id = 21;
pub const MPV_EVENT_PROPERTY_CHANGE: mpv_event_id = 22;

pub type mpv_end_file_reason = c_int;
pub const MPV_END_FILE_REASON_EOF: mpv_end_file_reason = 0;
pub const MPV_END_FILE_REASON_STOP: mpv_end_file_reason = 2;
pub const MPV_END_FILE_REASON_QUIT: mpv_end_file_reason = 3;
pub const MPV_END_FILE_REASON_ERROR: mpv_end_file_reason = 4;
pub const MPV_END_FILE_REASON_REDIRECT: mpv_end_file_reason = 5;

#[repr(C)]
pub struct mpv_event {
    pub event_id: mpv_event_id,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct mpv_event_property {
    pub name: *const c_char,
    pub format: mpv_format,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct mpv_event_end_file {
    pub reason: mpv_end_file_reason,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union mpv_node_u {
    pub string: *mut c_char,
    pub flag: c_int,
    pub int64: i64,
    pub double_: c_double,
    pub list: *mut mpv_node_list,
    pub ba: *mut c_void,
}

#[repr(C)]
pub struct mpv_node {
    pub u: mpv_node_u,
    pub format: mpv_format,
}

/// Un bloc d'octets rendu par mpv (`MPV_FORMAT_BYTE_ARRAY` : les pixels d'une capture).
#[repr(C)]
pub struct mpv_byte_array {
    pub data: *mut c_void,
    pub size: usize,
}

#[repr(C)]
pub struct mpv_node_list {
    pub num: c_int,
    pub values: *mut mpv_node,
    pub keys: *mut *mut c_char,
}

/// API de rendu (`render.h`) : mpv rend l'image en mémoire (`sw` : les aperçus) ou dans une texture
/// OpenGL à nous (la vidéo sous X11, Mac Intel).
#[repr(C)]
pub struct mpv_render_context {
    _private: [u8; 0],
}

#[repr(C)]
pub struct mpv_render_param {
    pub kind: c_int,
    pub data: *mut c_void,
}

pub const MPV_RENDER_PARAM_INVALID: c_int = 0;
pub const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
pub const MPV_RENDER_PARAM_SW_SIZE: c_int = 17;
pub const MPV_RENDER_PARAM_SW_FORMAT: c_int = 18;
pub const MPV_RENDER_PARAM_SW_STRIDE: c_int = 19;
pub const MPV_RENDER_PARAM_SW_POINTER: c_int = 20;
pub const MPV_RENDER_UPDATE_FRAME: u64 = 1;

/// Pourquoi libmpv manque — liste FERMÉE (jamais un chemin dans un message).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    NotFound,
    MissingSymbol,
    /// API client < 2.0 (une libmpv trop ancienne).
    TooOld,
}

/// Les fonctions de libmpv dont le lecteur se sert, résolues une fois.
pub struct Api {
    _lib: libloading::Library,
    pub error_string: unsafe extern "C" fn(c_int) -> *const c_char,
    pub free: unsafe extern "C" fn(*mut c_void),
    pub create: unsafe extern "C" fn() -> *mut mpv_handle,
    pub initialize: unsafe extern "C" fn(*mut mpv_handle) -> c_int,
    pub terminate_destroy: unsafe extern "C" fn(*mut mpv_handle),
    pub set_option_string: unsafe extern "C" fn(*mut mpv_handle, *const c_char, *const c_char) -> c_int,
    pub command_async: unsafe extern "C" fn(*mut mpv_handle, u64, *mut *const c_char) -> c_int,
    pub set_property_async: unsafe extern "C" fn(*mut mpv_handle, u64, *const c_char, mpv_format, *mut c_void) -> c_int,
    pub get_property_string: unsafe extern "C" fn(*mut mpv_handle, *const c_char) -> *mut c_char,
    pub observe_property: unsafe extern "C" fn(*mut mpv_handle, u64, *const c_char, mpv_format) -> c_int,
    pub wait_event: unsafe extern "C" fn(*mut mpv_handle, c_double) -> *mut mpv_event,
    pub wakeup: unsafe extern "C" fn(*mut mpv_handle),
    /// Bancs seulement (`shot.rs`) : absentes, le lecteur vit sans elles.
    pub command_node: Option<unsafe extern "C" fn(*mut mpv_handle, *mut mpv_node, *mut mpv_node) -> c_int>,
    pub free_node_contents: Option<unsafe extern "C" fn(*mut mpv_node)>,
    pub render_create:
        unsafe extern "C" fn(*mut *mut mpv_render_context, *mut mpv_handle, *mut mpv_render_param) -> c_int,
    pub render_set_update_callback:
        unsafe extern "C" fn(*mut mpv_render_context, Option<unsafe extern "C" fn(*mut c_void)>, *mut c_void),
    pub render_update: unsafe extern "C" fn(*mut mpv_render_context) -> u64,
    pub render_render: unsafe extern "C" fn(*mut mpv_render_context, *mut mpv_render_param) -> c_int,
    pub render_free: unsafe extern "C" fn(*mut mpv_render_context),
}

static API: OnceLock<Result<Api, LoadError>> = OnceLock::new();

/// libmpv, chargée au premier lecteur.
pub fn api() -> Result<&'static Api, LoadError> {
    API.get_or_init(load).as_ref().map_err(|e| *e)
}

/// Où chercher libmpv, dans l'ordre : `TENTACLE_LIBMPV` (banc), le paquet (`Frameworks` du
/// `.app`, à côté de l'exécutable ailleurs), le cache du bureau puis celui de la coquille CEF
/// (développement macOS : le fork avec le contexte `moltenvk`, `pnpm desktop:deps`), la chaîne
/// Linux du fork (développement : le contexte `wlhostvk`, `packaging/linux/deps.sh`), puis le nom
/// du système.
fn candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    // Banc seulement : une version livrée ne charge jamais une bibliothèque nommée par
    // l'environnement dans le processus qui tient le Trousseau (S-18).
    if let Some(path) = crate::hooks::bench_var("TENTACLE_LIBMPV") {
        out.push(path.into());
    }
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from));
    let (file, system): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("libmpv.2.dylib", &["libmpv.2.dylib"])
    } else if cfg!(windows) {
        ("libmpv-2.dll", &["libmpv-2.dll", "mpv-2.dll"])
    } else {
        ("libmpv.so.2", &["libmpv.so.2", "libmpv.so"])
    };
    if let Some(dir) = &exe_dir {
        out.push(dir.join("../Frameworks").join(file));
        out.push(dir.join(file));
    }
    if cfg!(target_os = "macos")
        && let Some(home) = std::env::var_os("HOME")
    {
        for cache in [".cache/tentacle-desktop", ".cache/tentacle-cef"] {
            out.push(
                PathBuf::from(&home)
                    .join(cache)
                    .join("deps/mpv/b81be4b7/lib")
                    .join(file),
            );
        }
    }
    if cfg!(target_os = "linux")
        && let Some(home) = std::env::var_os("HOME")
    {
        out.push(
            PathBuf::from(&home)
                .join(".cache/tentacle-desktop/deps")
                .join(format!("linux-{}", std::env::consts::ARCH))
                .join("prefix/lib")
                .join(file),
        );
    }
    out.extend(system.iter().map(PathBuf::from));
    out
}

fn load() -> Result<Api, LoadError> {
    let lib = candidates()
        .into_iter()
        // SAFETY : libmpv n'a pas de constructeur global à effet de bord.
        .find_map(|path| unsafe { libloading::Library::new(&path) }.ok())
        .ok_or(LoadError::NotFound)?;
    // SAFETY : chaque symbole a la signature de `client.h` (API 2.x).
    unsafe {
        let version: libloading::Symbol<unsafe extern "C" fn() -> c_ulong> = lib
            .get(b"mpv_client_api_version\0")
            .map_err(|_| LoadError::MissingSymbol)?;
        if (version)() >> 16 < 2 {
            return Err(LoadError::TooOld);
        }
        macro_rules! sym {
            ($name:literal) => {
                *lib.get(concat!($name, "\0").as_bytes())
                    .map_err(|_| LoadError::MissingSymbol)?
            };
        }
        Ok(Api {
            error_string: sym!("mpv_error_string"),
            free: sym!("mpv_free"),
            create: sym!("mpv_create"),
            initialize: sym!("mpv_initialize"),
            terminate_destroy: sym!("mpv_terminate_destroy"),
            set_option_string: sym!("mpv_set_option_string"),
            command_async: sym!("mpv_command_async"),
            set_property_async: sym!("mpv_set_property_async"),
            get_property_string: sym!("mpv_get_property_string"),
            observe_property: sym!("mpv_observe_property"),
            wait_event: sym!("mpv_wait_event"),
            wakeup: sym!("mpv_wakeup"),
            command_node: lib.get(b"mpv_command_node\0").ok().map(|symbol| *symbol),
            free_node_contents: lib.get(b"mpv_free_node_contents\0").ok().map(|symbol| *symbol),
            render_create: sym!("mpv_render_context_create"),
            render_set_update_callback: sym!("mpv_render_context_set_update_callback"),
            render_update: sym!("mpv_render_context_update"),
            render_render: sym!("mpv_render_context_render"),
            render_free: sym!("mpv_render_context_free"),
            _lib: lib,
        })
    }
}
