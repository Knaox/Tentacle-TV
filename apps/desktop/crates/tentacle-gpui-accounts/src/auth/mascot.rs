//! La mascotte AUX COULEURS DU THÈME (`TentacleSvg.tsx`) : le dessin est celui de `brand/` (le
//! fichier du kit), ses dégradés prennent les jetons du schéma courant — comme sur le web, où les
//! arrêts sont des variables CSS (`--octopus-*`, `--brand-*`). Une image par schéma, gardée.
use std::sync::Arc;

use gpui::{App, AssetSource, Global, Image, ImageFormat, ImageSource, Img, Pixels, Rgba, Styled, img};
use tentacle_gpui_kit::theme::{self, Palette, ThemeMode};
use tentacle_gpui_kit::{Assets, Icon};

#[derive(Default)]
struct Mascots {
    dark: Option<Arc<Image>>,
    light: Option<Arc<Image>>,
}

impl Global for Mascots {}

fn hex(color: Rgba) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", byte(color.r), byte(color.g), byte(color.b))
}

/// Remplace, dans l'ordre, les arrêts du dégradé `id` par `stops`.
fn restop(svg: &str, id: &str, stops: &[Rgba]) -> String {
    let Some(start) = svg.find(&format!("<linearGradient id=\"{id}\"")) else {
        return svg.to_owned();
    };
    let Some(length) = svg[start..].find("</linearGradient>") else {
        return svg.to_owned();
    };
    let (before, rest) = svg.split_at(start);
    let (block, after) = rest.split_at(length);
    let mut out = String::with_capacity(block.len());
    let mut remaining = block;
    for stop in stops {
        let Some(at) = remaining.find("stop-color=\"") else {
            break;
        };
        let value = at + "stop-color=\"".len();
        let Some(end) = remaining[value..].find('"') else {
            break;
        };
        out.push_str(&remaining[..value]);
        out.push_str(&hex(*stop));
        remaining = &remaining[value + end..];
    }
    out.push_str(remaining);
    format!("{before}{out}{after}")
}

/// Le dessin de `brand/`, ses couleurs prises au schéma `p` (les arrêts de `TentacleSvg.tsx`).
pub fn themed_svg(source: &str, p: &Palette) -> String {
    let mut svg = restop(source, "gHd", &[p.octopus_head_light, p.brand_mid, p.octopus_mid]);
    svg = restop(&svg, "gT", &[p.octopus_tube, p.octopus_tube_deep]);
    svg = restop(&svg, "gV", &[p.brand_light, p.octopus_mid, p.brand_accent]);
    svg = restop(&svg, "gA", &[p.brand_mid_deep, p.octopus_mid, p.brand_accent]);
    svg = restop(&svg, "gP", &[p.brand_accent_light, p.brand_accent]);
    // Les joues : `var(--brand-accent-deep)`.
    svg.replace("fill=\"#DB2777\"", &format!("fill=\"{}\"", hex(p.brand_accent_deep)))
}

fn source() -> Option<String> {
    let bytes = Assets.load(Icon::TentacleLogo.path()).ok().flatten()?;
    String::from_utf8(bytes.into_owned()).ok()
}

/// Le poulpe au tricorne, de `size` points de côté.
pub fn mascot(size: Pixels, cx: &mut App) -> Img {
    let mode = theme::mode();
    let mascots = cx.default_global::<Mascots>();
    let slot = match mode {
        ThemeMode::Dark => &mut mascots.dark,
        ThemeMode::Light => &mut mascots.light,
    };
    if slot.is_none() {
        let svg = source().map(|source| themed_svg(&source, &theme::palette_of(mode)));
        *slot = svg.map(|svg| Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes())));
    }
    match slot.clone() {
        Some(image) => img(ImageSource::Image(image)).size(size).flex_none(),
        None => img(ImageSource::Resource(gpui::Resource::Embedded(
            Icon::TentacleLogo.path().into(),
        )))
        .size(size)
        .flex_none(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gradients_take_the_tokens_of_the_scheme() {
        let source = source().expect("le logo du kit");
        let dark = themed_svg(&source, &theme::palette_of(ThemeMode::Dark));
        let light = themed_svg(&source, &theme::palette_of(ThemeMode::Light));
        let tube = hex(theme::palette_of(ThemeMode::Dark).octopus_tube);
        assert!(dark.contains(&format!("<stop offset=\"0\" stop-color=\"{tube}\"")));
        // Le dessin ne change pas : seules des couleurs bougent.
        assert_eq!(dark.len(), source.len());
        assert_eq!(light.len(), source.len());
        // Le tricorne garde ses encres fixes dans les deux schémas.
        assert!(dark.contains("#3C3450") && light.contains("#3C3450"));
    }

    #[test]
    fn an_unknown_gradient_changes_nothing() {
        assert_eq!(restop("<svg/>", "gX", &[theme::hex(0)]), "<svg/>");
    }
}
