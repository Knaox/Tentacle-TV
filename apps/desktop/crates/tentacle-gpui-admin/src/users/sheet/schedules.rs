//! Le programme d'accès (`ScheduleListField.tsx`) : les plages PERMISES, une ligne par plage (le
//! jour, « 8:00 - 20:30 », la croix), « Jamais » quand le serveur a posé sa plage sentinelle, sinon
//! « à toute heure » ; dessous, le jour, l'heure de début et de fin (à la demi-heure) et
//! « Ajouter ». Pour soi : l'avis que ces plages s'appliquent aussi à l'administrateur.
use gpui::{
    Context, Div, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use serde_json::{Value, json};
use tentacle_client::{AccessScheduleDto, AdminUserSheet, parental_model};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Select};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::UserSheet;
use super::rows::{labelled, right_error};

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
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::palette().text_tertiary)
                .child(label),
        )
        .child(select)
}

fn schedules_of(rights: &Value) -> Vec<AccessScheduleDto> {
    serde_json::from_value(rights["accessSchedules"].clone()).unwrap_or_default()
}

impl UserSheet {
    fn hour_select(&self, id: &'static str, value: f64, start: bool, pending: bool, cx: &mut Context<Self>) -> Select {
        let hours = parental_model::schedule_hours();
        let shown = if start { &hours[..hours.len() - 1] } else { &hours[1..] };
        let mut select = Select::new(id, half_key(value)).disabled(pending);
        for hour in shown {
            select = select.option(half_key(*hour), parental_model::format_hour(*hour));
        }
        let sheet = cx.entity().downgrade();
        select.on_select(move |key, _, cx| {
            let Ok(halves) = key.parse::<f64>() else { return };
            sheet
                .update(cx, |sheet, cx| {
                    if start {
                        sheet.schedule.start_hour = halves / 2.0;
                    } else {
                        sheet.schedule.end_hour = halves / 2.0;
                    }
                    cx.notify();
                })
                .ok();
        })
    }

    pub(super) fn schedules_field(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let list = schedules_of(rights);
        let never = parental_model::is_never_schedule(&list);
        let pending = self.is_pending("accessSchedules");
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
            let lines: Vec<Div> = list
                .iter()
                .enumerate()
                .map(|(index, schedule)| {
                    let from = parental_model::format_hour(schedule.start_hour);
                    let to = parental_model::format_hour(schedule.end_hour);
                    let current = list.clone();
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
                                    .id(SharedString::from(format!("right-schedule-remove-{index}")))
                                    .size(px(24.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme::RADIUS_PILL)
                                    .when(!pending, |cross| {
                                        cross
                                            .cursor_pointer()
                                            .hover(|style| style.bg(theme::palette().fill_soft))
                                            .on_click(cx.listener(move |sheet, _, _, cx| {
                                                let next = parental_model::remove_schedule(&current, index);
                                                sheet.write_field("accessSchedules", json!(next), cx);
                                            }))
                                    })
                                    .child(icon(Icon::XBold, px(14.0), p.text_tertiary)),
                            ),
                    )
                })
                .collect();
            div().mt(px(8.0)).flex().flex_col().gap(px(6.0)).children(lines)
        };
        let valid = parental_model::schedule_is_valid(&self.schedule);
        let duplicate = !never
            && list
                .iter()
                .any(|existing| parental_model::same_schedule(existing, &self.schedule));
        let mut days = Select::new("right-schedule-day", self.schedule.day_of_week.clone()).disabled(pending);
        for day in parental_model::SCHEDULE_DAYS {
            days = days.option(day, day_name(day));
        }
        let sheet = cx.entity().downgrade();
        let days = days.on_select(move |key, _, cx| {
            let key = key.to_owned();
            sheet
                .update(cx, |sheet, cx| {
                    sheet.schedule.day_of_week = key;
                    cx.notify();
                })
                .ok();
        });
        let from = self.hour_select("right-schedule-from", self.schedule.start_hour, true, pending, cx);
        let to = self.hour_select("right-schedule-to", self.schedule.end_hour, false, pending, cx);
        let current = list.clone();
        labelled(
            t!("userRights:fields.accessSchedules.label"),
            t!("userRights:fields.accessSchedules.hint"),
        )
        // Pour soi : ces plages valent aussi pour l'administrateur qui les pose.
        .when(view.is_self, |field| {
            field.child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.status_warning_bg)
                    .px(px(12.0))
                    .py(px(8.0))
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .text_color(p.status_warning_fg)
                    .child(
                        div()
                            .mt(px(2.5))
                            .flex_none()
                            .child(icon(Icon::Warning, px(14.0), p.status_warning_fg)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(t!("userRights:summary.scheduleSelfNotice")),
                    ),
            )
        })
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
                Button::new("right-schedule-add", t!("userRights:parental.scheduleAdd"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .icon(Icon::PlusBold)
                    .disabled(pending || !valid || duplicate)
                    .on_click(cx.listener(move |sheet, _, _, cx| {
                        let next = parental_model::add_schedule(&current, sheet.schedule.clone());
                        sheet.write_field("accessSchedules", json!(next), cx);
                    })),
            ),
        )
        .children(right_error(self.error_for("accessSchedules")))
    }
}
