//! « Qui regarde ? » à l'ouverture (`FamilyLaunchSettingsSection.tsx`, serveur 1.31.1,
//! `family.launchPlatforms`) : un interrupteur, les plateformes où la question s'affiche PAR DÉFAUT
//! (tuiles à cocher), « Enregistrer » — rien ne part avant. L'état de départ est celui que le serveur
//! RÉPOND (`admin.familySettings` → `launch`) ; un enregistrement repart de sa réponse.
use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminFamilyLaunch, AdminIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, check};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::FamilyPage;
use crate::pan;
use crate::switch::switch;

/// Le brouillon : l'interrupteur et les plateformes cochées, dans l'ordre de l'écran.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct LaunchDraft {
    pub enabled: bool,
    pub platforms: Vec<(String, bool)>,
}

impl LaunchDraft {
    pub fn of(saved: &AdminFamilyLaunch) -> Self {
        Self {
            enabled: saved.enabled,
            platforms: saved.platforms.clone(),
        }
    }
}

fn platform_icon(platform: &str) -> Icon {
    match platform {
        "desktop" => Icon::Monitor,
        "web" => Icon::Globe,
        "mobile" => Icon::DeviceMobile,
        _ => Icon::Television,
    }
}

impl FamilyPage {
    fn launch_save(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.launch_draft.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        self.launch_saved = false;
        self.send(
            AdminIntent::FamilyLaunchSet {
                enabled: draft.enabled,
                platforms: draft.platforms,
            },
            "profilePicker:adminPolicy.saveError",
            cx,
        );
        self.launch_pending = true;
        cx.notify();
    }

    fn launch_change(&mut self, change: impl FnOnce(&mut LaunchDraft), cx: &mut Context<Self>) {
        if let Some(draft) = &mut self.launch_draft {
            change(draft);
            self.launch_saved = false;
            cx.notify();
        }
    }

    pub(super) fn launch_section(&self, saved: &AdminFamilyLaunch, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let draft = self.launch_draft.clone().unwrap_or_else(|| LaunchDraft::of(saved));
        let dirty = draft != LaunchDraft::of(saved);
        let enabled = draft.enabled;
        let toggle = pan::line(
            None,
            t!("profilePicker:launchSettings.enabled"),
            Some(t!("profilePicker:launchSettings.enabledHint").into()),
            Some(
                switch(
                    "family-launch-enabled",
                    enabled,
                    false,
                    true,
                    cx.listener(|page, _, _, cx| page.launch_change(|draft| draft.enabled = !draft.enabled, cx)),
                )
                .into_any_element(),
            ),
        );
        let mut tiles = div().mt(px(8.0)).grid().grid_cols(2).gap(px(10.0));
        for (index, (platform, on)) in draft.platforms.iter().enumerate() {
            let (on, name) = (*on, platform.clone());
            tiles = tiles.child(
                div()
                    .id(("family-launch-platform", index))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .p(px(14.0))
                    .rounded(px(15.0))
                    .border_2()
                    .when(on, |tile| tile.bg(p.accent_soft).border_color(p.accent))
                    .when(!on, |tile| {
                        tile.bg(p.fill_subtle)
                            .border_color(gpui::transparent_black())
                            .when(enabled, |tile| {
                                tile.hover(|style| style.bg(theme::palette().fill_medium))
                            })
                    })
                    .when(enabled, |tile| tile.cursor_pointer())
                    .child(check(on))
                    .child(icon(platform_icon(platform), px(18.0), p.text_secondary))
                    .child(
                        div()
                            .min_w_0()
                            .child(pan::name(t!(&format!(
                                "profilePicker:launchSettings.platform_{platform}"
                            ))))
                            .child(pan::hint(t!(&format!(
                                "profilePicker:launchSettings.platformHint_{platform}"
                            )))),
                    )
                    .on_click(cx.listener(move |page, _, _, cx| {
                        if page.launch_draft.as_ref().is_some_and(|draft| draft.enabled) {
                            let name = name.clone();
                            page.launch_change(
                                |draft| {
                                    if let Some(entry) = draft.platforms.iter_mut().find(|(known, _)| *known == name) {
                                        entry.1 = !on;
                                    }
                                },
                                cx,
                            );
                        }
                    })),
            );
        }
        let nowhere = enabled && draft.platforms.iter().all(|(_, on)| !on);
        let status = if self.failed.is_some() && self.launch_pending {
            Some((t!("profilePicker:adminPolicy.saveError"), p.status_error_fg))
        } else if self.launch_saved && !dirty {
            Some((t!("profilePicker:launchSettings.saved"), p.text_tertiary))
        } else if dirty {
            Some((t!("profilePicker:launchSettings.unsaved"), p.text_tertiary))
        } else {
            None
        };
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.0))
            .gap_y(px(8.0))
            .py(px(6.0))
            .child(
                Button::new(
                    "family-launch-save",
                    if self.busy && self.launch_pending {
                        t!("profilePicker:launchSettings.saving")
                    } else {
                        t!("profilePicker:launchSettings.save")
                    },
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Solid)
                .disabled(!dirty || self.busy)
                .on_click(cx.listener(|page, _, _, cx| page.launch_save(cx))),
            )
            .children(status.map(|(text, color)| div().text_size(px(12.0)).text_color(color).child(text)));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(toggle)
            .child(
                div()
                    .when(!enabled, |set| set.opacity(0.5))
                    .child(pan::name(t!("profilePicker:launchSettings.platformsLegend")))
                    .child(tiles),
            )
            .when(nowhere, |body| {
                body.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(p.status_warning_fg)
                        .child(t!("profilePicker:launchSettings.nowhere")),
                )
            })
            .child(footer);
        pan::pan()
            .child(pan::pan_title(
                t!("profilePicker:launchSettings.title"),
                Some(crate::kit::server_scope().into_any_element()),
            ))
            .child(pan::hint(t!("profilePicker:launchSettings.description")).max_w(px(640.0)))
            .child(body)
    }
}
