//! Ce que la fenêtre prête au lecteur : son ancre native (là où ranger la surface de mpv, sous la
//! vue de GPUI) et un cœur de mpv neuf, branché sur le canal d'évènements du lecteur qui le demande.

use futures_channel::mpsc::UnboundedSender;

use super::mpv::{CoreError, MpvCore, MpvEvent};
use super::surface::VideoSurface;

#[derive(Clone)]
pub struct SurfaceHost {
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    anchor: Option<super::surface::WindowAnchor>,
    events: Option<UnboundedSender<(u64, MpvEvent)>>,
}

impl SurfaceHost {
    /// À créer sur le fil de l'interface, pour la fenêtre où la vidéo doit paraître.
    pub fn new(window: &gpui::Window) -> Self {
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        let _ = window;
        // Linux : la carte où GPUI dessine cette fenêtre — mpv dessinera et décodera sur la même.
        #[cfg(target_os = "linux")]
        super::gpu_choice::remember(window);
        Self {
            #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
            anchor: super::surface::WindowAnchor::of(window),
            events: None,
        }
    }

    /// Le canal du lecteur qui tient cet hôte (un par lecteur).
    pub(crate) fn set_events(&mut self, tx: UnboundedSender<(u64, MpvEvent)>) {
        self.events = Some(tx);
    }

    /// La vue de GPUI de la fenêtre principale (macOS) : le PiP s'ancre à sa fenêtre.
    #[cfg(target_os = "macos")]
    pub(crate) fn main_view(&self) -> Option<objc2::rc::Retained<objc2_app_kit::NSView>> {
        self.anchor.as_ref().map(|anchor| anchor.view())
    }

    /// Bancs : l'ordre des vues natives de la fenêtre, et son état vu du système.
    pub fn stacking(&self) -> String {
        #[cfg(target_os = "macos")]
        return self.anchor.as_ref().map(|a| a.stacking()).unwrap_or_default();
        #[cfg(not(target_os = "macos"))]
        String::new()
    }

    pub fn window_state(&self) -> String {
        #[cfg(target_os = "macos")]
        return self.anchor.as_ref().map(|a| a.window_state()).unwrap_or_default();
        #[cfg(not(target_os = "macos"))]
        String::new()
    }

    /// Le PiP est-il possible ici ? Linux : sous Wayland, si le compositeur sait les fenêtres en
    /// superposition (KDE, wlroots — pas GNOME) ; la vidéo peinte par GPUI (X11), toujours — une
    /// carte dans la page (`pip/inpage.rs`).
    pub fn pip_possible(&self) -> bool {
        #[cfg(target_os = "linux")]
        return match self.anchor.as_ref().filter(|_| linux_subsurface()) {
            Some(anchor) => anchor.layer_shell(),
            None => true,
        };
        #[cfg(not(target_os = "linux"))]
        cfg!(any(target_os = "macos", windows))
    }

    /// La fenêtre principale (Windows) : le PiP s'ancre à elle, sa place en part.
    #[cfg(windows)]
    pub(crate) fn main_anchor(&self) -> Option<super::surface::WindowAnchor> {
        self.anchor
    }

    pub(crate) fn create_surface(&self) -> Option<Box<dyn VideoSurface>> {
        // Mac Intel : la couche OpenGL (sa libmpv n'a ni Vulkan ni MoltenVK) ; Apple Silicon : Metal.
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        {
            let surface = super::surface::MacGlSurface::create(self.anchor.as_ref()?)?;
            Some(Box::new(surface))
        }
        #[cfg(all(target_os = "macos", not(target_arch = "x86_64")))]
        {
            let surface = super::surface::MacSurface::create(self.anchor.as_ref()?)?;
            Some(Box::new(surface))
        }
        #[cfg(windows)]
        {
            let surface = super::surface::WinSurface::create(self.anchor.as_ref()?)?;
            Some(Box::new(surface))
        }
        // Linux, Wayland : la sous-surface, si la libmpv chargée sait y dessiner (`wlhostvk`, le
        // fork) — celle d'une distribution ne le sait pas. Sinon (X11, ou cette libmpv-là) : l'image
        // de l'API de rendu de mpv, peinte par GPUI (`surface/linux_render.rs`).
        #[cfg(target_os = "linux")]
        {
            if let Some(anchor) = self.anchor.as_ref().filter(|_| linux_subsurface()) {
                let surface = super::surface::WaylandSurface::create(anchor)?;
                return Some(Box::new(surface));
            }
            Some(Box::new(super::surface::RenderSurface::create()))
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        None
    }

    /// Un cœur de mpv neuf ; ses évènements partent étiquetés `generation` (un cœur remplacé
    /// se tait : ses évènements tardifs s'écartent).
    pub(crate) fn create_core(&self, generation: u64, observed: &[&str]) -> Result<MpvCore, CoreError> {
        let mut options = super::options::init_options(crate::hooks::silent());
        // Banc des sauts (I-1) : une VRAIE sortie son (son horloge, sa latence), en sourdine et à
        // volume nul — `TENTACLE_BENCH_AO=coreaudio`. Rien n'est audible ; le son du Mac n'est pas touché.
        if let Some(ao) = crate::hooks::bench_var("TENTACLE_BENCH_AO").and_then(|v| v.into_string().ok()) {
            let ao: &'static str = Box::leak(ao.into_boxed_str());
            options.retain(|(name, _)| !matches!(*name, "ao" | "mute" | "volume"));
            options.extend([("ao", ao), ("mute", "yes"), ("volume", "0")]);
        }
        // Ce que le décodage pose en plus (Linux, pilote NVIDIA : pas de H.264 matériel, un logiciel
        // économe). Ici et non dans `init_options` : l'aperçu des cartes, qui en hérite, garde les siens.
        options.extend_from_slice(crate::hardware_decoding::mpv_decoding_options());
        for (name, value) in bench_overrides() {
            options.retain(|(known, _)| known != name);
            options.push((name, value));
        }
        let tx = self.events.clone().ok_or(CoreError::Mpv(-1))?;
        MpvCore::create(&options, observed, generation, tx)
    }
}

/// Linux, Wayland : la vidéo va-t-elle dans la sous-surface (la libmpv du fork, `wlhostvk`) ? Sinon
/// l'image est peinte par GPUI — ce que le banc force par `TENTACLE_VIDEO_RENDER_API=1` (le chemin
/// de X11 éprouvé sous Wayland).
#[cfg(target_os = "linux")]
fn linux_subsurface() -> bool {
    super::mpv::knows_wlhostvk() && crate::hooks::bench_var("TENTACLE_VIDEO_RENDER_API").is_none_or(|v| v != "1")
}

/// Bancs : des options de mpv posées PAR-DESSUS celles du lecteur, pour comparer deux réglages sans
/// recompiler — `TENTACLE_BENCH_MPV_OPTS="hwdec=no;demuxer-max-bytes=64MiB"` (une option par
/// `;`) ; et le journal de mpv dans un fichier (`TENTACLE_BENCH_MPV_LOG`) : le périphérique Vulkan
/// pris, le décodeur essayé puis retenu. Lues une fois ; rien dans une version livrée.
fn bench_overrides() -> &'static [(&'static str, &'static str)] {
    static OVERRIDES: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
    OVERRIDES.get_or_init(|| {
        let leak = |text: &str| -> &'static str { Box::leak(text.to_owned().into_boxed_str()) };
        let text = |name: &str| crate::hooks::bench_var(name).and_then(|v| v.into_string().ok());
        let mut out: Vec<(&'static str, &'static str)> = text("TENTACLE_BENCH_MPV_OPTS")
            .unwrap_or_default()
            .split(';')
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, value)| (leak(name.trim()), leak(value.trim())))
            .collect();
        if let Some(path) = text("TENTACLE_BENCH_MPV_LOG") {
            out.push(("log-file", leak(&path)));
        }
        out
    })
}
