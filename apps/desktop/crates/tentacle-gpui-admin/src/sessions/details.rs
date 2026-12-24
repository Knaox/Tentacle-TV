//! Ce qu'une lecture dit d'elle (`SessionCard.tsx`, `PlaybackDetails.tsx`, `DeliveryChip.tsx`) : la
//! pastille de livraison (direct, remux, son, vidéo), le résumé chiffré de la page, le pourquoi d'un
//! transcodage, l'application et l'appareil, l'étiquette d'un invité de la Famille.
use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, SharedString, Stateful, Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminSessionApp, AdminSessionCard, admin_humanize_reason};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::i18n::{current_lang, lookup, translate_with};
use tentacle_gpui_kit::{t, theme};

use crate::kit::Tone;

/// (libellé, compteur, infobulle, ton) d'une livraison.
fn delivery_style(kind: &str) -> (&'static str, &'static str, &'static str, Tone) {
    match kind {
        "direct" => ("directPlay", "countDirect", "directPlayHint", Tone::Success),
        "remux" => ("remux", "countRemux", "remuxHint", Tone::Success),
        "audio" => ("audioTranscode", "countAudio", "audioTranscodeHint", Tone::Warning),
        "video" => ("transcode", "countVideo", "transcodeHint", Tone::Warning),
        _ => ("pending", "countPending", "pendingHint", Tone::Neutral),
    }
}

/// L'étiquette de livraison ; `count` : celle du résumé (« 2 en direct »).
pub fn delivery_chip(kind: &str, count: Option<u32>) -> Stateful<Div> {
    let (label, counter, hint, tone) = delivery_style(kind);
    let text = match count {
        Some(count) => t!(&format!("sessions:{counter}"), count = count),
        None => t!(&format!("sessions:{label}")),
    };
    // Ce que la livraison veut dire, au survol (H-6).
    div()
        .id(SharedString::from(format!("delivery-{kind}-{}", count.unwrap_or(0))))
        .title(t!(&format!("sessions:{hint}")))
        .flex_none()
        .child(crate::kit::pill(tone, text, true))
}

/// Combien de lectures par livraison, au bout du titre de la section.
pub fn summary(counts: &[(String, u32)]) -> Div {
    div().flex().flex_wrap().justify_end().gap(px(6.0)).children(
        counts
            .iter()
            .filter(|(_, count)| *count > 0)
            .map(|(kind, count)| delivery_chip(kind, Some(*count))),
    )
}

fn short_key(kind: &str) -> &'static str {
    match kind {
        "direct" => "sessions:directPlayShort",
        "remux" => "sessions:remuxShort",
        "audio" => "sessions:audioTranscodeShort",
        "video" => "sessions:transcodeShort",
        _ => "sessions:pendingShort",
    }
}

/// Une ligne « libellé  valeur ».
fn row(label: String, value: Div) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .gap(px(10.0))
        .child(div().min_w(px(72.0)).text_color(p.text_tertiary).child(label))
        .child(value.min_w_0().flex_1().text_color(p.text_secondary))
}

/// Ce que la lecture dit d'elle : l'application, puis comment le média arrive — ou qu'une extension la joue.
pub fn facts(card: &AdminSessionCard) -> Div {
    let p = theme::palette();
    let told = div().child(app_label(&card.app, card.subline.clone()));
    if card.from_extension {
        told.child(
            div()
                .text_color(p.text_tertiary)
                .child(t!("sessions:extensionPlayback")),
        )
    } else {
        told.child(playback_details(card))
    }
}

/// Comment le média arrive, et pourquoi il est converti.
fn playback_details(card: &AdminSessionCard) -> Div {
    let p = theme::palette();
    let explanation = &card.explanation;
    let encoder = explanation.encoder.as_deref().map(|name| {
        if name == "software" {
            t!("sessions:software")
        } else {
            t!("sessions:encoderHardware", name = name.to_owned())
        }
    });
    let completion = card
        .completion
        .map(|percent| t!("sessions:completion", percent = percent));
    let what: Vec<String> = [Some(t!(short_key(&card.delivery))), encoder, completion]
        .into_iter()
        .flatten()
        .collect();
    let lang = current_lang();
    let reasons: Vec<String> = explanation
        .reasons
        .iter()
        .map(|line| {
            let key = format!("sessions:{}", line.key);
            if lookup(lang, &key).is_none() {
                return admin_humanize_reason(&line.reason);
            }
            let params: Vec<(&str, String)> = line
                .params
                .iter()
                .map(|(name, value)| (name.as_str(), value.clone()))
                .collect();
            translate_with(lang, &key, &params)
        })
        .collect();
    let mut list = div().flex().flex_col().gap(px(2.0));
    if card.delivery != "direct" {
        let why = match reasons.len() {
            0 => div().text_color(p.text_tertiary).child(t!("sessions:whyUnknown")),
            1 => div().child(reasons[0].clone()),
            _ => reasons.iter().fold(div().flex().flex_col().gap(px(2.0)), |list, text| {
                list.child(format!("• {text}"))
            }),
        };
        list = list.child(row(t!("sessions:why"), why));
    }
    if !explanation.changes.is_empty() {
        list = list.child(row(
            t!("sessions:changes"),
            div().child(explanation.changes.join(" · ")),
        ));
    }
    if let Some(line) = &card.source_line {
        list = list.child(row(t!("sessions:source"), div().child(line.clone())));
    }
    let list = if what.len() > 1 {
        list.child(row(t!("mueAdmin:sessions.how"), div().child(what.join(" · "))))
    } else {
        list
    };
    list
}

/// L'application, sa version (en chiffres) et l'appareil (`SessionAppLabel`).
pub fn app_label(app: &AdminSessionApp, after: Option<String>) -> Stateful<Div> {
    let p = theme::palette();
    let tail = [app.device.clone(), after]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    let lead = !app.name.is_empty() || app.version.is_some();
    // Coupé, le libellé se lit entier au survol (`title={full}`, H-6).
    let full = [
        Some(app.name.clone()),
        app.version.clone(),
        (!tail.is_empty()).then(|| tail.clone()),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    div()
        .id("session-app")
        .title(full)
        .flex()
        .min_w_0()
        .truncate()
        .text_color(p.text_tertiary)
        .child(app.name.clone())
        .when_some(app.version.clone(), |label, version| {
            label.child(
                div()
                    .when(!app.name.is_empty(), |version| version.ml(px(4.0)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .child(version),
            )
        })
        .when(!tail.is_empty(), |label| {
            label.child(if lead { format!(" · {tail}") } else { tail.clone() })
        })
}

/// L'étiquette d'un invité de la Famille (« Invité de … »).
pub fn guest_tag(owner: Option<&String>) -> Option<Div> {
    let owner = owner.filter(|owner| !owner.is_empty())?;
    Some(crate::kit::pill(
        Tone::Brand,
        t!("family:guestOf", owner = owner.clone()),
        true,
    ))
}
