//! Les lectures et les gestes de la page Métadonnées : `GET /api/admin/metadata`,
//! `…/metadata/regions`, `GET /api/admin/trailers` ; test, pose et retrait de la
//! clé, pays, AlloCiné. Le refus du serveur (`{ error }`) devient l'avis à dire.

use serde_json::{Value, json};

use super::countries::COUNTRIES;
use super::notices::{MetadataNotice, save_notice, test_notice};
use super::{CountryOption, MetadataAction, MetadataPage, TmdbKeyState, TrailerSource, TrailersView};
use crate::admin::user_sheet::exchange;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HttpMethod, TextCollation};

fn s(v: &Value, pointer: &str) -> Option<String> {
    v.pointer(pointer).and_then(Value::as_str).map(str::to_owned)
}

fn country_name(code: &str, french: bool) -> String {
    COUNTRIES.iter().find(|(c, ..)| *c == code).map_or_else(
        || code.to_owned(),
        |(_, fr, en)| if french { (*fr).to_owned() } else { (*en).to_owned() },
    )
}

/// Les langues qu'un serveur sert le plus souvent, nommées ; une autre : son code.
fn language_name(code: &str, french: bool) -> String {
    let names: [(&str, &str, &str); 8] = [
        ("en", "anglais", "English"),
        ("fr", "français", "French"),
        ("de", "allemand", "German"),
        ("es", "espagnol", "Spanish"),
        ("it", "italien", "Italian"),
        ("pt", "portugais", "Portuguese"),
        ("nl", "néerlandais", "Dutch"),
        ("ja", "japonais", "Japanese"),
    ];
    let base = code.split(['-', '_']).next().unwrap_or(code).to_ascii_lowercase();
    names.iter().find(|(c, ..)| *c == base).map_or_else(
        || code.to_uppercase(),
        |(_, fr, en)| if french { (*fr).to_owned() } else { (*en).to_owned() },
    )
}

fn trailer_source(label: &str, status: Option<&Value>) -> TrailerSource {
    let paused = status.and_then(|s| s.get("state")).and_then(Value::as_str) == Some("paused");
    TrailerSource {
        label: label.to_owned(),
        paused,
        until: status
            .and_then(|s| s.get("until"))
            .and_then(Value::as_f64)
            .map(|u| u as i64),
        reason: status
            .and_then(|s| s.get("reason"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

async fn countries(context: &CoreContext, locale: &str, current: &str) -> (Vec<CountryOption>, bool) {
    let french = locale.to_ascii_lowercase().starts_with("fr");
    let known: Vec<(String, u32)> = match exchange(context, HttpMethod::Get, "/api/admin/metadata/regions", None).await
    {
        Ok((200..=299, body)) => body
            .get("regions")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|r| {
                        Some((
                            r.get("code")?.as_str()?.to_owned(),
                            r.get("providers")?.as_u64()? as u32,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let covered = !known.is_empty();
    let mut codes: Vec<String> = if covered {
        known.iter().map(|(c, _)| c.clone()).collect()
    } else {
        COUNTRIES.iter().map(|(c, ..)| (*c).to_owned()).collect()
    };
    if current.len() == 2 && current.chars().all(|c| c.is_ascii_uppercase()) && !codes.iter().any(|c| c == current) {
        codes.push(current.to_owned());
    }
    let options: Vec<CountryOption> = codes
        .into_iter()
        .map(|code| CountryOption {
            name: country_name(&code, french),
            english_name: country_name(&code, false),
            providers: covered.then(|| known.iter().find(|(c, _)| *c == code).map_or(0, |(_, n)| *n)),
            code,
        })
        .collect();
    let collation = TextCollation::default().locale(locale.to_owned());
    let sorted = context
        .services
        .sort_by_text(options.clone(), |o| o.name.clone(), &collation)
        .await
        .unwrap_or(options);
    (sorted, covered)
}

/// `admin.metadataPage`.
pub async fn read_metadata_page(context: &CoreContext, locale: &str) -> Result<MetadataPage, Refusal> {
    let (status, body) = exchange(context, HttpMethod::Get, "/api/admin/metadata", None).await?;
    if !(200..300).contains(&status) {
        return Err(Refusal("load_failed"));
    }
    let watch_region = s(&body, "/watchRegion")
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| "FR".to_owned());
    let tmdb = TmdbKeyState {
        configured: body
            .pointer("/tmdb/configured")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        source: s(&body, "/tmdb/source"),
        last4: s(&body, "/tmdb/last4"),
    };
    let (countries, covered) = countries(context, locale, &watch_region).await;
    let french = locale.to_ascii_lowercase().starts_with("fr");
    let trailers = if context.capabilities.server_has("trailers.catalog") {
        match exchange(context, HttpMethod::Get, "/api/admin/trailers", None).await {
            Ok((200..=299, t)) => Some(TrailersView {
                allocine: t.get("allocine").and_then(Value::as_bool).unwrap_or(false),
                allocine_available: t.get("allocineAvailable").and_then(Value::as_bool).unwrap_or(false),
                language_name: t
                    .get("language")
                    .and_then(Value::as_str)
                    .map(|l| language_name(l, french)),
                sources: vec![
                    trailer_source("YouTube", t.pointer("/sources/youtube")),
                    trailer_source("Dailymotion", t.pointer("/sources/dailymotion")),
                ],
            }),
            _ => None,
        }
    } else {
        None
    };
    let fanout = super::fanout_view(body.get("fanout"), tmdb.configured);
    Ok(MetadataPage {
        tmdb,
        watch_region,
        countries,
        covered,
        trailers,
        fanout,
    })
}

/// `admin.metadataAction` — l'avis à dire (`null` : rien, le geste a réussi sans phrase).
pub async fn metadata_action(
    context: &CoreContext,
    action: &MetadataAction,
) -> Result<Option<MetadataNotice>, Refusal> {
    let error_of = |body: &Value| body.get("error").and_then(Value::as_str).unwrap_or("").to_owned();
    Ok(match action {
        MetadataAction::TestKey { key } => {
            let body = key.as_ref().map_or_else(|| json!({}), |k| json!({ "tmdbApiKey": k }));
            let (status, answer) =
                exchange(context, HttpMethod::Post, "/api/admin/metadata/tmdb/test", Some(&body)).await?;
            let outcome = if (200..300).contains(&status) {
                answer.get("result").and_then(Value::as_str).unwrap_or("").to_owned()
            } else {
                error_of(&answer)
            };
            Some(test_notice(&outcome, key.is_none()))
        }
        MetadataAction::SaveKey { key } => {
            let body = json!({ "tmdbApiKey": key.trim() });
            let (status, answer) = exchange(context, HttpMethod::Put, "/api/admin/metadata", Some(&body)).await?;
            (!(200..300).contains(&status)).then(|| save_notice(&error_of(&answer)))
        }
        MetadataAction::SaveRegion { region } => {
            let body = json!({ "watchRegion": region });
            let (status, answer) = exchange(context, HttpMethod::Put, "/api/admin/metadata", Some(&body)).await?;
            (!(200..300).contains(&status)).then(|| save_notice(&error_of(&answer)))
        }
        MetadataAction::SetAllocine { enabled } => {
            let body = json!({ "allocine": enabled });
            let (status, answer) = exchange(context, HttpMethod::Put, "/api/admin/trailers", Some(&body)).await?;
            (!(200..300).contains(&status)).then(|| save_notice(&error_of(&answer)))
        }
    })
}
