//! LES ACTIONS de la scène — `DetailActions.tsx`, `DetailPlayButton.tsx`, `DetailActionCapsule.tsx` :
//! Lecture (seule en couleur), bande-annonce, la capsule des bascules, puis votre note. Une même
//! hauteur de 52 pour les quatre. Chaque geste part au moteur et se voit tout de suite.
use gpui::{AnyElement, Context, Div, Rgba, Stateful, div, prelude::*, px};
use tentacle_client::{CardModel, FicheView, UserDataToggle};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::theme::{self, TextScaleExt, ThemeMode};
use tentacle_gpui_kit::{Icon, arrival, bench, i18n, icon, route, session, t};

use super::facts::ON_MEDIA_ACCENT;
use super::stage::{Lines, on_media};
use super::title::secondary;
use super::{MediaPage, extras_online, play_ring, rating};

/// Les gestes de la capsule pas encore branchés : leur bouton ne se montre pas (à rallumer avec eux).
const KEEP_OFFLINE: bool = true;

/// « Reste 1 h 48 min » / « Reste 42 min » (`remainingLabel`).
fn remaining_label(total: f64) -> String {
    let (hours, minutes) = ((total / 60.0).floor() as u32, (total % 60.0) as u32);
    if hours > 0 {
        t!(
            "media:detailRemainingHours",
            hours = hours,
            minutes = format!("{minutes:02}")
        )
    } else {
        t!("media:detailRemainingMinutes", count = minutes)
    }
}

/// `DetailPlayPill` : `.btn.btn-play.btn-lg` — le dégradé du logo, 52 de haut, 26 de marge.
fn play_pill(
    label: String,
    (remaining, progress): (Option<String>, Option<f32>),
    (target, version): (String, Option<String>),
    card: Option<CardModel>,
) -> Stateful<Div> {
    let p = theme::palette();
    let ink = p.cta_brand_fg;
    div()
        .id("detail.play")
        .relative()
        .children(bench::probe("detail.play"))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.0))
        .h(px(52.0))
        .px(px(26.0))
        .rounded(theme::RADIUS_PILL)
        .child(tentacle_gpui_kit::paint::action_fill::action_fill(theme::RADIUS_PILL))
        .text_color(ink)
        .cursor_pointer()
        .active(|style| {
            let pressed = 52.0 * theme::PRESS_SCALE;
            style.h(px(pressed)).my(px((52.0 - pressed) / 2.0))
        })
        // L'icône Lecture dans sa case de 32, l'anneau de la reprise autour (`ProgressRing`).
        .child(play_ring::play_glyph(progress, ink))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_scale(theme::TEXT_BASE)
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .whitespace_nowrap()
                        .child(label),
                )
                .children(remaining.map(|remaining| {
                    // `mt-0.5 text-xs font-medium`.
                    div()
                        .mt(px(2.0))
                        .text_scale(theme::TEXT_XS)
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .whitespace_nowrap()
                        .child(remaining)
                })),
        )
        // « Lire » NAVIGUE vers le lecteur (reprise, flux, pistes : au moteur), la carte reçue remise avec.
        .on_click(move |_, _, cx| {
            if let Some(card) = card.clone() {
                arrival::hand_over(cx, &target, card);
            }
            route::navigate(super::versions::watch_path(&target, version.as_deref()).as_str(), cx)
        })
}

/// Le bouton de lecture : rien pour une collection (elle se parcourt) ni pour une série sans épisode à lire.
fn play(page: &MediaPage, view: &FicheView) -> Option<Stateful<Div>> {
    match view.kind.as_str() {
        // Une collection se parcourt (`browse_collection`) ; une saison se lit, comme un film.
        "BoxSet" => None,
        "Series" => {
            let play = page.actions.series.get()?.clone()?;
            let verb = i18n::tr(if play.pill.resume {
                "common:resume"
            } else {
                "common:play"
            });
            let label = match &play.pill.code {
                Some(code) => format!("{verb} {code}"),
                None => verb,
            };
            Some(play_pill(label, (None, None), (play.episode_id, None), None))
        }
        _ => {
            let verb = i18n::tr(if view.resume.is_some() {
                "common:resume"
            } else {
                "common:play"
            });
            let remaining = view
                .resume
                .and_then(|resume| resume.remaining_minutes)
                .map(remaining_label);
            let progress = view.resume.map(|resume| resume.progress as f32);
            Some(play_pill(
                verb,
                (remaining, progress),
                (view.id.clone(), page.actions.version.clone()),
                page.handed.clone(),
            ))
        }
    }
}

/// Une collection n'a rien à lire : son action principale parcourt son contenu (« Voir les 3 titres »).
fn browse_collection(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Button> {
    if view.kind != "BoxSet" {
        return None;
    }
    let count = page.rows.collection.count().filter(|count| *count > 0)?;
    Some(
        Button::new("detail.browse", t!("media:detailBrowseCollection", count = count))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .icon(Icon::Rows)
            .on_click(cx.listener(|page, _, window, cx| page.scroll_to_sections(window, cx))),
    )
}

/// `TrailerButton` : `.btn.btn-on-media.btn-lg`, présent seulement quand le moteur a de quoi lancer — la
/// locale au lecteur, une vidéo en ligne à sa visionneuse (`extras_online::open_target`).
fn trailer(page: &MediaPage, view: &FicheView) -> Option<Stateful<Div>> {
    let target = page.actions.trailers.get()?.target.clone()?;
    let p = theme::palette_of(ThemeMode::Dark);
    let item_id = view.id.clone();
    Some(
        on_media("detail.trailer", 52.0)
            .gap(px(10.0))
            // 26 de marge, moins le liseré d'un point.
            .px(px(25.0))
            .text_scale(theme::TEXT_BASE)
            .tooltip(tip(i18n::tr("common:watchTrailer")))
            .child(icon(Icon::FilmStrip, px(20.0), p.on_media_primary))
            .child(i18n::tr("common:trailer"))
            .on_click(move |_, _, cx| extras_online::open_target(&item_id, &target, cx)),
    )
}

/// `DetailCapsule` : un voile d'encre à moitié opaque, son arête en ombre intérieure.
pub fn capsule() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(52.0))
        .rounded(theme::RADIUS_PILL)
        .bg(theme::scrim_media(0.5))
        // `shadow-edge` : l'arête du haut, en ombre intérieure.
        .shadow(theme::box_shadow(theme::shadows().shadow_edge))
}

/// `CapsuleButton` : 40 × 40, le glyphe plein et à la teinte franche quand l'état est vrai.
pub fn capsule_button(id: &'static str, glyph: Icon, active: bool, size: f32) -> Stateful<Div> {
    let ink: Rgba = if active { ON_MEDIA_ACCENT } else { secondary() };
    inked_capsule_button(id, glyph, ink, !active, size)
}

/// Le même bouton à l'encre donnée ; `brightens` : le glyphe s'éclaire au survol.
pub fn inked_capsule_button(id: &'static str, glyph: Icon, ink: Rgba, brightens: bool, size: f32) -> Stateful<Div> {
    let p = theme::palette_of(ThemeMode::Dark);
    div()
        .id(id)
        .group(id)
        .relative()
        .children(bench::probe(id))
        .size(px(size))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        // `hover:bg-white/10`.
        .hover(|style| style.bg(theme::hex_alpha(0xFFFFFF, 0.1)))
        .active(move |style| {
            let pressed = size * theme::PRESS_SCALE;
            style.size(px(pressed)).m(px((size - pressed) / 2.0))
        })
        .child(icon(glyph, px(20.0), ink).when(brightens, |glyph| {
            glyph.group_hover(id, |style| style.text_color(p.on_media_primary))
        }))
}

fn toggles(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    let data = &view.user_data;
    // Le nom de chaque bascule dit ce que fera le clic (`title` du web).
    let button = |id,
                  (off, on): (Icon, Icon),
                  active: bool,
                  (add, remove): (&str, &str),
                  toggle: UserDataToggle,
                  cx: &mut Context<MediaPage>| {
        capsule_button(id, if active { on } else { off }, active, 40.0)
            .tooltip(tip(i18n::tr(if active { remove } else { add })))
            .on_click(cx.listener(move |page, _, _, cx| page.toggle(toggle, cx)))
    };
    let watched = button(
        "detail.watched",
        (Icon::CheckCircle, Icon::CheckCircleFill),
        data.played,
        ("cards:markWatched", "cards:markUnwatched"),
        UserDataToggle::Played,
        cx,
    );
    // Hors ligne : ce que l'appareil garde, et « vu » (tenu par l'appareil, J-5) ; le reste écrit au serveur.
    if super::state::offline(cx) {
        let kept = super::device_remove::offline_with(page, view, cx);
        return Some(capsule().gap(px(2.0)).px(px(6.0)).children(kept).child(watched));
    }
    let mut row = capsule()
        .gap(px(2.0))
        .px(px(6.0))
        .child(button(
            "detail.watchlist",
            (Icon::BookmarkSimple, Icon::BookmarkSimpleFill),
            data.watchlist,
            ("common:addToMyList", "common:removeFromMyList"),
            UserDataToggle::Watchlist,
            cx,
        ))
        .child(button(
            "detail.favorite",
            (Icon::Heart, Icon::HeartFill),
            data.favorite,
            ("common:addToFavorites", "common:removeFromFavorites"),
            UserDataToggle::Favorite,
            cx,
        ))
        .child(watched);
    // Garder hors ligne (bureau, avec le droit) : un film ou un épisode, par la feuille de la zone du hors
    // ligne (action nommée). Une session de PROFIL n'a pas de hors ligne à elle : aucun bouton.
    if KEEP_OFFLINE && page.offline_shown(cx) {
        row = row.children(super::device_remove::with_keep(page, view, cx));
    }
    // « Regarder ensemble » (`useWtDetailAction`) : la séance du moteur décide, `ensemble` agit.
    row = row.children(super::together::button(page, view));
    Some(row)
}

/// La rangée d'actions (`mt-7`, `gap-3`).
pub fn actions(
    page: &MediaPage,
    view: &FicheView,
    lines: &mut Lines,
    cx: &mut Context<MediaPage>,
) -> Option<AnyElement> {
    let row = div()
        .mt(px(28.0))
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .children(play(page, view))
        .children(browse_collection(page, view, cx))
        .children(trailer(page, view).filter(|_| !super::state::offline(cx)))
        .children(toggles(page, view, cx))
        .children(rating::rating(page, view, cx))
        .children(super::delete::more(page, view, cx))
        .children(super::trailer_hint::line(page, view, cx));
    let _ = session::view(cx);
    Some(lines.rise("detail-actions", row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ce_qu_il_reste() {
        assert_eq!(remaining_label(108.0), "Reste 1 h 48 min");
        assert_eq!(remaining_label(42.0), "Reste 42 min");
        assert_eq!(remaining_label(63.0), "Reste 1 h 03 min");
    }
}
