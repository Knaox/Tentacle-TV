//! « VOS GENRES » et « VF OU VO ? » (`.bar`, la barre partagée) : le temps par genre, puis la part de chaque
//! version d'après la piste audio LUE. Tant que l'échantillon est mince, on dit depuis quand on mesure.
use gpui::{Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{t, theme};

use super::super::look::{Line, bars, small};
use super::super::words::{day, duration, percent};

/// L'ordre des versions dans la barre.
const VERSIONS: [&str; 3] = ["original", "local", "otherDubs"];
/// Sous cette part, le nom d'une version ne tient plus dans son morceau : il se lit dessous.
const NAMED_FROM: f64 = 0.2;

/// Les genres ; `None` : aucun.
pub fn genres(stats: &StatsPage, raw: &Value) -> Option<Div> {
    let most = stats.genres.first()?.share.max(0.001);
    let seconds = |rank: usize| raw["genres"][rank]["seconds"].as_f64().unwrap_or(0.0);
    let lines = stats.genres.iter().enumerate().map(|(rank, genre)| Line {
        label: genre.label.clone(),
        fill: (genre.share / most) as f32,
        value: format!("{} · {}", duration(seconds(rank)), genre.percent),
        muted: false,
    });
    Some(
        div()
            .child(title(t!("stats:genresTitle"), TitleSize::D3))
            .child(div().mt(px(14.0)).child(bars(lines.collect(), 116.0)))
            .child(small(t!("stats:genresNote")).mt(px(6.0))),
    )
}

/// « VF ou VO ? » ; `None` : rien relevé, et rien en cours de relevé.
pub fn versions(raw: &Value) -> Option<Div> {
    let p = theme::palette();
    let listening = &raw["listening"];
    let block = || div().child(title(t!("stats:listeningTitle"), TitleSize::D3));
    let Some(shares) = listening["versions"].as_object() else {
        let since = listening["since"].as_str()?;
        let date = day(since.get(..10).unwrap_or(since), true);
        return Some(block().child(small(t!("stats:listeningPending", date = date)).mt(px(8.0))));
    };
    let share = |version: &str| shares.get(version).and_then(Value::as_f64).unwrap_or(0.0);
    let present: Vec<&str> = VERSIONS.into_iter().filter(|version| share(version) > 0.0).collect();
    let fills = [
        (p.accent, p.on_accent),
        (p.fill_medium, p.text_primary),
        (p.fill_soft, p.text_secondary),
    ];
    let name = |version: &str| {
        format!(
            "{}, {}",
            t!(&format!("stats:version_{version}")),
            percent(share(version))
        )
    };
    let mut bar = div()
        .mt(px(14.0))
        .h(px(38.0))
        .flex()
        .gap(px(3.0))
        .rounded(px(9.0))
        .overflow_hidden()
        .text_size(px(14.0))
        .line_height(px(38.0))
        .font_weight(theme::WEIGHT_650);
    let mut below = Vec::new();
    for (rank, version) in present.iter().enumerate() {
        let (fill, ink) = fills[rank.min(2)];
        let named = share(version) >= NAMED_FROM;
        if !named {
            below.push((fill, name(version)));
        }
        let mut part = div()
            .h_full()
            .rounded(px(3.0))
            .bg(fill)
            .text_color(ink)
            .overflow_hidden();
        part.style().flex_grow = Some(share(version) as f32);
        part.style().flex_basis = Some(px(0.0).into());
        bar = bar.child(part.when(named, |part| part.px(px(12.0)).whitespace_nowrap().child(name(version))));
    }
    let measured = listening["versionSeconds"].as_f64().unwrap_or(0.0);
    Some(
        block()
            .child(bar)
            .children((!below.is_empty()).then(|| {
                div()
                    .mt(px(8.0))
                    .flex()
                    .gap(px(16.0))
                    .text_size(px(13.0))
                    .text_color(p.text_secondary)
                    .children(below.into_iter().map(|(fill, said)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.0))
                            .child(div().size(px(10.0)).rounded(px(3.0)).bg(fill))
                            .child(said)
                    }))
            }))
            .child(small(t!("stats:listeningVersionBase", duration = duration(measured))).mt(px(8.0))),
    )
}
