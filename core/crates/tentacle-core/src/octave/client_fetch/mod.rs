//! Les REQUÊTES DÉLÉGUÉES (`clientFetch`) — une extension décrit une requête
//! HTTP, l'appareil l'exécute depuis SA connexion (la sienne est permise là où
//! celle du serveur ne l'est pas), dans les bornes que l'extension a DÉCLARÉES.
//! Le contrat est générique (`runtime.clientFetch`, `plugin:clientFetch`) : le
//! cœur ne nomme aucune extension ni aucune source.
//!
//! - `policy` : le manifeste, l'adresse et la requête permis (parité avec
//!   `packages/shared/src/plugins/pluginClientFetch.ts`) ;
//! - `quota` : le plafond de l'appareil, par extension ;
//! - `direct_source` : le flux qu'une requête déléguée a obtenu, lu en direct
//!   par le moteur audio de l'hôte, le serveur en repli ;
//! - `run` : l'exécution, redirections suivies et revalidées PAR LE CŒUR ;
//! - `agent` : le canal de l'appareil écouté, la réponse rendue au serveur.
//!
//! Natif seulement : un navigateur ne joint pas un hôte tiers pour une
//! extension (CORS), le web reste servi par le serveur.

pub mod agent;
pub mod direct_source;
pub mod policy;
pub mod quota;
pub mod run;

#[cfg(test)]
mod agent_tests;
#[cfg(test)]
mod tests;
