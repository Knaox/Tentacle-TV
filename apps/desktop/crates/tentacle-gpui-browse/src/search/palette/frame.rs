//! LE CADRE de la palette : le voile (0,62 de la page ; un appui le ferme), la feuille
//! (`lg-sheet lg-palette` : 760 au plus, 10 points sous le bandeau, `max-h-[min(78vh,720px)]`,
//! rayon 20, `--surface-modal`, son ombre et son filet), le champ (64 de haut) et le pied des
//! raccourcis (40). Le clavier est pris en CAPTURE sur la feuille, avant le champ.
use gpui::{AnyElement, App, Context, Div, KeyDownEvent, Render, SharedString, Window, div, prelude::*, px, relative};
use tentacle_gpui_kit::completion;
use tentacle_gpui_kit::components::{ThemedInput, kbd};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::{Palette, close, current};

/// Le calque : rien tant que la palette est fermée.
pub fn render(_: &mut Window, cx: &mut App) -> Option<AnyElement> {
    Some(current(cx)?.into_any_element())
}

/// `step_index` du moteur : d'un bout à l'autre de la liste, sections comprises.
fn step(current: i64, delta: i64, length: i64) -> i64 {
    if length <= 0 {
        return -1;
    }
    if current < 0 {
        return if delta > 0 { 0 } else { length - 1 };
    }
    (current + delta + length) % length
}

/// Un raccourci du pied : ses touches, son libellé.
fn hint(keys: &[&str], label: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .gap(px(2.0))
                .children(keys.iter().map(|key| kbd(key.to_string()).min_w(px(18.0)))),
        )
        .child(label)
}

impl Palette {
    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let length = self.shown.as_ref().map_or(0, |shown| shown.options.len()) as i64;
        match key {
            "down" | "up" => {
                self.active = step(self.active, if key == "down" { 1 } else { -1 }, length);
                self.reveal.reveal(self.active.max(0) as usize);
            }
            "escape" => close(window, cx),
            // → au bout de la saisie : la suite proposée. Tab arrive en action `FocusNext` (`accept_completion`) : GPUI
            // joue les liaisons avant ce `key_down`, qui ne le voit jamais.
            "right" if !modifiers.shift => match self.completed(cx) {
                Some(full) => self.set_query(full, window, cx),
                // → sans complétion : le curseur bouge dans le champ.
                None => return,
            },
            "enter" => {
                let typed = !self.value(cx).trim().is_empty();
                if modifiers.platform || modifiers.control || (typed && !self.current(cx)) || self.active < 0 {
                    self.all_results(window, cx);
                } else {
                    self.activate(self.active as usize, window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// La saisie complétée par la suite proposée, curseur au bout (`atEnd`) ; sinon rien.
    fn completed(&self, cx: &App) -> Option<String> {
        let value = self.value(cx);
        let at_end = self.input.read(cx).cursor() == value.len();
        completion::completed(&value, at_end, self.completion(cx).as_deref())
    }

    /// Tab : la suite proposée se prend ; sans elle, Tab garde son rôle (le contrôle suivant).
    fn accept_completion(
        &mut self,
        _: &tentacle_gpui_kit::focus::FocusNext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.completed(cx) {
            Some(full) => {
                self.set_query(full, window, cx);
                cx.notify();
            }
            None => cx.propagate(),
        }
    }

    fn field(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let value = self.value(cx);
        // La complétion : la saisie invisible, puis la suite à l'encre quaternaire, sous le champ.
        let ghost = self.completion(cx).map(|rest| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(div().invisible().child(value.clone()))
                .child(div().text_color(p.text_quaternary).child(rest))
        });
        let clear =
            (!value.is_empty()).then(|| {
                div()
                    .id("palette.clear")
                    .children(bench::probe("palette.clear"))
                    .size(px(32.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .hover(move |style| style.bg(p.fill_soft))
                    .cursor_pointer()
                    .tooltip(tentacle_gpui_kit::cards::tip::text(i18n::tr("search:clear")))
                    .on_click(cx.listener(|palette, _: &gpui::ClickEvent, window, cx| {
                        palette.set_query(String::new(), window, cx)
                    }))
                    .child(icon(Icon::XBold, px(16.0), p.text_secondary))
            });
        let escape = div()
            .id("palette.escape")
            .cursor_pointer()
            .on_click(|_, window, cx| close(window, cx))
            .child(kbd(i18n::tr("search:escape")));
        let _ = window;
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.0))
            .h(px(64.0))
            .px(px(20.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(icon(Icon::MagnifyingGlass, px(20.0), p.text_secondary))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(17.0))
                    .line_height(px(24.0))
                    .children(ghost)
                    .child(ThemedInput::new(&self.input)),
            )
            .children(clear)
            .child(escape)
            // La recherche en vol : un trait à l'accent sous le champ (`omnibox-progress`).
            .children(self.fetching.then(|| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-1.0))
                    .h(px(2.0))
                    .child(div().w(relative(0.33)).h_full().bg(gpui::Rgba { a: 0.6, ..p.accent }))
            }))
    }

    fn footer(&self, cx: &App) -> Div {
        let p = theme::palette();
        let typed = !self.value(cx).trim().is_empty();
        let took = self
            .shown
            .as_ref()
            .filter(|_| self.current(cx))
            .and_then(|shown| shown.took_ms)
            .map(|ms| i18n::tr_with("search:foundIn", &[("ms", (ms.max(1.0) as i64).to_string())]));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(16.0))
            .h(px(40.0))
            .px(px(16.0))
            .border_t_1()
            // Verre allumé : un pied sans filet (`.lg-palette-foot`), comme Spotlight.
            .border_color(if glass::enabled() {
                gpui::Rgba {
                    a: 0.0,
                    ..p.border_subtle
                }
            } else {
                p.border_subtle
            })
            .text_size(px(11.0))
            .text_color(p.text_quaternary)
            .child(hint(&["↑", "↓"], i18n::tr("search:hintNavigate")))
            .child(hint(&["↵"], i18n::tr("search:hintOpen")))
            .children(
                self.completion(cx)
                    .map(|_| hint(&["⇥"], i18n::tr("search:hintComplete"))),
            )
            .children(typed.then(|| {
                hint(
                    &[tentacle_gpui_kit::keys::command_key(), "↵"],
                    i18n::tr("search:hintAllResults"),
                )
            }))
            .child(div().ml_auto().children(took))
    }
}

impl Render for Palette {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let viewport = window.viewport_size();
        let max_height = (viewport.height * 0.78).min(px(720.0));
        // `lg-sheet lg-palette` : la feuille est une surface de VERRE (le verre du système, rayon 28,
        // quand il est allumé ; sinon l'habit ci-dessous, rayon 20, au pixel près).
        let sheet = glass::surface("palette", GlassSpec::surface().radius(26.0))
            .children(bench::probe("palette"))
            .track_focus(&self.focus)
            .key_context(completion::CONTEXT)
            .on_action(cx.listener(Self::accept_completion))
            .capture_key_down(cx.listener(Self::on_key))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(760.0))
            .max_h(max_height)
            .overflow_hidden()
            .plate(px(26.0), Grade::Deep)
            .shadow(vec![
                gpui::BoxShadow {
                    color: theme::hex_alpha(0x000000, 0.9).into(),
                    offset: gpui::point(px(0.0), px(40.0)),
                    blur_radius: px(90.0),
                    spread_radius: px(-20.0),
                    inset: false,
                },
                gpui::BoxShadow {
                    color: theme::hex_alpha(0xFFFFFF, 0.07).into(),
                    offset: gpui::point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(1.0),
                    inset: false,
                },
            ])
            .child(self.field(window, cx))
            .child(
                div()
                    .id(SharedString::from("palette.list"))
                    // `min-h-0 flex-1` dans une feuille à hauteur de contenu : la liste ne prend que
                    // sa place (rétrécissable par défaut), et défile au-delà de `max-h`.
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.reveal.scroll)
                    .p(px(8.0))
                    .child(self.list(cx)),
            )
            .child(self.footer(cx));
        // Le voile : `rgba(var(--scrim-page-rgb), 0.62)` ; verre allumé, `--lgc-scrim` (`.lg-scrim`),
        // plus léger. Un appui dessus ferme.
        let scrim = if glass::enabled() {
            glass::ink::scrim()
        } else {
            gpui::Rgba { a: 0.62, ..p.surface_0 }
        };
        div()
            .id("palette-veil")
            .absolute()
            .inset_0()
            .bg(scrim)
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, window, cx| close(window, cx))
            .flex()
            .justify_center()
            // La feuille à hauteur de son contenu (sans cela, la rangée l'étire).
            .items_start()
            .px(px(12.0))
            .pt(theme::BAND_HEIGHT + px(10.0))
            .child(sheet)
    }
}
