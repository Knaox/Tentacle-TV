//! Ce qu'une notification MONTRE : son icône et son ton (`notifVisuals.tsx`), son titre (clé et
//! paramètres du moteur), son heure relative (`formatAgo` de `NotifRow.tsx`). Le moteur a déjà
//! tranché (`visual`, `state`, `ago`) : on traduit seulement en icône, en jeton et en mots.
use gpui::Rgba;
use tentacle_client::{NotificationParam, NotificationRow, NotificationTitle};
use tentacle_gpui_kit::theme::Palette;
use tentacle_gpui_kit::{Icon, i18n};

/// Le ton d'une pastille dans les jetons du thème (`TONE_STYLE`) : (encre, fond).
pub fn tone_colors(tone: &str, p: &Palette) -> (Rgba, Rgba) {
    match tone {
        "success" => (p.status_success_fg, p.status_success_bg),
        "info" => (p.status_info_fg, p.status_info_bg),
        "warning" => (p.status_warning_fg, p.status_warning_bg),
        "danger" => (p.status_error_fg, p.status_error_bg),
        // `neutral` et tout ton inconnu : l'encre tertiaire sur `--fill-soft`.
        _ => (p.text_tertiary, p.fill_soft),
    }
}

/// L'icône de la famille ou de l'état (`STATE_ICON`, puis `notifIcon`) — jamais d'emoji.
pub fn glyph_icon(glyph: &str) -> Icon {
    match glyph {
        "available" => Icon::CheckCircle,
        "progress" => Icon::Truck,
        "pending" => Icon::Hourglass,
        "blocked" => Icon::Warning,
        "declined" => Icon::Prohibit,
        "failed" => Icon::XCircle,
        "ticket" => Icon::Lifebuoy,
        "family" => Icon::Users,
        "watchlist" => Icon::Queue,
        "request" => Icon::Clock,
        "title" => Icon::FilmStrip,
        _ => Icon::Bell,
    }
}

/// Le titre : la clé et ses paramètres (un paramètre peut être lui-même une clé), sinon le texte brut.
pub fn title_text(title: &NotificationTitle) -> String {
    let Some(key) = &title.key else {
        return title.text.clone().unwrap_or_default();
    };
    let params: Vec<(&str, String)> = title
        .params
        .iter()
        .map(|(name, param)| match param {
            NotificationParam::Text(value) => (*name, value.clone()),
            NotificationParam::Key(key) => (*name, i18n::tr(key)),
        })
        .collect();
    i18n::tr_with(key, &params)
}

/// L'heure relative de la ligne (`formatAgo`) ; au-delà d'une semaine, la date courte de la langue — la
/// règle du kit et du moteur (`tentacle_gpui_kit::when::ago_text`, `text::when`), plus de calendrier ici (H-10).
pub use tentacle_gpui_kit::when::ago_text;

/// Le titre de la bibliothèque dont parle une ligne : sa cible (`item`), ou l'ajout qu'elle annonce.
pub fn library_item(row: &NotificationRow) -> Option<&str> {
    let target = match row.target["kind"].as_str() {
        Some("item") => row.target["itemId"].as_str(),
        None if row.r#type == "library_added" => row.ref_id.as_deref(),
        _ => None,
    };
    target.filter(|id| !id.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn row(kind: &str, ref_id: Option<&str>, target: Value) -> NotificationRow {
        let raw = json!({
            "id": "n", "type": kind, "title": "t", "body": null, "refId": ref_id, "target": target, "read": false,
            "createdAt": "2026-12-23T10:00:00Z", "visual": { "glyph": "title", "tone": null }, "state": null,
            "ago": { "unit": "now" }, "displayTitle": { "key": null, "text": "t", "params": {} },
            "displayBody": null, "route": null,
        });
        serde_json::from_value(raw).expect("une ligne lisible")
    }

    #[test]
    fn only_a_title_of_the_library_has_a_poster() {
        let item = row("library_added", None, json!({ "kind": "item", "itemId": "abc" }));
        assert_eq!(library_item(&item), Some("abc"));
        // Un serveur d'avant les cibles : l'ajout porte le titre dans sa référence.
        assert_eq!(
            library_item(&row("library_added", Some("def"), Value::Null)),
            Some("def")
        );
        // Un ticket, une demande : leur référence n'est pas un titre.
        assert_eq!(library_item(&row("ticket_reply", Some("7"), Value::Null)), None);
        let tmdb = row("request_status", Some("9"), json!({ "kind": "title", "tmdbId": 603 }));
        assert_eq!(library_item(&tmdb), None);
    }
}
