//! Les CONTRÔLES propres à Ma liste — `WatchlistControls.tsx` du web : les étapes de visionnage
//! et leurs comptes (à la place du statut de la bibliothèque), le type (Tous / Films / Séries),
//! grille ou liste. Tous dans le segmenté de la bibliothèque (`SegmentedControl` : pastilles de 32,
//! la choisie sur la plaque `--surface-4`, le compte en petite pilule).
use std::rc::Rc;

use gpui::{App, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::WatchlistSummary;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

/// Ce qu'un segment fait au clic : la clé choisie.
pub(super) type OnPick = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;

/// Un segment : sa clé, son libellé (ou l'infobulle d'une icône), son compte, son icône.
pub(super) struct Segment {
    pub key: &'static str,
    pub label: String,
    pub count: Option<usize>,
    pub icon: Option<Icon>,
}

/// Les étapes de Ma liste : clé de l'adresse (`?progress=`), libellé.
pub(super) const STAGES: [(&str, &str); 4] = [
    ("all", "watchlist:stageAll"),
    ("new", "watchlist:stageNew"),
    ("inProgress", "watchlist:stageInProgress"),
    ("watched", "watchlist:stageWatched"),
];

/// Les onglets de type (`useCollectionFilters` › `tabs`).
pub(super) const KINDS: [(&str, &str); 3] = [
    ("all", "common:allFilter"),
    ("Movie", "common:moviesFilter"),
    ("Series", "common:seriesFilter"),
];

fn count_for(stage: &str, counts: &WatchlistSummary) -> usize {
    match stage {
        "new" => counts.new,
        "inProgress" => counts.in_progress,
        "watched" => counts.watched,
        _ => counts.total,
    }
}

/// Les étapes et leurs comptes ; une étape vide disparaît, sauf « Tout » et l'active.
pub(super) fn stage_segments(stage: &str, counts: &WatchlistSummary) -> Vec<Segment> {
    STAGES
        .into_iter()
        .filter(|(key, _)| *key == "all" || *key == stage || count_for(key, counts) > 0)
        .map(|(key, label)| Segment {
            key,
            label: i18n::tr(label),
            count: Some(count_for(key, counts)),
            icon: None,
        })
        .collect()
}

pub(super) fn kind_segments() -> Vec<Segment> {
    KINDS
        .into_iter()
        .map(|(key, label)| Segment {
            key,
            label: i18n::tr(label),
            count: None,
            icon: None,
        })
        .collect()
}

/// Grille ou liste, en icônes : au trait au repos, PLEINE (grille) ou grasse (liste) choisie.
pub(super) fn view_segments(list_view: bool) -> Vec<Segment> {
    vec![
        Segment {
            key: "grid",
            label: i18n::tr("watchlist:viewGrid"),
            count: None,
            icon: Some(if list_view {
                Icon::SquaresFour
            } else {
                Icon::SquaresFourFill
            }),
        },
        Segment {
            key: "list",
            label: i18n::tr("watchlist:viewList"),
            count: None,
            icon: Some(if list_view { Icon::ListBold } else { Icon::List }),
        },
    ]
}

/// Le segmenté : une pilule `--surface-2` de 3 de marge, des segments de 32.
pub(super) fn segmented(name: &'static str, segments: Vec<Segment>, selected: &str, on_pick: OnPick) -> Div {
    let p = theme::palette();
    let options = segments.into_iter().map(|segment| {
        let on = segment.key == selected;
        let id = SharedString::from(format!("{name}.{}", segment.key));
        let pick = on_pick.clone();
        let key = segment.key;
        let ink = if on { p.text_primary } else { p.text_secondary };
        let option = div()
            .id(id.clone())
            .relative()
            .children(bench::probe(id))
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(32.0))
            .when(segment.icon.is_some(), |option| option.w(px(36.0)))
            .when(segment.icon.is_none(), |option| option.px(px(14.0)))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(13.0))
            .line_height(px(19.5))
            .font_weight(WEIGHT_SEMIBOLD)
            .whitespace_nowrap()
            .cursor_pointer()
            .text_color(ink)
            .on_click(move |_, window, cx| pick(key, window, cx))
            .map(|option| match segment.icon {
                Some(which) => option.child(icon(which, px(16.0), ink)),
                None => option.child(segment.label.clone()),
            })
            .children(segment.count.map(|count| {
                let (bg, fg) = if on {
                    (p.fill_medium, p.text_primary)
                } else {
                    (p.fill_soft, p.text_tertiary)
                };
                div()
                    .ml(px(6.0))
                    .px(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(bg)
                    .text_color(fg)
                    .text_size(px(10.0))
                    .line_height(px(15.0))
                    .font_weight(WEIGHT_BOLD)
                    .child(count.to_string())
            }));
        if on {
            option.bg(p.surface_4).shadow(theme_marker_shadow())
        } else {
            option.hover(move |style| style.text_color(p.text_primary))
        }
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .children(options)
}

/// L'ombre de la plaque choisie (`.lg-seg-marker` : reflet du haut, ombre courte).
fn theme_marker_shadow() -> Vec<gpui::BoxShadow> {
    vec![
        gpui::BoxShadow {
            color: theme::hex_alpha(0xFFFFFF, 0.07).into(),
            offset: gpui::point(px(0.0), px(1.0)),
            blur_radius: px(0.0),
            spread_radius: px(0.0),
            inset: true,
        },
        gpui::BoxShadow {
            color: theme::hex_alpha(0x000000, 0.3).into(),
            offset: gpui::point(px(0.0), px(2.0)),
            blur_radius: px(6.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
}
