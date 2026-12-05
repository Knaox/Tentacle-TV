//! La LECTURE des titres gardés et ce qui l'entoure, éprouvées PAR LA PORTE :
//! la source locale, la progression, la purge des titres vus, la file des
//! rapports et son drain, le rapprochement avec le serveur, la photo de
//! session et les réglages de la base, les side-cars de sous-titres — sur le banc du
//! moteur (base et disque en mémoire, réseau de doublure, horloge qu'on avance).

mod keep;
pub(super) mod kit;
mod playback;
mod profile;
mod purge;
mod reconcile;
mod settle;
mod store;
mod subtitles;
mod sync;
mod watched;
