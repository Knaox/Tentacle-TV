//! L'APERÇU de bande-annonce au survol (web, bureau) ou au focus (TV) — la
//! machine d'états PURE (`machine`), ses temps (`timing`), son état
//! (`state`), ce que la porte en rend (`door`), le rognage des bandes noires (`letterbox`). Le délai choisi par
//! l'utilisateur et le pas de chaque plateforme sont dans `discovery::trailers`.

pub mod door;
pub mod letterbox;
#[cfg(test)]
mod letterbox_tests;
pub mod machine;
pub mod placement;
pub mod state;
#[cfg(test)]
mod tests;
pub mod timing;
#[cfg(test)]
mod tv_tests;
