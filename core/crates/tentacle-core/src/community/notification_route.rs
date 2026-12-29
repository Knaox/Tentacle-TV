//! OÙ mène une notification sur le web et le bureau — portage de
//! `resolveNotificationRoute` (`notificationRoute.ts`, plateforme `web`) et de
//! la cible `item` (`notificationDestination.ts`). Une cible `title` ou
//! `extension` se résout au clic avec les extensions et la bibliothèque : elle
//! garde ici la route tirée du type (la règle d'avant), à défaut.

use serde_json::Value;

use crate::family::protocol::is_family_notification_type;
use crate::text::encode_uri_component;

/// La route de la notification, ou `None` (rien à ouvrir).
pub fn web_route(kind: &str, ref_id: Option<&str>, target: &Value) -> Option<String> {
    if target.get("kind").and_then(Value::as_str) == Some("item")
        && let Some(item_id) = target.get("itemId").and_then(Value::as_str)
    {
        return Some(format!("/media/{}", encode_uri_component(item_id)));
    }
    let ref_id = ref_id.filter(|id| !id.is_empty());
    match kind {
        "ticket_reply" | "ticket_status" => {
            Some(ref_id.map_or_else(|| "/support".to_owned(), |id| format!("/support?ticketId={id}")))
        }
        "ticket_new" | "ticket_user_reply" | "ticket_user_closed" => Some(ref_id.map_or_else(
            || "/admin/tickets".to_owned(),
            |id| format!("/admin/tickets?ticketId={id}"),
        )),
        "library_added" => ref_id.map(|id| format!("/media/{id}")),
        "watchlist_share" => Some("/watchlist".to_owned()),
        "music_playlist_shared" => ref_id.map(|id| format!("/octave/playlist/{}", encode_uri_component(id))),
        kind if is_family_notification_type(kind) => Some("/family".to_owned()),
        // `request_status` : la page de l'extension qui tient les demandes — elle se résout au clic.
        _ => None,
    }
}

/// La route du TYPE sur un téléphone ou une tablette (`resolveNotificationRoute`, plateforme `mobile`) : le support n'y a qu'un
/// écran (l'administrateur y voit tous les tickets), une liste partagée se lit dans « Ma liste ». `request_status` se résout
/// au toucher, avec les extensions (`extensions::handheld::tap`).
pub fn handheld_route(kind: &str, ref_id: Option<&str>) -> Option<String> {
    let of_web = match kind {
        "ticket_new" | "ticket_user_reply" | "ticket_user_closed" => "ticket_reply",
        kind => kind,
    };
    web_route(of_web, ref_id, &Value::Null)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_target_first_then_the_type() {
        assert_eq!(
            web_route("autre", None, &json!({ "kind": "item", "itemId": "a b" })).as_deref(),
            Some("/media/a%20b")
        );
        assert_eq!(
            web_route("ticket_reply", Some("t1"), &Value::Null).as_deref(),
            Some("/support?ticketId=t1")
        );
        assert_eq!(
            web_route("ticket_new", None, &Value::Null).as_deref(),
            Some("/admin/tickets")
        );
        assert_eq!(
            web_route("family_invite", None, &Value::Null).as_deref(),
            Some("/family")
        );
        assert_eq!(web_route("library_added", None, &Value::Null), None);
        assert_eq!(web_route("request_status", Some("x"), &Value::Null), None);
    }

    #[test]
    fn a_phone_has_one_support_screen() {
        assert_eq!(
            handheld_route("ticket_new", Some("t1")).as_deref(),
            Some("/support?ticketId=t1")
        );
        assert_eq!(handheld_route("ticket_user_closed", None).as_deref(), Some("/support"));
        assert_eq!(
            handheld_route("watchlist_share", Some("x")).as_deref(),
            Some("/watchlist")
        );
        assert_eq!(
            handheld_route("library_added", Some("abc")).as_deref(),
            Some("/media/abc")
        );
    }
}
