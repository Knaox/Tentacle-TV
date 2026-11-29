//! Le PLATEAU de la mini-carte d'une case d'extension — le jumeau du `PreviewPanel.tsx` de l'extension
//! (et du plateau de la bibliothèque, `panel.rs`, dont il prend les ronds) : les gestes que la
//! case offre, dans SON ordre — l'action principale en tête (« Demander » / « Choisir les
//! saisons » au dégradé de marque, « Regarder » en disque blanc), puis ses gestes —, et « Plus
//! d'infos » (i) poussé au bout, qui ouvre la fiche du titre.
use std::rc::Rc;

use gpui::{App, Div, Rgba, SharedString, Window, div, prelude::*, px};

use super::super::metrics::MiniMetrics;
use super::super::panel::{Round, button};
use crate::cards::markers::ON_MEDIA_ACCENT;
use crate::{Icon, i18n, theme};

/// Le ton d'un rond du plateau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiniTone {
    /// L'action principale d'une demande : le dégradé de marque, le glyphe blanc.
    Brand,
    /// L'action principale d'une lecture : le disque blanc, l'encre `#0b0b0d`.
    Light,
    /// Un geste : le rond de verre.
    Quiet,
}

/// Un geste de la mini-carte (rejoué au volet de la case).
pub type MiniAct = Rc<dyn Fn(&mut Window, &mut App)>;

/// Un rond du plateau : ce que la case dit de son geste, et ce qu'il fait.
pub struct MiniButton {
    pub id: SharedString,
    pub label: String,
    pub glyph: Icon,
    pub tone: MiniTone,
    /// Allumé (Ma liste, J'aime posés) : le fond à 22 %, l'accent posé sur média.
    pub active: bool,
    pub on_click: MiniAct,
}

fn white(alpha: f32) -> Rgba {
    theme::hex_alpha(0xFFFFFF, alpha)
}

fn look(m: &MiniMetrics, button: &MiniButton) -> Round {
    let (side, rest, hover, face, ink) = match (button.tone, button.active) {
        (MiniTone::Brand, _) => (
            m.primary,
            white(0.0),
            white(0.0),
            Some(theme::cta_brand_gradient()),
            white(1.0),
        ),
        (MiniTone::Light, _) => (m.primary, white(1.0), white(0.86), None, theme::hex(0x0B0B0D)),
        (MiniTone::Quiet, true) => (m.button, white(0.22), white(0.22), None, ON_MEDIA_ACCENT),
        (MiniTone::Quiet, false) => (m.button, white(0.13), white(0.2), None, white(0.95)),
    };
    Round {
        side,
        rest,
        hover,
        face,
        glyph: button.glyph,
        glyph_size: m.icon,
        ink,
        label: button.label.clone(),
    }
}

/// Le plateau : les ronds de la case, puis « Plus d'infos » s'il ouvre quelque chose.
pub(super) fn tray(
    id: &str,
    m: &MiniMetrics,
    buttons: &[MiniButton],
    on_open: Option<MiniAct>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let mut tray = div().flex().flex_1().items_center().gap(px(m.button_gap));
    for item in buttons {
        let on_click = item.on_click.clone();
        tray = tray.child(button(
            SharedString::from(format!("{id}.mini.{}", item.id)),
            look(m, item),
            Box::new(move |_, window, cx| on_click(window, cx)),
            window,
            cx,
        ));
    }
    if let Some(open) = on_open {
        let details = button(
            SharedString::from(format!("{id}.mini.details")),
            Round {
                side: m.button,
                rest: white(0.13),
                hover: white(0.2),
                face: None,
                glyph: Icon::Info,
                glyph_size: m.icon,
                ink: white(0.95),
                label: i18n::tr("cards:moreInfo"),
            },
            Box::new(move |_, window, cx| open(window, cx)),
            window,
            cx,
        );
        tray = tray.child(details.ml_auto());
    }
    tray
}
