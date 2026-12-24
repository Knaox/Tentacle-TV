//! Une VUE lue en entier, la réponse d'un geste, la page suivante d'une
//! collection et le bloc `views` du manifeste — pendant exact de
//! `viewDocument.ts`.

use std::collections::BTreeSet;

use serde_json::Value;

use super::action::{read_actions, read_after};
use super::item::{read_grid_item, read_items, read_list_item, read_more};
use super::media::{ReadContext, read_image};
use super::model::{VIEW_CONTRACT, VIEW_RESERVED_PARAMS, ViewOpen, ViewPresentation, ViewTone};
use super::model_fields::{ViewActionResult, ViewPageRef, ViewSlot, ViewSlotPlace, ViewsMeta};
use super::model_nodes::{ViewDocument, ViewMorePage, ViewWidth};
use super::node::{VIEW_MAX_NODES, read_children};
use super::path::{read_image_host, read_view_path};
use super::read::{get, read_enum, read_line, read_list, read_number, read_paragraphs, read_string_map, record};

/// Ce que la lecture sait de l'extension qui sert la vue.
#[derive(Clone, Debug, Default)]
pub struct ViewSource {
    pub plugin_id: String,
    pub image_hosts: Vec<String>,
}

impl ViewSource {
    pub fn context(&self) -> ReadContext {
        ReadContext {
            plugin_id: self.plugin_id.clone(),
            image_hosts: self.image_hosts.clone(),
            budget: VIEW_MAX_NODES,
        }
    }
}

/// `contract === 1` (un `1.0` de JSON vaut 1, comme en JavaScript).
fn is_contract(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64) == Some(f64::from(VIEW_CONTRACT))
}

/// La relecture : 2 000 à 3 600 000 ms, entière ; sinon jamais.
fn read_refresh(value: Option<&Value>) -> Option<u32> {
    read_number(value)
        .filter(|ms| ms.fract() == 0.0 && (2000.0..=3_600_000.0).contains(ms))
        .map(|ms| ms as u32)
}

/// Une vue à ouvrir : sa route (sous la racine de l'extension), ses paramètres, sa présentation
/// — `fallback` quand elle n'est pas dite. Une route illisible : rien à ouvrir.
fn read_open(value: Option<&Value>, fallback: ViewPresentation) -> Option<ViewOpen> {
    let open = record(value)?;
    let path = read_view_path(get(open, "path"))?;
    let presentation = match read_enum(get(open, "as"), &["page", "sheet"]) {
        Some("sheet") => ViewPresentation::Sheet,
        Some(_) => ViewPresentation::Page,
        None => fallback,
    };
    Some(ViewOpen {
        path,
        params: read_string_map(get(open, "params")),
        presentation,
    })
}

/// Une vue lue, ou rien : sans `contract: 1`, sans titre ou sans corps lisible.
pub fn read_view_document(raw: Option<&Value>, source: &ViewSource) -> Option<ViewDocument> {
    let doc = record(raw)?;
    if !is_contract(get(doc, "contract")) {
        return None;
    }
    let title = read_line(get(doc, "title"), 80)?;
    let mut context = source.context();
    let body = read_children(get(doc, "body"), &mut context, 1);
    if body.is_empty() {
        return None;
    }
    let mut state = read_string_map(get(doc, "state"));
    state.retain(|key, _| !VIEW_RESERVED_PARAMS.contains(&key.as_str()));
    Some(ViewDocument {
        contract: VIEW_CONTRACT,
        title,
        subtitle: read_line(get(doc, "subtitle"), 200),
        state,
        refresh_ms: read_refresh(get(doc, "refreshMs")),
        toolbar: read_actions(get(doc, "toolbar"), 4, &context),
        body,
        width: match read_enum(get(doc, "width"), &["narrow", "medium", "wide"]) {
            Some("narrow") => Some(ViewWidth::Narrow),
            Some("medium") => Some(ViewWidth::Medium),
            Some("wide") => Some(ViewWidth::Wide),
            _ => None,
        },
        // À l'arrivée de la page : une feuille par-dessus elle, sauf si la vue dit « page ».
        open: read_open(get(doc, "open"), ViewPresentation::Sheet),
    })
}

/// La sorte de collection qui demande sa page suivante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewMoreKind")]
pub enum MoreKind {
    List,
    Grid,
}

/// La page suivante d'une liste ou d'une grille.
pub fn read_more_page(raw: Option<&Value>, kind: MoreKind, source: &ViewSource) -> Option<ViewMorePage> {
    let page = record(raw)?;
    let items = get(page, "items").filter(|items| items.is_array())?;
    let mut context = source.context();
    let more = read_more(get(page, "more"));
    let detail = |raw: Option<&Value>, context: &mut ReadContext| read_children(raw, context, 2);
    Some(match kind {
        MoreKind::List => ViewMorePage::List {
            items: read_items(
                Some(items),
                &mut context,
                200,
                |raw, context| read_list_item(raw, context, detail),
                |item| &item.id,
            ),
            more,
        },
        MoreKind::Grid => ViewMorePage::Grid {
            items: read_items(
                Some(items),
                &mut context,
                200,
                |raw, context| read_grid_item(raw, context),
                |item| &item.id,
            ),
            more,
        },
    })
}

fn read_result_tone(value: Option<&Value>) -> Option<ViewTone> {
    Some(
        match read_enum(value, &["neutral", "info", "success", "warning", "danger", "brand"])? {
            "neutral" => ViewTone::Neutral,
            "info" => ViewTone::Info,
            "brand" => ViewTone::Brand,
            "success" => ViewTone::Success,
            "warning" => ViewTone::Warning,
            _ => ViewTone::Danger,
        },
    )
}

fn is_error_code(text: &str) -> bool {
    (1..=40).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-'))
}

/// La réponse d'un `call` ; un corps qui n'est pas un objet vaut `{ ok }` selon le statut HTTP.
pub fn read_action_result(value: Option<&Value>, http_ok: bool, source: &ViewSource) -> ViewActionResult {
    let empty = Value::Object(Default::default());
    let body = record(value).unwrap_or(&empty);
    let ok = match get(body, "ok") {
        Some(Value::Bool(flag)) => *flag && http_ok,
        _ => http_ok,
    };
    let error = get(body, "error")
        .and_then(Value::as_str)
        .filter(|code| is_error_code(code))
        .map(str::to_owned);
    let open = read_open(get(body, "open"), ViewPresentation::Page);
    ViewActionResult {
        ok,
        message: read_paragraphs(get(body, "message"), 200),
        tone: read_result_tone(get(body, "tone")),
        image: read_image(get(body, "image"), &source.context()),
        error: if ok { None } else { error },
        after: read_after(get(body, "after")),
        open: if ok { open } else { None },
    }
}

/// Le bloc `views` d'un manifeste ; `nav_paths` : les `path` de ses `navItems` montrés.
pub fn read_plugin_views_meta(raw: Option<&Value>, nav_paths: &[String]) -> Option<ViewsMeta> {
    let meta = record(raw)?;
    if !is_contract(get(meta, "contract")) {
        return None;
    }
    let mut seen = BTreeSet::new();
    let pages = read_list(get(meta, "pages"), 20, |page| {
        let page = record(Some(page))?;
        let nav = get(page, "nav")
            .and_then(Value::as_str)
            .filter(|nav| nav_paths.iter().any(|known| known == nav));
        let view = read_view_path(get(page, "view"));
        let (nav, view) = (nav?.to_owned(), view?);
        let badge = read_view_path(get(page, "badge"));
        seen.insert(nav.clone()).then_some(ViewPageRef { nav, view, badge })
    });
    if pages.is_empty() {
        return None;
    }
    let mut image_hosts: Vec<String> = Vec::new();
    for host in read_list(get(meta, "imageHosts"), 10, read_image_host) {
        if !image_hosts.contains(&host) {
            image_hosts.push(host);
        }
    }
    // Un emplacement par lieu (le premier gagne).
    let mut places = BTreeSet::new();
    let slots = read_list(get(meta, "slots"), 10, |slot| {
        let slot = record(Some(slot))?;
        let place = match read_enum(get(slot, "place"), &["home", "title", "search"])? {
            "home" => ViewSlotPlace::Home,
            "title" => ViewSlotPlace::Title,
            _ => ViewSlotPlace::Search,
        };
        let view = read_view_path(get(slot, "view"))?;
        places.insert(place).then_some(ViewSlot { place, view })
    });
    Some(ViewsMeta {
        contract: VIEW_CONTRACT,
        pages,
        image_hosts,
        generation: read_view_path(get(meta, "generation")),
        slots,
    })
}
