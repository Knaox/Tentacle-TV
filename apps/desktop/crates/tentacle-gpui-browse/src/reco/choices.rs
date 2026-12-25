//! « OU BIEN » : les autres titres de la une, en vignettes au pied de la scène, à droite des gestes. Un clic
//! met le titre à la une. Montrées dès deux titres ; celle du titre montré porte l'anneau. Elles se serrent pour
//! tenir toutes ; trop serrées, la bande défile de côté, une flèche à chaque bout pendant le survol.
use gpui::{Context, Div, ScrollHandle, SharedString, Window, div, prelude::*, px, size};
use tentacle_client::RecoSpotlightItem;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::rail::arrows::with_arrows_over;
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{bench, t};

use super::RecoPage;

const GAP: f32 = 10.0;
/// Une vignette : jamais plus large ; plus étroite que `NARROWEST`, la bande défile, ses vignettes à `SCROLLED`.
const WIDEST: f32 = 148.0;
const NARROWEST: f32 = 104.0;
const SCROLLED: f32 = 128.0;
/// La bande la plus courte : une vignette, et assez de la suivante pour savoir qu'elle continue.
const SHORTEST: f32 = 190.0;
/// La place des boutons au plus large, une série à demander (« Choisir les saisons », « Voir la fiche », Ma liste, J'aime,
/// « Ne plus me proposer »), quel que soit le titre montré : d'un titre à l'autre, les vignettes ne bougent pas. Une
/// langue plus bavarde prend sur la bande, qui défile alors un peu.
const BUTTONS: f32 = 556.0;
/// L'air entre les boutons et la bande.
pub(super) const AIR: f32 = 32.0;
/// La place de l'anneau, que la piste couperait.
const RING: f32 = 6.0;

/// La bande dans une page de cette largeur utile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fit {
    thumb: f32,
    /// Sa largeur ; plus courte que ses vignettes, elle défile.
    band: f32,
}

/// `None` : pas même une vignette. PUR.
fn fit(content: f32, count: usize) -> Option<Fit> {
    let room = content - BUTTONS - AIR;
    if count < 2 || room < SHORTEST {
        return None;
    }
    let gaps = GAP * (count - 1) as f32;
    let shared = ((room - gaps) / count as f32).min(WIDEST).floor();
    let thumb = if shared < NARROWEST { SCROLLED } else { shared };
    Some(Fit {
        thumb,
        band: (thumb * count as f32 + gaps).min(room),
    })
}

/// L'affiche du même titre, quand sa vignette est un décor de Jellyfin (qu'il n'a peut-être pas).
fn poster_of(item: &RecoSpotlightItem) -> Option<String> {
    let url = item.thumb_url.as_ref()?;
    url.contains("/Images/Backdrop")
        .then(|| url.replace("/Images/Backdrop", "/Images/Primary"))
}

pub(super) fn strip(
    choices: &[RecoSpotlightItem],
    selected: &str,
    content: f32,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut Context<RecoPage>,
) -> Option<Div> {
    let Fit { thumb: width, band } = fit(content, choices.len())?;
    let p = theme::palette();
    let height = (width * 9.0 / 16.0).round();
    let thumbs: Vec<_> = choices
        .iter()
        .map(|item| {
            let chosen = item.key == selected;
            let name = SharedString::from(format!("reco.spotlight.pick.{}", item.key));
            let key = item.key.clone();
            // L'anneau, à trois points de l'image, comme la vignette choisie de l'accueil.
            let ring = |color: gpui::Rgba| {
                div()
                    .absolute()
                    .top(px(-5.0))
                    .left(px(-5.0))
                    .w(px(width + 10.0))
                    .h(px(height + 10.0))
                    .rounded(px(13.0))
                    .border_2()
                    .border_color(color)
            };
            div()
                .id(name.clone())
                .relative()
                .children(bench::probe(name))
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(px(9.0))
                .bg(p.surface_2)
                .cursor_pointer()
                .tooltip(tip(item.title.clone()))
                .when(!chosen, |thumb| thumb.opacity(0.78).hover(|style| style.opacity(1.0)))
                // Visée, son grand décor vient déjà : le clic ne l'attend pas.
                .on_hover({
                    let url = item.backdrop_url.clone();
                    cx.listener(move |page, hovered: &bool, window, cx| {
                        if let Some(url) = url.as_deref().filter(|_| *hovered) {
                            let scale = window.scale_factor();
                            page.decor.update(cx, |decor, cx| decor.expect(url, scale, cx));
                        }
                    })
                })
                .on_click(cx.listener(move |page, _, _, cx| page.pick(key.clone(), cx)))
                // Sans décor chez Jellyfin, l'affiche posée dessous paraît.
                .children(poster_of(item).map(|url| {
                    div().absolute().inset_0().child(
                        ImageBox::new(SharedString::from(format!("spotlight-poster-{}", item.key)), Some(url))
                            .display_size(size(px(width), px(height)))
                            .rounded(px(9.0)),
                    )
                }))
                .child(
                    ImageBox::new(
                        SharedString::from(format!("spotlight-thumb-{}", item.key)),
                        item.thumb_url.clone(),
                    )
                    .placeholder(Placeholder::None)
                    .display_size(size(px(width), px(height)))
                    .rounded(px(9.0)),
                )
                .children(chosen.then(|| ring(p.accent)))
        })
        .collect();
    let track = div()
        .id("reco-spotlight-strip")
        .flex()
        .gap(px(GAP))
        .p(px(RING))
        .horizontal_track()
        .track_scroll(scroll)
        .children(thumbs);
    Some(
        div()
            .w(px(band))
            .min_w_0()
            .mb(px(2.0))
            .child(
                div()
                    .mb(px(10.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.text_secondary)
                    .child(t!("reco:spotlightAlternatives")),
            )
            // Le cadre des flèches fait la taille de la piste, anneau compris : c'est lui qui déborde.
            .child(div().m(px(-RING)).child(with_arrows_over(
                "reco-spotlight-arrows",
                scroll,
                0.0,
                track,
                window,
                cx,
            ))),
    )
}

#[cfg(test)]
mod tests {
    use super::{AIR, BUTTONS, GAP, SCROLLED, WIDEST, fit};

    fn needs(thumb: f32, count: f32) -> f32 {
        thumb * count + GAP * (count - 1.0)
    }

    #[test]
    fn five_choices_fit_beside_the_buttons() {
        // La page de Damien (25/12) : la cinquième sortait de l'écran.
        let his = fit(1200.0, 5).expect("une bande");
        assert_eq!((his.thumb, his.band), (114.0, needs(114.0, 5.0)));
        assert!(BUTTONS + AIR + his.band <= 1200.0);
        assert_eq!(fit(2000.0, 5).map(|fit| fit.thumb), Some(WIDEST));
    }

    #[test]
    fn a_smaller_window_scrolls_instead_of_losing_any() {
        let small = fit(900.0, 5).expect("une bande");
        assert_eq!(small.thumb, SCROLLED);
        assert_eq!(
            small.band,
            900.0 - BUTTONS - AIR,
            "toute la place, et pas un point de plus"
        );
        assert!(small.band < needs(SCROLLED, 5.0), "elle défile");
        assert_eq!(fit(700.0, 5), None);
        assert_eq!(fit(2000.0, 1), None);
    }
}
