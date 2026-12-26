//! La face du domaine sur la porte, rangée PAR SUJET : chaque sujet a ses
//! intentions, ses réponses et son aiguillage dans son fichier. Un sujet de
//! plus : un fichier ici, et une ligne dans `PlaybackIntent` / `PlaybackAnswer`
//! (`playback/mod.rs`). ⚠️ Les `type` traversent la porte : uniques dans tout
//! le domaine, jamais renommés.

pub mod address;
pub mod bitrate;
pub mod device;
pub mod open;
pub mod outage;
pub mod overlay;
pub mod plan;
pub mod problems;
pub mod quality;
pub mod recovery;
pub mod reports;
pub mod screen;
pub mod segments;
pub mod segments_load;
pub mod session;
pub mod still_watching;
pub mod tracking;
pub mod tracks;
pub mod watch;
