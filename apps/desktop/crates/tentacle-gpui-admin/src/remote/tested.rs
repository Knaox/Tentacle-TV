//! Ce que le serveur voit des adresses de Jellyfin après « Tester » (`AddressTestResults`).
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_gpui_kit::{t, theme};

use super::text;
use crate::kit::{self, Tone};

/// Ce que le serveur voit des adresses de Jellyfin (`AddressTestResults`), ligne par ligne.
pub(super) fn test_results(result: &Value) -> Div {
    let p = theme::palette();
    let mut list = div().rounded(theme::RADIUS_MD).bg(p.surface_2);
    let mut rows = 0;
    for (key, label) in [
        ("private", "remoteAccess:testPrivate"),
        ("public", "remoteAccess:testPublic"),
    ] {
        let Some(probe) = result.get(key).filter(|probe| probe.is_object()) else {
            continue;
        };
        let mut line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .px(px(12.0))
            .py(px(10.0))
            .when(rows > 0, |line| line.border_t_1().border_color(p.border_subtle))
            .child(
                div()
                    .mr_auto()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_primary)
                    .child(t!(label)),
            );
        if probe.get("ok") == Some(&Value::Bool(true)) {
            let version = text(probe, "/version");
            line = line.child(kit::pill(
                Tone::Success,
                t!(
                    "remoteAccess:testOk",
                    version = if version.is_empty() { "?" } else { version }
                ),
                true,
            ));
            if probe.get("sameOrigin") == Some(&Value::Bool(true)) {
                line = line.child(kit::pill(Tone::Success, t!("remoteAccess:testSameOrigin"), true));
            } else if let Some(cors) = probe.get("corsOk").and_then(Value::as_bool) {
                line = line.child(kit::pill(
                    if cors { Tone::Success } else { Tone::Warning },
                    t!(if cors {
                        "remoteAccess:testCorsOk"
                    } else {
                        "remoteAccess:testCorsRefused"
                    }),
                    true,
                ));
            }
        } else {
            let error = text(probe, "/error");
            line = line.child(kit::pill(
                if key == "public" { Tone::Neutral } else { Tone::Error },
                t!(
                    "remoteAccess:testUnreachable",
                    error = if error.is_empty() { "?" } else { error }
                ),
                true,
            ));
        }
        list = list.child(line);
        rows += 1;
    }
    div().flex().flex_col().gap(px(8.0)).child(list)
}
