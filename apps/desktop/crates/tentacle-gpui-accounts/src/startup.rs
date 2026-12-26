//! L'ORDRE DES FENÊTRES DU DÉMARRAGE (la proposition du code PIN, l'affiche d'invitation, les nouveautés,
//! l'invitation de la galerie) : la file est au MOTEUR (`family/startup`). Ici, qui n'a pas encore
//! tranché, et la relance de celle qui passe devant.
use gpui::App;
use tentacle_client::{StartupWindow, startup_ahead};

/// Les fenêtres qui n'ont pas encore tranché.
fn busy(cx: &App) -> Vec<StartupWindow> {
    [
        (crate::pin_suggest::decided(cx), StartupWindow::FamilyPin),
        (crate::family_invite::decided(cx), StartupWindow::Family),
        (crate::whats_new::decided(cx), StartupWindow::WhatsNew),
    ]
    .into_iter()
    .filter_map(|(decided, window)| (!decided).then_some(window))
    .collect()
}

/// Une fenêtre passe avant `me` : elle se repose la question (elle s'était écartée pendant un rideau, et
/// personne d'autre ne la relancerait) ; tranchée, elle rend la main. Vrai : `me` attend.
pub fn yields(me: StartupWindow, cx: &mut App) -> bool {
    match startup_ahead(false, me, &busy(cx)) {
        Some(StartupWindow::FamilyPin) => crate::pin_suggest::consider(cx),
        Some(StartupWindow::Family) => crate::family_invite::consider(cx),
        Some(StartupWindow::WhatsNew) => crate::whats_new::consider(cx),
        _ => return false,
    }
    true
}
