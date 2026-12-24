//! LE FONDU de la bande-annonce : l'image de la carte devient la vidéo, à sa première image, et le redevient. Rien
//! d'autre ne bouge sur la carte.
use std::time::Duration;

/// L'image cède à la vidéo.
pub const ENTER: Duration = Duration::from_millis(360);
/// Elle revient, un peu plus vite.
pub const EXIT: Duration = Duration::from_millis(220);
