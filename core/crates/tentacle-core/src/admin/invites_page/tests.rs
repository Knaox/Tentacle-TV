use super::*;

const NOW: i64 = 1_794_760_200_000;

#[test]
fn says_when_like_relative_time_format() {
    let r = |ms: i64| signed_relative(NOW + ms, NOW, "fr");
    assert_eq!(r(30_000), None);
    assert_eq!(r(5 * MINUTE).as_deref(), Some("dans 5 minutes"));
    assert_eq!(r(-2 * HOUR).as_deref(), Some("il y a 2 heures"));
    assert_eq!(r(DAY).as_deref(), Some("demain"));
    assert_eq!(r(3 * DAY).as_deref(), Some("dans 3 jours"));
    assert_eq!(r(-DAY).as_deref(), Some("hier"));
    assert_eq!(r(60 * DAY).as_deref(), Some("dans 2 mois"));
    assert_eq!(signed_relative(NOW + 3 * DAY, NOW, "en").as_deref(), Some("in 3 days"));
    assert_eq!(
        signed_relative(NOW - 400 * DAY, NOW, "en").as_deref(),
        Some("last year")
    );
}

#[test]
fn resolves_the_draft_within_the_server_bounds() {
    let draft = |uses: Option<u32>, custom: &str, hours: Option<u32>, expiry: &str, days: bool| InviteDraft {
        uses,
        custom_uses: custom.into(),
        expiry_hours: hours,
        custom_expiry: expiry.into(),
        custom_in_days: days,
    };
    let ok = resolve_draft(&draft(Some(1), "", Some(72), "", true), NOW, "fr", 60);
    assert_eq!((ok.max_uses, ok.expires_in_hours), (Some(1), Some(72)));
    assert_eq!(ok.deadline.as_deref(), Some("mercredi 18 novembre 2026 à 17:30"));
    let bad = resolve_draft(&draft(None, "101", None, "31", true), NOW, "fr", 60);
    assert!(bad.uses_error);
    assert_eq!(bad.expiry_error.as_deref(), Some("tooLong"));
    assert_eq!(
        resolve_draft(&draft(None, "5", None, "0", false), NOW, "fr", 60)
            .expiry_error
            .as_deref(),
        Some("invalid")
    );
    assert_eq!(
        resolve_draft(&draft(None, "5", None, "12", false), NOW, "fr", 60).expires_in_hours,
        Some(12)
    );
}

#[test]
fn knows_a_link_that_only_works_at_home() {
    assert!(is_local_only_url("http://172.16.1.173:13001/register?invite=x"));
    assert!(is_local_only_url("http://localhost:3001/register"));
    assert!(is_local_only_url("http://nas:3000/register"));
    assert!(is_local_only_url("http://[fd00::1]:3000/"));
    assert!(!is_local_only_url("https://tentacle.example.org/register"));
    assert!(!is_local_only_url("https://8.8.8.8/register"));
}

#[test]
fn the_created_invite_carries_its_link_and_deadline() {
    let answer =
        serde_json::json!({ "id": "i1", "key": "ab12", "maxUses": 5, "expiresAt": "2026-11-18T16:30:00.000Z" });
    let created = invite_created(&answer, "http://172.16.1.30:13001", "fr", 60).unwrap();
    assert_eq!(created.url, "http://172.16.1.30:13001/register?invite=ab12");
    assert!(created.local_only);
    assert_eq!(created.max_uses, 5);
    assert_eq!(created.deadline.as_deref(), Some("mercredi 18 novembre 2026 à 17:30"));
}

#[test]
fn the_page_counts_sorts_and_words_each_card() {
    use crate::admin::invites::invites_view;
    let list = serde_json::json!([
        { "id": "old", "key": "a", "maxUses": 1, "currentUses": 0, "expiresAt": "2026-11-15T15:00:00.000Z",
          "createdAt": "2026-11-10T10:00:00.000Z", "createdBy": null, "usages": [] },
        { "id": "new", "key": "b", "maxUses": 5, "currentUses": 2, "expiresAt": "2026-11-18T16:30:00.000Z",
          "createdAt": "2026-11-15T14:30:00.000Z", "createdBy": "Knaoxadmin",
          "usages": [{ "username": "Léa", "jellyfinUserId": "u1", "usedAt": "2026-11-15T15:00:00.000Z" }] },
        { "id": "done", "key": "c", "maxUses": 1, "currentUses": 1, "expiresAt": null,
          "createdAt": "2026-11-14T10:00:00.000Z", "usages": [{ "username": "Max", "usedAt": "2026-11-14T11:00:00.000Z" }] }
    ]);
    let view = invites_view(&list, "https://tv.example.com", NOW);
    let page = invites_page(view, NOW, "fr", 60);
    let counts: Vec<u32> = page.counts.iter().map(|(_, n)| *n).collect();
    assert_eq!(counts, vec![3, 1, 1, 1]);
    // Actives d'abord, puis la plus récente.
    let order: Vec<&str> = page.rows.iter().map(|r| r.card.id.as_str()).collect();
    assert_eq!(order, vec!["new", "done", "old"]);
    let new = &page.rows[0];
    let expiry = new.expiry.as_ref().unwrap();
    assert_eq!(
        (expiry.key.as_str(), expiry.when.as_deref()),
        ("expiresIn", Some("dans 3 jours"))
    );
    assert_eq!(expiry.title.as_deref(), Some("18 nov. 2026, 17:30"));
    assert_eq!(new.created.key, "createdAgoBy");
    assert_eq!(new.created.when.as_deref(), Some("il y a 2 heures"));
    assert!((new.ratio - 0.4).abs() < 1e-9);
    assert_eq!(new.used_on, vec![Some("15 nov. 2026, 16:00".to_owned())]);
    // Épuisée : l'échéance ne dit plus rien.
    assert!(page.rows[1].expiry.is_none());
    assert_eq!(page.rows[2].expiry.as_ref().unwrap().key, "expiredAgo");
}
