//! Le fournisseur de chiffrement de rustls, en UN seul endroit.
//!
//! rustls 0.23.48 déclare `crypto::ring::default_provider` obsolète : `ring` n'offre pas
//! d'échange de clés post-quantique. L'autre fournisseur, `aws-lc-rs`, est une bibliothèque C
//! à compiler pour chaque cible (Android, iOS, Windows, macOS, Linux) ; le changer se décide à
//! part. `ring` reste pleinement pris en charge par rustls : on le garde, sans avertissement
//! ailleurs.

/// Le fournisseur `ring` de rustls (le même pour TLS et pour l'aléa du système).
#[allow(deprecated)]
pub(crate) fn ring_provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::ring::default_provider()
}
