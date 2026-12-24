//! LE CADRE de la palette : la page effacée dans ses couleurs (`veil` ; un appui la ferme), la feuille (760
//! au plus, coins de 26, la matière des plaques, aux couleurs du premier résultat), le grand champ et le
//! pied des raccourcis. Le clavier est pris en CAPTURE sur la feuille, avant le champ.
use gpui::{AnyElement, App, Context, Div, KeyDownEvent, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::completion;
use tentacle_gpui_kit::components::{ThemedInput, scroll_thumb};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_MEDIUM, scoped};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::text::hint;
use super::veil::veil;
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

    fn field(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let value = self.value(cx);
        // La suite du meilleur résultat : la saisie invisible, puis ce qui la complète, grisé, sous le champ.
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
                    .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("search:clear")))
                    .on_click(cx.listener(|palette, _: &gpui::ClickEvent, window, cx| {
                        palette.set_query(String::new(), window, cx)
                    }))
                    .child(icon(Icon::XBold, px(14.0), p.text_secondary))
            });
        let escape = div()
            .id("palette.escape")
            .flex_none()
            .cursor_pointer()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary)
            .hover(move |style| style.text_color(p.text_primary))
            .on_click(|_, window, cx| close(window, cx))
            .child(i18n::tr("search:escape"));
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(14.0))
            .h(px(56.0))
            .px(px(12.0))
            .mb(px(8.0))
            .child(icon(Icon::MagnifyingGlass, px(20.0), p.text_primary))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(22.0))
                    .line_height(px(30.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .children(ghost)
                    .child(ThemedInput::new(&self.input)),
            )
            .children(clear)
            .child(escape)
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
            .h(px(34.0))
            .mt(px(6.0))
            .px(px(12.0))
            .text_size(px(12.0))
            .line_height(px(18.0))
            .text_color(p.text_tertiary)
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

    /// « Aucun résultat » : le serveur a répondu à cette saisie, et il n'a rien.
    fn nothing(&self, cx: &App) -> Option<Div> {
        use tentacle_client::OmniboxSection;
        let shown = self
            .shown
            .as_ref()
            .filter(|_| self.current(cx) && self.asked.is_none())?;
        let empty = shown.options.iter().all(|option| option.section == OmniboxSection::All);
        (empty && !shown.query.trim().is_empty()).then(|| {
            div()
                .px(px(12.0))
                .pt(px(6.0))
                .pb(px(10.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(theme::palette().text_secondary)
                .child(i18n::tr_with(
                    "search:noResults",
                    &[("query", shown.query.trim().to_owned())],
                ))
        })
    }

    fn sheet(&self, max_height: gpui::Pixels, cx: &mut Context<Self>) -> AnyElement {
        glass::surface("palette", GlassSpec::surface().radius(26.0))
            .children(bench::probe("palette"))
            .track_focus(&self.focus)
            .key_context(completion::CONTEXT)
            .on_action(cx.listener(Self::accept_completion))
            .capture_key_down(cx.listener(Self::on_key))
            .when(!self.emerge.leaving(), |sheet| {
                sheet
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(760.0))
            .max_h(max_height)
            .p(px(14.0))
            .overflow_hidden()
            .plate(px(26.0), Grade::Deep)
            .shadow(theme::shadow_modal())
            .text_color(theme::palette().text_primary)
            .child(self.field(cx))
            .child(
                div()
                    .relative()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(SharedString::from("palette.list"))
                            // La feuille prend la hauteur de son contenu ; au-delà, la liste seule défile.
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.reveal.scroll)
                            .children(self.nothing(cx))
                            .child(self.list(cx)),
                    )
                    .children(scroll_thumb(&self.reveal.scroll).map(|thumb| thumb.right(px(-9.0)))),
            )
            .child(self.footer(cx))
            .into_any_element()
    }
}

/// Le haut de la feuille, en part de la fenêtre (`9vh`), et sa hauteur au plus.
const TOP: f32 = 0.09;
const TALLEST: f32 = 0.82;

impl Render for Palette {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = window.viewport_size().height;
        // Le premier résultat habille la feuille : son bouton, sa matière, ce qui est à la couleur vive.
        let sheet = match self.skin {
            Some(skin) => scoped(Scope::Film(skin), || self.sheet(height * TALLEST, cx)).into_any_element(),
            None => self.sheet(height * TALLEST, cx),
        };
        let leaving = self.emerge.leaving();
        div()
            .id("palette-veil")
            .absolute()
            .inset_0()
            .when(!leaving, |page| {
                page.occlude()
                    .on_mouse_down(gpui::MouseButton::Left, |_, window, cx| close(window, cx))
            })
            .child(self.veiled(veil()))
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .justify_center()
                    // La feuille à hauteur de son contenu (sans cela, la rangée l'étire).
                    .items_start()
                    .px(px(16.0))
                    .pt(height * TOP)
                    .child(self.emerging(sheet)),
            )
    }
}
