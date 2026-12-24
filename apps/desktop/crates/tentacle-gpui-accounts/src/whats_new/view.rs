//! L'écran des NOUVEAUTÉS : une grande feuille (980 au plus, 760 de haut au plus) — son titre à
//! l'affiche, « Version x » ou « Depuis la version x », la colonne des nouveautés (240), le panneau (la
//! scène jouée en boucle, la sorte, « n / N », le titre, le texte, « Essayer »), le pied
//! (Précédent, les points ou la jauge, Suivant / Terminé). ← → Début Fin. Montré une fois au lancement
//! (`mod.rs`), et rouvert depuis « Du neuf » (`page.rs`).
use gpui::{
    Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Styled, Window,
    div, prelude::*, px,
};
use tentacle_client::{WhatsNewFeature, WhatsNewSelection};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, modal, title};
use tentacle_gpui_kit::{bench, t, theme};

/// La largeur d'une scène au plus, et de la colonne des nouveautés.
const SCENE: f32 = 600.0;
const LIST: f32 = 240.0;

/// L'en-tête et le pied de la feuille ; ce que les mots d'une nouveauté demandent ; la scène la plus basse.
const CHROME: f32 = 190.0;
const WORDS: f32 = 196.0;
const SCENE_LOW: f32 = 168.0;

fn sheet_height(window: &Window) -> f32 {
    (f32::from(window.viewport_size().height) * 0.92).min(760.0)
}

pub struct WhatsNewView {
    pub(super) selection: WhatsNewSelection,
    pub(super) index: usize,
    focus: FocusHandle,
    scenes: super::scene::SceneHost,
}

pub(super) fn tr(key: &str) -> String {
    t!(&format!("whatsNew:{key}"))
}

impl WhatsNewView {
    /// Au lancement : fermée par n'importe quel geste (croix, Échap, voile, Terminé, lien), la version est vue.
    pub fn at_launch(selection: WhatsNewSelection, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.on_release(|_, cx| super::closed(cx)).detach();
        Self::new(selection, 0, window, cx)
    }

    /// `index` : la nouveauté montrée d'abord.
    pub fn new(selection: WhatsNewSelection, index: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let scenes = super::scene::SceneHost::new(cx);
        Self {
            selection,
            index,
            focus,
            scenes,
        }
    }

    pub(super) fn go(&mut self, index: isize, cx: &mut Context<Self>) {
        let last = self.selection.features.len().saturating_sub(1) as isize;
        let next = index.clamp(0, last) as usize;
        if next != self.index {
            self.index = next;
            self.scenes.restart(self.selection.features[next].scene);
            cx.notify();
        }
    }

    fn feature(&self) -> &WhatsNewFeature {
        &self.selection.features[self.index.min(self.selection.features.len() - 1)]
    }

    fn list(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let p = theme::palette();
        let mut list = div().flex().flex_col().gap(px(2.0)).px(px(8.0));
        for (i, feature) in self.selection.features.iter().enumerate() {
            let current = i == self.index;
            list = list.child(
                div()
                    .id(SharedString::from(format!("whatsNew.item.{i}")))
                    .relative()
                    .children(bench::probe(format!("whatsNew.item.{i}")))
                    .flex()
                    .items_start()
                    .gap(px(10.0))
                    .rounded(theme::RADIUS_MD)
                    .px(px(12.0))
                    .py(px(10.0))
                    .cursor_pointer()
                    .when(current, |row| row.bg(p.fill_soft))
                    .hover(|style| style.bg(p.fill_subtle))
                    .child(super::parts::kind_dot(feature.kind))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(14.0))
                            .line_height(px(19.0))
                            .text_color(if current { p.text_primary } else { p.text_secondary })
                            .when(current, |text| text.font_weight(theme::WEIGHT_SEMIBOLD))
                            .child(tr(&feature.title_key)),
                    )
                    .on_click(cx.listener(move |view, _, _, cx| view.go(i as isize, cx))),
            );
        }
        div()
            .id("whatsNew.list")
            .w(px(LIST))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(p.border_subtle)
            .py(px(12.0))
            .child(list)
    }

    fn stage(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let p = theme::palette();
        let feature = self.feature().clone();
        let count = self.selection.features.len();
        // La feuille (980 au plus, moins ses marges), la colonne et ses propres marges.
        let sheet = (f32::from(window.viewport_size().width) - 48.0).min(980.0);
        let room = (sheet - LIST - 48.0).max(240.0);
        // Une fenêtre basse : la scène rapetisse, ses mots restent à l'écran.
        let tall = (sheet_height(window) - CHROME - WORDS).max(SCENE_LOW);
        let width = room.min(SCENE).min((tall * 16.0 / 9.0).round());
        let scene = div().mx_auto().w_full().max_w(px(width)).child(self.scenes.playing(
            feature.scene,
            width,
            true,
            window,
            cx,
        ));
        div()
            .id("whatsNew.stage")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .px(px(24.0))
            .py(px(12.0))
            .flex()
            .flex_col()
            .child(scene)
            .child(
                div()
                    .mt(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(super::parts::kind_badge(feature.kind))
                    .when(self.selection.spans_releases, |row| {
                        row.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("whatsNew:subtitleVersion", version = feature.version)),
                        )
                    })
                    .child(
                        div()
                            .ml_auto()
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(t!("whatsNew:progress", index = self.index + 1, total = count)),
                    ),
            )
            .child(
                div().mt(px(10.0)).child(
                    title(tr(&feature.title_key), TitleSize::D2)
                        .points(px(40.0))
                        .max_width(px(room))
                        .lines(2)
                        .color(p.text_primary),
                ),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .max_w(px(620.0))
                    .text_size(px(15.0))
                    .line_height(px(23.0))
                    .text_color(p.text_secondary)
                    .child(tr(&feature.body_key)),
            )
            .children(feature.route.map(|path| {
                div().mt(px(16.0)).flex().child(
                    Button::new("whatsNew.seeInApp", t!("mueSettings:news.try"))
                        .variant(ButtonVariant::Soft)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            modal::close(cx);
                            super::try_it::go(path, cx);
                        })),
                )
            }))
    }
}

impl Focusable for WhatsNewView {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for WhatsNewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // La modale du kit pose son focus après la construction : ← → doivent arriver ici.
        if !self.focus.contains_focused(window, cx) {
            self.focus.focus(window, cx);
        }
        let height = px(sheet_height(window));
        let last = self.selection.features.len() as isize - 1;
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
                let stroke = &event.keystroke;
                if stroke.modifiers.alt || stroke.modifiers.control || stroke.modifiers.platform {
                    return;
                }
                let index = view.index as isize;
                let next = match stroke.key.as_str() {
                    "right" => index + 1,
                    "left" => index - 1,
                    "home" => 0,
                    "end" => last,
                    _ => return,
                };
                view.go(next, cx);
                cx.stop_propagation();
            }))
            .h(height)
            .flex()
            .flex_col()
            .child(self.header())
            .child(
                div()
                    .min_h_0()
                    .flex_1()
                    .flex()
                    .child(self.list(cx))
                    .child(self.stage(window, cx)),
            )
            .child(self.footer(cx))
    }
}
