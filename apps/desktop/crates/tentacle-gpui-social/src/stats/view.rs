//! LE DESSIN de la page : ses états, puis ses sections dans l'ordre de la maquette ; ce qu'elle ne montre
//! pas suit, dans le même esprit.
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, px};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{Button, ButtonVariant, Segmented, skeleton};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, bench, page, t, theme};

use super::look::{self, SECTION_GAP, heading, section};
use super::sections::{about, bars, empty, people, persona, records, rhythm, taste, tastes, top};
use super::words::{day, duration};
use super::{PERIODS, StatsScreen, hero, share};

impl StatsScreen {
    /// « Partager » : rien avant la première séance, ni sans le droit de partage public.
    fn share_button(&self, raw: &Value, cx: &mut Context<Self>) -> Option<AnyElement> {
        if raw["hasHistory"].as_bool() != Some(true) || self.share_access.get() != Some(&true) {
            return None;
        }
        let button = Button::new("stats-share", t!("statsShare:button"))
            .variant(ButtonVariant::Soft)
            .icon(Icon::ShareNetwork)
            .on_click(cx.listener(|screen, _, _, cx| share::open(screen.period, cx)));
        Some(button.into_any_element())
    }

    fn periods(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut segmented = Segmented::new("stats-period").selected(self.period);
        for period in PERIODS {
            segmented = segmented.option(period, t!(&format!("stats:period_{period}")));
        }
        let weak = cx.entity().downgrade();
        let segmented = segmented.on_select(move |key, _, cx| {
            if let Some(period) = PERIODS.into_iter().find(|period| *period == key) {
                let _ = weak.update(cx, |screen, cx| screen.choose(period, cx));
            }
        });
        segmented.into_any_element()
    }

    /// La frise et la journée record.
    fn year(&self, raw: &Value) -> Option<Div> {
        let chart = self.year.clone()?;
        let unit = match raw["timeline"]["unit"].as_str() {
            Some("month") => "month",
            Some("year") => "year",
            _ => "day",
        };
        let head = if self.period == "year" {
            t!("stats:friezeTitle_year")
        } else {
            t!("stats:friezeTitle")
        };
        let record = &raw["records"]["biggestDay"];
        let record = record["seconds"]
            .as_f64()
            .filter(|seconds| *seconds >= 60.0)
            .map(|seconds| {
                div()
                    .mt(px(14.0))
                    .text_size(px(15.0))
                    .text_color(theme::palette().text_secondary)
                    .child(t!(
                        "stats:friezeRecord",
                        duration = duration(seconds),
                        date = day(record["date"].as_str().unwrap_or_default(), true)
                    ))
            });
        let said = t!(&format!("stats:friezeHint_{unit}"));
        Some(
            div()
                .mt(px(SECTION_GAP))
                .child(heading(head, Some(said)))
                .child(chart)
                .children(record),
        )
    }

    fn body(&mut self, stats: &StatsPage, raw: &Value, room: Pixels, window: &Window, cx: &mut Context<Self>) -> Div {
        let stacked = look::stacked(room);
        let (three, four): (u16, u16) = if stacked { (2, 2) } else { (3, 4) };
        let mut tools = vec![self.periods(cx)];
        tools.extend(self.share_button(raw, cx));
        let pending = self.stats.is_loading();
        let mut body = div().child(hero::hero(stats, raw, self.period, pending, tools, room, window));
        let about = about::about(
            raw,
            self.about_open,
            cx.listener(|screen, _, _, cx| {
                screen.about_open = !screen.about_open;
                cx.notify();
            }),
        );
        if stats.empty {
            // La période est vide ; vos goûts, eux, ne le sont pas.
            let show_all = Button::new("stats-show-all", t!("stats:periodEmptyCta"))
                .variant(ButtonVariant::Play)
                .on_click(cx.listener(|screen, _, _, cx| screen.choose("all", cx)));
            return body
                .child(empty::period(show_all.into_any_element()))
                .child(taste::taste(stats, raw))
                .children(taste::potential(stats, raw))
                .child(about);
        }
        body = body.children(self.year(raw)).child(hero::counters(stats, window));
        let hours = rhythm::rhythm(raw);
        let side = div()
            .flex()
            .flex_col()
            .gap(px(34.0))
            .children(tastes::genres(stats, raw))
            .children(tastes::versions(raw));
        body = body.child(columns(hours, side, stacked).mt(px(SECTION_GAP)));
        if let Some(podium) = top::podium(stats, raw, &self.posters, room, cx) {
            body = body.child(section(t!("stats:topTitle"), None, podium));
        }
        if let Some(badges) = persona::persona(stats, three, room) {
            body = body.child(div().mt(px(SECTION_GAP)).child(badges));
        }
        let lists = [
            (t!("stats:moviesTitle"), &stats.movie_list, false),
            (t!("stats:seriesTitle"), &stats.top_series, true),
        ];
        let lists: Vec<Div> = lists
            .into_iter()
            .filter(|(_, rows, _)| !rows.is_empty())
            .map(|(head, rows, series)| {
                let list = top::list(rows, series, raw, &self.thumbs);
                div()
                    .min_w_0()
                    .flex_1()
                    .child(heading(head, None))
                    .child(div().mt(px(10.0)).child(list))
            })
            .collect();
        if !lists.is_empty() {
            let row = div().mt(px(SECTION_GAP)).flex().items_start().gap(px(50.0));
            body = body.child(if stacked { row.flex_col().items_stretch() } else { row }.children(lists));
        }
        let panels: Vec<AnyElement> = bars::panels(raw)
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect();
        if !panels.is_empty() {
            body = body.child(look::rows(panels, three).mt(px(SECTION_GAP)));
        }
        if let Some(faces) = people::people(raw) {
            body = body.child(section(t!("stats:peopleTitle"), None, faces));
        }
        if let Some(cards) = records::records(raw, four, room) {
            body = body.child(section(t!("stats:recordsTitle"), None, cards));
        }
        body.child(taste::taste(stats, raw))
            .children(taste::potential(stats, raw))
            .child(about)
    }
}

/// La carte des heures à gauche, le reste à droite (`.two`, 1,6 pour 1) ; étroit, l'un sous l'autre.
fn columns(left: Option<Div>, right: Div, stacked: bool) -> Div {
    let row = div().flex().gap(px(50.0));
    let share = |part: Div, grow: f32| {
        let mut part = part.min_w_0();
        part.style().flex_grow = Some(grow);
        part.style().flex_basis = Some(px(0.0).into());
        part
    };
    match left {
        None => row.child(right.w_full()),
        Some(left) if stacked => row.flex_col().child(left).child(right),
        Some(left) => row.items_start().child(share(left, 1.6)).child(share(right, 1.0)),
    }
}

/// L'attente, à la forme de la page.
fn waiting(room: Pixels) -> Div {
    div()
        .child(skeleton("stats-wait-lead", px(280.0), px(20.0), px(8.0)))
        .child(
            div()
                .mt(px(14.0))
                .child(skeleton("stats-wait-total", room * 0.62, px(150.0), px(18.0))),
        )
        .child(
            div()
                .mt(px(26.0))
                .child(skeleton("stats-wait-period", px(320.0), px(40.0), px(20.0))),
        )
        .child(
            div()
                .mt(px(84.0))
                .child(skeleton("stats-wait-year", room, px(250.0), px(12.0))),
        )
}

impl Render for StatsScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle(cx);
        self.pane.element()
    }
}

impl StatsScreen {
    /// Ce qui défile : tout, porté d'un bloc (`carry::pane`).
    pub(super) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let room = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let answer = self.stats.get().cloned();
        let content = match answer.as_deref() {
            Some((_, raw)) if raw["hasHistory"].as_bool() == Some(false) => {
                empty::never_watched(room, if look::stacked(room) { 1 } else { 3 })
            }
            Some((stats, raw)) => self.body(stats, raw, room, window, cx),
            None if matches!(self.stats.state(), Loadable::Failed(_)) => {
                let retry = Button::new("stats-retry", t!("stats:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|screen, _, _, cx| screen.reload(cx)));
                empty::failed(retry.into_any_element(), room)
            }
            None => waiting(room),
        };
        content
            .relative()
            .children(bench::probe("stats.page"))
            .pt(page::TOP)
            .pb(px(110.0))
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .into_any_element()
    }
}
