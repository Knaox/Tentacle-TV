//! Les VISAGES des comptes du serveur, par leur nom : une lecture par visite de l'administration, gardée
//! cinq minutes, sert toutes les pages — sessions, tickets, droits, familles — dont les réponses ne
//! portent qu'un nom. Sans photo, l'initiale.
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::App;
use tentacle_client::{AdminAnswer, AdminIntent, AdminUserFilter, AdminUserSort, AdminUsersQuery, Client, Refused};
use tentacle_gpui_kit::engine::{self, QueryKey};
use tentacle_gpui_kit::i18n;

const FRESH: Duration = Duration::from_secs(300);

type Faces = Rc<HashMap<String, String>>;

fn key() -> QueryKey {
    QueryKey::new("admin.faces", &())
}

async fn read(client: Client) -> Result<Faces, Refused> {
    let AdminAnswer::UsersRoster(roster) = client.ask(AdminIntent::UsersRoster).await? else {
        return Err(Refused::internal());
    };
    let query = AdminUsersQuery {
        query: String::new(),
        filter: AdminUserFilter::All,
        sort: AdminUserSort::Name,
        locale: i18n::current_lang().code().to_owned(),
        tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
    };
    match client.ask(AdminIntent::UsersView { roster, query }).await? {
        AdminAnswer::UsersView(view) => Ok(Rc::new(
            view.rows
                .into_iter()
                .filter_map(|row| Some((row.user.name, row.photo?)))
                .collect(),
        )),
        _ => Err(Refused::internal()),
    }
}

/// Une page de l'administration s'ouvre : ses visages se préparent, et la page se redit à leur arrivée.
pub fn warm(cx: &mut App) {
    engine::prefetch_then(cx, key(), FRESH, read, |_: &Faces, cx| cx.refresh_windows());
}

/// La photo de ce compte, si elle est connue.
pub fn photo(name: &str) -> Option<String> {
    engine::recall::<Faces>(&key())?.get(name).cloned()
}
