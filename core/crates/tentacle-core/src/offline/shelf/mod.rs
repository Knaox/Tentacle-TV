//! « SUR CET APPAREIL » et l'accueil hors ligne : ce que ces pages montrent, décidé ici une fois pour tous
//! les écrans. Les règles (`rates`, `lot`, `outlook`, `cards`, `kept`) sont pures et servent aussi le bureau ;
//! `watch` retient ce que le moteur mesure d'un transfert à l'autre ; `device` et `home` en font une page
//! entière, en une réponse ; `live` et `live_publish`, le suivi en direct d'un lot.
//!
//! Une réponse porte des nombres, des états et des tailles écrites ; jamais une phrase : chaque app a ses
//! mots, et le mobile n'écrit pas « téléchargement ».

pub mod cards;
pub mod device;
pub mod follow;
pub mod home;
pub mod kept;
pub mod live;
pub mod live_publish;
pub mod lot;
pub mod outlook;
pub mod queue;
pub mod rates;
pub mod ready;
pub mod ready_batch;
#[cfg(test)]
pub(crate) mod testing;
pub mod watch;

#[cfg(test)]
mod tests;
