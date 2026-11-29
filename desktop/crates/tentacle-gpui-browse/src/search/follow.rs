//! L'ADRESSE de la recherche suit la page, et la page suit l'adresse — `searchParams.ts` : tout
//! l'état vit dans l'adresse (`?q=…&tab=…`, ou le parcours `?person=…&name=…`, `?genre=…`,
//! `?studio=…`). La page est GARDÉE en place (`route::keep_in_place`, posé par l'`init`) : la frappe
//! et les onglets REMPLACENT l'adresse sans refaire la page (le champ garde son focus), et un retour
//! arrière la réveille sur l'adresse d'avant.
use gpui::{Context, Window, prelude::*};
use tentacle_client::BrowseTarget;
use tentacle_gpui_kit::route::{self, Route};

use super::SearchPage;
use super::browse::BrowsePage;
use super::header::SearchTab;

/// `searchHref` : l'adresse d'une saisie et d'un onglet (« Tout » ne s'écrit pas).
pub fn search_href(query: &str, tab: SearchTab) -> String {
    let mut address = String::from("/search");
    let mut sep = '?';
    if !query.trim().is_empty() {
        address.push_str(&format!("?q={}", super::encode(query.trim())));
        sep = '&';
    }
    if tab != SearchTab::All {
        address.push_str(&format!("{sep}tab={}", tab.key()));
    }
    address
}

/// Le parcours que l'adresse demande, et le nom qu'elle porte.
pub fn browse_of(route: &Route) -> Option<(BrowseTarget, String)> {
    let value = |key: &str| route.query_value(key).map(str::to_owned);
    let target = match (value("person"), value("genre"), value("studio")) {
        (Some(id), _, _) => BrowseTarget::Person { id },
        (None, Some(name), _) => BrowseTarget::Genre { name },
        (None, None, Some(name)) => BrowseTarget::Studio { name },
        _ => return None,
    };
    let name = value("name")
        .or_else(|| value("genre"))
        .or_else(|| value("studio"))
        .unwrap_or_default();
    Some((target, name))
}

impl SearchPage {
    /// La saisie ou l'onglet ont changé : l'adresse est remplacée (pas d'entrée d'historique).
    pub(super) fn write_address(&self, cx: &mut Context<Self>) {
        if self.browse.is_some() {
            return;
        }
        let wanted = search_href(&self.query, self.tab);
        if route::current(cx).address() != wanted {
            route::replace(wanted, cx);
        }
    }

    /// L'adresse a changé (retour arrière, une puce, un parcours) : la page la reprend.
    pub(super) fn route_changed(&mut self, cx: &mut Context<Self>) {
        let current = route::current(cx);
        if current.path != "/search" {
            return;
        }
        match browse_of(&current) {
            Some((target, name)) => {
                let same = self
                    .browse
                    .as_ref()
                    .is_some_and(|(known, _)| format!("{known:?}") == format!("{target:?}"));
                if !same {
                    let view = cx.new(|cx| BrowsePage::new(target.clone(), name, cx));
                    self.browse = Some((target, view));
                }
            }
            None => {
                self.browse = None;
                let query = current.query_value("q").unwrap_or_default().trim().to_owned();
                let tab = current.query_value("tab").map(SearchTab::from_key).unwrap_or_default();
                if query != self.query || tab != self.tab {
                    // La saisie du champ suit au prochain rendu (il y faut la fenêtre).
                    if query != self.query {
                        self.pending = Some(query.clone());
                    }
                    self.query = query;
                    self.tab = tab;
                    self.run(cx);
                }
            }
        }
        cx.notify();
    }

    /// Une saisie venue de l'adresse passe dans le champ.
    pub(super) fn apply_pending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(query) = self.pending.take() {
            self.input.update(cx, |input, cx| input.set_value(query, window, cx));
        }
    }
}
