//! La BOÎTE D'IMAGE, vue de qui l'emploie : son attente (`Placeholder`) et ses réglages (taille
//! affichée, ajustement, rayon, zoom, case d'une planche, flou, chargement immédiat). Son rendu :
//! `image_box.rs`.
use gpui::{Corners, ElementId, IntoElement, ObjectFit, Pixels, Rgba, Size};

/// L'attente d'une image.
#[derive(Clone, Copy)]
pub enum Placeholder {
    /// `CardImage` : l'aplat du squelette (`--fill-shimmer`) tant qu'elle charge.
    Skeleton,
    /// `ui/FadeImage` : une couleur (celle de l'image, sinon `--surface-2`).
    Color(Rgba),
    /// Rien (l'appelant pose son fond).
    None,
}

#[derive(IntoElement)]
pub struct ImageBox {
    pub(super) id: ElementId,
    pub(super) url: Option<String>,
    pub(super) display: Option<Size<Pixels>>,
    pub(super) placeholder: Placeholder,
    pub(super) object_fit: ObjectFit,
    pub(super) eager: bool,
    /// Le rayon de chaque coin (`rounded`, `corners`).
    pub(super) corners: Corners<Pixels>,
    pub(super) zoom: f32,
    pub(super) left: bool,
    /// Une CASE d'une planche : (colonnes, rangées, colonne, rangée).
    pub(super) cell: Option<[f32; 4]>,
    /// Un flou gaussien (écart type, en points) : `blur()`.
    pub(super) blur: Option<Pixels>,
    /// Une saturation (`saturate()`, 1 = rien), faite au décodage après le flou.
    pub(super) saturate: Option<f32>,
    /// L'opacité que l'appelant donne à l'image (un fondu) : `group_opacity()`.
    pub(super) group_opacity: f32,
    /// Une seule CASE d'une planche, découpée au décodage (`tile`) : (colonnes, rangées, colonne, rangée).
    pub(super) tile: Option<[u32; 4]>,
    /// L'EMPLACEMENT épinglé de l'image (`pinned`).
    pub(super) pin: Option<gpui::SharedString>,
}

impl ImageBox {
    /// Une image qui REMPLIT son parent (`size_full`). `url` : `None` si la
    /// donnée prouve qu'il n'y a pas d'image (pas de requête vouée au 404).
    pub fn new(id: impl Into<ElementId>, url: Option<String>) -> Self {
        Self {
            id: id.into(),
            url,
            display: None,
            placeholder: Placeholder::Skeleton,
            object_fit: ObjectFit::Cover,
            eager: false,
            corners: Corners::default(),
            zoom: 1.0,
            left: false,
            cell: None,
            blur: None,
            saturate: None,
            group_opacity: 1.0,
            pin: None,
            tile: None,
        }
    }

    /// L'image est une PLANCHE de `columns` × `rows` vignettes (trickplay) : la boîte n'en montre
    /// que la case (`col`, `row`) — la planche est posée derrière, la boîte la coupe à son rayon.
    pub fn cell(mut self, columns: f32, rows: f32, col: f32, row: f32) -> Self {
        if columns >= 1.0 && rows >= 1.0 {
            self.cell = Some([columns, rows, col, row]);
        }
        self
    }

    /// Une seule CASE (`col`, `row`) d'une planche de `columns` × `rows` vignettes, DÉCOUPÉE AU
    /// DÉCODAGE (I-7) : seule la case est gardée en mémoire et sur la carte graphique — ~230 Ko pour
    /// une vignette de 320 × 180, au lieu des ~22 Mo de la planche entière (3200 × 1800). Les mêmes
    /// pixels, peints comme une image ordinaire. Pour UNE vignette (la reprise d'une carte) ; le
    /// survol de la barre de temps, qui parcourt toute la planche, garde `cell`.
    pub fn tile(mut self, columns: u32, rows: u32, col: u32, row: u32) -> Self {
        if columns >= 1 && rows >= 1 && col < columns && row < rows {
            self.tile = Some([columns, rows, col, row]);
        }
        self
    }

    /// `object-position: left center` d'une image entière (`contain`) : calée à GAUCHE de sa
    /// boîte au lieu d'y être centrée (un logo de titre).
    pub fn object_left(mut self) -> Self {
        self.left = true;
        self
    }

    /// Un ZOOM autour du centre (`transform: scale()` d'une image dans un cadre qui la rogne —
    /// le travelling d'une bannière) : l'image déborde de la boîte, la boîte la coupe à son rayon.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.max(1.0);
        self
    }

    /// Taille AFFICHÉE en points : l'image n'est jamais décodée plus grande
    /// (à la densité de l'écran) que ce qu'il faut pour couvrir la boîte.
    pub fn display_size(mut self, size: Size<Pixels>) -> Self {
        self.display = Some(size);
        self
    }

    pub fn placeholder(mut self, placeholder: Placeholder) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn object_fit(mut self, fit: ObjectFit) -> Self {
        self.object_fit = fit;
        self
    }

    /// Rayon des coins. GPUI ne rogne PAS un enfant au rayon de son parent
    /// (`overflow_hidden` découpe au rectangle) : le rayon se pose sur l'image
    /// et sur son aplat d'attente — le donner ici, pas sur le conteneur.
    pub fn rounded(mut self, radius: Pixels) -> Self {
        self.corners = Corners::all(radius);
        self
    }

    /// Un rayon par coin (M-21, vague 4M) : la case d'angle d'une mosaïque prend le rayon de SON coin de la
    /// mosaïque, les autres restent carrés — sinon le cadre arrondi montrait quatre coins carrés.
    pub fn corners(mut self, corners: Corners<Pixels>) -> Self {
        self.corners = corners;
        self
    }

    /// Un FLOU gaussien (`filter: blur(<rayon>)`, que GPUI n'a pas) fait au DÉCODAGE, une fois :
    /// l'image décodée à la taille de la boîte MOINS trois rayons de chaque côté, posée sur ce
    /// fond transparent, puis floutée — alpha compris, ses bords deviennent une lueur qui remplit
    /// la boîte. L'appelant agrandit donc la boîte de trois rayons de chaque côté (marges
    /// négatives) : c'est la place de la lueur. Une image floutée est une entrée de cache à part.
    pub fn blur(mut self, radius: Pixels) -> Self {
        self.blur = (radius > Pixels::ZERO).then_some(radius);
        self
    }

    /// Une SATURATION (`filter: saturate(<n>)`, que GPUI n'a pas), faite au décodage APRÈS le flou,
    /// par la matrice de `feColorMatrix type="saturate"` (Filter Effects 1), en sRGB tel quel comme
    /// Chromium. 1 : rien. Une image saturée est une entrée de cache à part.
    pub fn saturate(mut self, amount: f32) -> Self {
        self.saturate = ((amount - 1.0).abs() > f32::EPSILON && amount >= 0.0).then_some(amount);
        self
    }

    /// L'opacité de l'image (un fondu enchaîné), à donner ICI plutôt que par un `.opacity()` parent :
    /// zoomée, l'image se peint en plusieurs couches (`glide.rs`) et GPUI n'a pas d'opacité de groupe —
    /// chaque couche sous l'opacité du parent, elles s'additionnaient (le fond oscillait, G-5).
    pub fn group_opacity(mut self, opacity: f32) -> Self {
        self.group_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// ÉPINGLÉE à un emplacement nommé (la photo du compte, I-6) : jamais évincée, et quand
    /// l'adresse change, la dernière bonne image de l'emplacement reste peinte jusqu'à ce que la
    /// nouvelle soit décodée (`pins.rs`). Chargée d'emblée (`eager`).
    pub fn pinned(mut self, slot: impl Into<gpui::SharedString>) -> Self {
        self.pin = Some(slot.into());
        self.eager = true;
        self
    }

    /// `loading="eager"` : demandée dès le premier rendu (héros, fond de fiche).
    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }
}
