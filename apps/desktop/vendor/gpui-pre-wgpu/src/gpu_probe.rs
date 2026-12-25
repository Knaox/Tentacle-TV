//! TENTACLE (retouche n° 1) — banc : ce que chaque image COÛTE à la carte graphique, l'attente d'une image libre, et le
//! recensement d'une page. Le pendant de `gpui-pre-apple/src/metal_renderer/gpu_probe.rs` pour Linux.
//!
//! Éteinte d'office (un booléen lu par image) ; allumée par le canal de banc (`frames`, `census`). La carte n'est datée
//! que dans un processus de banc (`TENTACLE_BENCH_PORT`) : lui seul demande les requêtes d'horodatage au pilote.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::{Bounds, ScaledPixels, Scene};

static ON: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicU64 = AtomicU64::new(0);
static SEEN: Mutex<Vec<Event>> = Mutex::new(Vec::new());

/// Ce que la sonde relève, en millisecondes.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// La carte a rendu l'image.
    Rendered { frame: u64, ms: f64 },
    /// L'image est arrivée à l'écran (horloge du compositeur, secondes) ; `refresh` : la période de l'écran, en ms.
    Shown { surface: u32, at: f64, refresh: f64 },
    /// Une image remise que le compositeur n'a jamais montrée (une autre l'a remplacée).
    Discarded { surface: u32 },
    /// Le fil de l'interface a attendu une image libre de la chaîne.
    Waited { frame: u64, ms: f64 },
    /// Ce que le fil de l'interface a mis à écrire et remettre l'image, l'attente comprise.
    Encoded { frame: u64, ms: f64 },
}

/// Les primitives d'une page, et les surfaces peintes, en parts de l'écran (1 : l'écran entier, une fois).
#[derive(Clone, Copy, Debug, Default)]
pub struct Census {
    pub quads: usize,
    pub shadows: usize,
    pub glyphs: usize,
    pub pictures: usize,
    pub paths: usize,
    /// Les suites de tracés : chacune passe par une texture à la taille de la page.
    pub path_batches: usize,
    pub batches: usize,
    pub quads_painted: f64,
    pub shadows_painted: f64,
    pub glyphs_painted: f64,
    pub pictures_painted: f64,
    /// Peintes à l'opacité nulle : rien à l'écran, tout le travail.
    pub invisible: usize,
    pub invisible_painted: f64,
}

thread_local! {
    static CENSUS: Cell<Option<Census>> = const { Cell::new(None) };
    static WANTED: Cell<bool> = const { Cell::new(false) };
}

#[inline]
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Allume la sonde (et l'oublie de ce qu'elle savait), ou l'éteint.
pub fn set(on: bool) {
    if on && let Ok(mut seen) = SEEN.lock() {
        seen.clear();
    }
    ON.store(on, Ordering::Relaxed);
}

/// Ce qui a été relevé depuis `set(true)`.
pub fn seen() -> Vec<Event> {
    SEEN.lock().map(|seen| seen.clone()).unwrap_or_default()
}

/// La prochaine page sera recensée.
pub fn want_census() {
    CENSUS.set(None);
    WANTED.set(true);
}

pub fn census() -> Option<Census> {
    CENSUS.get()
}

fn push(event: Event) {
    if let Ok(mut seen) = SEEN.lock() {
        seen.push(event);
    }
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// Une image de la fenêtre commence à se rendre ; rend de quoi dater la suite.
pub(crate) fn frame() -> Option<Instant> {
    on().then(|| {
        FRAME.fetch_add(1, Ordering::Relaxed);
        Instant::now()
    })
}

pub(crate) fn waited(since: Option<Instant>) {
    if let Some(since) = since {
        push(Event::Waited { frame: FRAME.load(Ordering::Relaxed), ms: ms(since.elapsed()) });
    }
}

pub(crate) fn encoded(since: Option<Instant>) {
    if let Some(since) = since {
        push(Event::Encoded { frame: FRAME.load(Ordering::Relaxed), ms: ms(since.elapsed()) });
    }
}

/// La plateforme dit l'arrivée d'une image de cette surface.
pub fn shown(surface: u32, at: Duration, refresh: Duration) {
    push(Event::Shown { surface, at: at.as_secs_f64(), refresh: ms(refresh) });
}

pub fn discarded(surface: u32) {
    push(Event::Discarded { surface });
}

/// Les horodatages demandés au pilote : dans un banc, s'il les a.
pub(crate) fn features(adapter: &wgpu::Adapter) -> wgpu::Features {
    let stamps = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    if std::env::var_os("TENTACLE_BENCH_PORT").is_some() && adapter.features().contains(stamps) {
        stamps
    } else {
        wgpu::Features::empty()
    }
}

/// Date une image sur la carte : deux horodatages autour de ses passes, relus quand elle est finie.
pub(crate) struct Stamps {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    read: Arc<wgpu::Buffer>,
}

impl Stamps {
    pub(crate) fn open(device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) -> Option<Self> {
        if !on() || !device.features().contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            return None;
        }
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("gpu_probe"),
                size: 16,
                usage,
                mapped_at_creation: false,
            })
        };
        let stamps = Self {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("gpu_probe"),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: Arc::new(buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ)),
        };
        encoder.write_timestamp(&stamps.queries, 0);
        Some(stamps)
    }

    pub(crate) fn close(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.write_timestamp(&self.queries, 1);
        encoder.resolve_query_set(&self.queries, 0..2, &self.resolved, 0);
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, 16);
    }

    /// Après le dépôt : la lecture se fait quand la carte a fini, au détour d'une image suivante.
    pub(crate) fn read(self, queue: &wgpu::Queue) {
        let (frame, period) = (FRAME.load(Ordering::Relaxed), f64::from(queue.get_timestamp_period()));
        let read = self.read.clone();
        self.read.map_async(wgpu::MapMode::Read, .., move |done| {
            if done.is_err() {
                return;
            }
            if let Ok(view) = read.get_mapped_range(..) {
                let stamps: &[u64] = bytemuck::cast_slice(&view);
                let ticks = stamps[1].saturating_sub(stamps[0]) as f64;
                push(Event::Rendered { frame, ms: ticks * period / 1e6 });
            }
        });
    }
}

/// Recense la page si on l'a demandé. `size` : la fenêtre, en pixels.
pub(crate) fn count(scene: &Scene, (width, height): (f64, f64)) {
    if !WANTED.replace(false) {
        return;
    }
    let screen = (width * height).max(1.0);
    let part = |bounds: Bounds<ScaledPixels>, mask: Bounds<ScaledPixels>| {
        let seen = bounds.intersect(&mask);
        f64::from(seen.size.width.0.max(0.0)) * f64::from(seen.size.height.0.max(0.0)) / screen
    };
    let (mut batches, mut path_batches) = (0, 0);
    for batch in scene.batches() {
        batches += 1;
        path_batches += usize::from(matches!(batch, gpui::PrimitiveBatch::Paths(_)));
    }
    let mut census = Census {
        quads: scene.quads.len(),
        shadows: scene.shadows.len(),
        glyphs: scene.monochrome_sprites.len() + scene.subpixel_sprites.len(),
        pictures: scene.polychrome_sprites.len(),
        paths: scene.paths.len(),
        path_batches,
        batches,
        ..Census::default()
    };
    let mut hidden = (0, 0.0);
    let mut add = |total: &mut f64, painted: f64, shows: bool| {
        *total += painted;
        if !shows {
            hidden = (hidden.0 + 1, hidden.1 + painted);
        }
    };
    for quad in &scene.quads {
        let shows = !(quad.background.is_transparent() && quad.border_color.is_transparent());
        add(&mut census.quads_painted, part(quad.bounds, quad.content_mask.bounds), shows);
    }
    for shadow in &scene.shadows {
        // Une ombre déborde de sa boîte de trois fois son flou.
        let around = shadow.bounds.dilate(ScaledPixels(shadow.blur_radius.0 * 3.0));
        let shows = !shadow.color.is_transparent();
        add(&mut census.shadows_painted, part(around, shadow.content_mask.bounds), shows);
    }
    for glyph in &scene.monochrome_sprites {
        let shows = !glyph.color.is_transparent();
        add(&mut census.glyphs_painted, part(glyph.bounds, glyph.content_mask.bounds), shows);
    }
    for picture in &scene.polychrome_sprites {
        let shows = picture.opacity != 0.0;
        add(&mut census.pictures_painted, part(picture.bounds, picture.content_mask.bounds), shows);
    }
    (census.invisible, census.invisible_painted) = hidden;
    CENSUS.set(Some(census));
}
