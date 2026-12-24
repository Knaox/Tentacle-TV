//! La QUALITÉ du titre en cours — `shell/FormatBadge.tsx` : « Hi-Res · FLAC · 24 bits · 96 kHz »,
//! la mention vraie à la teinte franche ; dans le dock, un mot (`compact`) ou le pictogramme seul.
//! Les mots de `formatParts` (`@tentacle-tv/shared/octave` › `audioFormat.ts`), repris de l'écran
//! Dioxus (`components/marks.rs`).

use gpui::{AnyElement, Rgba, div, prelude::*, px};
use tentacle_gpui_kit::i18n::{Lang, current_lang};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t, theme};

use crate::data::models::AudioFormat;

fn codec_label(codec: &str) -> String {
    match codec.to_lowercase().as_str() {
        "flac" => "FLAC".to_owned(),
        "alac" => "ALAC".to_owned(),
        "opus" => "Opus".to_owned(),
        "aac" => "AAC".to_owned(),
        "mp3" => "MP3".to_owned(),
        "wav" => "WAV".to_owned(),
        "pcm" => "PCM".to_owned(),
        "dsd" => "DSD".to_owned(),
        "vorbis" => "Vorbis".to_owned(),
        "aiff" => "AIFF".to_owned(),
        _ => codec.to_uppercase(),
    }
}

/// « 96 kHz », « 44,1 kHz » (séparateur décimal de la langue).
fn sample_rate_label(hz: f64, lang: Lang) -> String {
    let tenths = (hz / 100.0).round() as i64;
    let (whole, tenth) = (tenths / 10, tenths % 10);
    let separator = if lang == Lang::Fr { ',' } else { '.' };
    if tenth == 0 {
        format!("{whole} kHz")
    } else {
        format!("{whole}{separator}{tenth} kHz")
    }
}

/// Ce que le format déclare, en mots courts (`formatParts`) : (mention, codec, détail).
fn parts(format: &AudioFormat, lang: Lang) -> (Option<String>, String, Option<String>) {
    let mut pieces = Vec::new();
    if format.lossless {
        if let Some(bits) = format.bit_depth.filter(|bits| *bits > 0.0) {
            pieces.push(t!("music:player.bits", count = bits as i64));
        }
        if let Some(rate) = format.sample_rate.filter(|rate| *rate > 0.0) {
            pieces.push(sample_rate_label(rate, lang));
        }
    } else if let Some(bitrate) = format.bitrate.filter(|bitrate| *bitrate > 0.0) {
        pieces.push(t!("music:player.kbps", count = (bitrate / 1000.0).round() as i64));
    } else if let Some(rate) = format.sample_rate.filter(|rate| *rate > 0.0) {
        pieces.push(sample_rate_label(rate, lang));
    }
    // Haute résolution : au-delà du CD (plus de 16 bits ou de 48 kHz), sans perte.
    let hi_res =
        format.lossless && (format.bit_depth.unwrap_or(0.0) > 16.0 || format.sample_rate.unwrap_or(0.0) > 48_000.0);
    let quality = if hi_res {
        Some(t!("music:player.hiRes"))
    } else if format.lossless {
        Some(t!("music:player.lossless"))
    } else {
        None
    };
    let detail = (!pieces.is_empty()).then(|| pieces.join(" · "));
    (quality, codec_label(&format.codec), detail)
}

/// Un mot (`compact`, la mention si elle est vraie, sinon le codec), ou le pictogramme seul (`only_icon`).
pub fn format_badge(format: &AudioFormat, only_icon: bool, accent: Rgba) -> Option<AnyElement> {
    if format.codec.is_empty() {
        return None;
    }
    let p = crate::theme::palette().base;
    let (quality, codec, detail) = parts(format, current_lang());
    let rest = match &detail {
        Some(detail) => format!("{codec} · {detail}"),
        None => codec.clone(),
    };
    let full = match &quality {
        Some(quality) => format!("{quality} · {rest}"),
        None => rest,
    };
    let chip = div()
        .id("octave-dock-quality")
        .flex()
        .flex_none()
        .h(px(22.0))
        .items_center()
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft);
    if only_icon {
        let tip = t!("music:shell.quality", detail = full);
        let tone = if quality.is_some() { accent } else { p.text_tertiary };
        return Some(
            chip.w(px(22.0))
                .justify_center()
                .tooltip(components::tip(tip))
                .child(icon(Icon::Waveform, px(12.0), tone))
                .into_any_element(),
        );
    }
    Some(
        chip.gap(px(6.0))
            .px_2()
            .text_size(px(11.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .tooltip(components::tip(full))
            .child(match quality {
                Some(quality) => div().text_color(accent).child(quality),
                None => div().child(codec),
            })
            .into_any_element(),
    )
}

/// La qualité EN ENTIER (la méta d'un album : « MP3 · 64 kb/s », « Hi-Res · FLAC · 24 bits · 96 kHz »),
/// aux couleurs de la page.
pub fn full_badge(format: &AudioFormat) -> Option<AnyElement> {
    if format.codec.is_empty() {
        return None;
    }
    let oc = crate::theme::palette();
    let p = oc.base;
    let (quality, codec, detail) = parts(format, current_lang());
    let rest = match &detail {
        Some(detail) => format!("{codec} · {detail}"),
        None => codec,
    };
    Some(
        div()
            .flex()
            .flex_none()
            .h(px(22.0))
            .items_center()
            .gap(px(6.0))
            .rounded(theme::RADIUS_SM)
            .bg(p.fill_soft)
            .px_2()
            .text_size(px(11.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .children(quality.map(|quality| div().text_color(oc.accent).child(quality)))
            .child(div().truncate().child(rest))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use tentacle_gpui_kit::i18n::Lang;

    use super::{codec_label, sample_rate_label};

    #[test]
    fn un_codec_se_lit_par_son_nom() {
        assert_eq!(codec_label("flac"), "FLAC");
        assert_eq!(codec_label("wma"), "WMA");
    }

    #[test]
    fn une_frequence_se_lit_dans_la_langue() {
        assert_eq!(sample_rate_label(44_100.0, Lang::Fr), "44,1 kHz");
        assert_eq!(sample_rate_label(44_100.0, Lang::En), "44.1 kHz");
    }
}
