//! Accueil et découverte › Recommandations (`RecoSettingsGroup.tsx`) : tendances en tête de
//! « Pour vous », suggestions personnalisées, hors bibliothèque (extension de demande), communauté, partage de
//! l'historique — réglages du COMPTE, document `reco` du moteur (`/api/preferences/reco` avec un
//! serveur), écrits aussitôt en « lire avant d'écrire » : chaque bascule relit le document, pose
//! SA clé, et réécrit le tout. Les lignes qui n'existent pas ici (extension de demande, tendances d'un serveur
//! d'avant) sont déjà retirées par le catalogue du moteur.
use gpui::{AnyElement, Context, IntoElement};
use serde_json::Value;
use tentacle_client::{AccountPrefsAnswer, AccountPrefsIntent, AccountsAnswer, AccountsIntent, Client};
use tentacle_gpui_kit::engine::{self, Refused};

use super::controls::toggle_switch;
use super::page::SettingsPage;

const DOCUMENT: &str = "reco";

/// La ligne du catalogue → la clé du document (et sa valeur quand le compte n'a rien écrit).
pub fn reco_key(setting: &str) -> Option<(&'static str, bool)> {
    Some(match setting {
        "trendingNow" => ("trendingNow", true),
        "recoPersonalized" => ("personalized", true),
        "recoVigie" => ("includeVigie", true),
        "recoCommunity" => ("community", true),
        "recoShareHistory" => ("shareHistory", true),
        _ => return None,
    })
}

/// Les réglages des recommandations, À PLAT. Avec un serveur, la lecture les enveloppe
/// (`{ stored, vigieAvailable, settings: { … } }`) mais l'écriture les attend à plat
/// (`PUT /api/preferences/reco`) ; en direct, le document est déjà plat. Les lire et les écrire
/// au même niveau : sans cela chaque bascule lisait le défaut et chaque écriture était refusée.
pub async fn read_reco(client: Client) -> Result<Value, Refused> {
    let intent = AccountPrefsIntent::PrefRead {
        document: DOCUMENT.to_owned(),
    };
    match client.ask(AccountsIntent::Prefs(intent)).await? {
        AccountsAnswer::Prefs(AccountPrefsAnswer::PrefRead(read)) => Ok(flat(read.value.unwrap_or(Value::Null))),
        _ => Err(Refused::internal()),
    }
}

fn flat(document: Value) -> Value {
    match document.get("settings") {
        Some(settings) if settings.is_object() => settings.clone(),
        _ => document,
    }
}

/// Relit les réglages, pose `key`, les réécrit à plat ; rend ce que le moteur garde (relu).
async fn write_reco(client: Client, key: &'static str, value: Value) -> Result<Value, Refused> {
    let mut document = read_reco(client.clone()).await?;
    if !document.is_object() {
        document = Value::Object(serde_json::Map::new());
    }
    // `vigieAvailable` se LIT seulement : le serveur ne le reçoit pas.
    if let Some(fields) = document.as_object_mut() {
        fields.remove("vigieAvailable");
        fields.insert(key.to_owned(), value);
    }
    let intent = AccountPrefsIntent::PrefWrite {
        document: DOCUMENT.to_owned(),
        value: document,
    };
    match client.ask(AccountsIntent::Prefs(intent)).await? {
        AccountsAnswer::Prefs(AccountPrefsAnswer::PrefWrite(_)) => read_reco(client).await,
        _ => Err(Refused::internal()),
    }
}

impl SettingsPage {
    /// L'interrupteur d'une ligne des recommandations ; `None` tant que le document n'est pas lu.
    pub(super) fn reco_toggle(&self, setting: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (key, default) = reco_key(setting)?;
        let document = self.docs.reco.get()?;
        let on = document.get(key).and_then(Value::as_bool).unwrap_or(default);
        let flips = self.flips.get(key).copied().unwrap_or(0);
        let id: &'static str = match key {
            "trendingNow" => "settings.reco.trendingNow",
            "personalized" => "settings.reco.personalized",
            "includeVigie" => "settings.reco.includeVigie",
            "community" => "settings.reco.community",
            _ => "settings.reco.shareHistory",
        };
        Some(
            toggle_switch(
                id,
                on,
                flips,
                Box::new(cx.listener(move |page, _, _, cx| page.flip_reco(key, !on, cx))),
            )
            .into_any_element(),
        )
    }

    /// La bascule se voit tout de suite ; la réponse du moteur la confirme (ou la rend).
    fn flip_reco(&mut self, key: &'static str, on: bool, cx: &mut Context<Self>) {
        *self.flips.entry(key).or_default() += 1;
        if let Some(Value::Object(mut fields)) = self.docs.reco.get().cloned() {
            fields.insert(key.to_owned(), Value::Bool(on));
            self.docs.reco.set(Value::Object(fields));
        }
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let kept = write_reco(client.clone(), key, Value::Bool(on)).await;
            let fresh = match kept {
                Ok(value) if value.is_object() => Ok(value),
                _ => read_reco(client).await,
            };
            let _ = page.update(cx, |page, cx| {
                if let Ok(value) = fresh {
                    page.docs.reco.set(value);
                }
                super::hero_rows::home_changed(cx);
                cx.notify();
            });
        })
        .detach();
    }
}

impl SettingsPage {
    /// « Équilibre des suggestions » (`RecoSettingsGroup`) : « Aventureux » à gauche, le curseur de 0 à
    /// 100 au pas de 5, « Sûr » à droite. La valeur suit la main ; l'écriture part au repos (300 ms).
    pub(super) fn reco_balance(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use gpui::{ParentElement, Styled, div, px};
        use tentacle_gpui_kit::components::Range;
        let p = tentacle_gpui_kit::theme::palette();
        let value = self.docs.reco.get()?["explorationBalance"].as_f64().unwrap_or(70.0) as f32;
        let side = |text: String| {
            div()
                .flex_none()
                .text_size(px(13.0))
                .font_weight(tentacle_gpui_kit::theme::WEIGHT_MEDIUM)
                .text_color(p.text_tertiary)
                .child(text)
        };
        let page = cx.entity().downgrade();
        let range = Range::new("settings.reco.balance", value, 0.0..=100.0)
            .step(5.0)
            .on_change(move |value, _, cx| {
                page.update(cx, |page, cx| page.move_balance(value, cx)).ok();
            });
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(side(tentacle_gpui_kit::t!("preferences:persoBalanceAdventurous")))
                .child(div().flex_1().child(range))
                .child(side(tentacle_gpui_kit::t!("preferences:persoBalanceSafe")))
                .into_any_element(),
        )
    }

    fn move_balance(&mut self, value: f32, cx: &mut Context<Self>) {
        let value = value.round() as i64;
        if let Some(Value::Object(mut fields)) = self.docs.reco.get().cloned() {
            fields.insert("explorationBalance".to_owned(), Value::from(value));
            self.docs.reco.set(Value::Object(fields));
        }
        let serial = {
            let counter = self.flips.entry("recoBalance").or_default();
            *counter += 1;
            *counter
        };
        cx.notify();
        cx.spawn(async move |page, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(300))
                .await;
            let Ok(Some(client)) = page.update(cx, |page, cx| {
                (page.flips.get("recoBalance").copied() == Some(serial)).then(|| engine::client(cx))
            }) else {
                return;
            };
            let _ = write_reco(client, "explorationBalance", Value::from(value)).await;
            let _ = page.update(cx, |_, cx| super::hero_rows::home_changed(cx));
        })
        .detach();
    }

    /// « Réinitialiser mon profil de goût » : un bouton à droite, confirmé.
    pub(super) fn reco_reset(&self) -> AnyElement {
        use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ConfirmSpec, confirm_dialog, modal};
        use tentacle_gpui_kit::t;
        Button::new("settings.reco.reset", t!("preferences:persoResetProfileConfirm"))
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .on_click(|_, _, cx| {
                let spec = ConfirmSpec {
                    title: t!("preferences:persoResetProfile").into(),
                    message: t!("preferences:persoResetProfileBody").into(),
                    confirm: t!("preferences:persoResetProfileConfirm").into(),
                    cancel: t!("common:cancel").into(),
                    danger: true,
                };
                confirm_dialog(cx, spec, |dialog, _, cx| {
                    dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
                    let client = engine::client(cx);
                    cx.spawn(async move |cx| {
                        let intent = AccountsIntent::Action(tentacle_client::AccountActionIntent::ResetTasteProfile);
                        let _ = client.ask(intent).await;
                        cx.update(|cx| {
                            super::hero_rows::home_changed(cx);
                            modal::close(cx)
                        });
                    })
                    .detach();
                });
            })
            .into_any_element()
    }
}
