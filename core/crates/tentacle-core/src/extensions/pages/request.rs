//! Les REQUÊTES d'une vue : la lire, faire partir un geste, lire la page
//! suivante d'une collection. Toutes passent par la BORNE
//! (`views::view_request_url` : rien ne sort de `/api/plugins/<id>/`) et
//! portent `X-Tentacle-View`, que le serveur vérifie une seconde fois.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::arrange::{arrange_document, arrange_more};
use super::prune::{prune_document, prune_grid_item, prune_list_item};
use super::registry::source_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::read::is_key;
use crate::extensions::views::{
    MoreKind, VIEW_CONTRACT, VIEW_REQUEST_HEADER, VIEW_RESERVED_PARAMS, ViewActionResult, ViewDo, ViewDocument,
    ViewMethod, ViewMore, ViewMorePage, ViewValue, read_action_result, read_more_page, read_view_document,
    view_request_url,
};
use crate::host::{HttpMethod, HttpResponse};
use crate::net::{RefusedResponse, Upstream};

/// Ce que l'APP dit d'elle à chaque requête de vue (`lang`, `client`, `tz`, `screen`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewClientContext")]
pub struct ViewClientContext {
    /// « fr » ou « en ».
    pub lang: String,
    /// « web », « desktop », « mobile » ou « tv ».
    pub client: String,
    /// Le fuseau IANA de l'appareil (« Europe/Paris »), s'il est connu.
    #[serde(default)]
    #[ts(optional)]
    pub tz: Option<String>,
    /// « phone » ou « wide ».
    #[serde(default)]
    #[ts(optional)]
    pub screen: Option<String>,
    /// Le client sait poser les marques du compte sur un titre TMDB (noter, Ma liste, « j'aime » :
    /// `viewMark`, `viewRate`). Sans cela, ces gestes sont retirés des vues qu'il lit.
    #[serde(default)]
    #[ts(optional)]
    pub title_marks: Option<bool>,
    /// Le client reçoit ses vues RANGÉES (`arrange`) : le mur ou les lignes, les couleurs d'une affiche, les filtres
    /// posés, les jours d'un calendrier. Sans cela, la vue est telle que l'extension la sert.
    #[serde(default)]
    #[ts(optional)]
    pub arranged: Option<bool>,
}

impl ViewClientContext {
    /// Ce client pose-t-il les marques du compte ?
    pub fn marks(&self) -> bool {
        self.title_marks == Some(true)
    }

    /// Ce client demande-t-il ses vues rangées ?
    pub fn arranges(&self) -> bool {
        self.arranged == Some(true)
    }

    /// La langue lue : « en » sinon « fr ».
    pub fn lang(&self) -> &str {
        if self.lang == "en" { "en" } else { "fr" }
    }

    /// Les paramètres d'une requête : ceux de la vue (sans les réservés), puis ceux de l'app ;
    /// `origin` : l'adresse du serveur telle que l'app la joint.
    pub fn params(&self, state: &BTreeMap<String, String>, origin: Option<&str>) -> BTreeMap<String, String> {
        let mut params: BTreeMap<String, String> = state
            .iter()
            .filter(|(key, _)| !VIEW_RESERVED_PARAMS.contains(&key.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let client = match self.client.as_str() {
            "desktop" | "mobile" | "tv" => self.client.clone(),
            _ => "web".to_owned(),
        };
        params.insert("lang".to_owned(), self.lang().to_owned());
        params.insert("client".to_owned(), client);
        params.insert("contract".to_owned(), VIEW_CONTRACT.to_string());
        if let Some(tz) = self.tz.as_ref().filter(|tz| tz.len() <= 60 && !tz.is_empty()) {
            params.insert("tz".to_owned(), tz.clone());
        }
        let screen = if self.screen.as_deref() == Some("phone") {
            "phone"
        } else {
            "wide"
        };
        params.insert("screen".to_owned(), screen.to_owned());
        if let Some(origin) = origin.filter(|origin| !origin.is_empty() && origin.len() <= 200) {
            params.insert("origin".to_owned(), origin.trim_end_matches('/').to_owned());
        }
        params
    }
}

fn method_of(method: ViewMethod) -> HttpMethod {
    match method {
        ViewMethod::Get => HttpMethod::Get,
        ViewMethod::Post => HttpMethod::Post,
        ViewMethod::Put => HttpMethod::Put,
        ViewMethod::Patch => HttpMethod::Patch,
        ViewMethod::Delete => HttpMethod::Delete,
    }
}

/// L'adresse du serveur Tentacle telle que l'app la joint (le client web : la page elle-même).
fn origin_of(context: &CoreContext) -> Option<String> {
    context.tentacle().ok().map(|server| server.access().server_url.clone())
}

/// Envoie une requête bornée et rend la réponse, quel que soit son statut (un refus est montré aux guets).
/// `etag` : l'empreinte de la vue qu'on a déjà — inchangée, le serveur répond 304, sans corps.
async fn send(
    context: &CoreContext,
    plugin_id: &str,
    method: HttpMethod,
    url: &str,
    body: Option<&Value>,
    etag: Option<&str>,
) -> Result<HttpResponse, Refusal> {
    let server = context.tentacle()?;
    let mut request = server.request(method, url, &[]).header(VIEW_REQUEST_HEADER, plugin_id);
    if let Some(etag) = etag {
        request = request.header("If-None-Match", etag);
    }
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = match context.host.http.send(request).await {
        Ok(response) => response,
        Err(error) => {
            context.net.report_suspect();
            return Err(Refusal(error.code()));
        }
    };
    if !response.is_success() && response.status != NOT_MODIFIED {
        let path = url.split('?').next().unwrap_or_default();
        context.net.report_refused(&RefusedResponse {
            upstream: Upstream::Tentacle,
            path,
            response: &response,
        });
    }
    Ok(response)
}

/// Le refus d'une réponse qui n'est pas un succès (une vue, une page suivante).
fn refusal_of(response: &HttpResponse) -> Refusal {
    match response.status {
        401 => Refusal("server_unauthorized"),
        403 => Refusal("view_forbidden"),
        404 => Refusal("view_not_found"),
        502..=504 => Refusal("server_unavailable"),
        _ => Refusal("view_failed"),
    }
}

const NOT_MODIFIED: u16 = 304;

/// Une vue lue, et l'empreinte que le serveur lui donne.
#[derive(Clone, Debug)]
pub struct Etagged {
    pub view: Rc<ViewDocument>,
    pub etag: Option<String>,
}

/// Lit une vue de l'extension : son chemin, son état, ce que l'app dit d'elle ; `fresh` : la lecture SUIT un geste abouti de l'utilisateur (la clé réservée
/// `fresh=1` : « ne servez pas une copie gardée ») — jamais posée par une relecture de fond. `known` : la même vue, lue
/// plus tôt ; inchangée chez le serveur, elle est rendue telle quelle (rien à relire).
pub async fn read_view(
    context: &CoreContext,
    plugin_id: &str,
    path: &str,
    state: &BTreeMap<String, String>,
    client: &ViewClientContext,
    fresh: bool,
    known: Option<&Etagged>,
) -> Result<Etagged, Refusal> {
    let (source, _) = source_of(context, plugin_id, client.lang()).await?;
    let mut params = client.params(state, origin_of(context).as_deref());
    if fresh {
        params.insert("fresh".to_owned(), "1".to_owned());
    }
    let url = view_request_url(plugin_id, path, &params).ok_or(Refusal("view_out_of_bounds"))?;
    let etag = known.and_then(|known| known.etag.as_deref());
    let response = send(context, plugin_id, HttpMethod::Get, &url, None, etag).await?;
    if let (NOT_MODIFIED, Some(known)) = (response.status, known) {
        return Ok(known.clone());
    }
    if !response.is_success() {
        return Err(refusal_of(&response));
    }
    let raw: Value = response.json().ok_or(Refusal("view_invalid"))?;
    let mut view = read_view_document(Some(&raw), &source).ok_or(Refusal("view_invalid"))?;
    prune_document(&mut view, client.marks());
    if client.arranges() {
        arrange_document(&mut view, client.lang());
    }
    Ok(Etagged {
        view: Rc::new(view),
        etag: response.header("ETag").map(str::to_owned),
    })
}

/// Lit une route de l'extension telle quelle (le compteur d'une ligne de navigation), sous la même borne qu'une vue.
pub async fn read_route(context: &CoreContext, plugin_id: &str, path: &str, lang: &str) -> Result<Value, Refusal> {
    let params = BTreeMap::from([("lang".to_owned(), lang.to_owned())]);
    let url = view_request_url(plugin_id, path, &params).ok_or(Refusal("view_out_of_bounds"))?;
    let response = send(context, plugin_id, HttpMethod::Get, &url, None, None).await?;
    if !response.is_success() {
        return Err(refusal_of(&response));
    }
    response.json().ok_or(Refusal("view_invalid"))
}

/// Le corps d'un geste : son corps fixe, puis les valeurs saisies (clés sûres), puis les éléments choisis.
fn call_body(
    body: &BTreeMap<String, ViewValue>,
    values: &BTreeMap<String, ViewValue>,
    ids: Option<&[String]>,
) -> Value {
    let mut out = Map::new();
    let entries = body.iter().chain(values.iter().filter(|(key, _)| is_key(key)));
    for (key, value) in entries {
        out.insert(key.clone(), serde_json::to_value(value).unwrap_or(Value::Null));
    }
    if let Some(ids) = ids {
        out.insert(
            "ids".to_owned(),
            Value::from(ids.iter().take(500).cloned().collect::<Vec<_>>()),
        );
    }
    Value::Object(out)
}

/// Fait partir un geste `call` vers SA route ; la réponse de l'extension est lue, jamais crue.
pub async fn call_action(
    context: &CoreContext,
    plugin_id: &str,
    action: &ViewDo,
    values: &BTreeMap<String, ViewValue>,
    ids: Option<&[String]>,
    client: &ViewClientContext,
) -> Result<ViewActionResult, Refusal> {
    let ViewDo::Call {
        method,
        path,
        params,
        body,
        ..
    } = action
    else {
        return Err(Refusal("view_not_a_call"));
    };
    let (source, _) = source_of(context, plugin_id, client.lang()).await?;
    let url = view_request_url(plugin_id, path, &client.params(params, origin_of(context).as_deref()))
        .ok_or(Refusal("view_out_of_bounds"))?;
    let body = (*method != ViewMethod::Get).then(|| call_body(body, values, ids));
    let response = send(context, plugin_id, method_of(*method), &url, body.as_ref(), None).await?;
    let raw: Option<Value> = response.json();
    Ok(read_action_result(raw.as_ref(), response.is_success(), &source))
}

/// La page suivante d'une liste ou d'une grille.
pub async fn more_items(
    context: &CoreContext,
    plugin_id: &str,
    more: &ViewMore,
    kind: MoreKind,
    client: &ViewClientContext,
) -> Result<ViewMorePage, Refusal> {
    let (source, _) = source_of(context, plugin_id, client.lang()).await?;
    let url = view_request_url(
        plugin_id,
        &more.path,
        &client.params(&more.params, origin_of(context).as_deref()),
    )
    .ok_or(Refusal("view_out_of_bounds"))?;
    let response = send(context, plugin_id, HttpMethod::Get, &url, None, None).await?;
    if !response.is_success() {
        return Err(refusal_of(&response));
    }
    let raw: Value = response.json().ok_or(Refusal("view_invalid"))?;
    let mut page = read_more_page(Some(&raw), kind, &source).ok_or(Refusal("view_invalid"))?;
    match &mut page {
        ViewMorePage::List { items, .. } => {
            items.iter_mut().for_each(|item| prune_list_item(item, client.marks()));
            if client.arranges() {
                arrange_more(items, client.lang());
            }
        }
        ViewMorePage::Grid { items, .. } => items.iter_mut().for_each(|item| prune_grid_item(item, client.marks())),
    }
    Ok(page)
}

/// La génération d'une extension (`{ generation }` de sa route), ou rien.
pub async fn read_generation(context: &CoreContext, plugin_id: &str, route: &str) -> Option<Value> {
    let url = view_request_url(plugin_id, route, &BTreeMap::new())?;
    let response = send(context, plugin_id, HttpMethod::Get, &url, None, None).await.ok()?;
    let raw: Value = response.is_success().then(|| response.json()).flatten()?;
    raw.get("generation")
        .filter(|value| value.is_string() || value.is_number())
        .cloned()
}
