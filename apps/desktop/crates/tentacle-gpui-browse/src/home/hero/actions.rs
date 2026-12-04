//! Les ACTIONS de la bannière — `HeroActions`, `CardQuickActions` (variante `inline`) : « Lecture »
//! au dégradé de marque, « Plus d'infos », puis Ma liste → favori → vu en ronds, et le hors ligne.
use gpui::{App, ClickEvent, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::{CardStatusKind, HeroSlide, keep_button_look};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::keep_mark::{ON_MEDIA_SUCCESS, in_flight_dot, keep_glyph};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_ACCENT;
use tentacle_gpui_kit::cards::shared::shared;
use tentacle_gpui_kit::cards::tip;
use tentacle_gpui_kit::cards::tray::slot;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, motion};

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Le survol d'un bouton de la bannière en TRANSITION (`duration-hover` 160 ms, `ease`).
pub(super) fn hover_level(id: &str, window: &mut Window, cx: &mut App) -> (f32, motion::HoverTrack) {
    let hover = theme::DURATION_HOVER;
    motion::hover(
        SharedString::from(format!("{id}.hover")),
        (hover, hover),
        theme::ease_css(),
        window,
        cx,
    )
}

/// Un geste de la bannière.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroAction {
    Play,
    Details,
    Toggle(CardStatusKind),
    Offline,
    /// « Ne plus me proposer » d'une diapositive « Pour vous ».
    Dismiss,
}

/// Le socle d'un bouton en pilule de 48 : appui (`--press-scale` en transition, 120 ms), repère
/// de banc. GPUI n'a pas d'échelle : la pilule se resserre en hauteur autour de son centre.
pub(super) fn pill(name: &'static str, on_click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let (pressing, press) = motion::press(format!("{name}.press"), window, cx);
    let shrink = 48.0 * (1.0 - theme::PRESS_SCALE) * pressing;
    let motion::PressTrack { down, up } = press;
    let up_out = up.clone();
    div()
        .id(name)
        .relative()
        .children(bench::probe(name))
        .flex()
        .flex_none()
        .items_center()
        .h(px(48.0 - shrink))
        .my(px(shrink / 2.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(16.0))
        .line_height(px(24.0))
        .whitespace_nowrap()
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            down(event, window, cx)
        })
        .on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| up(event, window, cx))
        .on_mouse_up_out(gpui::MouseButton::Left, move |event, window, cx| {
            up_out(event, window, cx)
        })
        .on_click(on_click)
}

/// « Lecture » / « Reprendre » (`.hero-cta-primary`) : le dégradé de marque, `--elev-2` ; au
/// survol un voile noir à 10 % (`::before`).
fn play_button(slide: &HeroSlide, on_click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let (level, track) = hover_level("hero.play", window, cx);
    let label = if slide.text.progress_percent.is_some() {
        i18n::tr("common:resume")
    } else {
        i18n::tr("common:play")
    };
    pill("hero.play", on_click, window, cx)
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .gap(px(10.0))
        .px(px(28.0))
        .font_weight(WEIGHT_BOLD)
        .text_color(p.cta_brand_fg)
        .bg(theme::cta_brand_gradient())
        .shadow(theme::elev_2())
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(theme::RADIUS_PILL)
                .bg(theme::hex_alpha(0x000000, 0.1 * level)),
        )
        .child(icon(Icon::PlayFill, px(20.0), p.cta_brand_fg))
        .child(label)
        .children(
            slide
                .text
                .episode_code
                .clone()
                .map(|code| div().font_weight(WEIGHT_MEDIUM).child(code)),
        )
}

/// Une pilule SUR L'IMAGE (`.btn-on-media`) : l'encre à 58 %, 74 % au survol, filet blanc à 16 %,
/// glyphe de 20 et libellé — « Plus d'infos » ici, « Bande-annonce » ou « Voir la fiche » ailleurs (la
/// une de « Pour vous »). `name` : son identifiant (repère de banc compris).
pub fn media_pill(
    name: &'static str,
    (glyph, label): (Icon, String),
    on_click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let (level, track) = hover_level(name, window, cx);
    pill(name, on_click, window, cx)
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .gap(px(8.0))
        .px(px(24.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.on_media_primary)
        .bg(theme::hex_alpha(0x0B0B0C, motion::mix(0.58, 0.74, level)))
        .border_1()
        .border_color(theme::hex_alpha(0xFFFFFF, 0.16))
        .child(icon(glyph, px(20.0), p.on_media_primary))
        .child(label)
}

/// « Plus d'infos ».
fn info_button(on_click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    media_pill(
        "hero.info",
        (Icon::Info, i18n::tr("common:moreInfo")),
        on_click,
        window,
        cx,
    )
}

/// Un rond d'action : sa taille, son fond au repos et au survol, son glyphe, son libellé.
struct Round {
    side: f32,
    rest: Rgba,
    hover: Rgba,
    glyph: Icon,
    glyph_size: f32,
    ink: Rgba,
    label: String,
}

fn round(name: SharedString, look: Round, on_click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let Round {
        side,
        rest,
        hover,
        glyph,
        glyph_size,
        ink,
        label,
    } = look;
    let (pressing, press) = motion::press(format!("{name}.press"), window, cx);
    let (level, track) = hover_level(&name, window, cx);
    let mark = bench::probe(name.clone());
    let button = div()
        .id(name)
        .relative()
        .children(mark)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(motion::mix_rgba(rest, hover, level))
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .cursor_pointer()
        .tooltip(tip::text(label))
        .on_click(on_click)
        .child(icon(glyph, px(glyph_size), ink));
    motion::press_round(button, side, pressing, press)
}

fn toggle_label_key(kind: CardStatusKind, active: bool) -> &'static str {
    match (kind, active) {
        (CardStatusKind::Watchlist, false) => "cards:addToWatchlist",
        (CardStatusKind::Watchlist, true) => "cards:removeFromWatchlist",
        (CardStatusKind::Favorite, false) => "cards:addToFavorites",
        (CardStatusKind::Favorite, true) => "cards:removeFromFavorites",
        (CardStatusKind::Watched, false) => "cards:markWatched",
        (CardStatusKind::Watched, true) => "cards:markUnwatched",
    }
}

/// Les trois RONDS Ma liste → favori → vu (44 points, `bg-white/15`, `/24` au survol, l'état actif en
/// accent) — la bannière de l'accueil et la une de « Pour vous ». `prefix` : leurs identifiants
/// (`<prefix>.watchlist`…) ; `states` : `[Ma liste, favori, vu]` ; `on` : le geste de chacun.
pub fn status_rounds(
    prefix: &str,
    states: [bool; 3],
    on: impl Fn(CardStatusKind) -> Click,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let white = theme::hex(0xFFFFFF);
    let mut toggles = Vec::new();
    for kind in tentacle_client::CARD_STATUS_ORDER {
        let active = states[slot(kind)];
        let glyph = match (kind, active) {
            (CardStatusKind::Watchlist, false) => Icon::BookmarkSimple,
            (CardStatusKind::Watchlist, true) => Icon::BookmarkSimpleFill,
            (CardStatusKind::Favorite, false) => Icon::Heart,
            (CardStatusKind::Favorite, true) => Icon::HeartFill,
            (CardStatusKind::Watched, false) => Icon::CheckCircle,
            (CardStatusKind::Watched, true) => Icon::CheckCircleFill,
        };
        toggles.push(round(
            SharedString::from(format!("{prefix}.{}", kind.as_str())),
            Round {
                side: 44.0,
                // `bg-[rgba(255,255,255,0.15)]`, `hover:bg-[rgba(255,255,255,0.24)]`.
                rest: theme::hex_alpha(0xFFFFFF, 0.15),
                hover: theme::hex_alpha(0xFFFFFF, 0.24),
                glyph,
                glyph_size: 20.0,
                ink: if active { ON_MEDIA_ACCENT } else { white },
                label: i18n::tr(toggle_label_key(kind, active)),
            },
            on(kind),
            window,
            cx,
        ));
    }
    div().flex().gap(px(6.0)).children(toggles)
}

/// La rangée d'actions d'une diapositive ; `on` fabrique le geste de chaque bouton.
pub fn actions(
    slide: &HeroSlide,
    states: [bool; 3],
    on: impl Fn(HeroAction) -> Click,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    // Une diapositive « Pour vous » : « Voir la fiche » et « Ne plus me proposer » (`RecoHeroContent`).
    if slide.reco_key.is_some() {
        return super::reco_actions::reco_actions(|action| on(action), window, cx);
    }
    let white = theme::hex(0xFFFFFF);
    let toggles = status_rounds("hero", states, |kind| on(HeroAction::Toggle(kind)), window, cx);
    // Rien du hors ligne sous une séance de profil, ni sans le droit du serveur (la règle des cartes).
    let offered = tentacle_gpui_kit::cards::shared::offline_offered(cx);
    // Ce que l'appareil garde du titre (L-14) : le bouton le dit comme celui des cartes, le geste ne change pas.
    let device = offered
        .then(|| shared(cx).read(cx).device_state(&slide.item.id))
        .flatten();
    let keep = keep_button_look(device, slide.item.r#type == "Episode");
    let offline = offered.then(|| {
        let button = round(
            SharedString::from("hero.offline"),
            Round {
                side: 36.0,
                // `bg-[rgba(11,11,12,0.72)]`, `hover:bg-[rgba(11,11,12,0.88)]`.
                rest: theme::hex_alpha(0x0B0B0C, 0.72),
                hover: theme::hex_alpha(0x0B0B0C, 0.88),
                glyph: keep_glyph(keep.done),
                glyph_size: 16.0,
                ink: if keep.on_device { ON_MEDIA_SUCCESS } else { white },
                label: i18n::tr(keep.label_key),
            },
            on(HeroAction::Offline),
            window,
            cx,
        );
        button.when(keep.in_flight, |button| button.child(in_flight_dot(Scale(1.0))))
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(play_button(slide, on(HeroAction::Play), window, cx))
        .child(info_button(on(HeroAction::Details), window, cx))
        .child(
            div()
                .ml(px(4.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(toggles)
                .children(offline),
        )
}
