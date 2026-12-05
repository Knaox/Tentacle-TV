//! « À suivre » — `shell/QueuePanel.tsx` : le titre en cours (à la teinte franche), puis les DEUX
//! files dans l'ordre réel de lecture : la file de l'utilisateur (avec « Vider »), puis la suite du
//! contexte. Un clic sur une entrée y saute ; son plateau (monter, descendre, retirer) paraît au
//! survol, par-dessus la fin de la ligne. Un îlot à l'encre de panneau, qui ENTRE en glissant
//! (`octaveSlideIn` : 24 px et l'opacité, 320 ms, `--ease-drawer`).

use gpui::{Animation, AnimationExt, AnyElement, App, Div, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, t};

use crate::components::{artwork::Artwork, eyebrow, fade, suggested_mark};
use crate::player::actions;
use crate::player::state::{QueueEntry, QueueShown};
use crate::theme as oc;

/// La hauteur FIXE d'une entrée (pochette 40 + marges).
const ENTRY_HEIGHT: f32 = 52.0;

/// Un petit bouton rond du panneau (`h-8 w-8`, tertiaire → primaire au survol sur `--oc-hover`).
fn small(id: impl Into<SharedString>, glyph: Icon, enabled: bool, tip: String) -> Stateful<Div> {
    let oc = oc::palette();
    let p = oc.base;
    let id: SharedString = id.into();
    let button = div()
        .id(id.clone())
        .group(id.clone())
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded_full()
        .tooltip(components::tip(tip))
        .child(icon(glyph, px(16.0), p.text_tertiary).group_hover(id, move |style| style.text_color(p.text_primary)));
    if enabled {
        button.cursor_pointer().hover(move |style| style.bg(oc.hover))
    } else {
        button.opacity(0.3)
    }
}

fn entry(
    item: &QueueEntry,
    index: usize,
    count: usize,
    current: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let track = &item.track;
    let uid = item.uid.clone();
    let group = SharedString::from(format!("octave-queue-{uid}"));
    let mut line = track.artist_line();
    if let Some(album) = &track.album {
        line.push_str(" · ");
        line.push_str(&album.title);
    }
    // Le voile (`hover:bg-octave-hover`) et le plateau (`transition-opacity duration-150`) se fondent.
    let reveal = fade::amount(&group, window, cx);
    let key = group.clone();
    let row = div()
        .id(group.clone())
        .on_hover(move |hovered, _, cx| fade::hovered(&key, *hovered, cx))
        .relative()
        .flex()
        .flex_none()
        .h(px(ENTRY_HEIGHT))
        .items_center()
        .gap_2()
        .rounded(oc::RADIUS_NAV)
        .px(px(6.0))
        // Une entrée À SUIVRE porte, en tête, la place de sa poignée (20) et de sa case de sélection (24).
        .when(!current, |row| {
            row.child(div().w_5().flex_none()).child(div().w_6().flex_none())
        })
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_3()
                .child(
                    Artwork::new(
                        SharedString::from(format!("octave-queue-art-{uid}")),
                        track.artwork_url.as_deref(),
                        px(40.0),
                    )
                    .label(track.title.clone())
                    .thumb()
                    .render(cx),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_sm()
                                .font_weight(WEIGHT_MEDIUM)
                                .text_color(if current { oc.accent } else { p.text_primary })
                                .child(track.title.clone()),
                        )
                        .child(div().truncate().text_xs().text_color(p.text_tertiary).child(line)),
                )
                .when(item.suggested, |line| line.child(suggested_mark::mark()))
                // Le titre en cours : sa houle, au bout (`NowSwell ml-auto mr-1`).
                .when(current, |line| {
                    line.child(div().ml_auto().mr_1().child(icon(Icon::Waves, px(16.0), oc.accent)))
                }),
        )
        .child(crate::components::track_menu::track_menu(
            &group, track, current, reveal, None, cx,
        ));
    if current {
        return row.bg(oc.accent_soft).into_any_element();
    }
    let (up, down, gone, jump) = (uid.clone(), uid.clone(), uid.clone(), uid);
    let tray = div()
        .absolute()
        .right(px(40.0))
        .top(px((ENTRY_HEIGHT - 36.0) / 2.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(oc.ink_menu)
        .p(px(2.0))
        .shadow(oc::shadow_menu())
        .opacity(reveal)
        .child(
            small(
                format!("octave-q-up-{up}"),
                Icon::CaretUp,
                index > 0,
                t!("music:queue.moveUp"),
            )
            .on_click(move |_, _, cx| {
                actions::queue(json!({ "type": "move", "uid": up, "toIndex": index as i64 - 1 }), cx)
            }),
        )
        .child(
            small(
                format!("octave-q-down-{down}"),
                Icon::CaretDown,
                index + 1 < count,
                t!("music:queue.moveDown"),
            )
            .on_click(move |_, _, cx| {
                actions::queue(json!({ "type": "move", "uid": down, "toIndex": index as i64 + 1 }), cx)
            }),
        )
        .child(
            small(format!("octave-q-x-{gone}"), Icon::X, true, t!("music:queue.remove"))
                .on_click(move |_, _, cx| actions::queue(json!({ "type": "remove", "uid": gone }), cx)),
        );
    // Caché, le plateau ne prend pas les clics (`pointer-events-none`).
    row.cursor_pointer()
        .bg(fade::over(oc.hover, reveal))
        .on_click(move |_, _, cx| actions::queue(json!({ "type": "jumpTo", "uid": jump }), cx))
        .when(reveal > 0.01, |row| row.child(tray))
        .into_any_element()
}

/// `from`, `count` : la place de la rubrique dans SA file (les suggestions suivent la suite du contexte).
fn section(
    title: String,
    items: &[QueueEntry],
    clear: bool,
    (from, count): (usize, usize),
    window: &mut Window,
    cx: &mut App,
) -> Option<Div> {
    if items.is_empty() {
        return None;
    }
    let oc = oc::palette();
    let p = oc.base;
    let rows: Vec<AnyElement> = items
        .iter()
        .enumerate()
        .map(|(i, item)| entry(item, from + i, count, false, window, cx))
        .collect();
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .pr_1()
        .child(eyebrow(title).px_2().pb(px(6.0)))
        .children(clear.then(|| {
            div()
                .id("octave-queue-clear")
                .mt(px(-6.0))
                .cursor_pointer()
                .rounded_full()
                .px(px(10.0))
                .py_1()
                .text_xs()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .hover(move |style| style.bg(oc.hover).text_color(p.text_primary))
                .child(t!("music:queue.clear"))
                .on_click(|_, _, cx| actions::queue(json!({ "type": "clearUserQueue" }), cx))
        }));
    Some(div().pt_5().child(head).child(div().flex().flex_col().children(rows)))
}

pub fn queue_panel(queue: &QueueShown, close: impl Fn(&mut App) + 'static, window: &mut Window, cx: &mut App) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let current = queue.current.clone();
    let context_title = if queue.context_title_key.is_empty() {
        t!("music:queue.fromContext")
    } else {
        t!(&format!("music:{}", queue.context_title_key))
    };
    let empty = queue.user_queue.is_empty() && queue.context_queue.is_empty() && queue.suggestions.is_empty();
    let now = current.map(|item| {
        div()
            .child(eyebrow(t!("music:queue.nowPlaying")).px_2().pb(px(6.0)).pt_2())
            .child(entry(&item, 0, 0, true, window, cx))
    });
    let mine = (0, queue.user_queue.len());
    let user = section(t!("music:queue.userQueue"), &queue.user_queue, true, mine, window, cx);
    let (rest, more) = (queue.context_queue.len(), queue.suggestions.len());
    let context = section(context_title, &queue.context_queue, false, (0, rest + more), window, cx);
    let heading = t!("music:suggestions.continuous.heading");
    let suggested = section(heading, &queue.suggestions, false, (rest, rest + more), window, cx);
    div()
        .flex()
        .flex_col()
        .h_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .pb_2()
                .pt_4()
                .child(
                    crate::components::heading(t!("music:queue.upNext"))
                        .text_size(px(18.0))
                        .line_height(px(28.0)),
                )
                .child(
                    small("octave-queue-close", Icon::X, true, t!("music:queue.close"))
                        .on_click(move |_, _, cx| close(cx)),
                ),
        )
        .child(
            div()
                .id("octave-queue-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px_2()
                .pb_4()
                .children(now)
                .children(user)
                .children(context)
                .children(suggested)
                .children(empty.then(|| {
                    div()
                        .px_2()
                        .pt_5()
                        .text_sm()
                        .text_color(p.text_tertiary)
                        .child(t!("music:queue.empty"))
                })),
        )
}

/// L'îlot de la file (`octave-drawer octave-island my-2 mr-2 w-[--oc-queue-width]`), qui ENTRE en glissant.
pub fn island(content: Div) -> AnyElement {
    let oc = oc::palette();
    div()
        .flex_none()
        .w(oc::QUEUE_WIDTH)
        .my_2()
        .mr_2()
        .rounded(oc::RADIUS_PANEL)
        .overflow_hidden()
        .bg(oc.ink_raised)
        .shadow(oc::shadow_panel())
        .child(content)
        .with_animation(
            "octave-queue-in",
            Animation::new(oc::DURATION_SLOW).with_easing(theme::ease_drawer()),
            |panel, delta| {
                panel
                    .opacity(delta)
                    .ml(px(24.0 * (1.0 - delta)))
                    .mr(px(8.0 - 24.0 * (1.0 - delta)))
            },
        )
        .into_any_element()
}
