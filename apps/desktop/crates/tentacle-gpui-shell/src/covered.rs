//! CE QUI NOUS RECOUVRE : la souris est-elle vraiment sur notre fenêtre ? macOS envoie ses mouvements à une fenêtre
//! même quand le Dock, une notification ou une autre app est par-dessus : l'affiche dessous se croyait survolée et
//! lançait sa bande-annonce. Windows et Linux, eux, disent la sortie : rien à demander.
use gpui::App;

pub fn install(cx: &mut App) {
    #[cfg(target_os = "macos")]
    tentacle_gpui_kit::front::set_probe(macos::click_would_be_ours, cx);
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::{MainThreadMarker, NSPoint};

    /// Un clic, là où est la souris, toucherait-il la fenêtre qui a le clavier ? Une question au système (de l'ordre
    /// du dixième de milliseconde) : posée au départ d'une bande-annonce, jamais à chaque mouvement.
    pub(super) fn click_would_be_ours() -> bool {
        if MainThreadMarker::new().is_none() {
            return true;
        }
        // SAFETY : messages publics d'AppKit, sur le fil principal (vérifié) ; `keyWindow` peut être nul.
        unsafe {
            let app: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
            let key: Option<Retained<AnyObject>> = msg_send![&*app, keyWindow];
            let Some(key) = key else { return false };
            let ours: isize = msg_send![&*key, windowNumber];
            let at: NSPoint = msg_send![class!(NSEvent), mouseLocation];
            let under: isize =
                msg_send![class!(NSWindow), windowNumberAtPoint: at, belowWindowWithWindowNumber: 0_isize];
            under == ours
        }
    }
}
