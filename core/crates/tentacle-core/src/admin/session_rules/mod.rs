//! Les règles du tableau de bord des sessions (`packages/shared/src/adminSessions/`)
//! que la page lit : mises en forme, explication de la lecture, application,
//! retour des commandes.

pub mod app;
pub mod explain;
pub mod feedback;
pub mod format;
#[cfg(test)]
mod tests;
