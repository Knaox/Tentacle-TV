//! LE MUR : une bibliothèque ou une liste telle qu'elle se RANGE et se parcourt. Ce que Jellyfin ne sait pas
//! faire se fait ici, une fois pour toutes les apps :
//! - `sort` : les tris offerts, la COULEUR, les goûts ; le dernier choisi, par bibliothèque ;
//! - `arrange` : l'arc-en-ciel, d'après le ton des affiches (`appearance::picture`) ; `ribbon` : son spectre ;
//! - `pick` : « Au hasard » ; `evening` : « Lancer la soirée » ; `series_now` : la série en cours ;
//! - `marks` : ce que le bord de l'écran dit d'un autre tri, lettres ou décennies ;
//! - `row` : ce qu'une ligne de liste dit d'un titre ;
//! - `order`, `kept` : l'ordre d'un mur déjà montré, et celui qui se retrouve au lancement suivant ;
//! - `view` : ce qui se montre d'abord, et ce qui se demande ensuite ;
//! - `tile`, `page`, `list` : la même chose en TUILES légères, pour un téléphone et ses milliers de titres.
//!
//! Le bureau appelle les règles pures en fonction et garde ses propres cartes ; un téléphone passe par la porte.
pub mod arrange;
pub mod door;
pub mod evening;
pub mod kept;
pub mod languages;
pub mod list;
pub mod listed;
pub mod marks;
pub mod order;
pub mod page;
pub mod pick;
pub mod ribbon;
pub mod row;
pub mod series_now;
pub mod sort;
#[cfg(test)]
mod tests;
pub mod tile;
pub mod view;
