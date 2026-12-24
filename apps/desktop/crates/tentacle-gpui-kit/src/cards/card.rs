//! LA carte d'un titre — `PosterCard` / `PosterTile` (affiche 2:3, le clic ouvre la fiche) et
//! `EpisodeCard` (vignette 16:9, le clic lance la lecture) du web, en UNE entité : au repos ses
//! marqueurs, au survol le survol unique des cartes (voile, étoiles, plateau). Le modèle vient du
//! MOTEUR (`CardModel`, `CardOverlay`) ; les gestes y repartent et se voient tout de suite.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Context, Entity, Pixels, Point, Subscription, px};
use tentacle_client::{CardModel, CardOverlay, CardStatusKind};

use super::hover::{REVEAL_IN, REVEAL_OUT};
use super::preview::drive::PreviewDrive;
use super::shared::{self, CardShared, OverlaySurface, rating_identity};
use super::tray::slot;
use super::tween::Tween;
use crate::{engine, theme};

/// Le format d'une carte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardShape {
    /// L'affiche 2:3 : le clic ouvre la fiche.
    Poster,
    /// La vignette 16:9 : le clic lance la lecture.
    Landscape,
}

/// Ce que la légende d'une affiche dit sous son titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardCaption {
    /// Une rangée : ce qu'une carte regroupée apporte, « S01E02 · Titre » d'un épisode, sinon l'année.
    Row,
    /// Une grille de bibliothèque : « 1958 · 2 h 08 » d'un film, « 2008 · Série ».
    Grid,
    /// Une GRANDE affiche (Mes favoris) : son nom en lettres étroites, dessous l'année et la durée.
    Grand,
    /// Un résultat de la RECHERCHE (et du parcours d'une personne, d'un genre) : « Film · 1968 ».
    Search,
}

/// « Ne plus me proposer » au plateau d'une carte de recommandation : la page retire le titre
/// (`key` : l'identifiant du titre dans la bibliothèque, `item.id`) et le dit au moteur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardDismissed {
    pub key: String,
}

impl gpui::EventEmitter<CardDismissed> for TitleCard {}

pub struct TitleCard {
    pub(super) model: CardModel,
    pub(super) shape: CardShape,
    /// Une recommandation : le survol prend la variante `reco`.
    pub(super) reco: bool,
    pub(super) caption: CardCaption,
    pub(super) width: Pixels,
    pub(super) hovered: bool,
    /// L'échelle et les ombres du cadre (`--duration-card`, `--ease-out`).
    pub(super) lift: Tween,
    /// Le fondu du survol (200 ms à l'entrée, 130 à la sortie).
    pub(super) reveal: Tween,
    /// `[Ma liste, favori, vu]`, gestes en vol compris.
    pub(super) states: [bool; 3],
    /// Le demi-cran d'étoile survolé.
    pub(super) star_hover: Option<u8>,
    pub(super) shared: Entity<CardShared>,
    _shared: Subscription,
    /// Le pointeur est sur la carte ; sur sa mini-carte d'aperçu (l'une OU l'autre : survolée).
    pub(super) card_hover: bool,
    pub(super) mini_hover: bool,
    /// Ce que voit le moteur de l'aperçu (`engage.rs`), et où est le pointeur : sur une commande
    /// (plateau, étoiles — leurs zones, relevées au dessin), hors de l'image (la légende).
    pub(super) engaged: bool,
    pub(super) on_control: bool,
    pub(super) off_image: bool,
    pub(super) controls: Rc<Cell<[Option<Bounds<Pixels>>; 2]>>,
    /// La mini-carte était vue à l'image d'avant (`watch_hidden`).
    pub(super) was_shown: bool,
    /// Tant que l'aperçu est sollicité : la page couverte par une fenêtre se relit (`engage.rs`).
    pub(super) covered_watch: Option<gpui::Task<()>>,
    /// La fiche préparée au survol tenu (`prefetch.rs`, D-7).
    pub(super) prefetch: Option<gpui::Task<()>>,
    /// Les portes globales de l'aperçu (silence, défilement), observées.
    _gates: Subscription,
    /// Où le pointeur a dit son dernier mouvement à la machine de l'aperçu.
    pub(super) pointer: Option<Point<Pixels>>,
    /// Le pilote de l'aperçu (né au premier survol).
    pub(super) preview: Option<PreviewDrive>,
    /// La mini-carte : 0 rangée, 1 montrée (linéaire en temps, lue par `MiniPhase`).
    pub(super) mini: Tween,
    /// Le cadre de l'image dans la fenêtre, tel que la dernière image l'a posé.
    pub(super) anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Ce cadre au moment où la mini-carte a été placée.
    pub(super) placed_anchor: Option<Bounds<Pixels>>,
    /// La largeur de la fenêtre, et la place de la page.
    pub(super) window_width: f32,
    pub(super) page_area: Bounds<Pixels>,
    /// L'ouverture dans sa rangée (0 fermée, 1 ouverte), et si elle la demande (`open`).
    pub(super) open: Tween,
    pub(super) wants_open: bool,
    /// Une vignette 16:9 dont le clic ouvre la FICHE, comme une affiche (Ma liste).
    pub(super) detail_click: bool,
    /// La carte vit dans une rangée, qui écarte ses voisines pour la mini-carte.
    pub(super) in_rail: bool,
    /// L'adresse de la page qui a fait naître la carte : une autre adresse, c'est qu'on la quitte
    /// (`useRouteHeld` : aucun aperçu ne s'ouvre sous le curseur pendant la sortie).
    pub(super) born_path: String,
    /// Les puces du survol (`CardMetaOverlay`), demandées au premier survol.
    pub(super) meta: Option<tentacle_client::CardMeta>,
    pub(super) meta_asked: bool,
    /// La mini-carte a été fermée (Échap, appui ailleurs…) : pas d'aperçu avant un nouveau survol.
    pub(super) dismissed: bool,
    /// Le pointeur était dans le cadre de la carte au dernier avis de survol.
    pub(super) pointer_inside: bool,
    /// Ce que « Lire » lance pour une SÉRIE, demandé au premier survol (`None` : pas encore su).
    pub(super) series_play: Option<super::ask::SeriesCardPlay>,
    /// Le groupe du son de la mini-carte est survolé ; l'ouverture de sa réglette du volume.
    pub(super) sound_hover: bool,
    pub(super) sound_open: Tween,
    /// Ce qu'elle occupait à son dernier dessin : sa place, hors champ (`away.rs`).
    pub(super) laid: super::away::Laid,
    /// Le menu du clic droit, ouvert (`context_menu.rs`).
    pub(super) context_menu: Option<super::context_menu::ContextMenu>,
}

fn states_of(model: &CardModel) -> [bool; 3] {
    let mut states = [false; 3];
    for kind in &model.markers.statuses {
        states[slot(*kind)] = true;
    }
    states
}

impl TitleCard {
    pub fn new(model: CardModel, shape: CardShape, cx: &mut Context<Self>) -> Self {
        let shared = shared::shared(cx);
        let gates = super::preview::gates::gates(cx);
        Self {
            states: states_of(&model),
            model,
            shape,
            reco: false,
            caption: CardCaption::Row,
            width: px(0.0),
            hovered: false,
            lift: Tween::at(0.0),
            reveal: Tween::at(0.0),
            star_hover: None,
            _shared: cx.observe(&shared, |_, _, cx| cx.notify()),
            shared,
            card_hover: false,
            mini_hover: false,
            engaged: false,
            on_control: false,
            off_image: false,
            controls: Rc::new(Cell::new([None; 2])),
            was_shown: false,
            covered_watch: None,
            prefetch: None,
            _gates: cx.observe(&gates, Self::gates_changed),
            pointer: None,
            preview: None,
            mini: Tween::at(0.0),
            anchor: Rc::new(Cell::new(None)),
            placed_anchor: None,
            window_width: 1440.0,
            page_area: Bounds::default(),
            open: Tween::at(0.0),
            wants_open: false,
            detail_click: false,
            in_rail: false,
            sound_hover: false,
            sound_open: Tween::at(0.0),
            born_path: crate::route::current(cx).path,
            series_play: None,
            dismissed: false,
            pointer_inside: false,
            meta: None,
            meta_asked: false,
            laid: Default::default(),
            context_menu: None,
        }
    }

    /// La clé de la carte dans sa liste (celle du moteur).
    pub fn key(&self) -> &str {
        &self.model.key
    }

    pub fn model(&self) -> &CardModel {
        &self.model
    }

    /// Le pointeur est sur la mini-carte d'aperçu de cette carte (elle prend le pointeur : sa
    /// rangée ne le voit plus, mais il est toujours « dans » la rangée).
    pub fn mini_hovered(&self) -> bool {
        self.mini_hover
    }

    /// La liste impose sa largeur (un nombre entier de cartes remplit la rangée).
    pub fn set_width(&mut self, width: Pixels, cx: &mut Context<Self>) {
        if self.width != width {
            self.width = width;
            cx.notify();
        }
    }

    /// Une grille passe du mur de grandes affiches à la grille ordinaire, sans perdre la carte.
    pub fn set_grand(&mut self, grand: bool, cx: &mut Context<Self>) {
        let caption = if grand { CardCaption::Grand } else { CardCaption::Grid };
        if self.caption != caption {
            self.caption = caption;
            cx.notify();
        }
    }

    /// Le moteur a relu le titre : la carte garde son survol, prend le nouveau modèle.
    pub fn set_model(&mut self, model: CardModel, cx: &mut Context<Self>) {
        if self.model != model {
            self.states = states_of(&model);
            self.model = model;
            self.forget_place();
            cx.notify();
        }
    }

    pub(super) fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered == hovered {
            return;
        }
        self.hovered = hovered;
        super::preview::trace::line(&self.model.key, || format!("survol {hovered}"));
        let target = if hovered { 1.0 } else { 0.0 };
        self.lift.go(target, theme::DURATION_CARD, theme::ease_out());
        if !hovered {
            self.star_hover = None;
            self.pointer = None;
            // `gateAfterClose` : la garde ne tombe qu'à une VRAIE sortie de la carte.
            if !self.pointer_inside {
                self.dismissed = false;
            }
        }
        self.sync_reveal();
        self.sync_open(cx);
        if hovered && engine::is_installed(cx) {
            self.ask_series_play(cx);
            self.ask_card_meta(cx);
        }
        self.prefetch_on_hold(hovered && engine::is_installed(cx), cx);
        if engine::is_installed(cx) {
            // Une carte sans aperçu (collection, musique) ne monte aucun pilote ; la page qu'on
            // quitte n'en ouvre plus.
            let leaving = crate::route::current(cx).path != self.born_path;
            let enabled = self
                .shared
                .read(cx)
                .preview_settings()
                .is_none_or(|settings| settings.enabled);
            let has_preview = super::preview::subject::of_card(&self.model).is_some() && !leaving && enabled;
            if self.preview.is_none() && hovered && has_preview {
                self.preview = Some(PreviewDrive::new(cx));
            }
            // Le lecteur d'aperçu se préchauffe dès le survol, AVANT l'intention : son cœur est
            // prêt quand le flux arrive (la référence charge hls.js d'avance, D-5).
            if hovered
                && has_preview
                && let Some(port) = super::preview::port::port(cx)
            {
                port.warm(cx);
            }
            // Ce que voit le moteur : le survol, moins ce qui l'interdit (`engage.rs`).
            self.sync_engine(cx);
        }
        cx.notify();
    }

    /// Le survol de la carte (voile, étoiles, plateau) cède à la mini-carte quand elle se montre.
    pub(super) fn sync_reveal(&mut self) {
        let shown = self.hovered && !self.preview.as_ref().is_some_and(PreviewDrive::visible);
        let (target, duration) = if shown { (1.0, REVEAL_IN) } else { (0.0, REVEAL_OUT) };
        self.reveal.go(target, duration, theme::ease_out());
    }

    pub(super) fn is_watched(&self) -> bool {
        self.states[slot(CardStatusKind::Watched)]
    }

    /// Les états à montrer au repos, dans l'ordre du moteur.
    pub(super) fn statuses(&self) -> Vec<CardStatusKind> {
        tentacle_client::CARD_STATUS_ORDER
            .into_iter()
            .filter(|kind| self.states[slot(*kind)])
            .collect()
    }

    /// Le survol que le moteur donne à cette carte ; `None` tant qu'il n'a pas répondu.
    pub(super) fn overlay(&self, cx: &Context<Self>) -> Option<CardOverlay> {
        let surface = match self.shape {
            _ if self.reco => OverlaySurface::Reco,
            _ if self.detail_click => OverlaySurface::Poster,
            CardShape::Poster => OverlaySurface::Poster,
            CardShape::Landscape => OverlaySurface::Landscape,
        };
        let rateable =
            rating_identity(&self.model).is_some() && shared::feature_available(cx, "library.personalRating");
        self.shared.read(cx).overlay(surface, self.resumes(), rateable).cloned()
    }
}
