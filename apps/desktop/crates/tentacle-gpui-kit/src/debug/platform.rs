//! Ce qui EXISTE sur ce système — la seule règle qui décide de ce que le menu de débogage montre.
//!
//! Une option dit ce dont elle a BESOIN (`Need`) ; `DebugContext::has` répond d'après les TRAITS de
//! la plateforme (`PlatformTraits`) et l'état de la lecture. Ce qui n'existe pas ici ne s'affiche
//! pas : ni ligne grisée, ni bascule sans effet. PUR (testé par plateforme) : les traits ne se
//! lisent du système qu'à UN endroit (`PlatformTraits::of_this_process`) — jamais un `cfg!` dans
//! une vue ni dans une zone.

/// Le système d'exploitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Windows,
    Linux,
}

impl Os {
    pub fn label(self) -> &'static str {
        match self {
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
            Self::Linux => "Linux",
        }
    }
}

/// Comment l'INTERFACE se capture en PNG.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiCapture {
    /// Aucun moyen dans ce binaire, sur ce système.
    #[default]
    None,
    /// Le rendu relu du GPU, sans écran (`Window::render_to_image` : macOS, fonction `bench`). La
    /// vidéo, une couche SOUS la fenêtre, n'y entre pas.
    Offscreen,
    /// L'outil de capture du bureau (Linux, KDE : `spectacle`) : la fenêtre telle que le
    /// compositeur la compose — la vidéo y entre.
    Compositor,
}

/// Les traits de la plateforme : ce que ce système (et ce binaire) sait faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformTraits {
    pub os: Os,
    /// Linux : la session est Wayland (sinon X11).
    pub wayland: bool,
    /// Linux : le bureau est GNOME (pas de `layer-shell` : pas de PiP en superposition).
    pub gnome: bool,
    /// Le verre natif se pose ici (macOS 26, pas coupé au lancement).
    pub native_glass: bool,
    /// Un écran dont le HDR se BASCULE (Windows, écran capable) : ailleurs, aucun interrupteur.
    pub hdr_switch: bool,
    pub ui_capture: UiCapture,
}

impl PlatformTraits {
    /// Un système nu : rien d'optionnel (les essais partent de là).
    pub const fn bare(os: Os) -> Self {
        Self {
            os,
            wayland: false,
            gnome: false,
            native_glass: false,
            hdr_switch: false,
            ui_capture: UiCapture::None,
        }
    }

    /// Les traits lus du système, UNE fois (le seul endroit où le système d'exploitation se lit) :
    /// l'OS et la session. Le verre, l'interrupteur HDR et la capture sont posés par qui les tient
    /// (`debug::update_platform`).
    pub fn of_this_process() -> Self {
        let os = if cfg!(target_os = "macos") {
            Os::MacOs
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Linux
        };
        let mut traits = Self::bare(os);
        if os == Os::Linux {
            traits.wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty());
            traits.gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|value| is_gnome(&value));
        }
        traits
    }

    /// La coquille qui répond, pour l'en-tête et le rapport : « GPUI · Linux (Wayland) ».
    pub fn shell_label(&self) -> String {
        match (self.os, self.wayland) {
            (Os::Linux, true) => "GPUI · Linux (Wayland)".to_owned(),
            (Os::Linux, false) => "GPUI · Linux (X11)".to_owned(),
            (os, _) => format!("GPUI · {}", os.label()),
        }
    }
}

/// `XDG_CURRENT_DESKTOP` (« ubuntu:GNOME », « KDE ») nomme-t-il GNOME ?
fn is_gnome(desktop: &str) -> bool {
    desktop.split(':').any(|part| part.eq_ignore_ascii_case("gnome"))
}

/// L'écran de la fenêtre est-il en HDR ? Le TROISIÈME témoin du verdict (après la source et la
/// sortie de mpv) : sous Wayland comme sous Windows, mpv peut transmettre du PQ à un écran resté en
/// SDR — le bureau le ramène alors en SDR, et ce n'est plus du HDR à l'écran. Posé par qui sait le
/// lire (`debug::set_screen_hdr`) ; ce qui ne se lit pas vaut INCONNU, jamais « non ».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScreenHdr {
    On,
    Off,
    #[default]
    Unknown,
}

/// Ce dont une option (une action, une ligne du diagnostic) a besoin pour EXISTER.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Le verre natif (`NSGlassEffectView`) : macOS 26.
    NativeGlass,
    /// L'interrupteur HDR de l'écran : Windows, écran capable.
    HdrSwitch,
    /// Une capture de l'interface en PNG, par l'un ou l'autre moyen.
    UiCapture,
    /// La vidéo se montre ici — partout depuis le 06/12/2026 (sous X11, peinte par GPUI).
    Video,
    /// Une sortie vidéo qui PEUT être HDR (le passthrough a un sens) : tout sauf Linux sous X11
    /// (X.Org n'a pas de HDR ; mpv y ramène tout en SDR).
    HdrOutput,
    /// La couche Metal du lecteur et sa plage étendue (EDR) : macOS.
    MetalLayer,
    /// La sous-surface Wayland du lecteur (`wlhostvk`) : Linux, Wayland.
    WaylandVideo,
    /// L'image de mpv PEINTE par GPUI (API de rendu OpenGL, `linux_render.rs`) : Linux, X11.
    PaintedVideo,
    /// Le PiP en superposition (`layer-shell`) : Linux, Wayland, hors GNOME.
    LayerShell,
    /// La cible DirectComposition du lecteur : Windows.
    DirectComposition,
    /// Les relevés du noyau (`/proc`) : Linux.
    ProcFs,
    /// Un lecteur à lire : une lecture en cours (la scène, ou la page d'essai).
    Playback,
    /// La SCÈNE du lecteur joue (sa séance, ses écrans de panne) — pas la page d'essai.
    StagePlayback,
}

impl Need {
    /// Ce besoin tient-il à la lecture (et non au système) ?
    pub fn is_playback(self) -> bool {
        matches!(self, Self::Playback | Self::StagePlayback)
    }
}

/// Ce que la règle reçoit : les traits de la plateforme, et l'état de la lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugContext {
    pub platform: PlatformTraits,
    /// Un lecteur à lire existe (scène ou page d'essai).
    pub playing: bool,
    /// La scène du lecteur joue.
    pub on_stage: bool,
}

impl DebugContext {
    pub const fn idle(platform: PlatformTraits) -> Self {
        Self {
            platform,
            playing: false,
            on_stage: false,
        }
    }

    /// LA règle : ce besoin est-il satisfait ici, maintenant ?
    pub fn has(&self, need: Need) -> bool {
        let p = &self.platform;
        match need {
            Need::NativeGlass => p.os == Os::MacOs && p.native_glass,
            Need::HdrSwitch => p.os == Os::Windows && p.hdr_switch,
            Need::UiCapture => p.ui_capture != UiCapture::None,
            Need::Video => true,
            Need::HdrOutput => p.os != Os::Linux || p.wayland,
            Need::MetalLayer => p.os == Os::MacOs,
            Need::WaylandVideo => p.os == Os::Linux && p.wayland,
            Need::PaintedVideo => p.os == Os::Linux && !p.wayland,
            Need::LayerShell => p.os == Os::Linux && p.wayland && !p.gnome,
            Need::DirectComposition => p.os == Os::Windows,
            Need::ProcFs => p.os == Os::Linux,
            Need::Playback => self.playing,
            Need::StagePlayback => self.on_stage,
        }
    }

    /// Tous ces besoins tiennent-ils ? (Aucun besoin : toujours.)
    pub fn has_all(&self, needs: &[Need]) -> bool {
        needs.iter().all(|need| self.has(*need))
    }

    /// Ces besoins tiendraient-ils PENDANT une lecture sur la scène ? (Ce qui ne manque que d'une
    /// lecture se compte — « 5 options de plus pendant une lecture » —, le reste n'existe pas ici.)
    pub fn waits_for_playback(&self, needs: &[Need]) -> bool {
        !self.has_all(needs) && needs.iter().all(|need| need.is_playback() || self.has(*need))
    }
}

#[cfg(test)]
mod tests;
