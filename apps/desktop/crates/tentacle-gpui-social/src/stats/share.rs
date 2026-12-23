//! « PARTAGER MES STATISTIQUES » — `ShareStatsModal.tsx`, `StatsShareLinkPanel.tsx`,
//! `SharePeriodPicker.tsx`, `StatsPrivacySummary.tsx` : la PÉRIODE montrée (changer celle d'un
//! lien actif le met à jour tout de suite, et le dit), ce qui devient public face à ce qui reste
//! privé, puis le lien (Copier, voir la page publique) ou « Créer le lien », et la révocation,
//! confirmée. Chaque résultat se dit DANS le panneau. Le bureau n'a pas de feuille de partage du
//! système (`canShareNatively` faux sous le bureau) : « Copier » fait le travail.
use gpui::{App, AppContext, Context, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Segmented, TitleSize, modal, skeleton, title};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{i18n, t};

use super::PERIODS;
use super::share_parts::{notice_line, privacy};

pub struct ShareStats {
    pub(super) mine: Resource<Value>,
    pub(super) draft: &'static str,
    pub(super) saving: Option<&'static str>,
    pub(super) period_notice: Option<(bool, String)>,
    pub(super) link_notice: Option<(bool, String)>,
    pub(super) confirming: bool,
    pub(super) revoking: bool,
    pub(super) copied: bool,
}

pub fn open(period: &'static str, cx: &mut App) {
    modal::open(cx, 560.0, move |_, cx| cx.new(|cx| ShareStats::new(period, cx)).into());
}

async fn mine(client: Client) -> Result<Value, Refused> {
    match client.ask(CommunityIntent::StatsShareMine).await? {
        CommunityAnswer::StatsShareMine(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

fn label(period: &str) -> String {
    i18n::tr(&format!("statsShare:period_{period}"))
}

impl ShareStats {
    fn new(period: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            mine: Resource::load(cx, |share| &mut share.mine, mine),
            draft: period,
            saving: None,
            period_notice: None,
            link_notice: None,
            confirming: false,
            revoking: false,
            copied: false,
        }
    }

    /// Le lien actif : son jeton et sa période.
    fn link(&self) -> Option<(String, &'static str)> {
        let value = self.mine.get()?;
        let token = value.get("token").and_then(Value::as_str)?.to_owned();
        let period = value.get("period").and_then(Value::as_str).unwrap_or(self.draft);
        Some((
            token,
            PERIODS.into_iter().find(|known| *known == period).unwrap_or(self.draft),
        ))
    }

    /// Crée le lien, ou change la période du lien actif.
    fn save(&mut self, period: &'static str, cx: &mut Context<Self>) {
        let existing = self.link().is_some();
        self.saving = Some(period);
        self.period_notice = None;
        self.link_notice = None;
        cx.notify();
        let client = engine::client(cx);
        let time_zone = super::device_time_zone();
        cx.spawn(async move |share, cx| {
            let answer = client
                .ask(CommunityIntent::StatsShareSave {
                    period: period.to_owned(),
                    time_zone,
                })
                .await;
            let _ = share.update(cx, |share, cx| {
                share.saving = None;
                match answer {
                    Ok(CommunityAnswer::StatsShareSave(value)) => {
                        share.mine.set(value);
                        if existing {
                            let text = i18n::tr_with("statsShare:periodSaved", &[("period", label(period))]);
                            share.period_notice = Some((true, text));
                        }
                    }
                    _ if existing => share.period_notice = Some((false, t!("statsShare:periodError"))),
                    _ => share.link_notice = Some((false, t!("statsShare:error"))),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn choose(&mut self, period: &'static str, cx: &mut Context<Self>) {
        match self.link() {
            None => {
                self.draft = period;
                cx.notify();
            }
            Some((_, current)) if current == period => {}
            Some(_) => self.save(period, cx),
        }
    }

    pub(super) fn revoke(&mut self, cx: &mut Context<Self>) {
        self.revoking = true;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |share, cx| {
            let answer = client.ask(CommunityIntent::StatsShareRevoke).await;
            let _ = share.update(cx, |share, cx| {
                share.revoking = false;
                share.confirming = false;
                if answer.is_ok() {
                    share.mine.set(Value::Null);
                    share.period_notice = None;
                    share.link_notice = Some((true, t!("statsShare:revoked")));
                } else {
                    share.link_notice = Some((false, t!("statsShare:revokeError")));
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for ShareStats {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let link = self.link();
        let shown = self
            .saving
            .filter(|_| link.is_some())
            .or(link.as_ref().map(|(_, period)| *period))
            .unwrap_or(self.draft);
        let mut picker = Segmented::new("stats-share-period").selected(shown).full_width();
        for period in PERIODS {
            picker = picker.option(period, label(period));
        }
        let weak = cx.entity().downgrade();
        let picker = picker.on_select(move |key, _, cx| {
            if let Some(period) = PERIODS.into_iter().find(|period| *period == key) {
                let _ = weak.update(cx, |share, cx| share.choose(period, cx));
            }
        });
        let outdated = self
            .mine
            .refusal()
            .is_some_and(|refusal| refusal.code == "server_not_found");
        let area = if self.mine.is_loading() && self.mine.get().is_none() {
            skeleton("stats-share-wait", px(496.0), px(48.0), theme::RADIUS_LG).into_any_element()
        } else if outdated {
            div()
                .px(px(14.0))
                .py(px(12.0))
                .rounded(theme::RADIUS_LG)
                .bg(p.fill_faint)
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(t!("statsShare:outdated"))
                .into_any_element()
        } else if let Some((token, _)) = &link {
            super::share_link::panel(self, token, cx).into_any_element()
        } else {
            Button::new(
                "stats-share-create",
                if self.saving.is_some() {
                    t!("statsShare:creating")
                } else {
                    t!("statsShare:create")
                },
            )
            .variant(ButtonVariant::Play)
            .full_width()
            .disabled(self.saving.is_some())
            .on_click(cx.listener(|share, _, _, cx| share.save(share.draft, cx)))
            .into_any_element()
        };
        // Une fenêtre basse : la feuille y tient, son contenu défile.
        div()
            .id("stats-share-sheet")
            .max_h(window.viewport_size().height * 0.92)
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .px(px(26.0))
                    .pt(px(26.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                title(t!("statsShare:title"), TitleSize::D2)
                                    .max_width(px(400.0))
                                    .lines(2),
                            )
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .text_size(px(15.0))
                                    .line_height(px(22.0))
                                    .text_color(p.text_secondary)
                                    .child(t!("statsShare:lead")),
                            ),
                    )
                    .child(
                        Button::new("stats-share-close", t!("common:close"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .on_click(|_, _, cx: &mut App| modal::close(cx)),
                    ),
            )
            .child(
                div()
                    .px(px(26.0))
                    .pt(px(20.0))
                    .pb(px(26.0))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(
                        div()
                            .child(
                                div()
                                    .mb(px(8.0))
                                    .flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(WEIGHT_SEMIBOLD)
                                            .text_color(p.text_primary)
                                            .child(t!("statsShare:periodLabel")),
                                    )
                                    .children(link.as_ref().map(|(_, period)| {
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(WEIGHT_MEDIUM)
                                            .text_color(p.text_tertiary)
                                            .child(i18n::tr_with("statsShare:linkActive", &[("period", label(period))]))
                                    })),
                            )
                            .child(picker)
                            .child(div().mt(px(8.0)).min_h(px(20.0)).children(
                                if self.saving.is_some() && link.is_some() {
                                    Some(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(p.text_tertiary)
                                            .child(t!("statsShare:periodSaving")),
                                    )
                                } else {
                                    notice_line(&self.period_notice)
                                },
                            )),
                    )
                    .child(privacy())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .children(notice_line(&self.link_notice))
                            .child(area),
                    ),
            )
    }
}
