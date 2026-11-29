//! Le programme d'accès (`ScheduleListField.tsx`) : les plages PERMISES, une ligne par plage (le
//! jour, « 8:00 - 20:30 », la croix), « Jamais » quand le serveur a posé sa plage sentinelle, sinon
//! « à toute heure » ; dessous, le jour, l'heure de début et de fin (à la demi-heure) et « Ajouter ».
use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::parental_model;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Select};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::ParentalDialog;
use super::fields::labelled;

fn day_name(day: &str) -> String {
    t!(&format!("userRights:parental.days.{day}"))
}

/// Une heure en clé de sélecteur (en demi-heures : « 15 » = 7:30).
fn half_key(hour: f64) -> String {
    ((hour * 2.0).round() as i64).to_string()
}

fn picker(label: String, select: Select) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .mb(px(6.0))
                .text_size(px(12.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(theme::palette().text_tertiary)
                .child(label),
        )
        .child(select)
}

impl ParentalDialog {
    fn hour_select(&self, id: &'static str, value: f64, start: bool, cx: &mut Context<Self>) -> Select {
        let hours = parental_model::schedule_hours();
        let shown = if start { &hours[..hours.len() - 1] } else { &hours[1..] };
        let mut select = Select::new(id, half_key(value)).disabled(self.pending);
        for hour in shown {
            select = select.option(half_key(*hour), parental_model::format_hour(*hour));
        }
        let dialog = cx.entity().downgrade();
        select.on_select(move |key, _, cx| {
            let Ok(halves) = key.parse::<f64>() else { return };
            dialog
                .update(cx, |dialog, cx| {
                    if start {
                        dialog.schedule.start_hour = halves / 2.0;
                    } else {
                        dialog.schedule.end_hour = halves / 2.0;
                    }
                    cx.notify();
                })
                .ok();
        })
    }

    pub(super) fn schedules_field(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let list = self.draft.access_schedules.clone();
        let never = parental_model::is_never_schedule(&list);
        let line = |content: Div| {
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .rounded(theme::RADIUS_MD)
                .bg(p.fill_subtle)
                .py(px(4.0))
                .pl(px(12.0))
                .pr(px(4.0))
                .min_h(px(32.0))
                .text_size(px(14.0))
                .child(icon(Icon::Clock, px(14.0), p.text_tertiary))
                .child(content)
        };
        let posted = if never {
            div().mt(px(8.0)).child(line(
                div()
                    .text_color(p.text_primary)
                    .child(t!("userRights:parental.scheduleNever")),
            ))
        } else if list.is_empty() {
            div()
                .mt(px(8.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(t!("userRights:parental.scheduleEmpty"))
        } else {
            div()
                .mt(px(8.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(list.iter().enumerate().map(|(index, schedule)| {
                    let from = parental_model::format_hour(schedule.start_hour);
                    let to = parental_model::format_hour(schedule.end_hour);
                    line(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(p.text_primary)
                                    .child(day_name(&schedule.day_of_week)),
                            )
                            .child(div().text_color(p.text_secondary).child(t!(
                                "userRights:parental.scheduleRange",
                                from = from,
                                to = to
                            )))
                            .child(
                                div()
                                    .id(SharedString::from(format!("parental-schedule-remove-{index}")))
                                    .size(px(28.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme::RADIUS_PILL)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(p.fill_soft))
                                    .child(icon(Icon::XBold, px(14.0), p.text_tertiary))
                                    .on_click(cx.listener(move |dialog, _, _, cx| {
                                        if !dialog.pending {
                                            dialog.draft.access_schedules =
                                                parental_model::remove_schedule(&dialog.draft.access_schedules, index);
                                            cx.notify();
                                        }
                                    })),
                            ),
                    )
                }))
        };
        let valid = parental_model::schedule_is_valid(&self.schedule);
        let duplicate = !never
            && list
                .iter()
                .any(|existing| parental_model::same_schedule(existing, &self.schedule));
        let mut days = Select::new("parental-schedule-day", self.schedule.day_of_week.clone()).disabled(self.pending);
        for day in parental_model::SCHEDULE_DAYS {
            days = days.option(day, day_name(day));
        }
        let dialog = cx.entity().downgrade();
        let days = days.on_select(move |key, _, cx| {
            let key = key.to_owned();
            dialog
                .update(cx, |dialog, cx| {
                    dialog.schedule.day_of_week = key;
                    cx.notify();
                })
                .ok();
        });
        let from = self.hour_select("parental-schedule-from", self.schedule.start_hour, true, cx);
        let to = self.hour_select("parental-schedule-to", self.schedule.end_hour, false, cx);
        labelled(
            t!("userRights:fields.accessSchedules.label"),
            t!("userRights:fields.accessSchedules.hint"),
        )
        .child(posted)
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_end()
                .gap(px(8.0))
                .child(picker(t!("userRights:parental.scheduleDay"), days))
                .child(picker(t!("userRights:parental.scheduleFrom"), from))
                .child(picker(t!("userRights:parental.scheduleTo"), to)),
        )
        .children((!valid).then(|| {
            div()
                .mt(px(6.0))
                .text_size(px(12.0))
                .text_color(p.status_error_fg)
                .child(t!("userRights:parental.scheduleInvalid"))
        }))
        .child(
            div().mt(px(8.0)).flex().child(
                Button::new("parental-schedule-add", t!("userRights:parental.scheduleAdd"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .disabled(self.pending || !valid || duplicate)
                    .on_click(cx.listener(|dialog, _, _, cx| {
                        dialog.draft.access_schedules =
                            parental_model::add_schedule(&dialog.draft.access_schedules, dialog.schedule.clone());
                        cx.notify();
                    })),
            ),
        )
    }
}
