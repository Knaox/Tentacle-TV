//! Le fil de RENDU de l'aperçu : réveillé par mpv quand une image attend, il la rend en mémoire à
//! la taille du cadre et la dépose (la dernière seulement : une interface en retard n'empile rien).
//! Une image n'est déposée que si la PORTE est ouverte pour l'ouverture en cours — jamais l'image
//! de la carte d'avant dans le cadre de la suivante.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use futures_channel::mpsc::UnboundedSender;

use crate::video::mpv::{MpvCore, SwRender};

/// Une image rendue : BGRA opaque, `width × height`, pour l'ouverture `epoch`.
pub struct RawFrame {
    pub epoch: u64,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

struct Shared {
    pending: Mutex<bool>,
    wake: Condvar,
    stop: AtomicBool,
    /// La taille demandée, en pixels (`largeur << 32 | hauteur`).
    size: AtomicU64,
    /// L'ouverture en cours, et celle pour laquelle la porte est ouverte.
    epoch: AtomicU64,
    open: AtomicU64,
    latest: Mutex<Option<RawFrame>>,
    rendered: AtomicU64,
}

impl Shared {
    fn wake(&self) {
        *self.pending.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.wake.notify_one();
    }
}

pub struct FrameSource {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl FrameSource {
    /// À créer APRÈS l'initialisation du cœur et AVANT `vo=libmpv`. `ready` : réveille l'interface
    /// (une image vient d'être déposée).
    pub fn start(core: &MpvCore, ready: UnboundedSender<()>) -> Option<Self> {
        let shared = Arc::new(Shared {
            pending: Mutex::new(false),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            size: AtomicU64::new(0),
            epoch: AtomicU64::new(0),
            open: AtomicU64::new(u64::MAX),
            latest: Mutex::new(None),
            rendered: AtomicU64::new(0),
        });
        let waker = shared.clone();
        let render = SwRender::create(core, move || waker.wake())?;
        let state = shared.clone();
        let thread = std::thread::Builder::new()
            .name("preview-render".into())
            .spawn(move || render_loop(render, state, ready))
            .ok()?;
        Some(Self {
            shared,
            thread: Some(thread),
        })
    }

    /// La taille du cadre, en pixels (les images suivantes la prennent).
    pub fn set_size(&self, width: u32, height: u32) {
        self.shared
            .size
            .store((u64::from(width) << 32) | u64::from(height), Ordering::Relaxed);
    }

    /// Une ouverture commence : la porte se ferme (les images rendues d'ici là sont jetées).
    pub fn begin(&self, epoch: u64) {
        self.shared.epoch.store(epoch, Ordering::SeqCst);
        *self.shared.latest.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Le fichier de l'ouverture `epoch` est chargé : ses images passent.
    pub fn open(&self, epoch: u64) {
        self.shared.open.store(epoch, Ordering::SeqCst);
    }

    /// La dernière image déposée (une seule fois).
    pub fn take(&self) -> Option<RawFrame> {
        self.shared.latest.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Bancs : images rendues depuis la naissance du fil.
    pub fn rendered(&self) -> u64 {
        self.shared.rendered.load(Ordering::Relaxed)
    }
}

impl Drop for FrameSource {
    /// Le fil sort et REND le contexte de rendu avant que le cœur ne parte (mpv l'exige).
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.wake();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn render_loop(render: SwRender, shared: Arc<Shared>, ready: UnboundedSender<()>) {
    loop {
        {
            let mut pending = shared.pending.lock().unwrap_or_else(|e| e.into_inner());
            while !*pending && !shared.stop.load(Ordering::SeqCst) {
                pending = shared.wake.wait(pending).unwrap_or_else(|e| e.into_inner());
            }
            *pending = false;
        }
        if shared.stop.load(Ordering::SeqCst) {
            return; // `render` part ici : le contexte est libéré sur ce fil
        }
        if !render.has_frame() {
            continue;
        }
        let size = shared.size.load(Ordering::Relaxed);
        let (width, height) = ((size >> 32) as u32, size as u32);
        let epoch = shared.epoch.load(Ordering::SeqCst);
        if width < 2 || height < 2 {
            continue;
        }
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        // L'image est TOUJOURS rendue (mpv attend qu'on la prenne) ; elle n'est déposée que porte ouverte.
        if !render.render(width, height, &mut pixels) || shared.open.load(Ordering::SeqCst) != epoch {
            continue;
        }
        // `bgr0` : le 4e octet est indéfini — GPUI veut du BGRA opaque.
        for px in pixels.as_chunks_mut::<4>().0 {
            px[3] = 0xff;
        }
        shared.rendered.fetch_add(1, Ordering::Relaxed);
        let was_empty = {
            let mut latest = shared.latest.lock().unwrap_or_else(|e| e.into_inner());
            latest
                .replace(RawFrame {
                    epoch,
                    width,
                    height,
                    pixels,
                })
                .is_none()
        };
        if was_empty && ready.unbounded_send(()).is_err() {
            return;
        }
    }
}
