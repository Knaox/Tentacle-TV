//! L'EMPILEMENT des vues du verre : page < verres du niveau 1 < leurs contenus < ce qui passe dessus < verres du niveau 2…
use std::collections::HashMap;

use gpui_apple::metal_renderer::glass_split::LiveGlass;
use objc2::rc::Retained;
use objc2_app_kit::NSView;

use super::native::{Overlay, Region, stack_above};

/// Une couche « dessus » posée, et son rang.
pub(super) struct Content {
    pub overlay: Overlay,
    pub level: u8,
    pub free: bool,
    /// Le verre dont c'est le contenu (`OverlayLayer::key`).
    pub key: u32,
}

/// Un rangement : (verre, niveau) dans l'ordre, et le rang de chaque couche « dessus ».
#[derive(PartialEq, Eq)]
struct Posed {
    glasses: Vec<(u32, u8)>,
    contents: Vec<(u8, bool)>,
}

#[derive(Default)]
pub(super) struct Stack {
    /// `None` : une vue vient de naître.
    posed: Option<Posed>,
    /// Les images où la matière des verres RANGÉS est encore redite (I-8, `Region::reassert`).
    reassert: u8,
    moved: Vec<u32>,
}

impl Stack {
    /// Une vue vient de naître : tout est à relire.
    pub fn stale(&mut self) {
        self.posed = None;
    }

    /// Range les vues quand l'empilement change ; sinon rien (aucun remue-ménage d'AppKit à chaque image). Une vue déjà à
    /// sa place n'est pas touchée : le verre de la colonne ne se reconstruit pas quand un autre paraît.
    pub fn settle(
        &mut self,
        host: &NSView,
        page: &NSView,
        live: &[LiveGlass],
        regions: &HashMap<u32, Region>,
        contents: &[Content],
    ) {
        let wanted = Posed {
            glasses: live.iter().map(|glass| (glass.region.id, glass.level)).collect(),
            contents: contents.iter().map(|content| (content.level, content.free)).collect(),
        };
        if self.posed.as_ref() != Some(&wanted) {
            if self.reassert == 0 {
                self.moved.clear();
            }
            self.range(host, page, live, regions, contents);
            log::info!(
                "[liquid-glass] {} verre(s) posé(s), {} couche(s) « dessus »",
                live.len(),
                contents.len()
            );
            self.posed = Some(wanted);
            self.reassert = 3;
        }
        // Après un rangement, la matière est redite à cette image et aux deux suivantes : AppKit peut reconstruire un verre
        // déplacé un tour de boucle plus tard. Les autres ne sont pas touchés.
        if self.reassert > 0 {
            self.reassert -= 1;
            for region in self.moved.iter().filter_map(|id| regions.get(id)) {
                region.reassert();
            }
        }
    }

    fn range(
        &mut self,
        host: &NSView,
        page: &NSView,
        live: &[LiveGlass],
        regions: &HashMap<u32, Region>,
        contents: &[Content],
    ) {
        let mut wanted: Vec<(Option<u32>, Retained<NSView>)> = Vec::new();
        for level in 1..=live.iter().map(|glass| glass.level).max().unwrap_or(0) {
            for glass in live.iter().filter(|glass| glass.level == level) {
                if let Some(region) = regions.get(&glass.region.id) {
                    wanted.push((Some(glass.region.id), region.clip.clone()));
                }
            }
            for free in [false, true] {
                let here = contents
                    .iter()
                    .filter(|content| content.level == level && content.free == free);
                wanted.extend(here.map(|content| (None, content.overlay.view.clone())));
            }
        }
        let mut under = page;
        let mut rank = rank_in(host, page);
        for (glass, view) in &wanted {
            let at = rank_in(host, view);
            if at.is_none() || at < rank {
                stack_above(host, view, under);
                self.moved.extend(glass);
            }
            rank = rank_in(host, view);
            under = view;
        }
    }
}

/// Le rang d'une vue parmi celles de `host`, du dessous au dessus ; `None` : elle n'y est pas.
fn rank_in(host: &NSView, view: &NSView) -> Option<usize> {
    host.subviews().iter().position(|there| core::ptr::eq(&*there, view))
}
