//! LA SCÈNE DE CE QUI ARRIVE : l'image du titre en route, plein cadre, et l'avancement de TOUT en très grand ;
//! ce qui est reçu, le temps qu'il reste, et un seul geste pour arrêter ou reprendre. Tout arrivé, elle le dit et
//! propose de regarder. Rien n'y tourne : elle ne change que quand des octets arrivent.
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px};
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, page, route, t};

use super::downloads::DownloadsPage;
use super::parts::gauge;
use super::words;
use crate::catalog::scene;
use crate::driver::disk::free_bytes;
use crate::queue::outlook::{Head, Mood, Outlook, to_come};

/// La hauteur de la scène : de quoi voir l'image, et le début de la file dessous.
pub fn height(window: &Window) -> f32 {
    (f32::from(page::height(window)) * 0.6).clamp(400.0, 640.0)
}

/// Le surtitre : le nom de la page, et ce qui est en route.
fn above(text: String) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_650)
        .text_color(p.accent)
        .child(icon(Icon::DownloadSimpleFill, px(17.0), p.accent))
        .child(text)
}

fn said(text: String) -> Div {
    div()
        .text_size(px(16.0))
        .line_height(px(24.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

/// Un bouton de la scène.
fn action(id: &'static str, label: String, glyph: Icon, main: bool) -> Button {
    Button::new(id, label)
        .icon(glyph)
        .size(ButtonSize::Large)
        .variant(if main {
            ButtonVariant::Play
        } else {
            ButtonVariant::OnMedia
        })
}

/// La phrase à côté du grand nombre, et ce qu'elle ajoute.
fn sentence(outlook: &Outlook, leader: &OfflineListEntry, entries: &[OfflineListEntry]) -> (String, Option<String>) {
    let name = words::name(leader, false);
    let tr = |key: &str| i18n::tr(key);
    match outlook.mood {
        Mood::Running => {
            let others = outlook.flying - 1;
            let line = if others == 0 {
                name
            } else {
                t!("mueDownloads:nowMore", count = others, title = name)
            };
            let unknown = matches!(outlook.head, Head::Received(_));
            (line, unknown.then(|| tr("mueDownloads:sizeUnknown")))
        }
        Mood::Preparing => (tr("mueDownloads:preparing"), Some(name)),
        Mood::Waiting => (tr("mueDownloads:waiting"), Some(name)),
        Mood::Cut => (tr("mueDownloads:cut"), Some(tr("mueDownloads:cutHint"))),
        Mood::Paused => (tr("mueDownloads:paused"), Some(tr("mueDownloads:pausedHint"))),
        Mood::NoRoom => {
            let missing = free_bytes()
                .map(|free| to_come(entries) - free)
                .filter(|missing| *missing > 0);
            let hint = match missing {
                Some(missing) => format!(
                    "{} {}",
                    t!("mueDownloads:noRoomMissing", size = words::size(missing)),
                    tr("mueDownloads:noRoomHint")
                ),
                None => tr("mueDownloads:noRoomHint"),
            };
            (tr("mueDownloads:noRoom"), Some(hint))
        }
        Mood::Failed => (
            t!("mueDownloads:failed", count = outlook.flying),
            // Un seul : sa raison, tout de suite.
            Some(match outlook.flying {
                1 => format!(
                    "{name} : {}",
                    words::reason(leader.file.error_code.as_deref()).to_lowercase()
                ),
                _ => tr("mueDownloads:failedHint"),
            }),
        ),
    }
}

/// Les gestes de la scène : un seul compte, celui que la situation appelle.
fn actions(page: &DownloadsPage, outlook: &Outlook, cx: &mut Context<DownloadsPage>) -> Vec<Button> {
    let queue = page.queue.read(cx);
    let busy = queue.busy;
    let (running, stopped) = (page.pausable(cx), page.resumable(cx));
    let pause = |main: bool, cx: &mut Context<DownloadsPage>| {
        action(
            "offline.all.pause",
            i18n::tr("downloads:pauseAll"),
            Icon::PauseFill,
            main,
        )
        .disabled(busy)
        .on_click(cx.listener(|page, _, _, cx| page.pause_all(cx)))
    };
    let resume = |label: &str, main: bool, cx: &mut Context<DownloadsPage>| {
        action("offline.all.resume", i18n::tr(label), Icon::PlayFill, main)
            .disabled(busy)
            .on_click(cx.listener(|page, _, _, cx| page.resume_all(cx)))
    };
    let mut out = Vec::new();
    match outlook.mood {
        Mood::NoRoom => {
            out.push(
                action(
                    "offline.all.room",
                    i18n::tr("mueDownloads:makeRoom"),
                    Icon::HardDrive,
                    true,
                )
                .on_click(cx.listener(|page, _, _, cx| page.make_room(cx))),
            );
            out.push(resume("downloads:resumeAll", false, cx));
        }
        Mood::Paused => out.push(resume("downloads:resumeAll", true, cx)),
        Mood::Cut => out.push(resume("downloads:retry", true, cx)),
        Mood::Failed => out.push(resume("downloads:retryAll", true, cx)),
        Mood::Running | Mood::Preparing | Mood::Waiting => {
            if running > 0 {
                out.push(pause(true, cx));
            }
            if stopped > 0 {
                out.push(resume("downloads:resumeAll", false, cx));
            }
        }
    }
    out
}

/// Sous la jauge : ce qui est reçu, ce qui est attendu ; à droite, le temps et le débit.
fn facts(outlook: &Outlook) -> Div {
    let received = match outlook.total {
        Some(total) => t!(
            "downloads:lotBytes",
            done = words::size(outlook.received),
            total = words::size(total)
        ),
        None => t!("mueDownloads:received", size = words::size(outlook.received)),
    };
    let p = theme::palette();
    div()
        .mt(px(12.0))
        .flex()
        .flex_wrap()
        .justify_between()
        .gap_x(px(20.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .child(div().font_weight(WEIGHT_650).text_color(p.text_primary).child(received))
        .children(words::pace(outlook.rate, outlook.seconds).map(|pace| div().text_color(p.text_secondary).child(pace)))
}

/// Ce qui arrive.
pub fn arriving(
    page: &DownloadsPage,
    outlook: &Outlook,
    leader: &OfflineListEntry,
    window: &Window,
    cx: &mut Context<DownloadsPage>,
) -> Div {
    let p = theme::palette();
    let room = scene::room(window);
    let (line, hint) = sentence(outlook, leader, page.queue.read(cx).entries());
    let (number, share) = match outlook.head {
        Head::Percent(percent) => (
            t!("mueDetail:transferPercent", percent = percent),
            Some(page.queue.read(cx).progress().and_then(|lot| lot.ratio).unwrap_or(0.0) as f32),
        ),
        Head::Received(bytes) => (words::size(bytes), None),
    };
    let mut eyebrow = i18n::tr("nav:downloads");
    if matches!(outlook.mood, Mood::Running | Mood::Preparing | Mood::Waiting) {
        eyebrow = format!("{eyebrow}, {}", t!("mueDownloads:onTheWay", count = outlook.flying));
    }
    if outlook.done > 0 {
        let here = t!("mueDownloads:alreadyHere", count = outlook.count, done = outlook.done);
        eyebrow = format!("{eyebrow}, {here}");
    }
    // Arrêtée, la jauge s'éteint : elle ne ment pas sur ce qui avance.
    let ink = match outlook.mood {
        Mood::Running | Mood::Preparing => p.accent,
        Mood::NoRoom | Mood::Failed => p.status_error_fg,
        Mood::Waiting | Mood::Cut | Mood::Paused => p.text_secondary,
    };
    let actions: Vec<AnyElement> = (actions(page, outlook, cx).into_iter())
        .map(IntoElement::into_any_element)
        .collect();
    div()
        .children(bench::probe("offline.hero"))
        .flex()
        .flex_col()
        .text_color(p.text_primary)
        .child(above(eyebrow))
        .child(
            div()
                .mt(px(14.0))
                .max_w(px(room))
                .flex()
                .items_end()
                .gap(px(26.0))
                .child(div().flex_none().child(title(number, TitleSize::D0)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pb(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(title(line, TitleSize::D3).max_width(px(room * 0.6)).lines(2))
                        .children(hint.map(said)),
                ),
        )
        .children(share.map(|share| div().mt(px(20.0)).max_w(px(room)).child(gauge(share, 8.0, ink))))
        .child(facts(outlook).max_w(px(room)))
        .child(div().mt(px(20.0)).flex().flex_wrap().gap(px(10.0)).children(actions))
}

/// Tout est là : ce qui vient d'arriver, prêt à être regardé.
pub fn arrived(entries: &[OfflineListEntry], window: &Window, cx: &mut Context<DownloadsPage>) -> Div {
    let p = theme::palette();
    let room = scene::room(window);
    let line = match entries {
        [one] => t!("mueDownloads:arrivedOne", title = words::name(one, false)),
        many => t!("mueDownloads:arrivedMore", count = many.len()),
    };
    // Un film : lui. Une série entière : son premier épisode.
    let first = (entries.iter()).min_by(|a, b| tentacle_client::kept_order(a, b));
    let watch = first.map(|entry| format!("/watch/{}", entry.file.item_id));
    div()
        .children(bench::probe("offline.arrived"))
        .flex()
        .flex_col()
        .items_start()
        .text_color(p.text_primary)
        .child(above(i18n::tr("nav:downloads")))
        .child(
            div()
                .mt(px(14.0))
                .child(title(i18n::tr("mueDownloads:arrived"), TitleSize::D0).max_width(px(room))),
        )
        .child(said(line).mt(px(16.0)).max_w(px(room)))
        .child(
            div()
                .mt(px(22.0))
                .flex()
                .gap(px(10.0))
                .children(watch.map(|watch| {
                    action(
                        "offline.arrived.watch",
                        i18n::tr("mueDownloads:watch"),
                        Icon::PlayFill,
                        true,
                    )
                    .on_click(move |_, _, cx| route::navigate(watch.as_str(), cx))
                }))
                .child(
                    action("offline.arrived.close", i18n::tr("common:close"), Icon::X, false).on_click(cx.listener(
                        |page, _, _, cx| {
                            page.queue.update(cx, |queue, cx| queue.seen(cx));
                        },
                    )),
                ),
        )
}
