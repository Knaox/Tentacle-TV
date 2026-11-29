//! « Extensions recommandées » de la vue d'ensemble (`RecommendedPluginsSection`,
//! `RecommendedPluginCard`) : ce qu'une extension apporte, où elle en est, et le geste suivant —
//! l'installer (l'installation du catalogue, la même que la page Plugins), l'activer, la régler sur
//! sa page, puis l'ouvrir. Rien ici ne sait ce que fait une extension.
//! Pas encore (`rapport.md`) : le formulaire `setup` qu'une extension déclare (« Tester et activer »)
//! — à sa place, sa page de réglages ou « Gérer dans Plugins » —, et le bandeau de redémarrage.
use gpui::{
    App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use serde_json::Value;
use tentacle_client::{AdminCallMethod, Client, Refused};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::recommended_footer::line;
use super::recommended_model::{Recommended, Status, recommended_now, status};
use crate::kit::{self, Tone};
use crate::plugins::market_name;
use crate::remote::call;

#[derive(Clone)]
pub(super) struct Lists {
    pub(super) installed: Vec<Value>,
    /// `None` : le catalogue n'a pas répondu.
    pub(super) catalog: Option<Vec<Value>>,
}

pub struct RecommendedSection {
    pub(super) lists: Resource<Lists>,
    /// Le geste en cours (`install`, `toggle`), par extension.
    pub(super) busy: Option<String>,
    /// Les extensions que les textes recommandent (lues une fois : les deux langues ont les mêmes clés).
    recommended: Vec<Recommended>,
}

pub fn section(cx: &mut App) -> Entity<RecommendedSection> {
    cx.new(|cx| RecommendedSection {
        lists: Resource::load(cx, |section: &mut RecommendedSection| &mut section.lists, load),
        busy: None,
        recommended: recommended_now(),
    })
}

fn array(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

pub(super) async fn load(client: Client) -> Result<Lists, Refused> {
    let installed = array(call(&client, AdminCallMethod::Get, "/api/plugins", None).await?);
    let catalog = call(&client, AdminCallMethod::Get, "/api/plugins/marketplace", None)
        .await
        .ok()
        .map(array);
    Ok(Lists { installed, catalog })
}

fn tone(name: &str) -> Tone {
    match name {
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        _ => Tone::Neutral,
    }
}

impl RecommendedSection {
    fn card(&self, rec: &Recommended, lists: Option<&Lists>, cx: &mut Context<Self>) -> gpui::Div {
        let p = theme::palette();
        let state = status(
            &rec.plugin_id,
            lists.map(|lists| lists.installed.as_slice()),
            lists.and_then(|lists| lists.catalog.as_deref()),
            lists.is_some_and(|lists| lists.catalog.is_none()),
        );
        let fallback = match &state {
            Status::Missing(entry) => market_name(entry),
            _ => rec.plugin_id.clone(),
        };
        let key = format!("adminRecommended:rec_{}_name", rec.plugin_id);
        // Le nom de l'extension dans `adminRecommended`, sinon celui du catalogue, sinon son identifiant.
        let name = Some(tentacle_gpui_kit::i18n::tr(&key))
            .filter(|said| *said != key)
            .unwrap_or(fallback);
        let compact = matches!(state, Status::Ready(_));
        let say = |suffix: &str| t!(&format!("adminRecommended:rec_{}_{suffix}", rec.plugin_id));
        let head = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(44.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_MD)
                    .bg(p.surface_3)
                    .child(icon(Icon::Compass, px(22.0), p.text_primary)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(name.clone()),
                            )
                            .children(state.pill().map(|(pill, key)| {
                                kit::pill(tone(pill), t!(&format!("adminRecommended:{key}")), true)
                            })),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(say("pitch")),
                    )
                    .when(!compact, |column| {
                        column
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .flex()
                                    .flex_wrap()
                                    .gap_x(px(16.0))
                                    .gap_y(px(4.0))
                                    .children((1..=rec.benefits).map(|index| {
                                        div()
                                            .flex()
                                            .items_start()
                                            .gap(px(6.0))
                                            .text_size(px(12.0))
                                            .line_height(px(19.5))
                                            .text_color(p.text_secondary)
                                            .child(div().mt(px(3.0)).child(icon(
                                                Icon::CheckBold,
                                                px(13.0),
                                                p.text_tertiary,
                                            )))
                                            .child(say(&format!("benefit{index}")))
                                    })),
                            )
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .text_size(px(12.0))
                                    .text_color(p.text_tertiary)
                                    .child(say("needs")),
                            )
                    }),
            );
        let footer = self.footer(rec, &state, &name, cx);
        div()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .child(head)
            .children(footer.map(|footer| {
                div()
                    .mt(px(16.0))
                    .pt(px(16.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .child(footer)
            }))
    }
}

impl Render for RecommendedSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let lists = self.lists.get().cloned();
        let body = match (lists.as_ref(), self.lists.state()) {
            (None, Loadable::Failed(_)) => div().child(line(t!("adminPlugins:loadInstalledError"), p.status_error_fg)),
            _ => div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .children(self.recommended.iter().map(|rec| self.card(rec, lists.as_ref(), cx))),
        };
        kit::section(
            Some(t!("adminRecommended:title")),
            Some(t!("adminRecommended:description")),
            false,
        )
        .child(div().px(px(20.0)).pb(px(20.0)).pt(px(16.0)).child(body))
    }
}
