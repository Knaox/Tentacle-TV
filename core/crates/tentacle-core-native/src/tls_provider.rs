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

/// Le client d'un BANC accepte en plus l'autorité dont `TENTACLE_BENCH_CA` donne le fichier PEM : un
/// mandataire HTTPS local, sans toucher au magasin de la machine. Jamais dans une livraison (`bench`).
#[cfg(feature = "bench")]
pub(crate) fn bench_authority(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    let authority = std::env::var_os("TENTACLE_BENCH_CA")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|pem| reqwest::Certificate::from_pem(&pem).ok());
    match authority {
        Some(authority) => builder.tls_certs_merge([authority]),
        None => builder,
    }
}

#[cfg(not(feature = "bench"))]
pub(crate) fn bench_authority(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    builder
}
