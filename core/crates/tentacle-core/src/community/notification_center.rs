//! La CLOCHE prête à afficher (serveur seulement) : les notifications du
//! serveur, chacune avec sa pastille, son icône et sa date relative, rangées
//! par période, filtrées, et le compte des non lues (`center_unread_count`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::notification_route::web_route;
use super::notification_text::{NotificationTitle, body_of, title_of};
use super::notification_view::{
    NotificationAgo, NotificationPeriod, NotificationStateMeta, NotificationVisual, ago, center_unread_count,
    period_of, state_meta, visual,
};
use super::notifications;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::handheld::tap;

/// Une notification telle que le serveur la sert (`AppNotification`) ; les champs inconnus passent.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Raw {
    id: String,
    r#type: String,
    title: String,
    body: Option<String>,
    ref_id: Option<String>,
    target: Value,
    state: Value,
    read: bool,
    created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotificationRow {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub body: Option<String>,
    pub ref_id: Option<String>,
    #[ts(type = "unknown")]
    pub target: Value,
    pub read: bool,
    pub created_at: String,
    pub visual: NotificationVisual,
    pub state: Option<NotificationStateMeta>,
    pub ago: NotificationAgo,
    /// Le titre et la ligne sous lui, tirés de la ligne brute (`notification_text`).
    pub display_title: NotificationTitle,
    pub display_body: Option<String>,
    /// Où elle mène sur le web et le bureau ; `None` : rien à ouvrir d'ici.
    pub route: Option<String>,
    /// Mène-t-elle quelque part ICI ? Sur un téléphone, une page d'extension et un titre à retrouver comptent aussi.
    #[serde(default)]
    pub leads: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotificationGroup {
    pub period: NotificationPeriod,
    pub rows: Vec<NotificationRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotificationCenter {
    /// Le compte AFFICHÉ (serveur, jamais moins que les non lues à l'écran).
    pub unread_count: u32,
    pub groups: Vec<NotificationGroup>,
    /// « Vous êtes à jour » / « Rien de non lu ».
    pub empty: bool,
    /// La liste s'arrête à la longueur demandée : il y en a peut-être d'autres.
    #[serde(default)]
    pub more: bool,
}

const ORDER: [NotificationPeriod; 4] = [
    NotificationPeriod::Today,
    NotificationPeriod::Yesterday,
    NotificationPeriod::Week,
    NotificationPeriod::Earlier,
];

/// Range une liste servie (la plus récente d'abord) ; `unread_only` : le filtre « Non lues ».
/// `fine` : quatre périodes (aujourd'hui, hier, cette semaine, plus tôt — le centre du mobile) ; sinon
/// deux (aujourd'hui, plus tôt — la cloche du web et du bureau, `groupNotificationsByDay`).
pub fn center_of(
    list: &Value,
    server_unread: Option<u32>,
    unread_only: bool,
    fine: bool,
    now: f64,
    tz_offset_minutes: f64,
) -> NotificationCenter {
    let raws: Vec<Raw> = list
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    let unread_loaded = raws.iter().filter(|raw| !raw.read).count() as u32;
    let mut groups: Vec<NotificationGroup> = ORDER
        .iter()
        .map(|period| NotificationGroup {
            period: *period,
            rows: Vec::new(),
        })
        .collect();
    for raw in raws.into_iter().filter(|raw| !unread_only || !raw.read) {
        let period = match period_of(&raw.created_at, now, tz_offset_minutes) {
            NotificationPeriod::Yesterday | NotificationPeriod::Week if !fine => NotificationPeriod::Earlier,
            period => period,
        };
        let route = web_route(&raw.r#type, raw.ref_id.as_deref(), &raw.target);
        let row = NotificationRow {
            visual: visual(&raw.r#type, &raw.state, &raw.target),
            state: state_meta(&raw.state),
            ago: ago(&raw.created_at, now),
            display_title: title_of(&raw.r#type, &raw.title, raw.body.as_deref()),
            display_body: body_of(&raw.r#type, raw.body.as_deref()),
            leads: route.is_some(),
            route,
            id: raw.id,
            r#type: raw.r#type,
            title: raw.title,
            body: raw.body,
            ref_id: raw.ref_id,
            target: raw.target,
            read: raw.read,
            created_at: raw.created_at,
        };
        if let Some(group) = groups.iter_mut().find(|group| group.period == period) {
            group.rows.push(row);
        }
    }
    groups.retain(|group| !group.rows.is_empty());
    NotificationCenter {
        unread_count: center_unread_count(server_unread, unread_loaded),
        empty: groups.is_empty(),
        groups,
        more: false,
    }
}

/// Le centre d'un téléphone : ce qui mène quelque part y est jugé avec ses extensions.
async fn for_handheld(context: &CoreContext, center: &mut NotificationCenter, lang: &str) {
    let rows = || center.groups.iter().flat_map(|group| &group.rows);
    let asked = rows().map(|row| (row.r#type.clone(), row.target.clone()));
    let pages = tap::pages_for(context, asked, lang).await;
    let pages = pages.as_deref().map_or(tap::Pages::Unknown, tap::Pages::Known);
    for row in center.groups.iter_mut().flat_map(|group| &mut group.rows) {
        row.leads = tap::leads(&row.r#type, row.ref_id.as_deref(), &row.target, &pages);
    }
}

/// La cloche, relue chez le serveur. `handheld` : la langue d'un téléphone ou d'une tablette.
pub async fn center(
    context: &CoreContext,
    limit: u32,
    unread_only: bool,
    fine: bool,
    tz_offset_minutes: f64,
    handheld: Option<&str>,
) -> Result<NotificationCenter, Refusal> {
    let unread = notifications::unread_count(context).await.ok();
    let list = notifications::unrolled(context, limit, unread.filter(|_| unread_only)).await?;
    let now = context.now_ms() as f64;
    let mut center = center_of(&list, unread, unread_only, fine, now, tz_offset_minutes);
    let shown: usize = center.groups.iter().map(|group| group.rows.len()).sum();
    center.more = shown >= limit as usize;
    if let Some(lang) = handheld {
        for_handheld(context, &mut center, lang).await;
    }
    Ok(center)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn rows_are_dressed_grouped_and_filtered() {
        let now = crate::offline::rules::js_date::js_date_parse("2026-11-13T12:00:00Z")
            .unwrap()
            .ms;
        let list = json!([
            { "id": "a", "type": "ticket_reply", "title": "Réponse", "read": false, "createdAt": "2026-11-13T11:58:00Z" },
            { "id": "b", "type": "request_status", "title": "Demande", "state": "available", "read": true,
              "createdAt": "2026-11-12T10:00:00Z" },
            { "id": "c", "type": "library_added", "title": "Nouveau", "read": false, "createdAt": "2026-10-01T10:00:00Z" },
        ]);
        let center = center_of(&list, Some(1), false, true, now, 60.0);
        assert_eq!(center.unread_count, 2, "jamais moins que les non lues à l'écran");
        let periods: Vec<NotificationPeriod> = center.groups.iter().map(|group| group.period).collect();
        assert_eq!(
            periods,
            [
                NotificationPeriod::Today,
                NotificationPeriod::Yesterday,
                NotificationPeriod::Earlier
            ]
        );
        assert_eq!(center.groups[0].rows[0].visual.glyph, "ticket");
        assert_eq!(center.groups[0].rows[0].ago, NotificationAgo::Minutes { count: 2.0 });
        assert_eq!(
            center.groups[1].rows[0].state.as_ref().map(|meta| meta.tone),
            Some("success")
        );
        let unread = center_of(&list, Some(2), true, true, now, 60.0);
        assert_eq!(unread.groups.iter().map(|group| group.rows.len()).sum::<usize>(), 2);
        assert!(center_of(&json!([]), None, false, true, now, 0.0).empty);
        // La cloche du web et du bureau : deux groupes.
        let coarse = center_of(&list, Some(1), false, false, now, 60.0);
        let periods: Vec<NotificationPeriod> = coarse.groups.iter().map(|group| group.period).collect();
        assert_eq!(periods, [NotificationPeriod::Today, NotificationPeriod::Earlier]);
    }
}
