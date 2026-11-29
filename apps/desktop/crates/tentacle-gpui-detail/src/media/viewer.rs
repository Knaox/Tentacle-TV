//! « VOIR LES IMAGES » — `DetailImageViewer.tsx` : par-dessus la fiche, sur l'encre de la visionneuse
//! (`rgba(11, 11, 12, 0.96)`, posée sur média dans les deux thèmes), le titre et « Décor · 1 sur 3 »,
//! la croix ; l'image en entier (contenue, rayon lg, ombre `0 30px 80px rgba(0,0,0,.6)`), les ronds
//! précédente / suivante, la pellicule des vignettes (la courante cerclée, les autres à demi). Fondu
//! d'entrée de 220 ms (`duration.base`, `easeOut`) ; Échap ferme, ← → parcourent ; un clic dans le
//! vide ferme. La galerie et ses adresses viennent du moteur (`FicheView.gallery`).
use gpui::{
    Animation, AnimationExt, BoxShadow, Context, Div, FocusHandle, KeyDownEvent, ObjectFit, SharedString, Window, div,
    point, prelude::*, px, size,
};
use tentacle_client::FicheView;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::MediaPage;
use super::stage::on_media;

// La pellicule des vignettes ; déclarée ici, son seul usager (`media/mod.rs` est à sa limite).
#[path = "viewer_strip.rs"]
mod viewer_strip;

/// La visionneuse ouverte : l'image courante, son focus (le clavier), son numéro d'ouverture.
pub struct Viewer {
    pub index: usize,
    focus: FocusHandle,
    serial: usize,
    /// Chaque changement d'image a son numéro ; au clavier, la nouvelle paraît sans animation.
    change: (usize, bool),
    /// Le fondu de sortie (`exitDuration`) est en cours.
    closing: bool,
}

impl MediaPage {
    /// Ouvre la visionneuse sur la première image de ce genre (`galleryIndexOf`), sinon la première.
    pub(crate) fn open_viewer(&mut self, kind: &str, view: &FicheView, window: &mut Window, cx: &mut Context<Self>) {
        let index = view.gallery.iter().position(|image| image.kind == kind).unwrap_or(0);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.viewer_serial += 1;
        self.viewer = Some(Viewer {
            index,
            focus,
            serial: self.viewer_serial,
            change: (0, false),
            closing: false,
        });
        cx.notify();
    }

    fn step_viewer(&mut self, delta: isize, (count, keyboard): (usize, bool), cx: &mut Context<Self>) {
        if let Some(viewer) = &mut self.viewer
            && count > 1
        {
            let index = (viewer.index as isize + delta).rem_euclid(count as isize) as usize;
            viewer.show(index, keyboard);
            cx.notify();
        }
    }

    /// La visionneuse s'efface (`exitDuration` : 0,65 de l'entrée), puis part.
    fn close_viewer(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.viewer.as_mut().filter(|viewer| !viewer.closing) else {
            return;
        };
        viewer.closing = true;
        let serial = viewer.serial;
        cx.notify();
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(EXIT).await;
            let _ = page.update(cx, |page, cx| {
                if page.viewer.as_ref().is_some_and(|viewer| viewer.serial == serial) {
                    page.viewer = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// `exitDuration(duration.base)`.
const EXIT: std::time::Duration = std::time::Duration::from_millis(143);

impl Viewer {
    fn show(&mut self, index: usize, keyboard: bool) {
        if index != self.index {
            self.index = index;
            self.change = (self.change.0 + 1, keyboard);
        }
    }
}

fn kind_label(kind: &str) -> String {
    i18n::tr(match kind {
        "poster" => "media:imageKindPoster",
        "still" => "media:imageKindStill",
        _ => "media:imageKindBackdrop",
    })
}

/// Un rond de la visionneuse (`icon-btn btn-on-media`).
fn round(id: &'static str, glyph: Icon, diameter: f32, glyph_size: f32) -> gpui::Stateful<Div> {
    let p = theme::palette_of(ThemeMode::Dark);
    on_media(id, diameter)
        .w(px(diameter))
        .justify_center()
        .child(icon(glyph, px(glyph_size), p.on_media_primary))
}

/// La visionneuse, à poser par-dessus toute la fiche.
pub fn overlay(page: &MediaPage, view: &FicheView, window: &Window, cx: &mut Context<MediaPage>) -> Option<Div> {
    let viewer = page.viewer.as_ref()?;
    let count = view.gallery.len();
    let current = view.gallery.get(viewer.index.min(count.checked_sub(1)?))?;
    let p = theme::palette_of(ThemeMode::Dark);
    let window_size = window.viewport_size();
    // L'image tient dans ce qui reste (`px-20`, l'en-tête, la pellicule).
    let room_w = f32::from(window_size.width) - 160.0;
    let room_h = f32::from(window_size.height) - 76.0 - if count > 1 { 92.0 } else { 20.0 };
    let (w, h) = if room_w / room_h > current.aspect as f32 {
        (room_h * current.aspect as f32, room_h)
    } else {
        (room_w, room_w / current.aspect as f32)
    };
    let subline = if count > 1 {
        format!(
            "{} · {}",
            kind_label(&current.kind),
            t!("media:imageViewerCounter", index = viewer.index + 1, count = count)
        )
    } else {
        kind_label(&current.kind)
    };
    let header = div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .px(px(32.0))
        .pt(px(24.0))
        .pb(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(16.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .child(view.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(p.on_media_secondary)
                        .child(subline),
                ),
        )
        .child(
            round("detail.viewer.close", Icon::X, 40.0, 20.0)
                .on_click(cx.listener(|page, _, _, cx| page.close_viewer(cx))),
        );
    let image = div()
        .id(SharedString::from(format!("detail.viewer.image.{}", viewer.index)))
        // La boîte d'image du kit remplit son parent : il porte la taille de l'image contenue.
        .w(px(w))
        .h(px(h))
        .rounded(theme::RADIUS_LG)
        .shadow(vec![BoxShadow {
            color: theme::hex_alpha(0x000000, 0.6).into(),
            offset: point(px(0.0), px(30.0)),
            blur_radius: px(80.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        // Un clic sur l'image ne ferme pas.
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            ImageBox::new(("detail-viewer", viewer.index), Some(current.url.clone()))
                .display_size(size(px(w), px(h)))
                .object_fit(ObjectFit::Contain)
                .rounded(theme::RADIUS_LG)
                .eager(),
        );
    // Une image choisie à la souris paraît (opacité, échelle 0,97 → 1) ; au clavier, aussitôt.
    let (change, keyboard) = viewer.change;
    let image = if change > 0 && !keyboard {
        let ease = Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out());
        let grow = move |image: gpui::Stateful<Div>, t: f32| {
            let scale = 0.97 + 0.03 * t;
            image.opacity(t).w(px(w * scale)).h(px(h * scale))
        };
        image
            .with_animation(("detail-viewer-swap", change), ease, grow)
            .into_any_element()
    } else {
        image.into_any_element()
    };
    let stage = div()
        .id("detail.viewer.stage")
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(80.0))
        .on_click(cx.listener(|page, _, _, cx| page.close_viewer(cx)))
        .child(image)
        .when(count > 1, |stage| {
            stage
                .child(
                    div()
                        .absolute()
                        .left(px(20.0))
                        .top_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .child(
                            round("detail.viewer.previous", Icon::CaretLeft, 48.0, 22.0).on_click(cx.listener(
                                move |page, _, _, cx| {
                                    cx.stop_propagation();
                                    page.step_viewer(-1, (count, false), cx)
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(20.0))
                        .top_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .child(
                            round("detail.viewer.next", Icon::CaretRight, 48.0, 22.0).on_click(cx.listener(
                                move |page, _, _, cx| {
                                    cx.stop_propagation();
                                    page.step_viewer(1, (count, false), cx)
                                },
                            )),
                        ),
                )
        });
    let strip = viewer_strip::strip(page, view, cx);
    let (serial, closing) = (viewer.serial, viewer.closing);
    Some(
        // `fixed inset-0` : la visionneuse couvre aussi la bande de titre, au-dessus de la page.
        div()
            .absolute()
            .top(-theme::BAND_HEIGHT)
            .left_0()
            .w_full()
            .h(window_size.height)
            .child(
                div()
                    .id(("detail-viewer", serial))
                    .track_focus(&viewer.focus)
                    .occlude()
                    .size_full()
                    .flex()
                    .flex_col()
                    // `background: rgba(11, 11, 12, 0.96)` (le style en ligne de la référence).
                    .bg(theme::hex_alpha(0x0B0B0C, 0.96))
                    .text_color(p.on_media_primary)
                    .on_key_down(cx.listener(move |page, event: &KeyDownEvent, _, cx| {
                        match event.keystroke.key.as_str() {
                            "escape" => page.close_viewer(cx),
                            "left" => page.step_viewer(-1, (count, true), cx),
                            "right" => page.step_viewer(1, (count, true), cx),
                            _ => return,
                        }
                        cx.stop_propagation();
                    }))
                    .child(header)
                    .child(stage)
                    .children(strip)
                    .with_animation(
                        SharedString::from(format!("detail-viewer-{serial}-{closing}")),
                        if closing {
                            Animation::new(EXIT)
                        } else {
                            Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out())
                        },
                        move |viewer, t| viewer.opacity(if closing { 1.0 - t } else { t }),
                    ),
            ),
    )
}
