//! Ce qu'une lecture dit d'elle (`SessionCard.tsx`, `PlaybackDetails.tsx`, `DeliveryChip.tsx`) : la
//! pastille de livraison (direct, remux, son, vidéo), le résumé chiffré de la page, le pourquoi d'un
//! transcodage, l'application et l'appareil, l'étiquette d'un invité de la Famille.
use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Rgba, SharedString, Stateful, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminSessionApp, AdminSessionCard, admin_humanize_reason};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::i18n::{current_lang, lookup, translate_with};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// (libellé, compteur, infobulle, fond, encre, icône) d'une livraison.
fn delivery_style(kind: &str) -> (&'static str, &'static str, &'static str, Rgba, Rgba, Icon) {
    let p = theme::palette();
    match kind {
        "direct" => (
            "directPlay",
            "countDirect",
            "directPlayHint",
            p.status_success_bg,
            p.status_success_fg,
            Icon::CheckCircleBold,
        ),
        "remux" => (
            "remux",
            "countRemux",
            "remuxHint",
            p.status_info_bg,
            p.status_info_fg,
            Icon::PackageBold,
        ),
        "audio" => (
            "audioTranscode",
            "countAudio",
            "audioTranscodeHint",
            p.status_warning_bg,
            p.status_warning_fg,
            Icon::WaveformBold,
        ),
        "video" => (
            "transcode",
            "countVideo",
            "transcodeHint",
            p.status_warning_bg,
            p.status_warning_fg,
            Icon::CpuBold,
        ),
        _ => (
            "pending",
            "countPending",
            "pendingHint",
            p.fill_soft,
            p.text_secondary,
            Icon::HourglassBold,
        ),
    }
}

/// La pastille de livraison ; `count` : celle du résumé (« 2 en direct »).
pub fn delivery_chip(kind: &str, count: Option<u32>, small: bool) -> Stateful<Div> {
    let (label, counter, hint, fill, ink, glyph) = delivery_style(kind);
    let text = match count {
        Some(count) => t!(&format!("sessions:{counter}"), count = count),
        None => t!(&format!("sessions:{label}")),
    };
    // Ce que la livraison veut dire, au survol (`title={t(style.hint)}`, H-6).
    div()
        .id(SharedString::from(format!("delivery-{kind}-{}", count.unwrap_or(0))))
        .title(t!(&format!("sessions:{hint}")))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(if small { 4.0 } else { 6.0 }))
        .h(px(if small { 24.0 } else { 28.0 }))
        .px(px(if small { 8.0 } else { 10.0 }))
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .when(kind == "video", |chip| {
            chip.border_1().border_color(theme::palette().status_warning)
        })
        .text_size(px(if small { 11.0 } else { 11.5 }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(icon(glyph, px(if small { 12.0 } else { 13.0 }), ink))
        .child(text)
}

/// Le résumé sous l'en-tête : « 3 lectures », un filet, puis une pastille par livraison.
pub fn summary(counts: &[(String, u32)]) -> Div {
    let p = theme::palette();
    let playing: u32 = counts.iter().map(|(_, count)| count).sum();
    let mut line = div().flex().flex_wrap().items_center().gap(px(8.0)).child(
        div()
            .text_size(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text_secondary)
            .child(t!("sessions:playingCount", count = playing)),
    );
    if playing > 0 {
        line = line.child(div().mx(px(4.0)).h(px(16.0)).w(px(1.0)).bg(p.border_subtle));
    }
    for (kind, count) in counts.iter().filter(|(_, count)| *count > 0) {
        line = line.child(delivery_chip(kind, Some(*count), true));
    }
    line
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

/// Une ligne « libellé · valeur » de la liste de définitions.
fn row(label: String, value: Div) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .gap(px(12.0))
        .child(div().min_w(px(72.0)).text_color(p.text_tertiary).child(label))
        .child(value.min_w_0().flex_1().text_color(p.text_secondary))
}

/// Comment le média arrive, et pourquoi il est converti.
pub fn playback_details(card: &AdminSessionCard) -> Div {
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
    let mut list = div().flex().flex_col().gap(px(4.0));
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
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.0))
                .gap_y(px(4.0))
                .child(delivery_chip(&card.delivery, None, false))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(what.join(" · ")),
                ),
        )
        .child(list)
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
    let p = theme::palette();
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .h(px(24.0))
            .px(px(8.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent_soft)
            .text_size(px(11.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.accent)
            .child(icon(Icon::UsersBold, px(12.0), p.accent))
            .child(t!("family:guestOf", owner = owner.clone())),
    )
}
