//! « SUR CET APPAREIL » et l'accueil hors ligne : ce que ces pages montrent, décidé ici une fois pour tous
//! les écrans. Les règles (`rates`, `lot`, `outlook`, `cards`, `kept`) sont pures et servent aussi le bureau ;
//! `watch` retient ce que le moteur mesure d'un transfert à l'autre ; `device` et `home` en font une page
//! entière, en une réponse ; `live`, `live_publish` et `follow`, le suivi en direct d'un lot ; `ready_batch`, quand
//! annoncer ce qui est prêt.
//!
//! Une réponse porte des nombres, des états, des tailles écrites, et QUELLE phrase dire (`words`) ; jamais son texte :
//! chaque app a ses mots (`follow` remplit ceux qu'elle donne), et le mobile n'écrit pas « téléchargement ».

pub mod art;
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
pub mod words;

#[cfg(test)]
mod tests;
