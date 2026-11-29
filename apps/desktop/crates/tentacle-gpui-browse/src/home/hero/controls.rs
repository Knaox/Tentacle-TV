//! Les COMMANDES de la bannière — `HeroIndicators` : les deux flèches, et les tirets des titres
//! (celui du titre montré est long, et se remplit le temps de sa diapositive).
use gpui::{App, ClickEvent, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Une flèche (`.icon-btn h-12 w-12`, encre à 55 %, 80 % au survol, reflet du haut).
pub fn arrow(next: bool, on_click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let name = if next { "hero.next" } else { "hero.prev" };
    // Le fond au survol en transition (`duration-hover`, 160 ms).
    let hover = theme::DURATION_HOVER;
    let (level, track) =
        tentacle_gpui_kit::motion::hover(format!("{name}.hover"), (hover, hover), theme::ease_css(), window, cx);
    let glyph = if next { Icon::CaretRight } else { Icon::CaretLeft };
    let button = div()
        .id(name)
        .children(bench::probe(name))
        .absolute()
        .top(gpui::relative(0.5))
        .mt(px(-24.0))
        .flex()
        .items_center()
        .justify_center()
        .size(px(48.0))
        .rounded(theme::RADIUS_PILL)
        // `bg-[rgba(19,19,21,0.55)]`, `hover:bg-[rgba(19,19,21,0.8)]` : écrits en dur par le web.
        .bg(theme::hex_alpha(
            0x131315,
            tentacle_gpui_kit::motion::mix(0.55, 0.8, level),
        ))
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .shadow(vec![gpui::BoxShadow {
            color: theme::hex_alpha(0xFFFFFF, 0.12).into(),
            offset: gpui::point(px(0.0), px(1.0)),
            blur_radius: px(0.0),
            spread_radius: px(0.0),
            inset: true,
        }])
        .cursor_pointer()
        .on_click(on_click)
        .child(icon(glyph, px(20.0), p.on_media_primary));
    if next {
        button.right(px(16.0))
    } else {
        button.left(px(16.0))
    }
}

/// Les tirets (`bottom-7 right-10`) : `fill` est l'avancée de la diapositive montrée (0 → 1).
pub fn indicators(count: usize, active: usize, fill: f32, on_select: impl Fn(usize) -> Click) -> Div {
    let dots = (0..count).map(|index| {
        let current = index == active;
        let name = SharedString::from(format!("hero.dot.{index}"));
        let pill = div()
            .relative()
            .h(px(4.0))
            .w(px(if current { 40.0 } else { 8.0 }))
            .rounded(theme::RADIUS_PILL)
            .overflow_hidden()
            // `bg-[rgba(255,255,255,0.34)]`, `group-hover/dot:bg-[rgba(255,255,255,0.6)]`.
            .bg(theme::hex_alpha(0xFFFFFF, 0.34));
        let pill = if current {
            pill.child(
                div()
                    .h_full()
                    .w(gpui::relative(fill.clamp(0.0, 1.0)))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::hex(0xFFFFFF)),
            )
        } else {
            pill.group_hover("hero-dot", |style| style.bg(theme::hex_alpha(0xFFFFFF, 0.6)))
        };
        div()
            .id(name.clone())
            .group("hero-dot")
            .relative()
            .children(bench::probe(name))
            .flex()
            .items_center()
            .h(px(24.0))
            .px(px(3.0))
            .cursor_pointer()
            .on_click(on_select(index))
            .child(pill)
    });
    div()
        .absolute()
        .bottom(px(28.0))
        .right(px(40.0))
        .flex()
        .items_center()
        .children(dots)
}
