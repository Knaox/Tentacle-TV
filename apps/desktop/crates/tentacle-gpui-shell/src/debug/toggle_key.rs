//! La TOUCHE qui ouvre et ferme le menu, telle que le texte la dit (H-20).
//!
//! Le raccourci est F9, comme la référence. Mais sur un clavier de Mac, la rangée du haut est d'office
//! celle des touches MULTIMÉDIA : F9 seule est « piste suivante », que le système garde pour lui et que
//! l'app ne reçoit jamais ; la vraie touche est alors fn + F9. Le réglage « Utiliser les touches F1,
//! F2, etc. comme touches de fonction standard » (Réglages Système › Clavier,
//! `com.apple.keyboard.fnState` du domaine global) inverse les deux. Le texte lit ce réglage : il ne
//! promet jamais une touche qui ne fait rien.

/// La touche à dire : « fn F9 » sur un Mac aux touches multimédia, « F9 » ailleurs.
pub(super) fn label() -> &'static str {
    label_for(media_keys_first())
}

/// PUR, testé : le libellé selon que la rangée du haut donne d'abord le multimédia.
fn label_for(media_first: bool) -> &'static str {
    if media_first { "fn F9" } else { "F9" }
}

/// La rangée du haut donne-t-elle d'abord les touches multimédia ? (macOS : vrai sauf réglage contraire.)
fn media_keys_first() -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        use objc2_foundation::NSString;
        // SÛRETÉ : deux messages publics de Foundation ; les réglages standard sont un singleton qui
        // vit autant que l'app, et leur liste de recherche comprend le domaine global.
        unsafe {
            let defaults: *mut AnyObject = msg_send![class!(NSUserDefaults), standardUserDefaults];
            if defaults.is_null() {
                return true;
            }
            let key = NSString::from_str("com.apple.keyboard.fnState");
            let standard: bool = msg_send![defaults, boolForKey: &*key];
            !standard
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::label_for;

    #[test]
    fn un_mac_aux_touches_multimedia_dit_fn() {
        assert_eq!(label_for(true), "fn F9");
        assert_eq!(label_for(false), "F9");
    }
}
