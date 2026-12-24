//! Un cœur de mpv : options posées avant l'initialisation, commandes et propriétés
//! ASYNCHRONES (jamais d'attente sur le fil de l'interface), propriétés observées, et un fil
//! d'évènements qui les remet par un canal — l'adaptateur les relit sur le fil de l'interface.

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use futures_channel::mpsc::UnboundedSender;

use super::clock::PlayClock;
use super::events::event_loop;
use super::ffi::{self, Api, LoadError};
use super::node::Node;
use super::trace;

/// Pourquoi un fichier s'est arrêté (`mpv_end_file_reason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason {
    Eof,
    Stop,
    Quit,
    Error,
    Redirect,
}

/// Ce que le fil d'évènements remet.
#[derive(Clone, Debug, PartialEq)]
pub enum MpvEvent {
    Property {
        name: String,
        value: Node,
    },
    StartFile,
    FileLoaded,
    VideoReconfig,
    Seek,
    PlaybackRestart,
    EndFile {
        reason: EndReason,
        error: i32,
    },
    /// Réponse d'une commande ou d'une écriture asynchrone (`error` < 0 : refus de mpv).
    Reply {
        id: u64,
        error: i32,
    },
    Shutdown,
}

#[derive(Clone, Copy)]
pub(super) struct Raw(pub(super) *mut ffi::mpv_handle);
// SAFETY : l'API client de libmpv est sûre entre fils (client.h).
unsafe impl Send for Raw {}
unsafe impl Sync for Raw {}

impl Raw {
    /// Méthode (et pas `raw.0` dans la fermeture) : la fermeture capture tout `Raw`, qui est `Send`.
    fn destroy(self, api: &Api) {
        unsafe { (api.terminate_destroy)(self.0) };
        // Le cache de mpv vient d'être libéré : mimalloc le rend tout de suite (`allocator.rs`).
        // (`malloc_zone_pressure_relief` sur la zone du système rendait 0 octet : retiré.)
        crate::hooks::reclaim_now();
    }
}

pub struct MpvCore {
    api: &'static Api,
    raw: Raw,
    closing: Arc<AtomicBool>,
    events: Option<JoinHandle<()>>,
    /// La position DATÉE (image et son), tenue par le fil d'évènements (`clock.rs`).
    clock: Arc<PlayClock>,
    /// Ce qui doit SURVIVRE à la destruction (`keep_until_destroyed`), rendu juste après elle.
    afterwards: Vec<Box<dyn Send>>,
    /// Tenu par une commande SYNCHRONE partie sur un autre fil (`aside`) : la destruction l'attend.
    borrowed: Arc<Mutex<()>>,
}

/// Le cœur, prêté à un autre fil pour une commande qui attend sa réponse (`shot.rs`).
pub(crate) struct Aside {
    raw: Raw,
    closing: Arc<AtomicBool>,
    borrowed: Arc<Mutex<()>>,
}

impl Aside {
    /// Joue `f` sur le cœur ; `None` : il se ferme.
    pub(crate) fn run<R>(self, f: impl FnOnce(*mut ffi::mpv_handle) -> Option<R>) -> Option<R> {
        let _held = self.borrowed.lock().ok()?;
        if self.closing.load(Ordering::SeqCst) {
            return None;
        }
        f(self.raw.0)
    }
}

fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

/// Pourquoi un cœur n'a pas pu naître.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreError {
    /// libmpv absente ou trop ancienne.
    Library(LoadError),
    /// mpv a refusé (code de `client.h`).
    Mpv(i32),
}

/// Code d'erreur de mpv en texte, pour les JOURNAUX seulement (jamais montré, jamais une adresse).
fn error_name(api: &Api, code: i32) -> String {
    unsafe { CStr::from_ptr((api.error_string)(code)) }
        .to_string_lossy()
        .into_owned()
}

impl MpvCore {
    /// Crée le cœur ; `observed` : les propriétés suivies (format nœud). Les évènements partent
    /// sur `tx`, étiquetés `generation`, à relire sur le fil de l'interface.
    pub fn create(
        options: &[(&str, &str)],
        observed: &[&str],
        generation: u64,
        tx: UnboundedSender<(u64, MpvEvent)>,
    ) -> Result<Self, CoreError> {
        let api = ffi::api().map_err(CoreError::Library)?;
        let raw = unsafe { (api.create)() };
        if raw.is_null() {
            return Err(CoreError::Mpv(-1));
        }
        for (name, value) in options {
            let r = unsafe { (api.set_option_string)(raw, c(name).as_ptr(), c(value).as_ptr()) };
            if r < 0 {
                eprintln!("[mpv] option {name} refusée : {}", error_name(api, r));
            }
        }
        let r = unsafe { (api.initialize)(raw) };
        if r < 0 {
            unsafe { (api.terminate_destroy)(raw) };
            return Err(CoreError::Mpv(r));
        }
        for (i, name) in observed.iter().enumerate() {
            unsafe { (api.observe_property)(raw, i as u64 + 1, c(name).as_ptr(), ffi::MPV_FORMAT_NODE) };
        }
        // L'horloge du son : suivie pour la position datée, jamais remise à l'interface.
        unsafe {
            (api.observe_property)(
                raw,
                observed.len() as u64 + 1,
                c("audio-pts").as_ptr(),
                ffi::MPV_FORMAT_NODE,
            )
        };
        let closing = Arc::new(AtomicBool::new(false));
        let clock = Arc::new(PlayClock::default());
        let (shared, flag, ticking) = (Raw(raw), closing.clone(), clock.clone());
        let events = std::thread::Builder::new()
            .name("mpv-events".into())
            .spawn(move || event_loop(api, shared, flag, generation, tx, &ticking))
            .map_err(|_| CoreError::Mpv(-1))?;
        Ok(Self {
            api,
            raw: Raw(raw),
            closing,
            events: Some(events),
            clock,
            afterwards: Vec::new(),
            borrowed: Arc::default(),
        })
    }

    /// Garde `keep` vivant jusqu'à la FIN de la destruction du cœur (faite hors du fil de
    /// l'interface) : Linux, la `wl_surface` où dessine le contexte Vulkan de mpv — la détruire
    /// avant lui serait une erreur de protocole Wayland.
    pub(crate) fn keep_until_destroyed(&mut self, keep: Box<dyn Send>) {
        self.afterwards.push(keep);
    }

    /// Commande asynchrone ; `id` revient dans `MpvEvent::Reply` (0 : sans réponse attendue).
    pub fn command(&self, id: u64, args: &[&str]) {
        trace::command(args);
        let owned: Vec<CString> = args.iter().map(|a| c(a)).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        let r = unsafe { (self.api.command_async)(self.raw.0, id, ptrs.as_mut_ptr()) };
        if r < 0 {
            eprintln!(
                "[mpv] commande {} refusée : {}",
                args.first().unwrap_or(&""),
                error_name(self.api, r)
            );
        }
    }

    /// Écriture asynchrone d'une propriété, en texte (mpv la convertit). Copiée avant le retour.
    pub fn set(&self, name: &str, value: &str) {
        trace::set(name, value);
        let value = c(value);
        let mut ptr: *const c_char = value.as_ptr();
        let data = (&mut ptr as *mut *const c_char).cast::<c_void>();
        let r = unsafe { (self.api.set_property_async)(self.raw.0, 0, c(name).as_ptr(), ffi::MPV_FORMAT_STRING, data) };
        if r < 0 {
            eprintln!("[mpv] propriété {name} refusée : {}", error_name(self.api, r));
        }
    }

    /// La position datée du lecteur (Watch Together).
    pub fn clock(&self) -> &PlayClock {
        &self.clock
    }

    /// Prête le cœur à un autre fil : il ne se détruit pas pendant ce temps.
    pub(crate) fn aside(&self) -> Aside {
        Aside {
            raw: self.raw,
            closing: self.closing.clone(),
            borrowed: self.borrowed.clone(),
        }
    }

    /// Le `mpv_handle*` (API de rendu : X11, et OpenGL sur Mac Intel).
    pub(crate) fn handle(&self) -> *mut ffi::mpv_handle {
        self.raw.0
    }

    /// Lecture SYNCHRONE d'une propriété en texte — bancs et diagnostics seulement.
    pub fn get_string(&self, name: &str) -> Option<String> {
        let p = unsafe { (self.api.get_property_string)(self.raw.0, c(name).as_ptr()) };
        if p.is_null() {
            return None;
        }
        let out = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
        unsafe { (self.api.free)(p.cast()) };
        Some(out)
    }
}

impl Drop for MpvCore {
    fn drop(&mut self) {
        // Le fil d'évènements sort d'abord (jamais `mpv_wait_event` pendant la destruction),
        // puis la destruction, HORS du fil de l'interface : la sortie vidéo peut y attendre.
        self.closing.store(true, Ordering::SeqCst);
        unsafe { (self.api.wakeup)(self.raw.0) };
        if let Some(t) = self.events.take() {
            let _ = t.join();
        }
        let (raw, api) = (self.raw, self.api);
        let afterwards = std::mem::take(&mut self.afterwards);
        let borrowed = self.borrowed.clone();
        let _ = std::thread::Builder::new().name("mpv-destroy".into()).spawn(move || {
            // Une image demandée d'un autre fil finit d'abord.
            let held = borrowed.lock();
            raw.destroy(api);
            drop(held);
            drop(afterwards);
            // Sa réserve rendue au tas, le tas la rend au système (`heaps.rs`).
            super::heaps::give_back();
        });
    }
}
