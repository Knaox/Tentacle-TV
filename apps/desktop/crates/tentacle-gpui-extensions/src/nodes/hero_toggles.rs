//! Les BASCULES d'un titre (Ma liste, J'aime, Noter) posées sur l'en-tête sombre d'une fiche : des ronds à
//! icône de 40, leur libellé en infobulle, leur glyphe PLEIN quand la vue les dit allumées (`pressed`) — le
//! cœur à l'accent de marque, le reste au blanc des médias, comme sur les cartes (M-16). Les gestes
//! principaux gardent leurs pilules à côté.
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewDo, ViewTitleAct};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::{Icon, bench, icon, theme};

use crate::act::run_key;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

/// Le côté d'une bascule (la hauteur d'un bouton moyen du kit : la rangée reste alignée).
const SIDE: f32 = 40.0;

/// Un geste de l'APP qui BASCULE une marque du compte (ou ouvre la note) : dessiné en rond à icône.
pub(super) fn is_mark(action: &ViewAction) -> bool {
    matches!(
        action.action,
        ViewDo::Title {
            act: ViewTitleAct::Watchlist | ViewTitleAct::Like | ViewTitleAct::Rate,
            ..
        }
    )
}

/// Le glyphe d'une bascule et son encre : plein quand elle est allumée. PUR, testé.
pub(super) fn mark_look(act: ViewTitleAct, pressed: bool) -> (Icon, MarkInk) {
    let glyph = match (act, pressed) {
        (ViewTitleAct::Watchlist, true) => Icon::BookmarkSimpleFill,
        (ViewTitleAct::Watchlist, false) => Icon::BookmarkSimple,
        (ViewTitleAct::Like, true) => Icon::HeartFill,
        (ViewTitleAct::Like, false) => Icon::Heart,
        (ViewTitleAct::Rate, true) => Icon::StarFill,
        _ => Icon::Star,
    };
    let ink = match (act, pressed) {
        (ViewTitleAct::Like, true) => MarkInk::Brand,
        (ViewTitleAct::Rate, true) => MarkInk::Gold,
        _ => MarkInk::White,
    };
    (glyph, ink)
}

/// L'encre d'une bascule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MarkInk {
    White,
    Brand,
    Gold,
}

impl Pane {
    /// Le rond d'une bascule ; en vol, l'anneau à la place du glyphe.
    pub(super) fn mark_on_media(&mut self, action: &ViewAction, scope: &str, cx: &mut Context<Self>) -> AnyElement {
        let ViewDo::Title { act, .. } = action.action else {
            return div().into_any_element();
        };
        let p = theme::palette();
        let busy = self.running.contains(&run_key(scope, &action.id));
        let (glyph, ink) = mark_look(act, action.pressed == Some(true));
        let color = match ink {
            MarkInk::White => p.on_media_primary,
            MarkInk::Brand => p.brand_accent,
            // L'or des étoiles de l'app (`look_more` : la note d'un titre).
            MarkInk::Gold => theme::hex(0xF5C518),
        };
        let inner: AnyElement = if busy {
            spinner(("ext-mark-ring", action.id.len()), 16.0, p.on_media_secondary).into_any_element()
        } else {
            icon(glyph, px(18.0), color).into_any_element()
        };
        let (owned, scope_owned) = (action.clone(), scope.to_owned());
        div()
            .id(look::id(scope, &format!("mark-{}", action.id)))
            .relative()
            .flex_none()
            .size(px(SIDE))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(ON_MEDIA_PILL)
            .border_1()
            .border_color(theme::hex_alpha(0xFFFFFF, 0.14))
            .when(!busy && !action.disabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.9)))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        pane.act(&owned, &scope_owned, Default::default(), None, cx);
                    }))
            })
            .tooltip(tip(action.label.clone()))
            .children(bench::probe(format!("ext.action.{}", action.id)))
            .child(inner)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lit_mark_is_drawn_full_and_inked() {
        assert_eq!(mark_look(ViewTitleAct::Like, true), (Icon::HeartFill, MarkInk::Brand));
        assert_eq!(mark_look(ViewTitleAct::Like, false), (Icon::Heart, MarkInk::White));
        assert_eq!(
            mark_look(ViewTitleAct::Watchlist, true),
            (Icon::BookmarkSimpleFill, MarkInk::White)
        );
        assert_eq!(mark_look(ViewTitleAct::Rate, true), (Icon::StarFill, MarkInk::Gold));
        assert_eq!(mark_look(ViewTitleAct::Rate, false), (Icon::Star, MarkInk::White));
    }
}
