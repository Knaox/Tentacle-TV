//! Le PLATEAU du survol d'une case — le jumeau de `PosterHover` de la page de demandes (CEF), lui-même jumeau du
//! plateau des cartes du cœur :
//!
//!   1. le VOILE du cœur (`--card-hover-veil`), qui s'arrête au-dessus du bandeau d'état ;
//!   2. en bas, centrés, les ÉTOILES (si la case offre « noter ») puis la CAPSULE : l'action
//!      principale en tête — « Demander » : le « + » au dégradé de marque ; « Regarder » : discret —,
//!      les autres actions principales au même ton, puis Ma liste et « j'aime », puis un bouton rond
//!      par geste qui a une icône, et le menu « ⋯ » pour ceux qui n'en ont pas.
//!
//! Rien au centre de l'image. Monté au survol et le temps de sa sortie (`card_motion`) ; ses gestes
//! ne prennent le pointeur que survolé.
use gpui::{AnyElement, BoxShadow, Context, Div, Rgba, div, point, prelude::*, px};
use tentacle_client::{ViewAction, ViewActionTone, ViewDo, ViewGridItem, ViewTitleAct};
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::cards::hover::hover_veil;
use tentacle_gpui_kit::cards::preview::controls;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use super::buttons::label_of;
use super::card_motion::{HoverLook, RISE};
use crate::act::run_key;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

/// `w-7` : un bouton de la capsule ; `h-3.5` : son glyphe.
const BUTTON: f32 = 28.0;
const GLYPH: f32 = 14.0;

/// Le ton d'un bouton de la capsule.
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    /// `brand` : le dégradé de marque, un liseré clair, l'ombre à la couleur de marque.
    Brand,
    /// `quiet` : le verre discret (« Regarder »).
    Quiet,
    /// Une bascule ou un geste : l'encre seule, un voile clair au survol.
    Plain,
    /// Une bascule ALLUMÉE (`pressed`) : un voile clair `white/15`, son glyphe plein à cette encre.
    On(Rgba),
}

/// Une bascule allumée (`ViewAction.pressed`) : son glyphe PLEIN et son encre — le cœur à l'accent de
/// marque, le reste au blanc des médias (`PosterHover` : `watchlist.active`, `favorite.active`).
fn pressed_look(action: &ViewAction, glyph: Icon) -> Option<(Icon, Tone)> {
    if action.pressed != Some(true) {
        return None;
    }
    let p = theme::palette();
    let liked = matches!(
        action.action,
        ViewDo::Title {
            act: ViewTitleAct::Like,
            ..
        }
    );
    let full = match glyph {
        Icon::BookmarkSimple => Icon::BookmarkSimpleFill,
        Icon::Heart => Icon::HeartFill,
        other => other,
    };
    Some((full, Tone::On(if liked { p.brand_accent } else { p.on_media_primary })))
}

/// Le geste « noter » d'une case : le titre visé.
pub(super) fn rate_title(item: &ViewGridItem) -> Option<&str> {
    item.actions.iter().find_map(|action| match &action.action {
        ViewDo::Title {
            act: ViewTitleAct::Rate,
            title,
        } if !action.disabled => Some(title.as_str()),
        _ => None,
    })
}

/// L'action principale : « Regarder » (lire un titre présent) est discrète, le reste à la marque.
fn primary_tone(action: &ViewAction) -> Tone {
    match &action.action {
        ViewDo::Title {
            act: ViewTitleAct::Play,
            ..
        } => Tone::Quiet,
        _ => Tone::Brand,
    }
}

fn shadow(color: Rgba, y: f32, blur: f32) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.0), px(y)),
        // `blur_radius` de GPUI = σ ; le flou du web vaut 2σ.
        blur_radius: px(blur / 2.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

impl Pane {
    /// Un bouton rond de la capsule : son glyphe, son libellé en infobulle, l'anneau s'il est en vol.
    fn capsule_button(
        &mut self,
        scope: &str,
        action: &ViewAction,
        glyph: Icon,
        tone: Tone,
        live: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let busy = self.running.contains(&run_key(scope, &action.id));
        let (owned, scope_owned) = (action.clone(), scope.to_owned());
        let ink = match tone {
            Tone::Brand => p.cta_brand_fg,
            Tone::Quiet => p.on_media_primary,
            Tone::Plain => p.on_media_secondary,
            Tone::On(ink) => ink,
        };
        let mut round = div()
            .id(look::id(scope, &format!("tray-{}", action.id)))
            .flex_none()
            .size(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .tooltip(tip(label_of(action, None)));
        round = match tone {
            Tone::Brand => round
                .bg(theme::cta_brand_gradient())
                .border_1()
                .border_color(theme::hex_alpha(0xFFFFFF, 0.25))
                .shadow(vec![shadow(Rgba { a: 0.5, ..p.brand }, 2.0, 10.0)]),
            Tone::Quiet => round
                .bg(theme::hex_alpha(0xFFFFFF, 0.2))
                .border_1()
                .border_color(theme::hex_alpha(0xFFFFFF, 0.3)),
            Tone::Plain => round,
            Tone::On(_) => round.bg(theme::hex_alpha(0xFFFFFF, 0.15)),
        };
        if busy {
            return round
                .child(spinner(
                    look::id(scope, &format!("tray-{}-ring", action.id)),
                    GLYPH,
                    ink,
                ))
                .into_any_element();
        }
        // « Regarder » : le triangle décalé d'un point (`ml-px`), comme la référence. Un glyphe ne
        // suit pas la couleur du texte : le survol du bouton le blanchit par son groupe.
        let group: gpui::SharedString = format!("ext-tray-{scope}-{}", action.id).into();
        let primary = p.on_media_primary;
        let mark = icon(glyph, px(GLYPH), ink)
            .when(tone == Tone::Quiet, |mark| mark.ml(px(1.0)))
            .when(tone == Tone::Plain && live, |mark| {
                mark.group_hover(group.clone(), move |style| style.text_color(primary))
            });
        round
            .group(group.clone())
            .child(mark)
            .when(action.disabled, |round| round.opacity(0.4))
            .when(!action.disabled && live, |round| {
                round
                    .cursor_pointer()
                    .hover(move |style| match tone {
                        Tone::Brand => style,
                        Tone::Quiet => style.bg(theme::hex_alpha(0xFFFFFF, 0.3)),
                        Tone::Plain => style.bg(theme::hex_alpha(0xFFFFFF, 0.1)),
                        Tone::On(_) => style,
                    })
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        pane.act(&owned, &scope_owned, Default::default(), None, cx);
                    }))
            })
            .into_any_element()
    }

    /// La capsule : `rounded-full border-white/15 bg-white/12 p-0.5 gap-0.5`, l'ombre du web.
    fn capsule(&mut self, scope: &str, item: &ViewGridItem, live: bool, cx: &mut Context<Self>) -> Option<Div> {
        let mut buttons: Vec<AnyElement> = Vec::new();
        if let Some(primary) = &item.primary {
            let glyph = if primary_tone(primary) == Tone::Quiet {
                Icon::PlayFill
            } else {
                Icon::PlusBold
            };
            buttons.push(self.capsule_button(scope, primary, glyph, primary_tone(primary), live, cx));
        }
        let mut plain = Vec::new();
        for action in &item.actions {
            let rate = matches!(
                action.action,
                ViewDo::Title {
                    act: ViewTitleAct::Rate,
                    ..
                }
            );
            if rate {
                continue;
            }
            // Une autre action principale (« Demander d'autres saisons ») : le « + » de marque.
            if action.tone == ViewActionTone::Primary {
                let glyph = action.icon.as_deref().and_then(look::glyph).unwrap_or(Icon::PlusBold);
                buttons.push(self.capsule_button(scope, action, glyph, Tone::Brand, live, cx));
                continue;
            }
            match look::action_glyph(action) {
                Some(glyph) => {
                    let (glyph, tone) = pressed_look(action, glyph).unwrap_or((glyph, Tone::Plain));
                    buttons.push(self.capsule_button(scope, action, glyph, tone, live, cx));
                }
                None => plain.push(action.clone()),
            }
        }
        buttons.extend(self.action_menu(&plain, scope, cx).map(IntoElement::into_any_element));
        (!buttons.is_empty()).then(|| {
            div()
                .flex()
                .min_w_0()
                .max_w_full()
                .items_center()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(theme::RADIUS_PILL)
                .border_1()
                .border_color(theme::hex_alpha(0xFFFFFF, 0.15))
                .bg(theme::hex_alpha(0xFFFFFF, 0.12))
                .shadow(vec![shadow(theme::hex_alpha(0x000000, 0.35), 4.0, 14.0)])
                .children(buttons)
        })
    }

    /// Le plateau du survol : le voile (au-dessus du bandeau `band`), les étoiles, la capsule.
    pub(super) fn tray(
        &mut self,
        scope: &str,
        item: &ViewGridItem,
        band: f32,
        clip: CardClip,
        motion: HoverLook,
        cx: &mut Context<Self>,
    ) -> Div {
        // Les gestes ne prennent le pointeur que survolé, jamais pendant le fondu de sortie.
        let live = self.ui.hovered.as_deref() == Some(scope);
        let rise = motion.rise();
        let mut group = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(-RISE * (1.0 - rise)))
            .px(px(8.0))
            .pb(px(10.0))
            .flex()
            .flex_col()
            .items_stretch()
            .gap(px(6.0))
            .opacity(rise);
        if let Some(title) = rate_title(item) {
            let title = title.to_owned();
            let stars = self.card_stars(scope, &title, cx);
            group = group.child(
                div()
                    .flex()
                    .justify_center()
                    .child(zoned(stars, scope, controls::STARS)),
            );
        }
        if let Some(capsule) = self.capsule(scope, item, live, cx) {
            group = group.child(
                div()
                    .flex()
                    .justify_center()
                    .child(zoned(capsule, scope, controls::TRAY)),
            );
        }
        clip.above(px(band))
            .child(hover_veil(clip, band > 0.0).opacity(motion.veil()))
            .child(group)
    }
}

/// Une commande du plateau et sa zone, relevée au dessin : le pointeur qui s'y tient ne lance pas
/// l'aperçu de la case (H-3, la règle de toutes les cartes : `controls` du kit).
fn zoned(control: impl IntoElement, scope: &str, slot: usize) -> Div {
    div()
        .relative()
        .child(control)
        .child(controls::control_zone(scope, slot))
}

#[cfg(test)]
mod tests {
    use tentacle_client::{ViewAction, ViewActionTone, ViewDo, ViewTitleAct};
    use tentacle_gpui_kit::Icon;

    use super::{Tone, pressed_look};

    fn toggle(act: ViewTitleAct, pressed: Option<bool>) -> ViewAction {
        ViewAction {
            id: "t".into(),
            label: "t".into(),
            icon: None,
            tone: ViewActionTone::Quiet,
            confirm: None,
            disabled: false,
            pressed,
            action: ViewDo::Title {
                act,
                title: "movie:1".into(),
            },
        }
    }

    #[test]
    fn a_pressed_toggle_is_drawn_full() {
        let on = pressed_look(&toggle(ViewTitleAct::Watchlist, Some(true)), Icon::BookmarkSimple);
        assert!(matches!(on, Some((Icon::BookmarkSimpleFill, Tone::On(_)))));
        let liked = pressed_look(&toggle(ViewTitleAct::Like, Some(true)), Icon::Heart);
        assert!(matches!(liked, Some((Icon::HeartFill, Tone::On(_)))));
        // Éteinte ou inconnue : dessinée éteinte.
        assert!(pressed_look(&toggle(ViewTitleAct::Like, Some(false)), Icon::Heart).is_none());
        assert!(pressed_look(&toggle(ViewTitleAct::Watchlist, None), Icon::BookmarkSimple).is_none());
    }
}
