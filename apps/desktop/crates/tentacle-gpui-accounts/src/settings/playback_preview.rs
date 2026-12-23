//! L'APERÇU en ruban d'« Intros, résumés et génériques » : un épisode entier en couleurs, ses passages
//! posés dessus, chacun dans l'état que donnent les choix du dessous — rien, un bouton, un saut.
use gpui::{AnyElement, IntoElement, ParentElement, Rgba, Styled, div, prelude::*, px, relative, size};
use tentacle_client::WhatsNewScenePoster;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::ribbon::{self, Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, extract, hex};
use tentacle_gpui_kit::{Icon, icon, t};

const HEIGHT: f32 = 74.0;
const RADIUS: f32 = 10.0;

/// Un passage : son début, sa largeur (parts du ruban), le dernier touche-t-il le bout ?
struct Passage {
    left: f32,
    width: f32,
    label: String,
    action: String,
}

/// Le voile d'un passage : plus il est foncé, plus le lecteur s'en charge.
fn veil(action: &str) -> f32 {
    match action {
        "auto" => 0.86,
        "button" => 0.66,
        _ => 0.0,
    }
}

fn mark(passage: Passage) -> gpui::Div {
    let shade = Rgba {
        a: veil(&passage.action),
        ..hex(0x151019)
    };
    let quiet = passage.action == "off";
    let ends = passage.left + passage.width > 0.99;
    let ink = hex(0xFFFFFF);
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(passage.left))
        .w(relative(passage.width))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .bg(shade)
        .when(ends, |mark| mark.rounded_r(px(RADIUS)))
        .overflow_hidden()
        .text_size(px(13.0))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(ink)
        .when(!quiet, |mark| {
            mark.child(div().min_w_0().truncate().child(passage.label))
                .children((passage.action == "auto").then(|| icon(Icon::SkipForwardFill, px(14.0), ink)))
        })
}

/// Le ruban d'un titre de la bibliothèque et ses deux passages ; sans titre, un aplat.
pub fn playback_preview(sample: Option<&WhatsNewScenePoster>, intro: &str, credits: &str) -> AnyElement {
    let p = theme::palette();
    let picture = sample.and_then(|poster| Some((poster, poster.backdrop_url.clone()?)));
    // L'image du décor se décode SOUS l'aplat, toute petite : c'est elle qui apprend ses couleurs au ruban.
    let teacher = picture.as_ref().map(|(poster, url)| {
        div().absolute().top_0().left_0().w(px(64.0)).h(px(36.0)).child(
            ImageBox::new(format!("settings-ribbon-{}", poster.id), Some(url.clone()))
                .display_size(size(px(64.0), px(36.0)))
                .eager(),
        )
    });
    let colors = picture
        .filter(|(_, url)| ribbon::setting::enabled() && extract::known(url).is_some())
        .map(|(poster, url)| {
            div()
                .absolute()
                .inset_0()
                .child(Ribbon::new(RibbonSource::new(&poster.id, Some(&url))).look(RibbonLook::Full))
        });
    let passages = [
        (0.03, 0.12, t!("mueSettings:playback.intro"), intro),
        (0.84, 0.16, t!("mueSettings:playback.credits"), credits),
    ];
    div()
        .relative()
        .mt(px(8.0))
        .mb(px(6.0))
        .h(px(HEIGHT))
        .children(teacher)
        .child(div().absolute().inset_0().rounded(px(RADIUS)).bg(p.surface_3))
        .children(colors)
        .children(passages.map(|(left, width, label, action)| {
            mark(Passage {
                left,
                width,
                label,
                action: action.to_owned(),
            })
        }))
        .into_any_element()
}
