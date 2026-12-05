//! Les lignes du menu d'un titre : celle qui agit et le referme, celle qui change ce qu'il montre, et le
//! choix d'une playlist.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;

use super::{Picking, set_open, set_picking};
use crate::data::models::Track;
use crate::theme as oc;

/// Une ligne du menu (`itemClass` : `gap-3 rounded-[10px] px-3 py-2 text-sm`, survol `--oc-hover`).
pub(super) fn item(id: String, glyph: Option<Icon>, label: String, run: impl Fn(&mut App) + 'static) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id(SharedString::from(id))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .py_2()
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .children(glyph.map(|glyph| icon(glyph, px(16.0), p.text_tertiary)))
        .child(div().truncate().child(label))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            set_open(None, cx);
            run(cx);
        })
        .into_any_element()
}

/// Une ligne qui NE ferme PAS le menu (elle change ce qu'il montre), avec un chevron éventuel.
pub(super) fn stay(
    id: String,
    glyph: Icon,
    label: String,
    trailing: Option<Icon>,
    run: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id(SharedString::from(id))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .py_2()
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .child(icon(glyph, px(16.0), p.text_tertiary))
        .child(div().flex_1().truncate().child(label))
        .children(trailing.map(|glyph| icon(glyph, px(16.0), p.text_tertiary)))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            run(cx);
        })
        .into_any_element()
}

/// Le choix d'une playlist (`PlaylistPicker`) : ‹ et le titre, un filet, « Nouvelle playlist… » (ajout), puis les
/// playlists modifiables — le nom ajoute (à sa place) ou retire ; « En tête » ajoute à la position 0.
pub(super) fn picker_rows(key: &SharedString, track: &Track, mode: Picking, cx: &App) -> Vec<AnyElement> {
    let p = oc::palette().base;
    let adding = mode == Picking::Add;
    let mut rows = vec![
        stay(
            format!("{key}-back"),
            Icon::CaretLeft,
            t!(if adding {
                "music:playlist.addTo"
            } else {
                "music:playlist.removeFrom"
            }),
            None,
            |cx| set_picking(Picking::None, cx),
        ),
        div().my_1().h(px(1.0)).bg(p.border_subtle).into_any_element(),
    ];
    if adding {
        let target = track.clone();
        rows.push(item(
            format!("{key}-new"),
            Some(Icon::Plus),
            t!("music:playlist.newEllipsis"),
            move |cx| crate::views::playlist_chooser::open(vec![target.clone()], cx),
        ));
    }
    let playlists = crate::data::playlist_add::editable(cx);
    if playlists.is_empty() && !adding {
        rows.push(
            div()
                .px_3()
                .py_2()
                .text_sm()
                .text_color(p.text_tertiary)
                .child(t!("music:playlist.none"))
                .into_any_element(),
        );
    }
    for (index, playlist) in playlists.into_iter().enumerate() {
        let (target, name) = (track.clone(), playlist.name.clone());
        let pick = item(format!("{key}-pl-{index}"), None, name, {
            let (target, playlist) = (target.clone(), playlist.clone());
            move |cx| {
                if adding {
                    crate::data::playlist_pick::add_to(&target, &playlist, false, cx);
                } else {
                    crate::data::playlist_pick::remove_from(&target, &playlist, cx);
                }
            }
        });
        if !adding {
            rows.push(pick);
            continue;
        }
        rows.push(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(div().min_w_0().flex_1().child(pick))
                .child(first_button(format!("{key}-pl-{index}-first"), move |cx| {
                    crate::data::playlist_pick::add_to(&target, &playlist, true, cx)
                }))
                .into_any_element(),
        );
    }
    rows
}

/// « En tête » (`rounded-full px-2.5 py-2 text-xs font-semibold`, tertiaire, survol `--oc-hover`).
fn first_button(id: String, run: impl Fn(&mut App) + 'static) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id(SharedString::from(id))
        .flex_none()
        .rounded_full()
        .px(px(10.0))
        .py_2()
        .text_xs()
        .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_tertiary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover).text_color(p.text_primary))
        .tooltip(tentacle_gpui_kit::components::tip(t!("music:playlist.addFirst")))
        .child(t!("music:playlist.first"))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            set_open(None, cx);
            run(cx);
        })
        .into_any_element()
}

/// Ce qui suit les gestes de file : pour une suggestion d'Enrichir, « Ajouter à la playlist » et « Ne plus
/// proposer » (M-18) ; sinon « Garder hors ligne » — jamais pour une suggestion (elle ne se garde pas).
pub(super) fn extra_rows(key: &SharedString, track: &Track, cx: &App) -> Vec<AnyElement> {
    if let Some((playlist, suggestion)) = crate::data::enrich::ids(track) {
        let (target, block) = (track.clone(), (playlist.clone(), suggestion.clone()));
        return vec![
            row_with(
                format!("{key}-enrich-add"),
                icon(Icon::ListPlus, px(16.0), oc::palette().base.text_tertiary),
                t!("music:suggestions.enrich.add"),
                move |cx| crate::data::enrich_gestures::add(&target, &playlist, &suggestion, cx),
            ),
            row_with(
                format!("{key}-enrich-block"),
                icon(Icon::Prohibit, px(16.0), oc::palette().base.text_tertiary),
                t!("music:suggestions.enrich.block"),
                move |cx| crate::data::enrich_gestures::block(&block.0, &block.1, cx),
            ),
        ];
    }
    if crate::data::enrich::is_suggestion(track) {
        return Vec::new();
    }
    keep_row(key, track, cx).into_iter().collect()
}

/// « Garder hors ligne » / « Retirer de cet appareil » (`KeepMenuItem`) : le menu est déjà le geste
/// réfléchi, le retrait s'y fait d'un clic. Rien hors de la porte du hors ligne.
pub(super) fn keep_row(key: &SharedString, track: &Track, cx: &App) -> Option<AnyElement> {
    use crate::data::offline;
    let visible = offline::visible(cx);
    if !visible {
        return None;
    }
    let p = oc::palette().base;
    let target = track.clone();
    Some(match offline::mark_of(&track.key, cx) {
        Some((stage, _)) => {
            let (glyph, ink) = if stage == "failed" {
                (Icon::WarningCircle, p.status_error_fg)
            } else {
                (Icon::DownloadSimpleFill, p.status_success_fg)
            };
            row_with(
                format!("{key}-unkeep"),
                icon(glyph, px(16.0), ink),
                t!("musicOffline:remove"),
                move |cx| offline::remove_track(&target.key, cx),
            )
        }
        None => row_with(
            format!("{key}-keep"),
            icon(Icon::DownloadSimple, px(16.0), p.text_tertiary),
            t!("musicOffline:keep"),
            move |cx| offline::keep_track(&target, cx),
        ),
    })
}

fn row_with(id: String, glyph: impl IntoElement, label: String, run: impl Fn(&mut App) + 'static) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id(SharedString::from(id))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .py_2()
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .child(glyph)
        .child(div().truncate().child(label))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            set_open(None, cx);
            run(cx);
        })
        .into_any_element()
}
