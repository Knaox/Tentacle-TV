//! « Serveur à mettre à jour » — les cas de `serverUpdateNotice.test.ts`, un pour un : la
//! comparaison des versions, l'obligatoire sous l'exigence (jamais masquable), l'invitation vers
//! une version PUBLIÉE, masquée jusqu'aux prochaines nouveautés.

use std::cmp::Ordering;

use super::super::server_notice::{
    ServerNoticeInput, ServerNoticeKind, compare_app_versions, is_server_outdated, is_server_update_masked,
    newest_published_missing_since, server_notice,
};
use crate::capabilities::{SERVER_CAPABILITIES, newest_missing_since};

fn newest() -> &'static str {
    newest_missing_since(&[]).expect("une nouveauté au contrat")
}

#[test]
fn versions_compare_segment_by_segment() {
    assert_eq!(compare_app_versions("1.22.3", "1.22.10"), Ordering::Less);
    assert_eq!(compare_app_versions("1.23.0", "1.22.99"), Ordering::Greater);
    assert_eq!(compare_app_versions("1.22", "1.22.0"), Ordering::Equal);
    assert_eq!(compare_app_versions("v1.22.1", "1.22.1"), Ordering::Equal);
    assert_eq!(compare_app_versions("1.22.1-beta", "1.22.1"), Ordering::Equal);
    assert_eq!(compare_app_versions("dev", "1.0.0"), Ordering::Less);
}

#[test]
fn outdated_below_the_requirement_never_on_an_unknown_version() {
    assert!(is_server_outdated(Some("1.22.0"), "1.22.1"));
    assert!(!is_server_outdated(Some("1.22.1"), "1.22.1"));
    assert!(!is_server_outdated(Some("1.23.0"), "1.22.1"));
    assert!(!is_server_outdated(None, "1.22.1"));
}

#[test]
fn the_mask_holds_while_its_mark_covers_today() {
    assert!(is_server_update_masked(Some("1.23.0"), "1.23.0"));
    assert!(is_server_update_masked(Some("1.23.0"), "1.22.1"));
    assert!(!is_server_update_masked(Some("1.23.0"), "1.24.0"));
    assert!(!is_server_update_masked(Some(""), "1.23.0"));
    assert!(!is_server_update_masked(None, "1.23.0"));
}

fn mandatory_base() -> ServerNoticeInput<'static> {
    ServerNoticeInput {
        server_version: Some("1.22.0"),
        min_server: "1.23.0",
        is_admin: true,
        ..ServerNoticeInput::default()
    }
}

#[test]
fn the_mandatory_notice_is_for_admins_below_the_requirement_and_never_dismissible() {
    let notice = server_notice(&mandatory_base()).expect("l'obligatoire");
    assert_eq!(
        (notice.kind, notice.blocking, notice.dismiss_key),
        (ServerNoticeKind::ServerUpdate, true, None)
    );
    assert_eq!((notice.required.as_str(), notice.server.as_str()), ("1.23.0", "1.22.0"));
    assert!(
        server_notice(&ServerNoticeInput {
            is_admin: false,
            ..mandatory_base()
        })
        .is_none()
    );
    let at_floor = ServerNoticeInput {
        server_version: Some("1.23.0"),
        ..mandatory_base()
    };
    assert!(server_notice(&at_floor).is_none());
    assert!(
        server_notice(&ServerNoticeInput {
            server_version: None,
            ..mandatory_base()
        })
        .is_none()
    );
}

fn news_base(capabilities: &'static [&'static str]) -> ServerNoticeInput<'static> {
    ServerNoticeInput {
        server_version: Some("1.23.0"),
        min_server: "1.23.0",
        is_admin: true,
        capabilities: Some(capabilities),
        dismissal: Some(None),
        latest_published: Some(Some(newest())),
    }
}

#[test]
fn the_invitation_needs_a_newer_feature_and_everything_read() {
    let notice = server_notice(&news_base(&[])).expect("l'invitation");
    assert_eq!((notice.kind, notice.blocking), (ServerNoticeKind::ServerNews, false));
    assert_eq!(notice.mark.as_deref(), Some(newest()));
    assert_eq!(notice.dismiss_key.as_deref(), Some("notices:serverNewsDismiss"));
    assert!(
        server_notice(&ServerNoticeInput {
            is_admin: false,
            ..news_base(&[])
        })
        .is_none()
    );
    let all: Vec<&'static str> = SERVER_CAPABILITIES.iter().map(|(key, _)| *key).collect();
    let all: &'static [&'static str] = Box::leak(all.into_boxed_slice());
    assert!(server_notice(&news_base(all)).is_none());
    // Sous l'exigence, c'est l'obligatoire qui parle.
    let below = ServerNoticeInput {
        server_version: Some("1.22.0"),
        ..news_base(&[])
    };
    assert_eq!(
        server_notice(&below).map(|notice| notice.kind),
        Some(ServerNoticeKind::ServerUpdate)
    );
    // Rien tant que la version, les capacités, le masquage ou la dernière publiée ne sont pas lus.
    for unread in [
        ServerNoticeInput {
            server_version: None,
            ..news_base(&[])
        },
        ServerNoticeInput {
            capabilities: None,
            ..news_base(&[])
        },
        ServerNoticeInput {
            dismissal: None,
            ..news_base(&[])
        },
        ServerNoticeInput {
            latest_published: None,
            ..news_base(&[])
        },
    ] {
        assert!(server_notice(&unread).is_none());
    }
}

#[test]
fn only_toward_a_published_version() {
    let declared: Vec<&'static str> = SERVER_CAPABILITIES
        .iter()
        .filter(|(_, since)| compare_app_versions(since, "1.31.4").is_le())
        .map(|(key, _)| *key)
        .collect();
    let declared: &'static [&'static str] = Box::leak(declared.into_boxed_slice());
    let base = |latest| ServerNoticeInput {
        server_version: Some("1.31.4"),
        min_server: "1.23.0",
        is_admin: true,
        capabilities: Some(declared),
        dismissal: Some(None),
        latest_published: Some(latest),
    };
    assert!(server_notice(&base(Some("1.31.4"))).is_none());
    assert_eq!(
        server_notice(&base(Some("1.40.0")))
            .and_then(|notice| notice.mark)
            .as_deref(),
        Some("1.40.0")
    );
    assert!(server_notice(&base(None)).is_none());
    assert_eq!(newest_published_missing_since(&[], "1.31.1"), Some("1.31.1"));
}

#[test]
fn the_invitation_is_masked_until_newer_features() {
    let masked = ServerNoticeInput {
        dismissal: Some(Some(newest())),
        ..news_base(&[])
    };
    assert!(server_notice(&masked).is_none());
    let older = ServerNoticeInput {
        dismissal: Some(Some("1.23.0")),
        ..news_base(&[])
    };
    assert!(server_notice(&older).is_some());
}
