//! La SESSION d'aperçu d'une case d'extension : ce que la carte de bibliothèque tient pour son
//! aperçu (`TitleCard`), tenu ici pour une case qui n'est pas une entité (elle est dessinée par le
//! volet de sa vue). Elle vit tant que la case est dessinée (`layer.rs`, l'état gardé par clé) et porte
//! la machine comme tout hôte (`host.rs`) : le flux se demande par la clé TMDB du titre
//! (`trailerPreviewTitle`), la réponse se garde dans la mémoire de TOUTES les cartes.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Bounds, Context, Pixels, Point, Size, Subscription, Task, size};
use tentacle_client::{PreviewMissReason, PreviewShape, PreviewViewport, TrailerPreviewOutcome};

use super::super::ask;
use super::super::drive::{Msg, PreviewDrive};
use super::super::gates;
use super::super::host::PreviewHost;
use super::super::video::rect_of;
use super::title::TitleRef;
use super::tray::{MiniAct, MiniButton};
use crate::cards::{Tween, shared};
use crate::{engine, i18n, theme};

/// Ce que la mini-carte d'une case porte, dit par la case à chaque image : le plateau de la case,
/// son titre, ses faits (« 2026 », note publique), sa ligne d'état, l'image du titre, et ce
/// qu'ouvre un clic sur la mini-carte (la fiche du titre).
pub struct MiniContent {
    pub name: String,
    pub still: Option<String>,
    pub year: Option<String>,
    /// Les faits disent « Film » ou « Série » après l'année (une case de vue) ; sinon l'année seule.
    pub with_kind: bool,
    pub vote: Option<f64>,
    pub detail: Option<String>,
    pub buttons: Vec<MiniButton>,
    /// Les étoiles de la case (la note du compte, posée d'un clic), à droite du titre ; sans
    /// elles, la mini-carte n'en a pas (« Noter » reste alors un rond du plateau).
    pub stars: Option<MiniStars>,
    pub on_open: Option<MiniAct>,
}

/// La fabrique des étoiles d'une case, dessinées par qui sait noter (le volet de la vue).
pub type MiniStars = std::rc::Rc<dyn Fn(&mut gpui::Window, &mut App) -> gpui::AnyElement>;

/// Un cadre relevé à la peinture, et quand.
pub(super) type Seen = (Bounds<Pixels>, std::time::Instant);

pub struct PreviewSession {
    pub(super) key: String,
    pub(super) title: TitleRef,
    pub(super) shape: PreviewShape,
    /// La rangée de la case (son nœud dans la vue) ; `None` : une grille, la mini-carte passe dessus.
    pub(super) rail: Option<String>,
    pub(super) content: Option<MiniContent>,
    /// La taille de l'image de la case (la mini-carte part d'elle).
    pub(super) frame: Size<Pixels>,
    pub(super) preview: Option<PreviewDrive>,
    pub(super) mini: Tween,
    pub(super) anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// La case entière (image et légende) dans la fenêtre, et quand elle a été relevée : toute la
    /// case engage l'aperçu.
    pub(super) card_bounds: Rc<Cell<Option<Seen>>>,
    pub(super) placed_anchor: Option<Bounds<Pixels>>,
    pub(super) viewport: Size<Pixels>,
    /// Le pointeur est sur la case ; sur sa mini-carte (l'une OU l'autre : survolée).
    pub(super) card_hover: bool,
    pub(super) mini_hover: bool,
    pub(super) hovered: bool,
    pub(super) engaged: bool,
    pub(super) pointer_inside: bool,
    pub(super) pointer: Option<Point<Pixels>>,
    /// La mini-carte a été fermée (Échap, appui ailleurs…) : pas d'aperçu avant un nouveau survol.
    pub(super) dismissed: bool,
    pub(super) was_shown: bool,
    pub(super) born_path: String,
    pub(super) covered_watch: Option<Task<()>>,
    pub(super) sound_open: Tween,
    pub(super) sound_hover: bool,
    _gates: Subscription,
}

impl PreviewSession {
    pub(super) fn new(
        key: String,
        title: TitleRef,
        shape: PreviewShape,
        rail: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let gates = gates::gates(cx);
        Self {
            key,
            title,
            shape,
            rail,
            content: None,
            frame: size(gpui::px(0.0), gpui::px(0.0)),
            preview: None,
            mini: Tween::at(0.0),
            anchor: Rc::new(Cell::new(None)),
            card_bounds: Rc::new(Cell::new(None)),
            placed_anchor: None,
            viewport: size(gpui::px(0.0), gpui::px(0.0)),
            card_hover: false,
            mini_hover: false,
            hovered: false,
            engaged: false,
            pointer_inside: false,
            pointer: None,
            dismissed: false,
            was_shown: false,
            born_path: crate::route::current(cx).path,
            covered_watch: None,
            sound_open: Tween::at(0.0),
            sound_hover: false,
            _gates: cx.observe(&gates, |session, gates, cx| session.gates_changed(gates, cx)),
        }
    }

    /// Les aperçus sont permis (réglage de l'appareil, moteur posé).
    pub(super) fn enabled(cx: &mut App) -> bool {
        engine::is_installed(cx)
            && shared::shared(cx)
                .read(cx)
                .preview_settings()
                .is_none_or(|settings| settings.enabled)
    }

    /// Le pilote, né au premier survol (ses gardes avec lui).
    pub(super) fn ensure_drive(&mut self, cx: &mut Context<Self>) {
        if self.preview.is_none() {
            let guards = super::leave::guards(cx);
            self.preview = Some(PreviewDrive::hosted(guards, cx));
        }
    }
}

impl PreviewHost for PreviewSession {
    fn preview_drive(&mut self) -> Option<&mut PreviewDrive> {
        self.preview.as_mut()
    }

    fn preview_key(&self) -> String {
        self.key.clone()
    }

    fn preview_subject(&self) -> String {
        self.title.key()
    }

    /// Le flux demandé au moteur par la clé TMDB — ou la réponse gardée tant qu'elle vaut.
    fn fetch_preview(&mut self, cycle: f64, retries: f64, at: f64, cx: &mut Context<Self>) {
        let Some(inbox) = self.preview.as_ref().map(|drive| drive.inbox.clone()) else {
            return;
        };
        let subject = self.title.key();
        let shared = shared::shared(cx);
        if let Some(outcome) = shared.read(cx).kept_preview_answer(&subject, at) {
            super::super::trace::line(&self.key, || "flux : réponse gardée".to_owned());
            let _ = inbox.try_send(Msg::Answer(cycle, outcome));
            return;
        }
        let client = engine::client(cx);
        let lang = i18n::current_lang().code().to_owned();
        let title = self.title;
        let shared = shared.downgrade();
        cx.spawn(async move |_, cx| {
            let outcome = ask::title_stream(&client, title.tmdb_id, title.media_type, &lang, retries)
                .await
                .unwrap_or(TrailerPreviewOutcome::Missing {
                    reason: PreviewMissReason::NoTrailer,
                    retry_in_ms: None,
                    ttl_ms: 0.0,
                });
            let ttl = match &outcome {
                TrailerPreviewOutcome::Found { ttl_ms, .. } | TrailerPreviewOutcome::Missing { ttl_ms, .. } => *ttl_ms,
            };
            if ttl > 0.0 {
                let kept = outcome.clone();
                let _ = shared.update(cx, |shared, _| shared.keep_preview_answer(subject, kept, at + ttl));
            }
            let _ = inbox.try_send(Msg::Answer(cycle, outcome));
        })
        .detach();
    }

    /// La place de la mini-carte (à chaque cycle : la case a pu défiler). Le bandeau, lui, vient
    /// de la case (`MiniContent`) : rien à demander au moteur.
    fn prepare_preview(&mut self, cx: &mut Context<Self>) {
        let Some(anchor) = self.anchor.get() else {
            return;
        };
        let viewport = self.viewport;
        let shape = self.shape;
        let client = engine::client(cx);
        cx.spawn(async move |session, cx| {
            let frame = PreviewViewport {
                width: f64::from(f32::from(viewport.width)),
                height: f64::from(f32::from(viewport.height)),
                // La mini-carte reste sous la bande de titre et la barre du haut.
                safe_top: f64::from(f32::from(theme::BAND_HEIGHT + theme::TOPNAV_HEIGHT)),
            };
            let placement = ask::place(&client, rect_of(anchor), shape, frame).await;
            let _ = session.update(cx, |session, cx| {
                if let Some(drive) = session.preview.as_mut() {
                    drive.placement = placement;
                    session.placed_anchor = Some(anchor);
                    // Le flux a pu arriver AVANT la place (réponse préparée) : la vidéo attendait.
                    super::super::video::mount_if_due(session, cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn preview_mini(&mut self) -> &mut Tween {
        &mut self.mini
    }

    fn preview_lost_sight(&mut self, cx: &mut Context<Self>) {
        self.lost_sight(cx);
    }
}
