//! RIEN ENCORE SUR CET ORDINATEUR : la page donne envie et dit comment faire ; ou elle dit pourquoi ce compte ne
//! peut rien y garder.
use gpui::{App, Div, Window, div, prelude::*, px};
use tentacle_gpui_kit::cards::shared::offline_offered;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, great_mascot, title};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, device, i18n, page, route, session};

/// Les trois pas, l'un sous l'autre.
pub fn steps() -> Div {
    let p = theme::palette();
    let step = |rank: &'static str, key: &str| {
        div()
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(30.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.fill_soft)
                    .text_size(px(14.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .child(rank),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(p.text_secondary)
                    .child(i18n::tr(key)),
            )
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(step("1", "downloads:emptyStep1"))
        .child(step("2", "downloads:emptyStep2"))
        .child(step("3", "downloads:emptyStep3"))
}

/// Le dernier mot du serveur sur le droit de garder de ce compte ; inconnu, il est tenu pour accordé.
fn refused(cx: &App) -> bool {
    use tentacle_core::offline::rights::{OFFLINE_KEEP_RIGHT_KEY, last_keep_right};
    let account = session::view(cx).map(|view| view.user_id);
    let told = device::get(OFFLINE_KEEP_RIGHT_KEY, cx);
    last_keep_right(told.as_deref(), account.as_deref()) == Some(false)
        || (session::features(cx).is_some_and(|features| features.settled) && !offline_offered(cx))
}

/// `unreadable` : la liste n'a pas pu être lue.
pub fn page(unreadable: bool, window: &Window, cx: &App) -> Div {
    let p = theme::palette();
    let (height, wide) = (page::height(window), page::width(window));
    let room = wide - page::PAD_LEFT - page::PAD_RIGHT;
    // Le poulpe à droite ; la fenêtre étroite n'a de place que pour les mots.
    let left = if wide < px(820.0) { room } else { room * 0.58 };
    let refused = refused(cx);
    let (name, message) = if unreadable {
        ("downloads:errorUnexpected", None)
    } else if refused {
        ("mueDownloads:noRightTitle", Some("mueDownloads:noRightMessage"))
    } else {
        ("mueDownloads:emptyTitle", Some("mueDownloads:emptyMessage"))
    };
    let inviting = !unreadable && !refused;
    let words = div()
        .w(left)
        .min_h(height)
        .pr(px(24.0))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(22.0))
        .pt(page::TOP)
        .child(title(i18n::tr(name), TitleSize::D1).max_width(left - px(24.0)).lines(3))
        .children(message.map(|message| {
            div()
                .max_w(px(500.0))
                .text_size(px(17.0))
                .line_height(px(26.0))
                .text_color(p.text_secondary)
                .child(i18n::tr(message))
        }))
        .when(inviting, |words| {
            words.child(steps().max_w(px(500.0))).child(
                div()
                    .mt(px(6.0))
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(
                        Button::new("offline.browse", i18n::tr("downloads:emptyAction"))
                            .variant(ButtonVariant::Solid)
                            .size(ButtonSize::Large)
                            .icon(Icon::FilmSlateFill)
                            .on_click(|_, _, cx| route::navigate("/", cx)),
                    )
                    .child(
                        Button::new("offline.browse.list", i18n::tr("mueDownloads:emptyList"))
                            .size(ButtonSize::Large)
                            .on_click(|_, _, cx| route::navigate("/watchlist", cx)),
                    ),
            )
        });
    let mascot = (left < room).then(|| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(left)
            .right(-page::PAD_RIGHT)
            .child(great_mascot().dimmed(!inviting))
    });
    div()
        .relative()
        .children(bench::probe("offline.empty"))
        .overflow_hidden()
        .mr(-page::PAD_RIGHT)
        .text_color(p.text_primary)
        .children(mascot)
        .child(words)
}
