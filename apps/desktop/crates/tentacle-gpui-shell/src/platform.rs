//! Ce que le PROCESSUS règle avant tout le reste (avant tout autre fil) : la graisse du texte de la
//! référence (`font_smoothing`) et le pilote Vulkan.
//!
//! macOS : le pilote Vulkan est CELUI DU PAQUET, et lui seul. libplacebo (mpv) passe par le
//! chargeur Vulkan, qui cherche ses pilotes dans le paquet PUIS dans les dossiers du système : sur
//! un Mac où Homebrew a `molten-vk`, il chargeait les deux MoltenVK. `VK_DRIVER_FILES` nomme le
//! manifeste du paquet : le chargeur n'en lit alors aucun autre. Repris de
//! `tentacle-desktop/src/video/vulkan_driver.rs`.

/// À appeler EN PREMIER dans `main` (aucun autre fil ne lit encore l'environnement).
pub fn prepare_process() {
    #[cfg(target_os = "macos")]
    font_smoothing::disable_for_this_app();
    pin_bundled_vulkan();
    // X11 : une échelle que GPUI ne lit pas le ferait paniquer à l'ouverture (`x11_scale.rs`).
    #[cfg(target_os = "linux")]
    crate::x11_scale::sanitize();
}

/// La GRAISSE du texte de la référence : la page de CEF est en `-webkit-font-smoothing:
/// antialiased` (`body.antialiased`). GPUI, lui, ÉPAISSIT les glyphes comme CoreGraphics dès que le
/// lissage des polices est permis — tout texte clair sortait plus gras et plus blanc que CEF
/// (relevé de `comptes` : un lien d'accent à 229,140,240 chez nous, 191,128,207 chez CEF). GPUI ne
/// lit que la préférence `AppleFontSmoothing` de l'APPLICATION courante : on la pose à 0 pour
/// cette app, avant le premier texte — le réglage du système de l'utilisateur n'est pas touché.
#[cfg(target_os = "macos")]
mod font_smoothing {
    use std::ffi::{c_char, c_void};

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFPreferencesCurrentApplication: *const c_void;
        fn CFPreferencesSetAppValue(key: *const c_void, value: *const c_void, application: *const c_void);
        fn CFStringCreateWithCString(allocator: *const c_void, text: *const c_char, encoding: u32) -> *const c_void;
        fn CFNumberCreate(allocator: *const c_void, kind: isize, value: *const c_void) -> *const c_void;
        fn CFRelease(object: *const c_void);
    }

    const UTF8: u32 = 0x0800_0100;
    const SINT32: isize = 3;

    pub(super) fn disable_for_this_app() {
        let zero: i32 = 0;
        // SAFETY : fonctions publiques de CoreFoundation ; chaque objet créé ici est relâché ici.
        unsafe {
            let key = CFStringCreateWithCString(std::ptr::null(), c"AppleFontSmoothing".as_ptr(), UTF8);
            let value = CFNumberCreate(std::ptr::null(), SINT32, (&raw const zero).cast());
            if !key.is_null() && !value.is_null() {
                CFPreferencesSetAppValue(key, value, kCFPreferencesCurrentApplication);
            }
            if !value.is_null() {
                CFRelease(value);
            }
            if !key.is_null() {
                CFRelease(key);
            }
        }
    }
}

/// macOS : le pilote Vulkan du paquet. Sans paquet (binaire de développement) ou si l'utilisateur a
/// déjà nommé un pilote : rien.
fn pin_bundled_vulkan() {
    #[cfg(target_os = "macos")]
    {
        if std::env::var_os("VK_DRIVER_FILES").is_some() || std::env::var_os("VK_ICD_FILENAMES").is_some() {
            return;
        }
        let manifest = std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.join("../Resources/vulkan/icd.d/MoltenVK_icd.json")))
            .filter(|manifest| manifest.is_file());
        let Some(manifest) = manifest else { return };
        // SAFETY : appelée au tout début de `main`, avant l'environnement tokio et la fenêtre —
        // aucun autre fil ne lit l'environnement à cet instant.
        unsafe {
            std::env::set_var("VK_DRIVER_FILES", &manifest);
            // L'ancien nom, pour un chargeur d'avant la 1.3.207.
            std::env::set_var("VK_ICD_FILENAMES", &manifest);
        }
    }
}

/// « Réduire les animations » (Réglages Système › Accessibilité › Affichage) — macOS seulement.
/// `TENTACLE_REDUCE_MOTION=1` l'impose, pour un banc.
pub fn reduce_motion() -> bool {
    if std::env::var("TENTACLE_REDUCE_MOTION").is_ok_and(|asked| asked == "1") {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        // SÛRETÉ : deux messages publics d'AppKit, sans argument ; l'espace de travail est un
        // singleton qui vit autant que l'app.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            if workspace.is_null() {
                return false;
            }
            msg_send![workspace, accessibilityDisplayShouldReduceMotion]
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// « Réduire les animations » et le mode d'ÉCONOMIE D'ÉNERGIE du système (M-8) suivis EN DIRECT, comme
/// `prefers-reduced-motion` dans CEF : relus toutes les deux secondes (un message d'AppKit, une valeur
/// que GPUI tient à jour) ; un changement redessine. `TENTACLE_POWER_MODE=low` (ou `normal`) impose
/// le mode, pour un banc.
pub fn follow_reduce_motion(cx: &mut gpui::App) {
    let read = |cx: &gpui::App| (reduce_motion(), power_saving(cx));
    let mut last = read(cx);
    apply_calm(last);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
            let now = cx.update(|cx| read(cx));
            if now != last {
                last = now;
                apply_calm(now);
                cx.update(|cx| cx.refresh_windows());
            }
        }
    })
    .detach();
}

fn apply_calm((reduce, saving): (bool, bool)) {
    use tentacle_gpui_kit::device;
    if saving != device::power_saving() {
        log::info!("économie d'énergie : {}", if saving { "active" } else { "coupée" });
    }
    device::set_reduced_motion(reduce);
    device::set_power_saving(saving);
}

/// Le système est-il en économie d'énergie ? GPUI le lit sur les trois systèmes (`PowerMode::LowPower`).
fn power_saving(cx: &gpui::App) -> bool {
    match std::env::var("TENTACLE_POWER_MODE").as_deref() {
        Ok("low") => true,
        Ok("normal") => false,
        _ => cx.power_mode() == gpui::PowerMode::LowPower,
    }
}

/// L'icône de la marque dans le Dock et le sélecteur d'apps (F-10), posée à l'exécution : un
/// binaire lancé hors de son paquet (`cargo run`) n'en a sinon aucune. Dans le paquet, la même
/// que son `CFBundleIconFile`. Jamais dans un banc (`background` : l'app n'a pas de Dock).
/// L'icône est celle que `brand/generate-icons.py` écrit pour la coquille CEF, jamais redessinée.
pub fn set_app_icon(background: bool) {
    #[cfg(target_os = "macos")]
    {
        use objc2::rc::{Allocated, Retained};
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        static ICON: &[u8] = include_bytes!("../../../packaging/icons/icon.icns");
        if background {
            return;
        }
        // SÛRETÉ : messages publics de Foundation et d'AppKit, sur le fil principal (appelé dans
        // `Application::run`) ; les octets sont statiques, `NSData` les recopie.
        unsafe {
            let data: *mut AnyObject = msg_send![
                class!(NSData),
                dataWithBytes: ICON.as_ptr().cast::<std::ffi::c_void>(),
                length: ICON.len()
            ];
            if data.is_null() {
                return;
            }
            let image: Allocated<AnyObject> = msg_send![class!(NSImage), alloc];
            let image: Option<Retained<AnyObject>> = msg_send![image, initWithData: data];
            let Some(image) = image else {
                return;
            };
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if !app.is_null() {
                let _: () = msg_send![app, setApplicationIconImage: &*image];
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = background;
}

/// L'icône de la FENÊTRE sous Linux : `_NET_WM_ICON`, que GPUI ne pose que sous X11 (Wayland relie la
/// fenêtre à son `.desktop` par l'`app_id`). Sans elle, un gestionnaire X11 qui ne lit pas les `.desktop`
/// (openbox, xfwm4, i3…) montrait l'icône générique dans la barre de titre, la barre des tâches et
/// Alt+Tab. L'icône 128 px que `brand/generate-icons.py` écrit pour le bureau, jamais redessinée ;
/// décodée une fois au lancement (~1 ms). `None` ailleurs, ou si le PNG ne se lit pas.
pub fn window_icon() -> Option<std::sync::Arc<image::RgbaImage>> {
    #[cfg(target_os = "linux")]
    {
        static ICON: &[u8] = include_bytes!("../../../packaging/icons/128x128.png");
        image::load_from_memory_with_format(ICON, image::ImageFormat::Png)
            .ok()
            .map(|icon| std::sync::Arc::new(icon.into_rgba8()))
    }
    #[cfg(not(target_os = "linux"))]
    None
}

#[cfg(test)]
mod tests {
    /// L'icône de la fenêtre se décode, carrée, à la taille que la marque écrit (Linux seulement).
    #[test]
    fn window_icon_decodes_on_linux_only() {
        let icon = super::window_icon();
        if cfg!(target_os = "linux") {
            let icon = icon.expect("128x128.png illisible");
            assert_eq!((icon.width(), icon.height()), (128, 128));
        } else {
            assert!(icon.is_none());
        }
    }
}
