//! L'APERÇU d'une case d'EXTENSION — la case d'une vue déclarative (les demandes : Découvrir, Parcourir,
//! la recherche, une collection…) dont l'élément porte `subject` (« movie:603 » : un titre TMDB,
//! souvent hors bibliothèque ; `docs/EXTENSIONS-VUES.md` § 3 et § 5). Le jumeau, dans le bureau,
//! de `PosterPreview.tsx` de l'extension sous CEF — lui-même jumeau du survol de la bibliothèque : la
//! MÊME machine du moteur (délai réglé par l'utilisateur, plancher de l'intention, son des
//! aperçus, sortie), la MÊME mini-carte, le MÊME lecteur. Ce qui change : le flux se demande par
//! la clé TMDB (`trailerPreviewTitle`, serveur `trailers.preview`), et le bandeau porte ce que la
//! case dit (son plateau, son titre, ses faits, sa ligne d'état).
//!
//! Le volet pose `PreviewCard` autour de la case (`layer.rs`) ; la session (`session.rs`) vit tant
//! que la case est dessinée et porte la machine comme la carte de bibliothèque (`host.rs`).
mod engage;
mod layer;
mod leave;
mod mini;
mod rail;
mod session;
mod sound;
mod title;
mod tray;

pub use layer::PreviewCard;
pub use rail::rail_lead;
pub use session::{Ceiling, MiniContent, MiniStars};
pub use title::{TitleRef, title_of};
pub use tray::{MiniAct, MiniButton, MiniTone};
