//! Les GESTES d'une vue — pendant exact de `viewActions.ts`. Un geste qui ne
//! se lit pas n'existe pas ; `call` est la seule requête, vers une route de
//! l'extension ; une confirmation illisible retire le geste.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::field::{CONFIRM_KINDS, read_fields_all};
use super::media::ReadContext;
use super::model::{
    ViewAction, ViewAfter, ViewConfirm, ViewDo, ViewMethod, ViewOpenTarget, ViewPresentation, ViewTitleAct, ViewValue,
};
use super::path::{read_external_url, read_path_template, read_view_path, template_keys};
use super::read::{
    get, is_key, read_action_tone, read_enum, read_icon, read_id, read_line, read_paragraphs, read_string_map,
    read_title_key, record, short_string,
};
use crate::extensions::text::utf16_len;

fn read_method(value: Option<&Value>) -> Option<ViewMethod> {
    Some(match read_enum(value, &["GET", "POST", "PUT", "PATCH", "DELETE"])? {
        "GET" => ViewMethod::Get,
        "POST" => ViewMethod::Post,
        "PUT" => ViewMethod::Put,
        "PATCH" => ViewMethod::Patch,
        _ => ViewMethod::Delete,
    })
}

pub fn read_after(value: Option<&Value>) -> Option<ViewAfter> {
    Some(match read_enum(value, &["refresh", "close", "back", "none"])? {
        "refresh" => ViewAfter::Refresh,
        "close" => ViewAfter::Close,
        "back" => ViewAfter::Back,
        _ => ViewAfter::None,
    })
}

pub fn read_presentation(value: Option<&Value>) -> ViewPresentation {
    match read_enum(value, &["page", "sheet"]) {
        Some("sheet") => ViewPresentation::Sheet,
        _ => ViewPresentation::Page,
    }
}

fn read_title_act(value: Option<&Value>) -> Option<ViewTitleAct> {
    Some(
        match read_enum(value, &["open", "play", "trailer", "rate", "watchlist", "like"])? {
            "open" => ViewTitleAct::Open,
            "play" => ViewTitleAct::Play,
            "trailer" => ViewTitleAct::Trailer,
            "rate" => ViewTitleAct::Rate,
            "watchlist" => ViewTitleAct::Watchlist,
            _ => ViewTitleAct::Like,
        },
    )
}

/// Une valeur de corps : scalaire, liste de textes (200 unités chacun), liste de nombres ; 50 au plus.
pub fn read_value(raw: &Value) -> Option<ViewValue> {
    match raw {
        Value::Null => Some(ViewValue::Null),
        Value::Bool(flag) => Some(ViewValue::Bool(*flag)),
        Value::Number(number) => Some(ViewValue::Number(number.clone())),
        Value::String(text) => (utf16_len(text) <= 2000).then(|| ViewValue::Text(text.clone())),
        Value::Array(items) if items.len() <= 50 => {
            if items.iter().all(|item| short_string(Some(item), 200).is_some()) {
                Some(ViewValue::List(
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect(),
                ))
            } else if items.iter().all(Value::is_number) {
                Some(ViewValue::Numbers(
                    items.iter().filter_map(|item| item.as_number().cloned()).collect(),
                ))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Le corps fixe d'un `call` : 20 clés au plus.
pub fn read_body(value: Option<&Value>) -> BTreeMap<String, ViewValue> {
    let mut out = BTreeMap::new();
    let Some(Value::Object(map)) = value else { return out };
    for (key, raw) in map {
        if out.len() >= 20 || !is_key(key) {
            continue;
        }
        if let Some(kept) = read_value(raw) {
            out.insert(key.clone(), kept);
        }
    }
    out
}

/// Une confirmation : `Err(())` si elle ne se lit pas (le geste est alors retiré).
fn read_confirm(value: Option<&Value>, context: &ReadContext) -> Result<Option<ViewConfirm>, ()> {
    let confirm = match value {
        None | Some(Value::Null) => return Ok(None),
        Some(confirm) => record(Some(confirm)).ok_or(())?,
    };
    let title = read_line(get(confirm, "title"), 80);
    let label = read_line(get(confirm, "confirm"), 40);
    let fields = match get(confirm, "fields") {
        // Une liste vide vaut l'absence : une confirmation sans champ.
        None => Some(Vec::new()),
        Some(Value::Array(items)) if items.is_empty() => Some(Vec::new()),
        Some(fields) => read_fields_all(Some(fields), 8, Some(CONFIRM_KINDS), context, false),
    };
    let (title, label, fields) = (title.ok_or(())?, label.ok_or(())?, fields.ok_or(())?);
    Ok(Some(ViewConfirm {
        title,
        text: read_paragraphs(get(confirm, "text"), 400),
        confirm: label,
        fields,
    }))
}

fn read_target(value: Option<&Value>) -> Option<ViewOpenTarget> {
    let target = record(value)?;
    match get(target, "kind").and_then(Value::as_str)? {
        "item" => read_id(get(target, "id")).map(|id| ViewOpenTarget::Item { id }),
        "page" => read_view_path(get(target, "path")).map(|path| ViewOpenTarget::Page {
            path,
            params: read_string_map(get(target, "params")),
        }),
        _ => None,
    }
}

/// Ce que fait un geste. Un `call` dont un `{clé}` n'a pas de valeur n'existe pas.
pub fn read_do(value: Option<&Value>) -> Option<ViewDo> {
    let action = record(value)?;
    let at = |key| get(action, key);
    match at("kind").and_then(Value::as_str)? {
        "call" => {
            let method = read_method(at("method"))?;
            let path = read_path_template(at("path"))?;
            let params = read_string_map(at("params"));
            if template_keys(&path).iter().any(|key| !params.contains_key(key)) {
                return None;
            }
            let after = read_after(at("after")).unwrap_or(ViewAfter::Refresh);
            Some(ViewDo::Call {
                method,
                path,
                params,
                body: read_body(at("body")),
                after,
            })
        }
        "view" => read_view_path(at("path")).map(|path| ViewDo::View {
            path,
            params: read_string_map(at("params")),
            presentation: read_presentation(at("as")),
        }),
        "state" => {
            let set = read_string_map(at("set"));
            (!set.is_empty()).then_some(ViewDo::State { set })
        }
        "open" => read_target(at("target")).map(|target| ViewDo::Open { target }),
        "title" => {
            let (act, title) = (read_title_act(at("act")), read_title_key(at("title")));
            Some(ViewDo::Title {
                act: act?,
                title: title?,
            })
        }
        "external" => read_external_url(at("url")).map(|url| ViewDo::External { url }),
        "copy" => at("text")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty() && utf16_len(text) <= 4000)
            .map(|text| ViewDo::Copy { text: text.to_owned() }),
        "refresh" => Some(ViewDo::Refresh),
        _ => None,
    }
}

fn is_action_id(text: &str) -> bool {
    (1..=40).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// Un geste : identifiant, libellé, ce qu'il fait — sinon rien.
pub fn read_action(value: Option<&Value>, context: &ReadContext) -> Option<ViewAction> {
    let raw = record(value)?;
    let id = get(raw, "id").and_then(Value::as_str).filter(|id| is_action_id(id))?;
    let label = read_line(get(raw, "label"), 40);
    let action = read_do(get(raw, "do"));
    let confirm = read_confirm(get(raw, "confirm"), context);
    let (label, action, confirm) = (label?, action?, confirm.ok()?);
    Some(ViewAction {
        id: id.to_owned(),
        label,
        icon: read_icon(get(raw, "icon")),
        tone: read_action_tone(get(raw, "tone")),
        confirm,
        disabled: matches!(get(raw, "disabled"), Some(Value::Bool(true))),
        pressed: get(raw, "pressed").and_then(Value::as_bool),
        action,
    })
}

/// Les gestes d'un bloc, `max` au plus, identifiants distincts (le premier gagne).
pub fn read_actions(value: Option<&Value>, max: usize, context: &ReadContext) -> Vec<ViewAction> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let Some(Value::Array(items)) = value else { return out };
    for raw in items {
        if out.len() >= max {
            break;
        }
        if let Some(action) = read_action(Some(raw), context)
            && seen.insert(action.id.clone())
        {
            out.push(action);
        }
    }
    out
}

fn is_call(action: &ViewAction) -> bool {
    matches!(action.action, ViewDo::Call { .. })
}

/// Un geste qui DOIT faire partir une requête.
pub fn read_call_action(value: Option<&Value>, context: &ReadContext) -> Option<ViewAction> {
    read_action(value, context).filter(is_call)
}

/// Des gestes qui font tous partir une requête (lus jusqu'à `max`, puis filtrés).
pub fn read_call_actions(value: Option<&Value>, max: usize, context: &ReadContext) -> Vec<ViewAction> {
    read_actions(value, max, context).into_iter().filter(is_call).collect()
}
