//! Le RENDU du code de provisionnement (`ProvisioningCodeSection.tsx`) : la carte `ui-panel p-6` —
//! le titre (`text-heading-3`), la pastille « Serveur », l'ÉTAT (« Code actif » / « Code
//! désactivé ») ; la phrase ; l'avis ambre sans URL publique ; puis la tuile : le code (18 / 700,
//! espacé), « Copier », « Régénérer le code » ; le compte dédié (identifiant, mot de passe, l'aide) ;
//! la date d'expiration, « Activer » ou « Désactiver », et le dernier mot.
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::provisioning::ProvisioningPanel;

/// `cls.lbl` : 12 / 600, tertiaire, 6 dessous.
fn label(text: String) -> Div {
    let p = theme::palette();
    div()
        .mb(px(6.0))
        .text_size(px(12.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_tertiary)
        .child(text)
}

fn note(text: String) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

/// `pointer-events-none` de CEF en lecture seule : un calque par-dessus, qui arrête le pointeur — les
/// champs ne prennent ni clic ni focus (« Copier », lui, reste libre : il n'est pas dessous).
fn locked_in(read_only: bool, content: Div) -> Div {
    div()
        .relative()
        .child(content)
        .when(read_only, |block| block.child(div().absolute().inset_0().occlude()))
}

impl Render for ProvisioningPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(state) = self.state.clone() else {
            return div();
        };
        let p = theme::palette();
        // Lecture seule tant que l'URL publique du serveur n'est pas configurée.
        let read_only = state.public_url.is_empty();
        let locked = read_only || self.busy;
        // Désactivé (H-18) : le code ne sert à rien — grisé, ni copié ni régénéré, et une ligne dit
        // comment le réactiver (la date et « Activer », qui restent libres dessous).
        let dormant = !state.enabled;
        let (chip_bg, chip_ink, chip) = if state.enabled {
            (
                p.status_success_bg,
                p.status_success_fg,
                t!("admin:provisioningEnabled"),
            )
        } else {
            (p.fill_soft, p.text_tertiary, t!("admin:provisioningDisabledState"))
        };
        let head = div()
            .mb(px(4.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("admin:provisioningTitle")),
            )
            .child(crate::settings::scope_badge("server"))
            .child(
                div()
                    .px(px(10.0))
                    .py(px(2.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(chip_bg)
                    .text_size(px(12.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(chip_ink)
                    .child(chip),
            );
        let warning = read_only.then(|| {
            div()
                .mb(px(16.0))
                .flex()
                .items_start()
                .gap(px(8.0))
                .rounded(theme::RADIUS_MD)
                .bg(p.status_warning_bg)
                .px(px(12.0))
                .py(px(8.0))
                .text_size(px(12.0))
                .text_color(p.status_warning_fg)
                .child(
                    div()
                        .mt(px(2.0))
                        .child(icon(Icon::Warning, px(16.0), p.status_warning_fg)),
                )
                .child(t!("admin:provisioningNeedsPublicUrl"))
        });
        let copy_label = if self.copied {
            t!("admin:provisioningCopied")
        } else {
            t!("admin:provisioningCopy")
        };
        let code_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .h(px(40.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_MD)
                    .bg(p.surface_3)
                    .text_size(px(18.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    // `tracking-[0.3em]` : une espace fine entre les signes.
                    .child(
                        state
                            .code
                            .chars()
                            .map(String::from)
                            .collect::<Vec<_>>()
                            .join("\u{2009}"),
                    ),
            )
            // La copie reste possible en lecture seule (`pointer-events-auto`).
            .child(
                Button::new("pair.provisioning.copy", copy_label)
                    .variant(ButtonVariant::Soft)
                    .disabled(dormant)
                    .on_click(cx.listener(|panel, _, _, cx| panel.copy(cx))),
            )
            .child(
                Button::new("pair.provisioning.regenerate", t!("admin:provisioningRegenerate"))
                    .variant(ButtonVariant::Soft)
                    .disabled(locked || dormant)
                    .on_click(cx.listener(|panel, _, window, cx| panel.regenerate(window, cx))),
            );
        let account = div()
            .flex()
            .flex_wrap()
            .gap(px(12.0))
            .child(div().flex_1().min_w(px(180.0)).child(Field::new(&self.user)))
            .child(div().flex_1().min_w(px(180.0)).child(Field::new(&self.password)));
        let toggle = if state.enabled {
            Button::new("pair.provisioning.disable", t!("admin:provisioningDisable"))
                .variant(ButtonVariant::Danger)
                .disabled(locked)
                .on_click(cx.listener(|panel, _, window, cx| panel.apply(false, window, cx)))
        } else {
            Button::new("pair.provisioning.enable", t!("admin:provisioningEnable"))
                .variant(ButtonVariant::Solid)
                .disabled(locked)
                .on_click(cx.listener(|panel, _, window, cx| panel.apply(true, window, cx)))
        };
        let said = self.said.clone().map(|(text, ok)| {
            div()
                .text_size(px(12.0))
                .text_color(if ok { p.status_success_fg } else { p.status_error_fg })
                .child(text)
        });
        let expiry = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(div().min_w(px(220.0)).child(Field::new(&self.expiry)))
            .child(toggle)
            .children(said);
        let tile = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .when(read_only, |tile| tile.opacity(0.5))
            .child(
                div()
                    .child(label(t!("admin:provisioningCodeLabel")))
                    .child(
                        div()
                            .when(dormant && !read_only, |row| row.opacity(0.5))
                            .child(code_row),
                    )
                    .children(dormant.then(|| div().mt(px(8.0)).child(note(t!("admin:provisioningDisabledHint"))))),
            )
            .child(locked_in(
                read_only,
                div()
                    .mt(px(4.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(label(t!("admin:provisioningAccount")))
                    .children(
                        (!state.account.is_empty())
                            .then(|| note(t!("admin:provisioningCurrentAccount", name = state.account.clone()))),
                    )
                    .child(account)
                    .child(note(t!("admin:provisioningAccountHelp"))),
            ))
            .child(locked_in(
                read_only,
                div()
                    .mt(px(4.0))
                    .child(label(t!("admin:provisioningExpiresAt")))
                    .child(expiry),
            ));
        tentacle_gpui_kit::components::panel()
            .mb(px(32.0))
            .p(px(24.0))
            .child(head)
            .child(
                div()
                    .mb(px(16.0))
                    .max_w(px(620.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_secondary)
                    .child(t!("admin:provisioningDescription")),
            )
            .children(warning)
            .child(tile)
    }
}
