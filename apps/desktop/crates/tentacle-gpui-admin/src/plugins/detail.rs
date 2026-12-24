//! La fiche d'un plugin du catalogue (`PluginDetailSheet`), en feuille à droite (480) : tout ce
//! qu'une carte résume — la description entière, les notes de la version publiée dans la langue de
//! l'administrateur (`changelog`), le dépôt, les plateformes — et le même geste que la carte.
use gpui::{
    AnyElement, AppContext, Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, WeakEntity, Window,
    div, px,
};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, IconButton};
use tentacle_gpui_kit::theme::TextScaleExt as _;
use tentacle_gpui_kit::{Icon, i18n, t, theme};

use super::changelog::{Block, Span, changelog_for, parse_changelog};
use super::sources::plain_pill;
use super::{PluginsPage, flag, text};
use crate::kit::Tone;

const WIDTH: f32 = 480.0;

pub struct PluginDetail {
    page: WeakEntity<PluginsPage>,
    entry: Value,
    /// L'extension installée de même identifiant (sa tuile), sinon l'entrée elle-même.
    twin: Value,
}

impl PluginsPage {
    pub(super) fn open_details(&mut self, entry: &Value, cx: &mut Context<Self>) {
        let page = cx.entity().downgrade();
        let twin = self.installed_twin(entry);
        let entry = entry.clone();
        let sheet = cx.new(|_| PluginDetail { page, entry, twin });
        crate::sheet::open_sized(sheet.into(), WIDTH, cx);
    }
}

/// La date de sortie en mots (« 29 septembre 2026 », « September 29, 2026 ») — la règle du moteur
/// (`text::when`, par le kit) ; `None` si ce n'est pas une date (H-10).
fn long_date(iso: &str) -> Option<String> {
    tentacle_gpui_kit::when::try_when_day(iso, tentacle_gpui_kit::when::WhenStyle::DayLong)
}

/// Les segments en UN texte qui revient à la ligne : le gras à l'encre primaire, le code sur un fond.
fn spans(spans: &[Span]) -> Div {
    let p = theme::palette();
    let mut text = String::new();
    let mut highlights = Vec::new();
    for span in spans {
        let start = text.len();
        text.push_str(&span.text);
        let style = if span.strong {
            Some(gpui::HighlightStyle {
                color: Some(p.text_primary.into()),
                font_weight: Some(FontWeight::SEMIBOLD),
                ..Default::default()
            })
        } else if span.code {
            Some(gpui::HighlightStyle {
                background_color: Some(p.fill_soft.into()),
                color: Some(p.text_primary.into()),
                ..Default::default()
            })
        } else {
            None
        };
        if let Some(style) = style.filter(|_| text.len() > start) {
            highlights.push((start..text.len(), style));
        }
    }
    div().child(gpui::StyledText::new(text).with_highlights(highlights))
}

fn notes(text: &str) -> Div {
    let p = theme::palette();
    let lang = i18n::current_lang().code();
    let blocks = parse_changelog(&changelog_for(text, lang));
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .text_size(px(14.0))
        .line_height(px(22.0))
        .text_color(p.text_secondary)
        .children(blocks.iter().map(|block| {
            match block {
                Block::Heading(title) => spans(title)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_tertiary),
                Block::Item { depth, spans: body } => div()
                    .flex()
                    .gap(px(8.0))
                    .pl(px(if *depth > 0 { 32.0 } else { 8.0 }))
                    .child(
                        div()
                            .text_color(p.text_quaternary)
                            .child(if *depth > 0 { "◦" } else { "•" }),
                    )
                    .child(spans(body).flex_1().min_w_0()),
                Block::Paragraph(body) => spans(body),
            }
        }))
}

/// Une ligne de la liste des faits : le libellé (120), puis la valeur.
fn fact(label: String, value: impl IntoElement) -> AnyElement {
    let p = theme::palette();
    div()
        .flex()
        .gap(px(16.0))
        .child(
            div()
                .w(px(120.0))
                .flex_shrink_0()
                .text_color(p.text_tertiary)
                .child(label),
        )
        .child(div().min_w_0().flex_1().text_color(p.text_primary).child(value))
        .into_any_element()
}

impl Render for PluginDetail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let entry = &self.entry;
        let name = super::market_name(entry);
        let author = text(entry, "author");
        let repo = super::catalog::repo_link(text(entry, "repo"));
        let released = long_date(text(entry, "releaseDate"));
        let changelog = text(entry, "changelog");
        let mut pills = div().flex().flex_wrap().gap(px(6.0)).child(if flag(entry, "official") {
            super::card_parts::shield_pill(Tone::Brand, t!("adminPlugins:official"))
        } else {
            plain_pill(
                Tone::Warning,
                t!(
                    "adminPlugins:thirdPartySource",
                    source = text(entry, "sourceName").to_owned()
                ),
            )
        });
        let category = text(entry, "category");
        if !category.is_empty() {
            pills = pills.child(plain_pill(Tone::Neutral, super::catalog::category_label(category)));
        }
        let installed = flag(entry, "installed");
        let mut actions = div().flex().flex_wrap().items_center().gap(px(8.0));
        if !installed && !flag(entry, "incompatible") {
            let page = self.page.clone();
            let target = entry.clone();
            actions = actions.child(
                Button::new("plugin-detail-install", t!("adminPlugins:install"))
                    .icon(Icon::DownloadSimple)
                    .variant(ButtonVariant::Accent)
                    .on_click(move |_, _, cx| {
                        crate::sheet::close(cx);
                        let _ = page.update(cx, |page, cx| page.install(&target, cx));
                    }),
            );
        }
        if let Some((href, _)) = repo.clone() {
            actions = actions.child(
                Button::new("plugin-detail-repo", t!("adminPlugins:sourceCode"))
                    .icon(Icon::ArrowSquareOut)
                    .variant(ButtonVariant::Soft)
                    .on_click(move |_, _, cx| cx.open_url(&href)),
            );
        }
        let mut version = format!("v{}", text(entry, "version"));
        let installed_version = text(entry, "installedVersion");
        if installed && !installed_version.is_empty() && installed_version != text(entry, "version") {
            version = format!(
                "{version} · {}",
                t!("adminPlugins:installedVersion", version = installed_version.to_owned())
            );
        }
        let mut facts: Vec<AnyElement> = Vec::new();
        facts.push(fact(
            t!("adminPlugins:factId"),
            div()
                .font_family(theme::FONT_MONO)
                .text_size(px(13.0))
                .child(text(entry, "pluginId").to_owned()),
        ));
        facts.push(fact(t!("adminPlugins:factVersion"), version));
        if let Some(date) = released.clone().filter(|_| changelog.is_empty()) {
            facts.push(fact(t!("adminPlugins:factReleased"), date));
        }
        facts.push(fact(
            t!("adminPlugins:factSource"),
            text(entry, "sourceName").to_owned(),
        ));
        let list = |key: &str, shape: &dyn Fn(&str) -> String, sep: &str| {
            entry
                .get(key)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(shape)
                        .collect::<Vec<_>>()
                        .join(sep)
                })
                .filter(|said| !said.is_empty())
        };
        let platform = |id: &str| {
            i18n::lookup(i18n::current_lang(), &format!("adminPlugins:platforms.{id}"))
                .map_or_else(|| id.to_owned(), str::to_owned)
        };
        if let Some(platforms) = list("platforms", &platform, " · ") {
            facts.push(fact(t!("adminPlugins:factPlatforms"), platforms));
        }
        if let Some(tags) = list("tags", &|tag| format!("#{tag}"), "  ") {
            facts.push(fact(t!("adminPlugins:factTags"), tags));
        }
        if let Some((_, label)) = repo {
            facts.push(fact(t!("adminPlugins:factRepo"), label));
        }
        let description = text(entry, "description");
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .p(px(20.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(super::card_parts::tile(&self.twin, &name, false, true))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                                    .text_color(p.text_primary)
                                    .child(name.clone()),
                            )
                            .children((!author.is_empty()).then(|| {
                                div()
                                    .mt(px(2.0))
                                    .text_size(px(14.0))
                                    .text_color(p.text_tertiary)
                                    .child(t!("adminPlugins:byAuthor", author = author.to_owned()))
                            })),
                    )
                    .child(
                        IconButton::new("plugin-detail-close", Icon::X).on_click(|_, _, cx| crate::sheet::close(cx)),
                    ),
            )
            .child(pills)
            .child(actions)
            .child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_secondary)
                    .child(if description.is_empty() {
                        t!("adminPlugins:noDescription")
                    } else {
                        description.to_owned()
                    }),
            )
            .children((!changelog.is_empty()).then(|| {
                div()
                    .p(px(16.0))
                    .rounded(px(14.0))
                    .bg(p.fill_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(t!(
                                        "adminPlugins:whatsNewIn",
                                        version = text(entry, "version").to_owned()
                                    )),
                            )
                            .children(
                                released.map(|date| div().text_size(px(12.0)).text_color(p.text_tertiary).child(date)),
                            ),
                    )
                    .child(notes(changelog))
            }))
            .child(div().flex().flex_col().gap(px(8.0)).text_size(px(14.0)).children(facts))
    }
}
