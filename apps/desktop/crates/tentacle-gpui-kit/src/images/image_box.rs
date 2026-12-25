//! La boîte d'image du web — `CardImage.tsx` (cartes) et `ui/FadeImage.tsx`
//! (le reste) : une teinte d'attente, puis UN fondu de 220 ms
//! (`--duration-card`, `ease-out`) ; déjà vue pendant la séance, l'image est là
//! d'emblée, sans fondu. Pas de balayage animé : le squelette du web est un
//! aplat (`.skeleton-shimmer` → `--fill-shimmer`).
//!
//! Chargement À L'APPROCHE, comme `useNearViewport("400px")` : l'image n'est
//! demandée que lorsque sa boîte est à l'écran, ou à moins de 400 points sous
//! (ou sur) la fenêtre — jamais d'avance en largeur dans une rangée
//! (`approach.rs`). Et RELÂCHÉE quand elle s'en éloigne de plus de 800
//! points : elle ne « sert » plus, le cache
//! peut la libérer (Chromium, de même, ne garde décodé que ce qu'il doit
//! peindre près de l'écran) ; au retour elle est relue du disque, déjà
//! décodée (`spill.rs`), sinon redécodée de ses octets gardés — sans réseau
//! ni fondu. C'est ce qui tient les affiches hors champ d'une rangée ou d'une
//! grille hors de la mémoire.

use gpui::{
    App, ElementId, Entity, ObjectFit, Pixels, Rgba, SharedString, Size, Window, canvas, div, prelude::*, size,
};

use super::approach::approaching;
use super::boxed::{ImageBox, Placeholder};
use super::fit::cache_uri;
use super::paint_layer::Layer;
use super::pipeline::ImageStatus;
use super::resized::{Kept, resized};
use crate::motion::mover::mover;
use crate::theme;

pub(super) struct NearState {
    pub(super) near: bool,
    /// La taille de l'image décodée, en texels (relevée à sa peinture) : le zoom continu en dépend.
    pub(super) texels: Option<(f32, f32)>,
    /// Taille mesurée de la boîte (à défaut de `display_size`).
    size: Option<Size<Pixels>>,
    /// Sa dernière image prête (`resized.rs`).
    pub(super) kept: Option<Kept>,
}

impl RenderOnce for ImageBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let eager = self.eager;
        let cell = self.cell;
        // Une planche se décode ENTIÈRE (jamais recadrée) : comme une image `contain`.
        let contain = matches!(self.object_fit, ObjectFit::Contain | ObjectFit::ScaleDown) || cell.is_some();
        let state: Entity<NearState> = window.use_keyed_state(self.id.clone(), cx, |_, _| NearState {
            near: eager,
            size: None,
            texels: None,
            kept: None,
        });
        // La taille de décodage : celle donnée, sinon celle mesurée à l'image
        // d'avant (l'image attend alors une image de plus).
        let display = self.display.or(state.read(cx).size).map(|shown| match cell {
            // La planche entière : la case affichée, fois le nombre de cases.
            Some([columns, rows, ..]) => size(shown.width * columns, shown.height * rows),
            None => shown,
        });
        let (blur, saturate) = (self.blur, self.saturate);
        let uri = self
            .url
            .as_deref()
            .and_then(|url| Some(cache_uri(url, display?, window.scale_factor(), contain, blur, saturate)))
            .map(|uri| super::fit::with_tile(uri, self.tile));
        // Épinglée : l'adresse à peindre est peut-être la DERNIÈRE BONNE de l'emplacement (I-6).
        let uri = match (&self.pin, uri) {
            (Some(slot), Some(uri)) => {
                let pipeline = super::pipeline(cx);
                Some(pipeline.update(cx, |pipeline, cx| pipeline.fetch_pinned(slot, uri, window, cx)))
            }
            (_, uri) => uri,
        };
        // Sa boîte change de taille : la même image, à l'ancienne, tient la place de la neuve.
        let (uri, settled) = match (&self.pin, &self.url, uri) {
            (None, Some(url), Some(uri)) if state.read(cx).near => {
                let (uri, settled) = resized(&state, url, uri, window, cx);
                (Some(uri), settled)
            }
            (_, _, uri) => (uri, false),
        };
        let status = match (&self.url, &uri) {
            (None, _) => ImageStatus::Failed,
            (Some(_), None) => ImageStatus::Unknown,
            (Some(_), Some(uri)) => super::status(uri, cx),
        };
        // Déjà là (vue pendant la séance) : l'image se rend dès le premier
        // rendu, sans attendre l'approche ; la sonde la relâche si elle est loin.
        let ready = matches!(status, ImageStatus::Ready { .. });
        let near = state.read(cx).near || (ready && !state.read(cx).probed());

        // Son fondu : depuis quand, et où il en est.
        let fading = match status {
            ImageStatus::Ready { since, fade: true } if !settled => super::fade::at(since).map(|at| (since, at)),
            _ => None,
        };
        let opacity = if ready { 1.0 } else { 0.0 };
        let waiting = !near || matches!(status, ImageStatus::Unknown | ImageStatus::Loading) || fading.is_some();
        let failed = matches!(status, ImageStatus::Failed);

        // La sonde : la boîte est-elle à l'approche de la zone visible, et
        // quelle est sa taille ?
        let probe = {
            let state = state.clone();
            let known = state.read(cx).size;
            // Son image est-elle demandée par CE rendu ? Sinon, à l'écran, l'arrivée de la page l'attend.
            let unasked = self.url.is_some() && !failed && !(near && uri.is_some());
            // Sa taille mesurée ne sert que si l'appelant ne l'a pas dite : sinon elle se note sans la redessiner.
            let sized = self.display.is_some();
            canvas(
                move |bounds, window, cx| {
                    let mask = window.content_mask().bounds;
                    let now_near = eager || approaching(bounds, mask, window.viewport_size(), near);
                    super::approach::bound_carry(bounds, now_near, window);
                    let measured = Some(bounds.size.map(|v| v.round()));
                    if now_near && !near && !super::approach::shown(bounds, mask) {
                        // Elle approche, encore hors de vue : son tour vient dans une ou deux images.
                        state.update(cx, |state, _| state.size = measured);
                        super::calls::wait_its_turn(&state, window, cx);
                        return;
                    }
                    if now_near == near && sized {
                        state.update(cx, |state, _| (state.near, state.size) = (now_near, measured));
                        return;
                    }
                    if now_near != near || measured != known {
                        if unasked && super::approach::shown(bounds, mask) {
                            super::pipeline(cx).update(cx, |pipeline, _| pipeline.will_ask());
                        }
                        state.update(cx, |state, cx| {
                            state.near = now_near;
                            state.size = measured;
                            cx.notify();
                        });
                        // Prévenue pendant un dessin, une vue se sait sale mais GPUI ne programme aucune image : après
                        // un saut de défilement en un seul évènement, l'image n'était jamais demandée.
                        let view = window.current_view();
                        window.on_next_frame(move |_, cx| cx.notify(view));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };

        // L'image : demandée au cache à la mise en place, peinte ici — le cache sait alors qu'elle
        // est dans l'atlas (`mark_painted`). Zoomée, les quatre découpes entières qui encadrent la
        // découpe idéale, fondues : un zoom continu, sans le saut d'un texel (F-4, `glide.rs`).
        let glide = state
            .read(cx)
            .texels
            .filter(|_| cell.is_none())
            .and_then(|texels| super::glide::glide(self.zoom, texels));
        // Zoomée en plusieurs couches, une opacité posée sur elles toutes les dérèglerait : elle se redessine.
        let square = self.corners == gpui::Corners::default();
        let single = glide.is_none() || (square && !contain && blur.is_none() && !self.left);
        let (faded, live) = match fading {
            Some((since, _)) if single => (1.0, Some(super::fade::play(state.entity_id(), since, window, cx))),
            Some((_, at)) => {
                window.request_animation_frame();
                (at, None)
            }
            None => (1.0, None),
        };
        // L'opacité de l'image : son propre fondu × celle que l'appelant lui donne (`group_opacity`).
        let shown = opacity * faded * self.group_opacity;
        let painter = uri.filter(|_| near && !failed).map(|uri| {
            let spec = Layer {
                uri,
                cell,
                contain,
                left: self.left,
                corners: self.corners,
                zoom: self.zoom,
                blurred: blur.is_some(),
            };
            // Coins droits, sans flou : une seule passe, au zoom exact.
            if glide.is_some() && single {
                let layer = spec.paint_through(Some(state.clone()));
                return div().absolute().size_full().opacity(shown).child(layer);
            }
            let Some(glide) = glide else {
                return div()
                    .absolute()
                    .size_full()
                    .opacity(shown)
                    .child(spec.paint(None, Some(state.clone())));
            };
            // Chaque couche à son opacité ABSOLUE, jamais sous une opacité parente : GPUI n'a pas
            // d'opacité de groupe, les couches s'additionneraient (G-5 : le fond oscillait en fondu).
            let layers = glide.layers.iter().zip(glide.opacities(shown)).enumerate();
            div().absolute().size_full().children(
                layers
                    .filter(|(index, (_, alpha))| *index == 0 || *alpha > super::glide::INVISIBLE)
                    .map(|(index, ((zooms, _), alpha))| {
                        div()
                            .absolute()
                            .size_full()
                            .opacity(alpha)
                            .child(spec.paint(Some(*zooms), (index == 0).then(|| state.clone())))
                    })
                    .collect::<Vec<_>>(),
            )
        });

        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_bl(self.corners.bottom_left)
            .rounded_br(self.corners.bottom_right)
            .when(waiting, |d| match self.placeholder {
                Placeholder::Skeleton => d.bg(theme::palette().fill_shimmer),
                Placeholder::Color(color) => d.bg(color),
                Placeholder::None => d,
            })
            // Une image qui ne charge pas : l'aplat neutre — sauf quand l'appelant pose son fond
            // (`Placeholder::None` : ce qui est dessous reste visible).
            .when(failed && !matches!(self.placeholder, Placeholder::None), |d| {
                d.bg(theme::palette().surface_2)
            })
            .child(probe)
            .map(|boxed| match (live, painter) {
                (Some(key), Some(painter)) => boxed.child(mover(key, painter.absolute().size_full())),
                (_, painter) => boxed.children(painter),
            })
    }
}

impl NearState {
    #[cfg(test)]
    pub(super) fn far() -> Self {
        Self {
            near: false,
            texels: None,
            size: None,
            kept: None,
        }
    }

    /// La sonde a-t-elle déjà mesuré la boîte ?
    fn probed(&self) -> bool {
        self.size.is_some()
    }
}

/// Un identifiant d'élément à partir d'un texte (`format!("poster-{id}")`).
pub fn image_id(value: impl Into<SharedString>) -> ElementId {
    ElementId::Name(value.into())
}
