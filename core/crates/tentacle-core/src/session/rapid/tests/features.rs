//! La fonction `account.quickConnect` au registre : le nom de l'entrée du menu du compte en dépend.

use crate::capabilities::{Situation, problems, provider_of, registry};
use crate::session::features::ACCOUNT_QUICK_CONNECT;
use crate::session::{Provider, SessionMode};

fn provider(mode: Option<SessionMode>, capabilities: &[&'static str]) -> Option<Provider> {
    provider_of(
        &ACCOUNT_QUICK_CONNECT,
        &Situation {
            mode,
            server_capabilities: capabilities,
        },
    )
}

#[test]
fn the_registry_knows_it_once_and_well_formed() {
    let features = registry();
    assert_eq!(
        features
            .iter()
            .filter(|feature| feature.key == "account.quickConnect")
            .count(),
        1
    );
    assert!(problems(&features).is_empty(), "{:?}", problems(&features));
}

#[test]
fn a_server_that_declares_it_gives_it_in_direct_jellyfin_and_an_older_server_nothing() {
    assert_eq!(
        provider(Some(SessionMode::Server), &["account.quickConnect"]),
        Some(Provider::Tentacle)
    );
    // Un serveur d'avant : l'entrée reste « Jumeler la TV ».
    assert_eq!(provider(Some(SessionMode::Server), &["account.access"]), None);
    // En direct, le Quick Connect de Jellyfin (F-19) — jamais celui d'un serveur.
    assert_eq!(provider(Some(SessionMode::Direct), &[]), Some(Provider::Jellyfin));
    assert_eq!(provider(None, &["account.quickConnect"]), None);
}
