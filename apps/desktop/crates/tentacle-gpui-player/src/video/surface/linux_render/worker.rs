//! Le FIL DE RENDU de la vidéo peinte par GPUI : réveillé par mpv quand une image attend (ou par la
//! surface quand la place change de taille), il la rend à la taille de la place, la relit et la
//! dépose — la dernière seulement : une interface en retard n'empile rien. OpenGL sans fenêtre
//! d'abord (`egl.rs`, `texture.rs`) ; sinon le rendu LOGICIEL de mpv, plafonné à 1080p (GPUI
//! agrandit) : 15 ms par image en 1080p, 68 en 4K — injouable au-delà.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use futures_channel::mpsc::UnboundedSender;

use super::egl::{self, Current};
use super::texture::Texture;
use crate::video::mpv::{FboRender, MpvCore, RawCore, SwRender};

/// Une image rendue : BGRA opaque, `width × height`, ligne du haut en premier.
pub(super) struct Picture {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) pixels: Vec<u8>,
}

#[derive(Default)]
struct Wake {
    /// mpv a une image (ou un rendu) à donner.
    mpv: bool,
    /// La place a changé de taille : l'image courante se refait, même en pause.
    force: bool,
    stop: bool,
}

struct Shared {
    wake: Mutex<Wake>,
    cond: Condvar,
    /// La taille demandée, en pixels (`largeur << 32 | hauteur`).
    size: AtomicU64,
    latest: Mutex<Option<Picture>>,
    rendered: AtomicU64,
}

impl Shared {
    fn poke(&self, set: impl FnOnce(&mut Wake)) {
        set(&mut self.wake.lock().unwrap_or_else(|e| e.into_inner()));
        self.cond.notify_one();
    }
}

/// Le rendu du fil : l'un ou l'autre. OpenGL : le rendu de mpv part AVANT la texture, la texture
/// avant le contexte (ordre des champs = ordre de destruction, contexte courant jusqu'au bout).
enum Backend {
    Gl {
        render: FboRender,
        texture: Texture,
        _current: Current,
    },
    Sw(SwRender),
}

impl Backend {
    fn has_frame(&self) -> bool {
        match self {
            Self::Gl { render, .. } => render.has_frame(),
            Self::Sw(render) => render.has_frame(),
        }
    }

    fn render(&mut self, (width, height): (u32, u32)) -> Option<Picture> {
        match self {
            Self::Gl { render, texture, .. } => {
                let fbo = texture.target(width, height)?;
                render.render(fbo, width, height).then(|| Picture {
                    width,
                    height,
                    pixels: texture.read(),
                })
            }
            Self::Sw(render) => {
                let (width, height) = super::device::software_size(width, height);
                let mut pixels = vec![0u8; width as usize * height as usize * 4];
                if !render.render(width, height, &mut pixels) {
                    return None;
                }
                // `bgr0` : le 4e octet est indéfini — GPUI veut du BGRA opaque.
                for px in pixels.as_chunks_mut::<4>().0 {
                    px[3] = 0xff;
                }
                Some(Picture { width, height, pixels })
            }
        }
    }
}

pub(super) struct Worker {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    /// Ce qui rend, pour le diagnostic (« OpenGL · … » ou « logiciel »).
    pub(super) label: String,
}

impl Worker {
    /// À créer APRÈS l'initialisation du cœur et AVANT `vo=libmpv`. `ready` réveille l'interface
    /// (une image vient d'être déposée). `None` : ni OpenGL ni le rendu logiciel n'ont pris.
    pub(super) fn start(core: &MpvCore, ready: UnboundedSender<()>) -> Option<Self> {
        let shared = Arc::new(Shared {
            wake: Mutex::new(Wake::default()),
            cond: Condvar::new(),
            size: AtomicU64::new(0),
            latest: Mutex::new(None),
            rendered: AtomicU64::new(0),
        });
        let forced_software = crate::hooks::bench_var("TENTACLE_VIDEO_RENDER").is_some_and(|v| v == "sw");
        if !forced_software {
            match spawn(&shared, Source::Gl(RawCore::of(core)), ready.clone()) {
                Ok(worker) => return Some(worker),
                // Un fil pris dans le pilote tient peut-être déjà le rendu de ce cœur : rien d'autre.
                Err(Failed::Stuck) => {
                    eprintln!("[lecteur] vidéo par OpenGL : le pilote ne répond pas");
                    return None;
                }
                Err(Failed::Refused(why)) => {
                    eprintln!("[lecteur] vidéo par OpenGL impossible ({why}) : rendu logiciel")
                }
            }
        }
        let waker = shared.clone();
        let render = SwRender::create(core, move || waker.poke(|w| w.mpv = true))?;
        match spawn(&shared, Source::Sw(render), ready) {
            Ok(worker) => Some(worker),
            Err(Failed::Refused(why)) => {
                eprintln!("[lecteur] rendu logiciel impossible ({why})");
                None
            }
            Err(Failed::Stuck) => None,
        }
    }

    /// La place mesure maintenant `width × height` pixels : l'image courante se refait à sa taille.
    pub(super) fn resize(&self, width: u32, height: u32) {
        let size = (u64::from(width) << 32) | u64::from(height);
        if self.shared.size.swap(size, Ordering::Relaxed) != size {
            self.shared.poke(|w| w.force = true);
        }
    }

    /// La dernière image déposée (une seule fois).
    pub(super) fn take(&self) -> Option<Picture> {
        self.shared.latest.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Bancs : images rendues depuis la naissance du fil.
    pub(super) fn rendered(&self) -> u64 {
        self.shared.rendered.load(Ordering::Relaxed)
    }
}

impl Drop for Worker {
    /// Le fil sort et REND le contexte de rendu (sur lui, contexte courant) avant que le cœur parte.
    fn drop(&mut self) {
        self.shared.poke(|w| w.stop = true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

enum Source {
    Gl(RawCore),
    Sw(SwRender),
}

enum Failed {
    Refused(String),
    /// Le fil ne répond pas (pilote) : il est abandonné, arrêté d'office s'il se réveille.
    Stuck,
}

/// Lance le fil ; il construit son rendu (OpenGL : SUR LUI, le contexte y est courant) et dit s'il a
/// pris. Cinq secondes au plus : un pilote qui ne répond pas ne fige pas l'interface.
fn spawn(shared: &Arc<Shared>, source: Source, ready: UnboundedSender<()>) -> Result<Worker, Failed> {
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<String, String>>(1);
    let state = shared.clone();
    let thread = std::thread::Builder::new()
        .name("video-render".into())
        .spawn(move || {
            let built = match source {
                Source::Sw(render) => Ok((Backend::Sw(render), "logiciel (mpv)".to_owned())),
                Source::Gl(core) => build_gl(&core, &state),
            };
            match built {
                Ok((backend, label)) => {
                    let _ = tx.send(Ok(label));
                    render_loop(backend, &state, &ready);
                }
                Err(why) => {
                    let _ = tx.send(Err(why));
                }
            }
        })
        .map_err(|e| Failed::Refused(e.to_string()))?;
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(label)) => Ok(Worker {
            shared: shared.clone(),
            thread: Some(thread),
            label,
        }),
        Ok(Err(why)) => {
            let _ = thread.join();
            Err(Failed::Refused(why))
        }
        Err(_) => {
            shared.poke(|w| w.stop = true);
            Err(Failed::Stuck)
        }
    }
}

fn build_gl(core: &RawCore, shared: &Arc<Shared>) -> Result<(Backend, String), String> {
    let current = Current::create()?;
    let texture = Texture::create(&current)?;
    let renderer = texture.renderer();
    if super::device::software_renderer(&renderer) {
        return Err(format!("OpenGL logiciel ({renderer})"));
    }
    let waker = shared.clone();
    let render = FboRender::create(core, egl::mpv_proc_address, move || waker.poke(|w| w.mpv = true))?;
    let api = if current.gles { "OpenGL ES" } else { "OpenGL" };
    let label = format!("{api} · {renderer} · {}", current.label());
    Ok((
        Backend::Gl {
            render,
            texture,
            _current: current,
        },
        label,
    ))
}

fn render_loop(mut backend: Backend, shared: &Shared, ready: &UnboundedSender<()>) {
    loop {
        let wake = {
            let mut wake = shared.wake.lock().unwrap_or_else(|e| e.into_inner());
            while !(wake.mpv || wake.force || wake.stop) {
                wake = shared.cond.wait(wake).unwrap_or_else(|e| e.into_inner());
            }
            std::mem::take(&mut *wake)
        };
        if wake.stop {
            return; // `backend` part ici, sur ce fil, contexte courant
        }
        // mpv exige que son réveil soit lu ; une image neuve se rend toujours (mpv l'attend).
        let fresh = wake.mpv && backend.has_frame();
        if !fresh && !wake.force {
            continue;
        }
        let size = shared.size.load(Ordering::Relaxed);
        // Place encore inconnue : l'image se rend quand même (mpv attend qu'on la prenne), petite.
        let size = (((size >> 32) as u32).max(2), (size as u32).max(2));
        let Some(picture) = backend.render(size) else {
            continue;
        };
        shared.rendered.fetch_add(1, Ordering::Relaxed);
        let was_empty = shared
            .latest
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .replace(picture)
            .is_none();
        if was_empty && ready.unbounded_send(()).is_err() {
            return;
        }
    }
}
