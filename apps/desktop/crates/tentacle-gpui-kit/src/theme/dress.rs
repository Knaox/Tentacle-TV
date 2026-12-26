//! L'HABIT de l'app : ses deux palettes (sombre et claire) et le dégradé de ses gestes principaux,
//! tirés du thème, du film à l'écran et de ce que l'utilisateur veut qu'il se passe entre eux : ce mélange
//! (`Look`) est une règle du moteur, ici elle se peint et se porte.
//!
//! `palette()` rend une VALEUR (`Palette` est `Copy`), jamais une référence tenue : rien ne fuit
//! d'un passage de couleurs à l'autre, et une fermeture `move` n'emporte que le champ qu'elle lit.
//! L'habit porté se partage par `Arc` ; chaque fil garde le sien et le relit quand il a changé.
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

pub use tentacle_client::appearance::{FilmMode, Look};

use super::ThemeMode;
use super::action::Action;
use super::generated::tokens::Palette;
use super::repaint::{SkinPalettes, paint};
use super::skin::Skin;

/// Un habit prêt à servir.
#[derive(Debug)]
pub struct Dress {
    pub look: Look,
    /// Sombre, claire.
    palettes: [Palette; 2],
    /// Sombre dans les deux schémas : ce qui se dessine dedans l'est aussi (`Scope::Dark`, `Scope::Video`).
    pub always_dark: bool,
}

impl Dress {
    pub fn new(look: Look) -> Self {
        let mut palettes = [look.skin.dark(), look.skin.light()];
        for (palette, action) in palettes.iter_mut().zip(look.action) {
            palette.cta_brand_fg = paint(action.ink);
        }
        Self {
            look,
            palettes,
            always_dark: false,
        }
    }

    /// Sur une vidéo : sombre dans les deux schémas.
    fn on_video(film: Option<Skin>) -> Self {
        Self::new(Look::video(film)).darkened()
    }

    /// Le même habit, sombre dans les deux schémas.
    pub fn darkened(&self) -> Self {
        Self {
            look: self.look.darkened(),
            palettes: [self.palettes[0]; 2],
            always_dark: true,
        }
    }

    #[inline]
    pub fn palette(&self, mode: ThemeMode) -> &Palette {
        &self.palettes[usize::from(mode == ThemeMode::Light)]
    }

    pub fn action(&self, mode: ThemeMode) -> Action {
        self.look.action[usize::from(mode == ThemeMode::Light)].into()
    }
}

/// Les habits portés : la page, le cadre, et ce qui se pose sur la vidéo (calculé au besoin).
#[derive(Debug)]
pub(super) struct Worn {
    pub page: Arc<Dress>,
    pub frame: Arc<Dress>,
    film: Option<Skin>,
    video: OnceLock<Arc<Dress>>,
    dark: OnceLock<Arc<Dress>>,
}

impl Worn {
    pub fn new(page: Look, frame: Look, film: Option<Skin>) -> Self {
        Self {
            page: Arc::new(Dress::new(page)),
            frame: Arc::new(Dress::new(frame)),
            film,
            video: OnceLock::new(),
            dark: OnceLock::new(),
        }
    }

    pub fn video(&self) -> Arc<Dress> {
        self.video.get_or_init(|| Arc::new(Dress::on_video(self.film))).clone()
    }

    /// La page, sombre même en clair : la scène d'un film.
    pub fn dark(&self) -> Arc<Dress> {
        self.dark.get_or_init(|| Arc::new(self.page.darkened())).clone()
    }
}

static EPOCH: AtomicU32 = AtomicU32::new(1);
static WORN: RwLock<Option<Arc<Worn>>> = RwLock::new(None);

struct Local {
    epoch: u32,
    worn: Arc<Worn>,
    /// L'habit d'une portée (`scope.rs`) ; vide : celui de la page.
    scopes: Vec<Arc<Dress>>,
}

impl Local {
    fn read() -> Self {
        let epoch = EPOCH.load(Ordering::Acquire);
        let worn = WORN.read().ok().and_then(|worn| worn.clone()).unwrap_or_else(at_rest);
        Self {
            epoch,
            worn,
            scopes: Vec::new(),
        }
    }
}

/// Avant qu'un thème soit posé (un essai, un fil parti trop tôt) : « Encre » au repos.
fn at_rest() -> Arc<Worn> {
    static REST: OnceLock<Arc<Worn>> = OnceLock::new();
    let (theme, mode) = (Skin::BRAND, FilmMode::default());
    REST.get_or_init(|| {
        Arc::new(Worn::new(
            Look::page(theme, None, mode),
            Look::frame(theme, None, mode),
            None,
        ))
    })
    .clone()
}

thread_local! {
    static LOCAL: RefCell<Local> = RefCell::new(Local::read());
}

/// Toute l'app porte cet habit (le fil de l'interface seul l'appelle : `live.rs`).
pub(super) fn wear(worn: Worn) {
    if let Ok(mut slot) = WORN.write() {
        *slot = Some(Arc::new(worn));
    }
    EPOCH.fetch_add(1, Ordering::Release);
}

/// Lit l'habit du lieu où l'on dessine.
#[inline]
pub(super) fn with<R>(read: impl FnOnce(&Dress) -> R) -> R {
    LOCAL.with_borrow_mut(|local| {
        if local.epoch != EPOCH.load(Ordering::Acquire) {
            let scopes = std::mem::take(&mut local.scopes);
            *local = Local {
                scopes,
                ..Local::read()
            };
        }
        read(local.scopes.last().unwrap_or(&local.worn.page))
    })
}

/// Les habits portés par toute l'app.
pub(super) fn worn() -> Arc<Worn> {
    with(|_| ());
    LOCAL.with_borrow(|local| local.worn.clone())
}

/// Dessine `run` dans l'habit `dress` (`scope.rs`).
pub(super) fn within<R>(dress: Arc<Dress>, run: impl FnOnce() -> R) -> R {
    LOCAL.with_borrow_mut(|local| local.scopes.push(dress));
    let out = run();
    LOCAL.with_borrow_mut(|local| local.scopes.pop());
    out
}
