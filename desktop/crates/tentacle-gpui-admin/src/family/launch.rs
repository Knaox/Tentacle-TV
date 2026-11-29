//! « Qui regarde ? » à l'ouverture (`FamilyLaunchSettingsSection.tsx`, serveur 1.31.1,
//! `family.launchPlatforms`) : un interrupteur, les plateformes où la question s'affiche PAR DÉFAUT
//! (tuiles à cocher), « Enregistrer » — rien ne part avant. L'état de départ est celui que le serveur
//! RÉPOND (`admin.familySettings` → `launch`) ; un enregistrement repart de sa réponse.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminFamilyLaunch, AdminIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, check};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::FamilyPage;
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
        // `SettingItem` : l'interrupteur centré sur le texte (`items-center gap-x-5`).
        let toggle = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(20.0))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("profilePicker:launchSettings.enabled")),
                    )
                    .child(
                        // `mt-0.5 max-w-[62ch] text-[13px] leading-relaxed`.
                        div()
                            .mt(px(2.0))
                            .max_w(px(516.5))
                            .text_size(px(13.0))
                            .line_height(px(21.125))
                            .text_color(p.text_tertiary)
                            .child(t!("profilePicker:launchSettings.enabledHint")),
                    ),
            )
            .child(switch(
                "family-launch-enabled",
                enabled,
                false,
                true,
                cx.listener(|page, _, _, cx| page.launch_change(|draft| draft.enabled = !draft.enabled, cx)),
            ));
        let mut tiles = div().mt(px(12.0)).grid().grid_cols(2).gap(px(12.0));
        for (index, (platform, on)) in draft.platforms.iter().enumerate() {
            let (on, name) = (*on, platform.clone());
            tiles = tiles.child(
                div()
                    .id(("family-launch-platform", index))
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .p(px(16.0))
                    .rounded(theme::RADIUS_XL)
                    .border(px(1.5))
                    .when(on, |tile| tile.bg(p.accent_soft).border_color(p.accent))
                    .when(!on, |tile| {
                        tile.bg(p.surface_2)
                            .border_color(gpui::transparent_black())
                            .when(enabled, |tile| tile.hover(|style| style.bg(theme::palette().surface_3)))
                    })
                    .when(enabled, |tile| tile.cursor_pointer())
                    .child(check(on))
                    .child(icon(platform_icon(platform), px(18.0), p.text_secondary))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(t!(&format!("profilePicker:launchSettings.platform_{platform}"))),
                            )
                            .child(
                                div()
                                    .mt(px(2.0))
                                    .text_size(px(12.0))
                                    .line_height(px(19.5))
                                    .text_color(p.text_tertiary)
                                    .child(t!(&format!("profilePicker:launchSettings.platformHint_{platform}"))),
                            ),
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
            .border_t_1()
            .border_color(p.border_subtle)
            .pt(px(20.0))
            .child(
                Button::new(
                    "family-launch-save",
                    if self.busy && self.launch_pending {
                        t!("profilePicker:launchSettings.saving")
                    } else {
                        t!("profilePicker:launchSettings.save")
                    },
                )
                .variant(ButtonVariant::Solid)
                .disabled(!dirty || self.busy)
                .on_click(cx.listener(|page, _, _, cx| page.launch_save(cx))),
            )
            .children(status.map(|(text, color)| div().text_size(px(12.0)).text_color(color).child(text)));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(toggle)
            .child(
                div()
                    .when(!enabled, |set| set.opacity(0.5))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("profilePicker:launchSettings.platformsLegend")),
                    )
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
        crate::form::scoped_section(
            t!("profilePicker:launchSettings.title"),
            Some(t!("profilePicker:launchSettings.description")),
            Vec::new(),
            body,
        )
    }
}
