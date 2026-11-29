//! Le DRAPEAU d'un pays (`CountryFlag.tsx`) : le SVG de `country-flag-icons` (3:2, MIT,
//! `assets/flags/`) en 24 × 16, rayon 3, `object-cover`, cerclé de `ring-1 ring-line-subtle` ; un
//! code sans drapeau garde la case neutre (`--fill-soft`). Les images décodées sont gardées.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use gpui::{
    BoxShadow, Div, Image, ImageFormat, ImageSource, ObjectFit, ParentElement, Styled, StyledImage, div, img, point, px,
};
use tentacle_gpui_kit::theme;

include!(concat!(env!("OUT_DIR"), "/flags.rs"));

fn image(code: &str) -> Option<Arc<Image>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Image>>>> = OnceLock::new();
    let svg = flag_svg(code)?;
    let mut cache = CACHE.get_or_init(Default::default).lock().ok()?;
    Some(
        cache
            .entry(code.to_owned())
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Svg, svg.to_vec())))
            .clone(),
    )
}

/// La case du drapeau, 24 × 16.
pub fn flag(code: &str) -> Div {
    let p = theme::palette();
    let frame = div()
        .w(px(24.0))
        .h(px(16.0))
        .flex_none()
        .rounded(px(3.0))
        .overflow_hidden();
    match image(&code.to_ascii_uppercase()) {
        Some(svg) => frame
            .shadow(vec![BoxShadow {
                color: p.border_subtle.into(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: false,
            }])
            .child(
                img(ImageSource::Image(svg))
                    .w(px(24.0))
                    .h(px(16.0))
                    .object_fit(ObjectFit::Cover),
            ),
        None => frame.bg(p.fill_soft),
    }
}
