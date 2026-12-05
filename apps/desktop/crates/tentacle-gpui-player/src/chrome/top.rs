//! Le HAUT de l'habillage (`GlassTopBar`) : le rond de sortie à l'encre (44 px, la flèche de
//! 24 px) et l'en-tête — le LOGO du titre comme sur la fiche, sinon le titre (Bricolage 17 / 650),
//! et sa ligne d'épisode (13 px) ; à droite, la marque « Lecture locale » d'un fichier lu depuis
//! l'appareil.

use gpui::{App, Div, IntoElement, ObjectFit, ParentElement, SharedString, Stateful, Styled, Window, div, px, size};
use tentacle_client::PlaybackWatchItem;
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_650, WEIGHT_MEDIUM, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::buttons::{Tone, ink_button};
use super::scrim::Hole;
use super::tokens::{EDGE, GAP, INLINE, ORB, fg, fg_2, ink};

/// La boîte du logo (L-4) : la hauteur du rond de sortie, à peu près — l'en-tête ne
/// grandit presque pas ; un logo étroit s'y cale à gauche, un logo large y est borné en largeur.
const LOGO_BOX: (f32, f32) = (240.0, 40.0);

/// Ce que l'en-tête dit du titre en lecture.
#[derive(Clone, Debug, Default)]
pub struct Heading {
    /// Le film, ou la série d'un épisode.
    pub title: SharedString,
    /// « S01E02 — Nom » d'un épisode.
    pub subtitle: Option<SharedString>,
    /// Le logo du titre (L-4) — l'adresse que donne le moteur, la même que la fiche.
    pub logo: Option<String>,
    /// Lu depuis un fichier GARDÉ sur l'appareil (`PlaybackOrigin::Device` du moteur, L-3).
    pub local: bool,
}

impl Heading {
    pub fn of(watch: Option<&PlaybackWatchItem>, local: bool) -> Self {
        Self {
            title: watch.map(|watch| watch.title.clone()).unwrap_or_default().into(),
            subtitle: watch
                .and_then(|watch| watch.episode_line.clone())
                .map(SharedString::from),
            logo: watch.and_then(|watch| watch.logo_url.clone()),
            local,
        }
    }
}

/// Le rond de sortie (`.lgp-orb`, variante `ink`) ; le geste se pose sur ce qu'il rend.
pub fn orb(window: &mut Window, cx: &mut App) -> Stateful<Div> {
    ink_button(
        window,
        cx,
        "back",
        ORB,
        icon(Icon::ArrowLeft, px(24.0), fg()),
        Some(t!("player:back").into()),
        Tone::Plain,
    )
    .bg(ink())
    .shadow(lift_shadow())
}

/// `--lg-player-lift-shadow`, l'ombre des formes d'encre :
/// `0 6px 18px rgba(0,0,0,.2), 0 1px 3px rgba(0,0,0,.16)`.
pub fn lift_shadow() -> Vec<gpui::BoxShadow> {
    let layer = |y: f32, blur: f32, alpha: f32| ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread: 0.0,
        color: hex_alpha(0x000000, alpha),
        inset: false,
    };
    theme::box_shadow(&[layer(6.0, 18.0, 0.2), layer(1.0, 3.0, 0.16)])
}

/// `.lgp-heading` : le logo du titre — une fois DÉCODÉ : jusque-là, et s'il n'y en a pas ou qu'il
/// échoue, le titre écrit (jamais un en-tête vide) — puis, s'il y en a une, la ligne d'épisode.
pub fn heading(heading: &Heading, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let display = size(px(LOGO_BOX.0), px(LOGO_BOX.1));
    // Gardé en service tant que l'en-tête le demande : chargé sans attendre d'être peint.
    let logo = heading
        .logo
        .clone()
        .filter(|url| images::keep(url, display, true, window, cx).is_some());
    let name = match logo {
        Some(url) => div()
            .relative()
            .w(display.width)
            .h(display.height)
            .children(bench::probe("player.title-logo"))
            .child(
                ImageBox::new("player-title-logo", Some(url))
                    .display_size(display)
                    .placeholder(Placeholder::None)
                    .object_fit(ObjectFit::Contain)
                    .object_left()
                    .eager(),
            ),
        None => div()
            .relative()
            .children(bench::probe("player.title-text"))
            .truncate()
            .font_family(theme::FONT_DISPLAY)
            .text_size(px(17.0))
            .line_height(px(20.4))
            .font_weight(WEIGHT_650)
            .text_color(fg())
            .child(heading.title.clone()),
    };
    let mut column = div().min_w_0().flex().flex_col().gap(px(2.0)).child(name);
    if let Some(subtitle) = heading.subtitle.clone() {
        column = column.child(
            div()
                .truncate()
                .text_size(px(13.0))
                .line_height(px(16.9))
                .text_color(fg_2())
                .child(subtitle),
        );
    }
    column
}

/// « Lecture locale » (L-3) : une pastille d'encre, l'icône du disque et le mot — jamais l'icône
/// seule. Discrète : 12 points, le second ton ; lisible sur n'importe quelle image (l'encre).
pub fn local_mark(heading: &Heading) -> Option<Div> {
    heading.local.then(|| {
        div()
            .relative()
            .children(bench::probe("player.local-mark"))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(30.0))
            .px(px(12.0))
            .rounded_full()
            .bg(ink())
            .shadow(lift_shadow())
            .child(icon(Icon::HardDrive, px(15.0), fg_2()))
            .child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(fg_2())
                    .child(t!("player:localPlayback")),
            )
    })
}

/// `.lgp-top__lead` : le rond puis l'en-tête, à 12 px.
///
/// La rangée a la HAUTEUR DU ROND (M-1) : le voile est percé à la place du rond (`orb_hole`), qui
/// ne doit donc dépendre de rien d'autre. Sans cette hauteur, un en-tête plus haut que le rond —
/// le logo (40) et sa ligne d'épisode : 58,9 points — dictait celle de la rangée et le rond, centré,
/// glissait de 7,45 points SOUS son trou : un croissant de vidéo nue au-dessus de lui, et son pied
/// d'encre sur le voile. L'en-tête plus haut déborde de part et d'autre, toujours centré sur le rond.
pub fn lead() -> Div {
    div().flex().items_center().gap(GAP).h(ORB)
}

/// La place du rond de sortie dans l'aire du lecteur : celle où le voile du haut est percé.
pub fn orb_hole() -> Hole {
    Hole {
        x: f32::from(INLINE),
        y: f32::from(EDGE),
        width: f32::from(ORB),
        height: f32::from(ORB),
        radius: f32::from(ORB) / 2.0,
    }
}
