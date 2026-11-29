//! Banc en arrière-plan sur macOS : une app de banc ne doit JAMAIS garder le premier plan — Damien
//! est au Mac pendant les bancs.
//!
//! Le constat (24/11, `lsappinfo front` relevé cinq fois par seconde pendant un banc à deux apps) :
//! une app de banc est devenue l'app de devant une seconde, sans geste de personne. GPUI rend toute
//! app « régulière » au démarrage (le `LSUIElement` du paquet de banc n'y change rien : `lsappinfo`
//! la dit `Foreground`) et la fenêtre de banc est un panneau de niveau haut : quand l'app de devant
//! rend la main (une app quittée, une fenêtre fermée), macOS choisissait la nôtre.
//!
//! Deux gardes, posées une fois la fenêtre ouverte :
//! - l'app redevient ACCESSOIRE (ni Dock, ni sélecteur d'apps) — la politique « interdite » ne se
//!   prend pas : macOS cesse alors d'afficher la fenêtre, et GPUI ne dessine plus rien (essayé) ;
//! - si macOS l'active quand même, elle REND LA MAIN aussitôt : elle se cache (le système réactive
//!   l'app d'avant), puis se remontre sans s'activer.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSString};

/// Le temps laissé au système pour réactiver l'app d'avant, avant de remontrer la fenêtre (s).
const SHOW_AGAIN_AFTER_S: f64 = 0.3;

/// À appeler une fois la fenêtre de banc ouverte, sur le fil de l'interface. Sans effet hors d'un
/// banc en arrière-plan.
pub(crate) fn settle() {
    if !crate::hooks::background_bench() {
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let give_back = RcBlock::new(move |_note: NonNull<NSNotification>| {
        let Some(mtm) = MainThreadMarker::new() else { return };
        // Le journal du banc le dit : une garde qui joue est un constat à relever.
        eprintln!("[banc] activée par macOS : l'app de banc rend la main");
        let app = NSApplication::sharedApplication(mtm);
        app.hide(None);
        // SAFETY : `unhideWithoutActivation` est une méthode sans argument de `NSApplication`,
        // rappelée par la boucle du fil de l'interface ; l'app vit autant que le processus.
        let _: () = unsafe {
            msg_send![&*app, performSelector: sel!(unhideWithoutActivation), withObject: std::ptr::null::<AnyObject>(), afterDelay: SHOW_AGAIN_AFTER_S]
        };
    });
    let name = NSString::from_str("NSApplicationDidBecomeActiveNotification");
    // SAFETY : le bloc ne capture rien ; l'observateur vit autant que le processus (jamais retiré).
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(&name),
            None,
            None,
            &give_back,
        )
    };
    std::mem::forget(observer);
}
