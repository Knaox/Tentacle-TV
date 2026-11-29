//! LA FEUILLE DES SAISONS à demander d'une série — `SeasonRequestDialog.tsx` et `SeasonRows.tsx`,
//! sur le modèle commun `seasonPick` (moteur) : une ligne par saison, dans l'ordre de l'extension.
//! Celles qu'on a disent « Dans la bibliothèque », celles déjà demandées leur état — d'un glyphe
//! ET d'un mot, jamais de la couleur seule ; les autres se cochent, la ligne entière pour cible.
//! « Demander N saisons » est l'action principale ; la réponse de l'extension se dit en avis, un
//! refus sur place. Échap, le voile et « Annuler » referment (la modale du kit).
//! Écart : le clavier n'entre pas de lui-même sur la première case.
use gpui::{AnyElement, App, AppContext, Context, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_client::{SeasonSheet as SheetData, TitleRequestOutcome, season_pick};
use tentacle_gpui_kit::components::{Button, ButtonVariant, IconButton, modal, toast};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, route};

use super::ask;

/// Ce que la page qui a ouvert la feuille fait quand une demande est partie.
pub type OnRequested = std::rc::Rc<dyn Fn(&mut App)>;

/// La série dont on demande les saisons.
#[derive(Clone)]
pub struct SeasonTarget {
    /// La série dans la bibliothèque, quand elle y est : ses saisons présentes ne se cochent pas.
    pub series_id: Option<String>,
    /// Sa clé TMDB (« tv:1396 »), celle que l'extension connaît.
    pub key: String,
    pub name: String,
    /// Appelé quand une demande est partie : la page qui a ouvert la feuille relit ce qu'elle montre
    /// (« N saisons à demander »).
    pub on_requested: Option<OnRequested>,
}

impl std::fmt::Debug for SeasonTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeasonTarget")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

impl SeasonTarget {
    /// La série d'une carte de la bibliothèque, si elle porte son identifiant TMDB (`seriesTitleKey`).
    pub fn of_card(card: &tentacle_client::CardModel) -> Option<Self> {
        let item = &card.item;
        let tmdb = item.provider_id("Tmdb").or_else(|| item.provider_id("tmdb"))?;
        let plain =
            (1..=10).contains(&tmdb.len()) && !tmdb.starts_with('0') && tmdb.bytes().all(|b| b.is_ascii_digit());
        (item.r#type == "Series" && plain).then(|| Self {
            series_id: Some(item.id.clone()),
            key: format!("tv:{tmdb}"),
            name: item.name.clone(),
            on_requested: None,
        })
    }
}

pub(super) struct SeasonSheet {
    target: SeasonTarget,
    /// `None` : les saisons se lisent encore.
    data: Option<SheetData>,
    checked: Vec<i64>,
    sending: bool,
    refusal: Option<String>,
}

/// Ouvre la feuille (une pour toute l'app) ; une ouverture neuve repart de zéro.
pub fn open(target: SeasonTarget, cx: &mut App) {
    modal::open(cx, 460.0, move |_, cx| cx.new(|cx| SeasonSheet::new(target, cx)).into());
}

impl SeasonSheet {
    fn new(target: SeasonTarget, cx: &mut Context<Self>) -> Self {
        let client = engine::client(cx);
        let lang = i18n::current_lang().code();
        let (key, series_id) = (target.key.clone(), target.series_id.clone());
        cx.spawn(async move |sheet, cx| {
            let data = ask::season_sheet(&client, key, lang, series_id).await;
            let _ = sheet.update(cx, |sheet, cx| {
                sheet.data = Some(data);
                cx.notify();
            });
        })
        .detach();
        Self {
            target,
            data: None,
            checked: Vec::new(),
            sending: false,
            refusal: None,
        }
    }

    pub(super) fn toggle(&mut self, number: i64, cx: &mut Context<Self>) {
        self.refusal = None;
        match self.checked.iter().position(|checked| *checked == number) {
            Some(at) => drop(self.checked.remove(at)),
            None => self.checked.push(number),
        }
        cx.notify();
    }

    fn submit(&mut self, chosen: Vec<i64>, cx: &mut Context<Self>) {
        if chosen.is_empty() || self.sending {
            return;
        }
        (self.sending, self.refusal) = (true, None);
        cx.notify();
        let client = engine::client(cx);
        let lang = i18n::current_lang().code();
        let key = self.target.key.clone();
        let requested = self.target.on_requested.clone();
        cx.spawn(async move |sheet, cx| {
            let outcome = ask::request(&client, key, lang, Some(chosen)).await;
            let refusal = match outcome {
                // Un choix que seule la page de l'extension sait faire.
                Some(TitleRequestOutcome::Open { href }) => {
                    cx.update(|cx| {
                        modal::close(cx);
                        route::navigate(href.as_str(), cx);
                    });
                    return;
                }
                Some(TitleRequestOutcome::Done { ok: true, message, .. }) => {
                    cx.update(|cx| {
                        toast::show(cx, message.unwrap_or_else(|| i18n::tr("cards:requestSent")));
                        modal::close(cx);
                        if let Some(requested) = &requested {
                            requested(cx);
                        }
                    });
                    return;
                }
                Some(TitleRequestOutcome::Done { message, .. }) => message,
                None => None,
            };
            let _ = sheet.update(cx, |sheet, cx| {
                sheet.sending = false;
                sheet.refusal = Some(refusal.unwrap_or_else(|| i18n::tr("cards:requestFailed")));
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SeasonSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let data = self.data.as_ref();
        // Sans réponse de l'extension (`answer` nul une fois lu) : l'échec, dit par le modèle.
        let failed = data.is_some_and(|data| data.answer.is_none());
        let library = data.map(|data| data.library.as_slice()).unwrap_or_default();
        let pick = season_pick(
            data.and_then(|data| data.answer.as_ref()),
            failed,
            &self.checked,
            library,
        );
        let rows: Vec<AnyElement> = pick
            .rows
            .iter()
            .flatten()
            .map(|row| match &row.status {
                Some(status) => Self::settled_row(row, status),
                None => Self::check_row(row, cx),
            })
            .collect();
        let message = pick.message.map(|message| {
            div()
                .px(px(12.0))
                .py(px(8.0))
                .text_scale(theme::TEXT_SM)
                .text_color(p.text_tertiary)
                .child(i18n::tr(message.i18n_key()))
        });
        let chosen = pick.chosen.clone();
        let submit_label = if chosen.is_empty() {
            i18n::tr("requests:seasonsSubmitIdle")
        } else {
            i18n::tr_with("requests:seasonsSubmit", &[("count", chosen.len().to_string())])
        };
        let header = div()
            .px(px(24.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(self.target.name.clone()),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_scale(theme::TEXT_SM)
                            .text_color(p.text_tertiary)
                            .child(i18n::tr("requests:seasonsSubtitle")),
                    ),
            )
            .child(IconButton::new("seasons.close", Icon::X).on_click(|_, _, cx| modal::close(cx)));
        let footer = div()
            .px(px(24.0))
            .pt(px(16.0))
            .pb(px(20.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .children(self.refusal.clone().map(|refusal| {
                div()
                    .text_scale(theme::TEXT_SM)
                    .text_color(p.status_error_fg)
                    .child(refusal)
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("seasons.cancel", i18n::tr("common:cancel"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("seasons.submit", submit_label)
                            .icon(Icon::PlusBold)
                            .variant(ButtonVariant::Solid)
                            .disabled(chosen.is_empty() || self.sending)
                            .on_click(cx.listener(move |sheet, _, _, cx| sheet.submit(chosen.clone(), cx))),
                    ),
            );
        div()
            .children(bench::probe("seasons.sheet"))
            .relative()
            .child(header)
            .child(
                div()
                    .id("seasons.rows")
                    .max_h(px(460.0))
                    .overflow_y_scroll()
                    .px(px(12.0))
                    .py(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(message)
                    .children(rows),
            )
            .child(footer)
    }
}
