//! « Proposer la suite même sans générique détecté » (`BeforeEndRules.tsx`,
//! `BeforeEndTargetFields.tsx`), sous « Avancé » de « D'un épisode à l'autre » : là où Jellyfin
//! n'a signalé AUCUN générique, le repère qui dit quand proposer la suite — un seuil par défaut
//! (98 % du média) et des règles CIBLÉES, chacune sur ses bibliothèques, en proportion ou en
//! secondes (une série d'une heure et un animé de vingt-trois minutes ne se ressemblent pas).
//! Éteint, la fin d'un épisode sans générique reste nue. Le moteur applique la règle
//! (`resolve_before_end`) ; cet écran n'écrit que le document (`next.beforeEnd*`).
use std::rc::Rc;

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_client::BEFORE_END_MAX_RULES;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{t, theme};

use super::before_end_fields::{WriteTarget, replace_rule, target_fields};
use super::controls::toggle_switch;
use super::page::SettingsPage;
use super::setting_parts::{leak_probe, sub_setting};

/// Une écriture du document `next.<champ>`.
type WriteNext = Rc<dyn Fn(Value, &mut App)>;

impl SettingsPage {
    /// Une écriture du document `next.<path>`.
    fn before_end_writer(&self, path: &'static str, cx: &mut Context<Self>) -> WriteNext {
        let page = cx.entity().downgrade();
        Rc::new(move |value, cx| {
            page.update(cx, |page, cx| page.patch_playback(&["next", path], value, cx))
                .ok();
        })
    }

    /// Une règle (`RuleCard`) : ses bibliothèques, son seuil, « Retirer ».
    fn before_end_rule(
        &self,
        index: usize,
        rules: &[Value],
        libraries: &[(String, String)],
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = theme::palette();
        let write = self.before_end_writer("beforeEndRules", cx);
        let rule = rules[index].clone();
        let chosen: Vec<String> = rule["libraryIds"]
            .as_array()
            .map(|ids| ids.iter().filter_map(|id| id.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let remove = {
            let (write, rules) = (write.clone(), rules.to_vec());
            Button::new(
                SharedString::from(format!("settings.beforeEnd.rule{index}.remove")),
                t!("preferences:beforeEndRemoveRule"),
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                let kept: Vec<Value> = rules
                    .iter()
                    .enumerate()
                    .filter(|(at, _)| *at != index)
                    .map(|(_, rule)| rule.clone())
                    .collect();
                write(Value::Array(kept), cx);
            })
        };
        let chips = libraries.iter().map(|(id, name)| {
            let on = chosen.contains(id);
            let (write, rules, rule, chosen, id) =
                (write.clone(), rules.to_vec(), rule.clone(), chosen.clone(), id.clone());
            div()
                .id(SharedString::from(format!("settings.beforeEnd.rule{index}.{id}")))
                .h(px(32.0))
                .px(px(14.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .cursor_pointer()
                .map(|chip| {
                    if on {
                        chip.bg(p.accent_soft)
                            .text_color(p.accent)
                            .border_1()
                            .border_color(p.accent)
                    } else {
                        chip.bg(p.fill_soft)
                            .text_color(p.text_secondary)
                            .hover(move |style| style.bg(p.fill_medium).text_color(p.text_primary))
                    }
                })
                .child(name.clone())
                .on_click(move |_, _, cx| {
                    let next: Vec<String> = if chosen.contains(&id) {
                        chosen.iter().filter(|other| **other != id).cloned().collect()
                    } else {
                        chosen.iter().cloned().chain([id.clone()]).collect()
                    };
                    // Une règle sans cible ne s'applique à rien : on ne laisse pas vider.
                    if next.is_empty() {
                        return;
                    }
                    let mut changed = rule.clone();
                    changed["libraryIds"] = json!(next);
                    write(replace_rule(&rules, index, changed), cx);
                })
        });
        let target_write: WriteTarget = {
            let (write, rules, rule) = (write.clone(), rules.to_vec(), rule.clone());
            Rc::new(move |mode, value, cx| {
                let mut changed = rule.clone();
                changed["mode"] = json!(mode);
                changed["value"] = json!(value);
                write(replace_rule(&rules, index, changed), cx);
            })
        };
        div()
            .rounded(theme::RADIUS_MD)
            .bg(p.surface_3)
            .p(px(16.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("preferences:beforeEndRuleTitle", index = index + 1)),
                    )
                    .child(remove),
            )
            .child(div().mt(px(12.0)).flex().flex_wrap().gap(px(8.0)).children(chips))
            .child(
                div()
                    .mt(px(12.0))
                    .child(target_fields(&format!("rule{index}"), &rule, target_write)),
            )
    }

    /// Le réglage entier ; `next` : le document `next` du compte.
    pub(super) fn before_end(&self, next: &Value, cx: &mut Context<Self>) -> AnyElement {
        let enabled = next["beforeEndEnabled"].as_bool().unwrap_or(true);
        let enabled_write = self.before_end_writer("beforeEndEnabled", cx);
        let toggle = toggle_switch(leak_probe("beforeEnd", "enabled"), enabled, 0, move |on, _, cx| {
            enabled_write(Value::Bool(*on), cx)
        });
        let head = sub_setting(
            t!("preferences:beforeEndEnabledTitle"),
            Some(t!("preferences:beforeEndEnabledHint")),
            Some(toggle.into_any_element()),
        );
        if !enabled {
            return head.into_any_element();
        }
        let p = theme::palette();
        let libraries = self.docs.libraries.get().cloned().unwrap_or_default();
        let rules: Vec<Value> = next["beforeEndRules"].as_array().cloned().unwrap_or_default();
        let default_write = self.before_end_writer("beforeEndDefault", cx);
        let default_fields = target_fields(
            "default",
            &next["beforeEndDefault"],
            Rc::new(move |mode, value, cx| default_write(json!({ "mode": mode, "value": value }), cx)),
        );
        let add = (!libraries.is_empty() && rules.len() < BEFORE_END_MAX_RULES).then(|| {
            let write = self.before_end_writer("beforeEndRules", cx);
            let (rules, first) = (rules.clone(), libraries[0].0.clone());
            Button::new("settings.beforeEnd.add", t!("preferences:beforeEndAddRule"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| {
                    let mut all = rules.clone();
                    all.push(json!({ "libraryIds": [first], "mode": "seconds", "value": 30 }));
                    write(Value::Array(all), cx);
                })
        });
        let cards: Vec<gpui::Div> = (0..rules.len())
            .map(|index| self.before_end_rule(index, &rules, &libraries, cx))
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(head)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .rounded(theme::RADIUS_XL)
                    .bg(p.surface_2)
                    .p(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(sub_setting(
                                t!("preferences:beforeEndDefaultTitle"),
                                Some(t!("preferences:beforeEndDefaultHint")),
                                None,
                            ))
                            .child(default_fields),
                    )
                    .children(cards)
                    .children(add.map(|add| div().flex().child(add))),
            )
            .into_any_element()
    }
}
