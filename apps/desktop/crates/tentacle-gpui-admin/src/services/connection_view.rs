//! La SECTION « Connexion à Jellyfin » telle que `JellyfinSection.tsx` la dessine : la portée et
//! l'état à côté du titre (`SectionBadges` : l'état, puis « Non enregistré » dès qu'on modifie),
//! la ligne d'identité et l'avis de Jellyfin sur la clé (`JellyfinFacts`), les deux champs avec
//! leur aide (`grid gap-4 md:grid-cols-2`), puis le pied (`SectionFooter`) : Annuler (modifié
//! seulement), Tester, Enregistrer (modifié et prêt seulement).
use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{AdminJellyfinConnection, AdminServicesPage};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Field, skeleton};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::ServicesPage;
use crate::kit::{self, Tone};

fn tone_of(name: &str) -> Tone {
    match name {
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        _ => Tone::Neutral,
    }
}

/// L'aide d'un champ (`mt-1.5 text-xs leading-relaxed text-content-quaternary`).
fn hint(said: String) -> Div {
    div()
        .mt(px(6.0))
        .text_size(px(13.0))
        .line_height(px(19.0))
        .text_color(theme::palette().text_tertiary)
        .child(said)
}

impl ServicesPage {
    /// Modifié : l'adresse n'est plus celle du serveur, ou une clé est tapée.
    pub(super) fn dirty(&self, saved: &AdminJellyfinConnection, cx: &Context<Self>) -> bool {
        let url = self.url.read(cx).value().trim().trim_end_matches('/').to_owned();
        url != saved.url.trim_end_matches('/') || !self.key.read(cx).value().trim().is_empty()
    }

    pub(super) fn connection_section(&self, state: &Loadable<AdminServicesPage>, cx: &mut Context<Self>) -> Div {
        let title = t!("adminServices:jellyfinConnectionTitle");
        let description = Some(t!("adminServices:jellyfinDescription"));
        let Loadable::Ready(AdminServicesPage {
            jellyfin: Some(jellyfin),
            ..
        }) = state
        else {
            let body = if matches!(state, Loadable::Loading) {
                div()
                    .flex()
                    .gap(px(16.0))
                    .child(skeleton("svc-wait-1", px(400.0), px(64.0), theme::RADIUS_MD))
                    .child(skeleton("svc-wait-2", px(400.0), px(64.0), theme::RADIUS_MD))
            } else {
                div().child(kit::notice(Tone::Error, None, t!("adminServices:loadError")))
            };
            return kit::scoped_section(title, description, Vec::new(), body);
        };
        let dirty = self.dirty(jellyfin, cx);
        let mut badges: Vec<AnyElement> = vec![
            kit::pill(
                tone_of(&jellyfin.summary.tone),
                t!(&format!("adminServices:{}", jellyfin.summary.label)),
                true,
            )
            .into_any_element(),
        ];
        if dirty {
            badges.push(kit::pill(Tone::Brand, t!("adminServices:unsaved"), true).into_any_element());
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .children(facts(jellyfin))
            .child(self.fields())
            .child(self.footer(jellyfin, dirty, cx));
        kit::scoped_section(title, description, badges, body)
    }

    fn fields(&self) -> Div {
        div()
            .flex()
            .items_start()
            .gap(px(16.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Field::new(&self.url).label(t!("adminServices:jellyfinUrlLabel")))
                    .child(hint(t!("adminServices:jellyfinUrlHint"))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Field::new(&self.key).label(t!("adminServices:jellyfinKeyLabel")))
                    .child(hint(t!("adminServices:jellyfinKeyHint"))),
            )
    }

    fn footer(&self, saved: &AdminJellyfinConnection, dirty: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let busy = self.busy.is_some();
        let typed = !self.url.read(cx).value().trim().is_empty();
        let key_ready = !self.key.read(cx).value().trim().is_empty() || saved.api_key_configured == Some(true);
        let ready = typed && key_ready;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .mr_auto()
                    .min_w_0()
                    .when_some(self.said.clone(), |status, (said, refused)| {
                        let ink = if refused {
                            p.status_error_fg
                        } else {
                            p.status_success_fg
                        };
                        status.child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(6.0))
                                .text_size(px(13.0))
                                .line_height(px(19.0))
                                .text_color(ink)
                                .child(div().mt(px(1.0)).child(icon(
                                    if refused {
                                        Icon::WarningCircleBold
                                    } else {
                                        Icon::CheckCircleBold
                                    },
                                    px(14.0),
                                    ink,
                                )))
                                .child(div().min_w_0().child(said)),
                        )
                    }),
            )
            .when(dirty, |footer| {
                let url = saved.url.clone();
                footer.child(
                    Button::new("jellyfin-cancel", t!("adminServices:cancel"))
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Soft)
                        .disabled(busy)
                        .on_click(cx.listener(move |page, _, window, cx| {
                            let url = url.clone();
                            page.url.update(cx, |state, cx| state.set_value(url, window, cx));
                            page.key.update(cx, |state, cx| state.set_value("", window, cx));
                            page.said = None;
                            cx.notify();
                        })),
                )
            })
            .child(
                Button::new(
                    "jellyfin-test",
                    t!(if self.busy == Some("test") {
                        "adminServices:testing"
                    } else {
                        "adminServices:test"
                    }),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Soft)
                .disabled(!ready || busy)
                .on_click(cx.listener(|page, _, _, cx| page.test_jellyfin(cx))),
            )
            .child(
                Button::new(
                    "jellyfin-save",
                    t!(if self.busy == Some("save") {
                        "adminServices:saving"
                    } else {
                        "adminServices:save"
                    }),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Solid)
                .disabled(!(dirty && ready) || busy)
                .on_click(cx.listener(|page, _, window, cx| page.save_jellyfin(window, cx))),
            )
    }
}

/// `JellyfinFacts` : « nom · Jellyfin version » (12 / 500, secondaire), puis l'avis sur la clé
/// (clé, 14, à la couleur du ton) — `gap-x-5`.
fn facts(jellyfin: &AdminJellyfinConnection) -> Option<Div> {
    let p = theme::palette();
    let version = jellyfin.version.clone();
    let health = jellyfin.key_health.clone();
    if version.is_none() && health.is_none() {
        return None;
    }
    let line = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(20.0))
        .gap_y(px(6.0))
        .text_size(px(12.0));
    let line = line.when_some(version, |line, version| {
        let said = match &jellyfin.server_name {
            Some(name) => t!("adminServices:jellyfinServer", name = name.clone(), version = version),
            None => t!("adminServices:jellyfinVersionOnly", version = version),
        };
        line.child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .child(said),
        )
    });
    Some(line.when_some(health, |line, (tone, key)| {
        let ink = match tone.as_str() {
            "success" => p.status_success_fg,
            "warning" => p.status_warning_fg,
            "error" => p.status_error_fg,
            _ => p.text_tertiary,
        };
        line.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_color(ink)
                .child(icon(Icon::Key, px(14.0), ink))
                .child(t!(&format!("adminServices:{key}"))),
        )
    }))
}
