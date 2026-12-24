//! LES GESTES de la scène : « Reprendre à 3:18 » au dégradé de la maison, la bande-annonce, regarder
//! ensemble, puis les ronds — ma liste, favori, vu, garder hors ligne, retirer de l'appareil, supprimer.
//! Chaque geste part au moteur et se voit tout de suite.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::{CardModel, FicheView, UserDataToggle};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::motion::gesture::Gesture;
use tentacle_gpui_kit::{Icon, arrival, i18n, route, t};

use super::stage::Lines;
use super::{MediaPage, device_remove, extras_online, state, versions};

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

/// Un bouton rond de la scène ; `on` : plein, à la couleur vive.
pub fn round(id: &'static str, glyph: Icon, on: bool, title: String) -> IconButton {
    IconButton::new(id, glyph)
        .variant(ButtonVariant::OnMedia)
        .size(ButtonSize::Large)
        .on(on)
        .title(title)
}

/// Un bouton à libellé de la scène.
pub fn wide(id: &'static str, glyph: Icon, label: String) -> Button {
    Button::new(id, label)
        .variant(ButtonVariant::OnMedia)
        .size(ButtonSize::Large)
        .icon(glyph)
}

/// « Lire » NAVIGUE vers le lecteur (reprise, flux, pistes : au moteur), la carte reçue remise avec.
fn play_button(label: String, target: String, version: Option<String>, card: Option<CardModel>) -> Button {
    Button::new("detail.play", label)
        .aims(versions::watch_path(&target, version.as_deref()))
        .variant(ButtonVariant::Play)
        .size(ButtonSize::Large)
        .icon(Icon::PlayFill)
        .on_click(move |_, _, cx| {
            if let Some(card) = card.clone() {
                arrival::hand_over(cx, &target, card);
            }
            route::navigate(versions::watch_path(&target, version.as_deref()).as_str(), cx)
        })
}

/// Les deux nombres d'un code d'épisode (« S1.E3 ») : saison, épisode. PUR.
fn code_numbers(code: &str) -> Option<(u32, u32)> {
    let mut numbers = code
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse().ok());
    Some((numbers.next()?, numbers.next()?))
}

/// Ce que dit le bouton d'une série : l'épisode seul quand elle n'a qu'une saison, sinon son code.
fn series_label(resume: bool, code: Option<&str>, single_season: bool) -> String {
    let verb = i18n::tr(if resume { "common:resume" } else { "mueDetail:play" });
    match code {
        None => verb,
        Some(code) => match code_numbers(code).filter(|_| single_season) {
            Some((_, episode)) if resume => t!("mueDetail:resumeEpisode", episode = episode),
            Some((_, episode)) => t!("mueDetail:playEpisode", episode = episode),
            None => format!("{verb} {code}"),
        },
    }
}

/// Le bouton de lecture : rien pour une collection (elle se parcourt) ni pour une série sans épisode à lire.
fn play(page: &MediaPage, view: &FicheView) -> Option<Button> {
    match view.kind.as_str() {
        "BoxSet" => None,
        "Series" => {
            let play = page.actions.series.get()?.clone()?;
            let single = view.season_count.is_none_or(|count| count <= 1.0);
            let label = series_label(play.pill.resume, play.pill.code.as_deref(), single);
            Some(play_button(label, play.episode_id, None, None))
        }
        _ => {
            let label = match (view.resume.is_some(), &view.user_data.resume_at) {
                (true, Some(at)) => t!("mueDetail:resumeAt", time = at.clone()),
                (true, None) => i18n::tr("common:resume"),
                _ => i18n::tr("mueDetail:play"),
            };
            let button = play_button(
                label,
                view.id.clone(),
                page.actions.version.clone(),
                page.handed.clone(),
            );
            // Ce qu'il reste se lit au survol.
            let left = view.resume.and_then(|resume| resume.remaining_minutes);
            Some(match left {
                Some(minutes) => button.title(remaining_label(minutes)),
                None => button,
            })
        }
    }
}

/// Une collection n'a rien à lire : son action principale parcourt son contenu (« Voir les 3 titres »).
fn browse_collection(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Button> {
    let count = (page.rows.collection.count()).filter(|count| view.kind == "BoxSet" && *count > 0)?;
    Some(
        Button::new("detail.browse", t!("media:detailBrowseCollection", count = count))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .icon(Icon::Rows)
            .on_click(cx.listener(|page, _, window, cx| page.scroll_to_sections(window, cx))),
    )
}

/// La bande-annonce, seulement quand le moteur a de quoi lancer.
fn trailer(page: &MediaPage, view: &FicheView) -> Option<Button> {
    let target = page.actions.trailers.get()?.target.clone()?;
    let item_id = view.id.clone();
    Some(
        wide("detail.trailer", Icon::MonitorPlay, i18n::tr("common:trailer"))
            .on_click(move |_, _, cx| extras_online::open_target(&item_id, &target, cx)),
    )
}

/// Une bascule du compte ; son nom dit ce que fera le clic.
fn toggle(
    id: &'static str,
    (off, on): (Icon, Icon),
    active: bool,
    (add, remove): (&str, &str),
    toggle: UserDataToggle,
    cx: &mut Context<MediaPage>,
) -> AnyElement {
    let title = i18n::tr(if active { remove } else { add });
    let gesture = match toggle {
        UserDataToggle::Favorite => Gesture::Heart,
        UserDataToggle::Watchlist => Gesture::Bookmark,
        UserDataToggle::Played => Gesture::Check,
    };
    round(id, if active { on } else { off }, active, title)
        .gesture(gesture)
        .on_click(cx.listener(move |page, _, _, cx| page.toggle(toggle, cx)))
        .into_any_element()
}

/// Les ronds, dans l'ordre de la maquette.
fn rounds(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Vec<AnyElement> {
    let data = &view.user_data;
    let watched = toggle(
        "detail.watched",
        (Icon::CheckCircle, Icon::CheckCircleFill),
        data.played,
        ("cards:markWatched", "cards:markUnwatched"),
        UserDataToggle::Played,
        cx,
    );
    // Hors ligne : ce que l'appareil garde, et « vu » (tenu par l'appareil, J-5) ; le reste écrit au serveur.
    if state::offline(cx) {
        let mut row = vec![watched];
        row.extend(device_remove::offline_with(page, view, cx));
        return row;
    }
    let mut row = vec![
        toggle(
            "detail.watchlist",
            (Icon::BookmarkSimple, Icon::BookmarkSimpleFill),
            data.watchlist,
            ("common:addToMyList", "common:removeFromMyList"),
            UserDataToggle::Watchlist,
            cx,
        ),
        toggle(
            "detail.favorite",
            (Icon::Heart, Icon::HeartFill),
            data.favorite,
            ("common:addToFavorites", "common:removeFromFavorites"),
            UserDataToggle::Favorite,
            cx,
        ),
        watched,
    ];
    // Garder hors ligne (avec le droit) : une session de PROFIL n'a pas de hors ligne à elle, aucun bouton.
    if page.offline_shown(cx) {
        row.extend(device_remove::with_keep(page, view, cx));
    }
    row
}

pub fn actions(
    page: &MediaPage,
    view: &FicheView,
    lines: &mut Lines,
    cx: &mut Context<MediaPage>,
) -> Option<AnyElement> {
    let online = !state::offline(cx);
    let row: Div = div()
        .mt(px(24.0))
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .children(play(page, view))
        .children(browse_collection(page, view, cx))
        .children(trailer(page, view).filter(|_| online))
        .children(super::together::button(page, view).filter(|_| online))
        .children(rounds(page, view, cx))
        .children(super::delete::more(page, view, cx));
    Some(lines.rise("detail-actions", row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left() {
        assert_eq!(remaining_label(108.0), "Reste 1 h 48 min");
        assert_eq!(remaining_label(42.0), "Reste 42 min");
        assert_eq!(remaining_label(63.0), "Reste 1 h 03 min");
    }

    #[test]
    fn a_series_with_one_season_names_its_episode() {
        assert_eq!(series_label(true, Some("S1.E3"), true), "Reprendre l'épisode 3");
        assert_eq!(series_label(false, Some("S1.E4"), true), "Lire l'épisode 4");
        assert!(series_label(true, Some("S2.E3"), false).ends_with("S2.E3"));
        assert_eq!(series_label(false, None, true), i18n::tr("mueDetail:play"));
    }
}
