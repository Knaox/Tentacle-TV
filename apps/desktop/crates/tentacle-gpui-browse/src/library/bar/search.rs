//! LA RECHERCHE de la barre : une loupe, qui s'ouvre en champ ; la frappe se pose avant de chercher.
use std::time::Duration;

use gpui::{AnyElement, ClickEvent, Context, MouseButton, Window, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{ThemedInput, focus_on_press, tip};
use tentacle_gpui_kit::{Icon, bench, icon, theme};

use super::BrowseBar;
use super::toolbar::chip;

/// La frappe se pose avant de chercher (`useDebouncedValue`, 300 ms).
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);

impl BrowseBar {
    /// La loupe ; touchée, elle s'ouvre en champ. Une recherche posée le garde ouvert.
    pub(super) fn search(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let written = !self.search.read(cx).value().is_empty();
        if !self.searching && !written {
            return chip("library.search", false)
                .w(px(36.0))
                .px(px(0.0))
                .justify_center()
                .tooltip(tip(self.invite.clone()))
                .on_click(cx.listener(|bar, _: &ClickEvent, window, cx| {
                    bar.searching = true;
                    bar.search.update(cx, |search, cx| search.focus(window, cx));
                    cx.notify();
                }))
                .child(icon(Icon::MagnifyingGlass, px(17.0), p.text_secondary))
                .into_any_element();
        }
        let close = div()
            .id("library.search.close")
            .children(bench::probe("library.search.close"))
            .size(px(26.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_medium))
            .on_click(cx.listener(|bar, _: &ClickEvent, window, cx| {
                bar.searching = false;
                bar.search.update(cx, |search, cx| search.set_value("", window, cx));
                cx.notify();
            }))
            .child(icon(Icon::X, px(13.0), p.text_secondary));
        div()
            .children(bench::probe("library.search"))
            .relative()
            .w(px(250.0))
            .h(px(36.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(px(13.0))
            .pr(px(5.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle)
            .text_size(px(13.5))
            .text_color(p.text_primary)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, focus_on_press(&self.search))
            .child(icon(Icon::MagnifyingGlass, px(16.0), p.text_tertiary))
            .child(div().flex_1().min_w_0().child(ThemedInput::new(&self.search)))
            .child(close)
            .into_any_element()
    }

    /// Recherche ET filtres retirés (« Effacer la recherche et les filtres ») : le champ se vide.
    pub fn reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_value("", window, cx));
        self.debounce = None;
        self.apply(
            vec![
                LibraryBrowseGesture::Reset,
                LibraryBrowseGesture::SetSearch { value: String::new() },
            ],
            cx,
        );
    }

    /// La frappe dans la recherche : posée 300 ms, elle devient un geste.
    pub(super) fn search_changed(&mut self, cx: &mut Context<Self>) {
        let value = self.search.read(cx).value().to_string();
        self.debounce = Some(cx.spawn(async move |bar, cx| {
            cx.background_executor().timer(SEARCH_DEBOUNCE).await;
            let _ = bar.update(cx, |bar, cx| {
                if bar.state.search != value {
                    bar.apply(vec![LibraryBrowseGesture::SetSearch { value }], cx);
                }
            });
        }));
    }
}
