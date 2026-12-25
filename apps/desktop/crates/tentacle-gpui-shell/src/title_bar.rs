//! LA BARRE DE TITRE DE WINDOWS aux couleurs de l'app.
//!
//! macOS la fond dans la page (`appears_transparent`). Sous Windows elle est celle du système : claire si Windows est en
//! clair, quel que soit le thème de l'app — une bande blanche au-dessus d'une page sombre. DWM sait la peindre
//! (Windows 11 : le fond, le titre, le liseré) ou au moins l'assombrir (Windows 10). La racine l'accorde à chaque
//! image ; rien ne part tant que rien n'a changé. Un film à l'écran, un thème choisi : elle suit le même passage que
//! la page. Le lecteur : noire, comme l'image.
use gpui::{Rgba, Window};

/// Une couleur de Win32 (`COLORREF` : `0x00BBGGRR`), sans opacité.
fn color_ref(color: Rgba) -> u32 {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    channel(color.r) | channel(color.g) << 8 | channel(color.b) << 16
}

/// Ce que la barre porte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Dress {
    /// Les boutons du système : clairs sur une barre sombre.
    dark: bool,
    back: u32,
    text: u32,
}

/// PUR : l'habit d'une barre sur ce fond. `text` : l'encre de la page, qui n'y serait plus lisible sur le noir du lecteur.
fn dress(back: Option<Rgba>, text: Rgba) -> Dress {
    let Some(back) = back else {
        return Dress {
            dark: true,
            back: 0,
            text: 0x00FF_FFFF,
        };
    };
    Dress {
        // La clarté perçue (Rec. 709) : au-dessus de la moitié, des boutons noirs.
        dark: 0.2126 * back.r + 0.7152 * back.g + 0.0722 * back.b < 0.5,
        back: color_ref(back),
        text: color_ref(text),
    }
}

/// Accorde la barre de `window` : `back`, l'aplat de la page, ou rien (la scène du lecteur). Sans effet ailleurs que
/// sous Windows.
pub(crate) fn follow(back: Option<Rgba>, text: Rgba, window: &Window) {
    let dress = dress(back, text);
    #[cfg(windows)]
    windows_bar::wear(dress, window);
    #[cfg(not(windows))]
    let _ = (dress, window);
}

#[cfg(windows)]
mod windows_bar {
    use std::cell::Cell;

    use gpui::Window;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE,
        DwmSetWindowAttribute,
    };

    use super::Dress;

    thread_local! {
        /// L'habit porté : une seule fenêtre a une barre de titre à nous.
        static WORN: Cell<Option<Dress>> = const { Cell::new(None) };
    }

    pub(super) fn wear(dress: Dress, window: &Window) {
        if WORN.get() == Some(dress) {
            return;
        }
        let Some(hwnd) = crate::background_windows::hwnd_of(window).map(|raw| HWND(raw as *mut _)) else {
            return;
        };
        for (what, value) in [
            (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(dress.dark)),
            (DWMWA_CAPTION_COLOR, dress.back),
            (DWMWA_TEXT_COLOR, dress.text),
            (DWMWA_BORDER_COLOR, dress.back),
        ] {
            set(hwnd, what, value);
        }
        WORN.set(Some(dress));
    }

    /// Windows 10 refuse les trois couleurs : la barre y est seulement sombre ou claire.
    fn set(hwnd: HWND, what: DWMWINDOWATTRIBUTE, value: u32) {
        // SÛRETÉ : la fenêtre vivante qu'on dessine ; DWM lit quatre octets dans l'entier prêté.
        let _ = unsafe { DwmSetWindowAttribute(hwnd, what, (&raw const value).cast(), size_of::<u32>() as u32) };
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Rgba, rgb};

    use super::{color_ref, dress};

    #[test]
    fn win32_reads_blue_first() {
        assert_eq!(color_ref(rgb(0x12_34_56)), 0x0056_3412);
        // Hors bornes (un passage de couleurs qui déborde) : jamais un octet du voisin.
        let wild = Rgba {
            r: 1.4,
            g: -0.2,
            b: 0.5,
            a: 0.3,
        };
        assert_eq!(color_ref(wild), 0x0080_00FF);
    }

    #[test]
    fn the_system_buttons_stay_readable_on_every_page() {
        assert!(dress(Some(rgb(0x0B_08_12)), rgb(0xFF_FF_FF)).dark);
        assert!(!dress(Some(rgb(0xF7_F5_FB)), rgb(0x18_12_20)).dark);
        // Le lecteur : noire, écrite en blanc, même quand l'app est en clair.
        let stage = dress(None, rgb(0x18_12_20));
        assert!(stage.dark);
        assert_eq!((stage.back, stage.text), (0, 0x00FF_FFFF));
    }
}
