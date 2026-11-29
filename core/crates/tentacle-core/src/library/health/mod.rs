//! PANNES ET CONNECTIVITÉ — pourquoi l'application ne joint plus son serveur
//! (`connectivity`), ce qu'un lecteur fait d'une panne de Jellyfin (`outage`),
//! quand Jellyfin est vraiment revenu (`probe`), et la migration de la base du serveur (`migration`).

pub mod connectivity;
pub mod door;
pub mod machine;
pub mod migration;
pub mod outage;
pub mod probe;
#[cfg(test)]
mod tests;
