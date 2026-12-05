//! Linux, X11 : la vidéo PEINTE PAR GPUI. Une libmpv LGPL n'a aucune sortie vidéo sous X11 (le code
//! X11 de mpv est GPL, `docs/LINUX-FENETRE-VIDEO.md`), et sans compositeur X11 ne mélange rien : la
//! seule voie qui marche partout est que GPUI dessine lui-même l'image. mpv la rend par son API de
//! rendu OpenGL dans une texture d'un contexte EGL SANS FENÊTRE (`linux_render/egl.rs`), le fil de
//! rendu la relit (`worker.rs`), et la place de la vidéo la peint (`painter.rs`) — en tête de la
//! scène du lecteur : commandes, chat, avis par-dessus, comme sous Wayland. Sans OpenGL : le rendu
//! logiciel de mpv, plafonné à 1080p.
//!
//! Prise aussi sous Wayland quand la libmpv chargée ne connaît pas `wlhostvk` (celle d'une
//! distribution) : la lecture marche, en SDR, au lieu de ne rien montrer. Toujours SDR : X.Org n'a
//! pas de HDR ; mpv ramène un HDR par son tone-mapping. Pas de prêt au PiP (`lend` : `None`).

mod device;
mod egl;
mod painter;
mod texture;
mod worker;

use gpui::{App, Bounds, Pixels, Window};

use self::painter::Painter;
use self::worker::Worker;
use super::{RectPt, VideoSurface};
use crate::video::mpv::MpvCore;

pub struct RenderSurface {
    worker: Option<Worker>,
    painter: Painter,
    /// Le réveil de l'interface, donné au fil de rendu à l'attache.
    ready: Option<futures_channel::mpsc::UnboundedSender<()>>,
    frame: RectPt,
    visible: bool,
    /// La taille en pixels de la place, relevée à la peinture (l'échelle de la fenêtre comprise).
    size: (u32, u32),
}

impl RenderSurface {
    pub fn create() -> Self {
        let (tx, rx) = futures_channel::mpsc::unbounded();
        Self {
            worker: None,
            painter: Painter::new(rx),
            ready: Some(tx),
            frame: RectPt::default(),
            visible: false,
            size: (0, 0),
        }
    }
}

/// Le décodage matériel en COPIE : l'image décodée doit revenir en mémoire pour l'API de rendu (le
/// décodage Vulkan de mpv ne se partage pas avec un contexte OpenGL). La liste et ses codecs restent
/// ceux du lecteur (`hardware_decoding.rs` : jamais de H.264 par le Vulkan de NVIDIA).
pub(crate) fn copy_decoding(list: &str) -> String {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| match name {
            "no" => "no".to_owned(),
            "auto-safe" | "auto-copy-safe" => "auto-copy-safe".to_owned(),
            "auto" | "yes" | "auto-copy" => "auto-copy".to_owned(),
            name if name.ends_with("-copy") => name.to_owned(),
            name => format!("{name}-copy"),
        })
        .fold(Vec::<String>::new(), |mut out, name| {
            if !out.contains(&name) {
                out.push(name);
            }
            out
        })
        .join(",")
}

impl VideoSurface for RenderSurface {
    fn show(&mut self) {
        self.visible = true;
    }

    fn hide(&mut self) {
        self.visible = false;
    }

    fn place(&mut self, frame: RectPt) {
        self.frame = frame;
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.size
    }

    /// Le décodage en copie, et l'API dite telle qu'elle est (le diagnostic lit `gpu-api` : le cœur
    /// naît avec `vulkan`, celle de la sous-surface).
    fn attach_options(&self) -> Vec<(String, String)> {
        let hwdec = copy_decoding(crate::hardware_decoding::mpv_hwdec_value());
        vec![("hwdec".into(), hwdec), ("gpu-api".into(), "opengl".into())]
    }

    /// Aucune option : le fil de rendu rend à la taille de la place.
    fn size_option(&self) -> &'static str {
        ""
    }

    fn frame(&self) -> Option<RectPt> {
        self.visible.then_some(self.frame)
    }

    fn attach_core(&mut self, core: &MpvCore) -> bool {
        let Some(ready) = self.ready.take() else {
            return self.worker.is_some();
        };
        self.worker = Worker::start(core, ready);
        if let Some(worker) = &self.worker {
            eprintln!("[lecteur] vidéo peinte par GPUI — {}", worker.label);
            if self.size.0 > 1 {
                worker.resize(self.size.0, self.size.1);
            }
        }
        self.worker.is_some()
    }

    /// Le fil s'arrête et rend le contexte de rendu de mpv AVANT la destruction du cœur.
    fn release_core(&mut self) {
        self.worker = None;
    }

    fn video_output(&self) -> &'static str {
        "libmpv"
    }

    fn renderer(&self) -> Option<(&str, u64, u64)> {
        let worker = self.worker.as_ref()?;
        Some((worker.label.as_str(), worker.rendered(), self.painter.painted))
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if !self.visible {
            return;
        }
        let scale = window.scale_factor();
        let px = |v: Pixels| (f32::from(v) * scale).round().max(0.0) as u32;
        let size = (px(bounds.size.width), px(bounds.size.height));
        if size != self.size {
            self.size = size;
            if let Some(worker) = &self.worker {
                worker.resize(size.0, size.1);
            }
        }
        let picture = self.worker.as_ref().and_then(Worker::take);
        self.painter.paint(picture, bounds, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::copy_decoding;

    #[test]
    fn the_decoding_list_becomes_its_copy_twin() {
        // NVIDIA : Vulkan seul, en copie.
        assert_eq!(copy_decoding("vulkan"), "vulkan-copy");
        assert_eq!(copy_decoding("vulkan,vaapi"), "vulkan-copy,vaapi-copy");
        assert_eq!(
            copy_decoding("vulkan,vaapi,auto-safe"),
            "vulkan-copy,vaapi-copy,auto-copy-safe"
        );
        // « Copie mémoire » et « logiciel » restent ce qu'ils sont.
        assert_eq!(
            copy_decoding("vulkan-copy,vaapi-copy,auto-copy-safe"),
            "vulkan-copy,vaapi-copy,auto-copy-safe"
        );
        assert_eq!(copy_decoding("no"), "no");
        assert_eq!(copy_decoding("auto-safe,auto-copy-safe"), "auto-copy-safe");
    }
}
