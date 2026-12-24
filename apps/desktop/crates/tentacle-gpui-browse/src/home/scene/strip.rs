//! LA BANDE du pied de la scène : une vignette par titre, son ruban, ce qu'il reste. Un clic la choisit,
//! un second la lit ; le clic droit ouvre ses états. Plus de titres que la place n'en montre : elle défile
//! de côté, une flèche à chaque bout pendant le survol.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, MouseButton, SharedString, Window, div, point, prelude::*, px, size,
};
use tentacle_gpui_kit::components::{ButtonVariant, IconButton};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, comeback, motion};

use super::Scene;
use super::keeping::Folding;
use super::layout::{Layout, RING, STRIP_GAP};
use super::title::SceneTitle;

const RADIUS: f32 = 12.0;
/// Une vignette qui n'est pas choisie est en retrait.
const RESTING: f32 = 0.72;

/// L'anneau de la vignette choisie : la couleur vive, détachée de l'image par un trait de la page.
fn ring(level: f32) -> Option<Div> {
    let p = theme::palette();
    (level > 0.001).then(|| {
        div()
            .absolute()
            .inset(px(-5.5))
            .rounded(px(RADIUS + 5.5))
            .border(px(2.5))
            .border_color(p.accent)
            .opacity(level)
    })
}

/// L'image d'une vignette : celle du titre, et par-dessus l'instant où l'on s'est arrêté.
fn picture(title: &SceneTitle, width: f32, opacity: f32) -> Div {
    let display = size(px(width), px(width * 9.0 / 16.0));
    let card = &title.card;
    let url = card.banner_url.clone().or_else(|| title.backdrop.clone());
    let base = ImageBox::new(SharedString::from(format!("scene-thumb-{}", title.id)), url)
        .display_size(display)
        .rounded(px(RADIUS))
        .group_opacity(opacity);
    let frame = card.resume_frame.as_ref().map(|frame| {
        let sheet = ImageBox::new(
            SharedString::from(format!("scene-frame-{}", title.id)),
            Some(frame.url.clone()),
        )
        // La case SEULE, découpée au décodage (I-7) : jamais la planche entière en mémoire.
        .tile(
            frame.columns as u32,
            frame.rows as u32,
            frame.col as u32,
            frame.row as u32,
        )
        .display_size(display)
        .placeholder(Placeholder::None)
        .rounded(px(RADIUS))
        .group_opacity(opacity);
        div().absolute().inset_0().child(sheet)
    });
    div().absolute().inset_0().child(base).children(frame)
}

/// Une vignette qui se replie : elle s'efface, et sa place se referme, l'écart compris.
fn leaving(folding: &Folding, width: f32) -> AnyElement {
    let progress = folding.progress();
    div()
        .flex_none()
        .relative()
        .w(px(width * (1.0 - progress)))
        .mr(px(-STRIP_GAP * progress))
        .h(px(width * 9.0 / 16.0))
        .overflow_hidden()
        .child(
            div()
                .relative()
                .w(px(width))
                .h_full()
                .child(picture(&folding.title, width, folding.opacity())),
        )
        .into_any_element()
}

impl Scene {
    pub(super) fn strip(&self, at: &Layout, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Rien au pied, mais un bandeau à part : ses tirets restent.
        let dashes = self.dashes(cx).map(|dashes| dashes.bottom_auto().top(px(-32.0)));
        if at.visible == 0 {
            return dashes.map(|dashes| div().relative().child(dashes).into_any_element());
        }
        let mut thumbs: Vec<AnyElement> = self
            .titles
            .strip
            .iter()
            .map(|title| self.thumb(title, at.thumb, window, cx).into_any_element())
            .collect();
        let width = at.thumb;
        // Celles qui s'en vont se replient à leur place.
        for folding in &self.folding {
            let at = folding.at.min(thumbs.len());
            thumbs.insert(at, leaving(folding, width));
        }
        let more = self.titles.strip.len() > at.visible;
        let track = div()
            .id("scene-strip")
            .flex()
            .gap(px(STRIP_GAP))
            // La place de l'anneau, que la piste couperait.
            .p(px(RING))
            .m(px(-RING))
            .map(|track| {
                if more {
                    track.horizontal_track().track_scroll(&self.strip)
                } else {
                    track.overflow_x_hidden()
                }
            })
            .children(thumbs);
        let stride = (at.thumb + STRIP_GAP) * at.visible as f32;
        Some(
            div()
                .id("scene-strip-zone")
                .relative()
                .children(bench::probe("scene.strip"))
                .mt(px(at.strip_top))
                .on_hover(cx.listener(|scene, hovered: &bool, _, cx| scene.strip_hover(*hovered, cx)))
                .child(track)
                .children(dashes)
                .children(self.arrows(more, stride, at.thumb * 9.0 / 16.0, cx))
                .into_any_element(),
        )
    }

    fn strip_hover(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.strip_hovered == hovered {
            return;
        }
        self.strip_hovered = hovered;
        self.keeping.strip = hovered;
        self.rehold(cx);
        self.arm(cx);
        cx.notify();
    }

    fn thumb(&self, title: &SceneTitle, width: f32, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let on = self.shown.as_deref() == Some(title.id.as_str());
        let name = SharedString::from(format!("scene.thumb.{}", title.id));
        let ease = theme::ease_css;
        let lit = motion::transition(format!("{name}.on"), on, theme::DURATION_BASE, ease(), window, cx);
        let (level, track) = motion::hover(
            name.clone(),
            (theme::DURATION_BASE, theme::DURATION_BASE),
            ease(),
            window,
            cx,
        );
        let opacity = motion::mix(RESTING, 1.0, lit.max(level));
        let (pick, menu) = (title.id.clone(), title.id.clone());
        let ribbon = Ribbon::new(RibbonSource::new(
            &title.id,
            title.card.banner_url.as_deref().or(title.backdrop.as_deref()),
        ))
        .look(RibbonLook::Thin);
        let ribbon = if title.started() {
            ribbon.progress((title.card.progress_percent / 100.0) as f32)
        } else {
            ribbon
        };
        div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .flex_none()
            .w(px(width))
            .cursor_pointer()
            .on_hover(move |hovered, window, cx: &mut App| track(hovered, window, cx))
            .on_click(cx.listener(move |scene, _: &ClickEvent, _, cx| {
                scene.thumbs.choose(&pick);
                scene.pick(&pick, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |scene, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    scene.open_menu(&menu, event.position, cx);
                }),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(width * 9.0 / 16.0))
                    .children(ring(lit))
                    .child(self.thumbs.place(&title.id).absolute().inset_0())
                    .child(picture(title, width, opacity))
                    .children(comeback::halo(&title.id, px(RADIUS), cx)),
            )
            .child(div().mt(px(11.0)).child(ribbon))
            .child(
                div()
                    .mt(px(7.0))
                    .h(px(20.0))
                    .flex()
                    .justify_between()
                    .gap(px(8.0))
                    .text_size(px(13.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(p.text_primary)
                            .child(title.name.clone()),
                    )
                    .children(
                        title
                            .left()
                            .map(|left| div().flex_none().text_color(p.text_tertiary).child(left)),
                    ),
            )
    }

    /// Une flèche à chaque bout où la bande continue, le temps du survol.
    fn arrows(&self, more: bool, stride: f32, height: f32, cx: &mut Context<Self>) -> Vec<Div> {
        if !more || !self.strip_hovered {
            return Vec::new();
        }
        let (offset, range) = (-f32::from(self.strip.offset().x), f32::from(self.strip.max_offset().x));
        let arrow = |left: bool, cx: &mut Context<Self>| {
            let glyph = if left { Icon::CaretLeft } else { Icon::CaretRight };
            let to = if left { offset - stride } else { offset + stride }.clamp(0.0, range);
            let button = IconButton::new(if left { "scene.strip.prev" } else { "scene.strip.next" }, glyph)
                .variant(ButtonVariant::OnMedia)
                .on_click(cx.listener(move |scene, _: &ClickEvent, _, cx| {
                    scene.strip.set_offset(point(px(-to), px(0.0)));
                    cx.notify();
                }));
            let place = div().absolute().top(px((height - 44.0) / 2.0)).child(button);
            if left {
                place.left(px(-14.0))
            } else {
                place.right(px(-14.0))
            }
        };
        let mut arrows = Vec::new();
        if offset > 1.0 {
            arrows.push(arrow(true, cx));
        }
        if offset < range - 1.0 {
            arrows.push(arrow(false, cx));
        }
        arrows
    }
}
