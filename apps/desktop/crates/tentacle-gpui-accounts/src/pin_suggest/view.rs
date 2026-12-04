//! La fenêtre « Posez votre code PIN » (`FamilyPinSuggestDialog.tsx`, 440) : le cadenas, « Action
//! recommandée », pourquoi (son profil s'ouvre depuis « Qui regarde ? » sur les écrans de la
//! famille), puis TROIS réponses de poids décroissant — « Poser un code PIN » (la fenêtre du code
//! à SA place, jamais deux l'une sur l'autre ; Entrée la joue), « Plus tard », et, discret, « Ne
//! plus afficher ». Fermer sans répondre (Échap, un clic à côté) vaut « Plus tard ».
//! Un aplat posé une fois, sans flou ni animation : rien ne coûte au repos.
use std::rc::Rc;

use gpui::{AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_client::{PinStartupChoice, pin_startup_effect};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow, modal};
use tentacle_gpui_kit::{Icon, icon, t, theme};

pub struct PinSuggest {
    /// La réponse donnée ; aucune : fermée sans répondre (« Plus tard »).
    choice: Option<PinStartupChoice>,
}

pub(super) fn open(cx: &mut gpui::App) {
    modal::open_with_primary(cx, 440.0, move |_, cx| {
        let dialog = cx.new(|cx| {
            cx.on_release(|dialog: &mut PinSuggest, cx| {
                let effect = pin_startup_effect(dialog.choice.unwrap_or(PinStartupChoice::Later));
                if effect.dismiss_for_account {
                    super::dismiss_for_account(cx);
                }
                // La fenêtre du code a pris sa place : c'est elle qui dira la fin.
                if !effect.open_pin_editor {
                    super::closed(cx);
                }
            })
            .detach();
            PinSuggest { choice: None }
        });
        let me = dialog.downgrade();
        let primary: modal::Primary = Rc::new(move |_, cx| {
            let _ = me.update(cx, |dialog, cx| dialog.choose(PinStartupChoice::Set, cx));
        });
        (dialog.into(), primary)
    });
}

impl PinSuggest {
    fn choose(&mut self, choice: PinStartupChoice, cx: &mut Context<Self>) {
        if self.choice.is_some() {
            return;
        }
        self.choice = Some(choice);
        modal::close(cx);
        if pin_startup_effect(choice).open_pin_editor {
            crate::settings::open_own_pin_at_startup(super::closed, cx);
        }
    }
}

impl Render for PinSuggest {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let head = div()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .size(px(56.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_XL)
                    .bg(p.accent_soft)
                    .child(icon(Icon::Lock, px(26.0), p.accent)),
            )
            .child(eyebrow(t!("family:pinSuggest.eyebrow")).mt(px(16.0)))
            .child(
                div()
                    .mt(px(6.0))
                    .text_size(px(20.0))
                    .line_height(px(28.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .text_center()
                    .child(t!("family:pinSuggest.title")),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_secondary)
                    .text_center()
                    .child(t!("family:pinSuggest.body")),
            );
        let why = div()
            .mt(px(20.0))
            .flex()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .text_size(px(14.0))
            .line_height(px(22.75))
            .text_color(p.text_secondary)
            .child(
                div()
                    .mt(px(3.0))
                    .flex_none()
                    .child(icon(Icon::ShieldCheck, px(18.0), p.accent)),
            )
            .child(div().min_w_0().child(t!("family:pinSuggest.why")));
        let answer = |choice: PinStartupChoice| cx.listener(move |dialog, _, _, cx| dialog.choose(choice, cx));
        let actions = div()
            .mt(px(24.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                Button::new("pin-suggest.set", t!("family:pinSuggest.set"))
                    .variant(ButtonVariant::Solid)
                    .full_width()
                    .on_click(answer(PinStartupChoice::Set)),
            )
            .child(
                Button::new("pin-suggest.later", t!("family:poster.later"))
                    .variant(ButtonVariant::Soft)
                    .full_width()
                    .on_click(answer(PinStartupChoice::Later)),
            )
            // La réponse définitive, à part et discrète : ni rouge (rien n'est détruit, la carte
            // de Réglages › Famille reste), ni au même poids que « Plus tard ».
            .child(
                div().mt(px(4.0)).flex().justify_center().child(
                    Button::new("pin-suggest.never", t!("notices:dismissForGood"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .on_click(answer(PinStartupChoice::Never)),
                ),
            );
        div().p(px(28.0)).child(head).child(why).child(actions)
    }
}
