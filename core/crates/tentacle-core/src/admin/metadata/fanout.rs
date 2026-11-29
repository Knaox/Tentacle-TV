//! Le calcul des recommandations de tous les comptes que la pose d'une clé TMDB déclenche
//! (`recoFanout.ts`, `fanout` de `GET /api/admin/metadata`) : pendant la passe, « préparation » tant
//! que les comptes ne sont pas comptés, puis un compteur ; après, le bilan de la dernière passe — si
//! elle a porté sur au moins un compte et que son heure de fin se lit (un serveur d'avant le bilan
//! n'en donne pas). Sans clé, le bilan d'une passe d'avant le retrait mentirait : rien, sauf une
//! passe en cours.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::library::detail::iso_date::parse_iso_ms;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "AdminRecoFanoutView")]
pub enum FanoutView {
    Preparing,
    Running {
        processed: u32,
        total: u32,
    },
    Done {
        #[serde(rename = "upToDate")]
        up_to_date: u32,
        failed: u32,
        /// Fin de la passe, millisecondes depuis 1970.
        #[serde(rename = "finishedAt")]
        #[ts(type = "number")]
        finished_at: i64,
    },
    Interrupted {
        processed: u32,
        total: u32,
        #[serde(rename = "finishedAt")]
        #[ts(type = "number")]
        finished_at: i64,
    },
}

impl FanoutView {
    /// Une passe en cours : la page se relit (toutes les 4 s, comme CEF).
    pub fn running(&self) -> bool {
        matches!(self, Self::Preparing | Self::Running { .. })
    }
}

fn count(fanout: &Value, key: &str) -> u32 {
    fanout
        .get(key)
        .and_then(Value::as_u64)
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
}

/// `fanoutView` — ce que la page dit de `fanout`, la clé TMDB posée ou non.
pub fn fanout_view(fanout: Option<&Value>, tmdb_configured: bool) -> Option<FanoutView> {
    let fanout = fanout.filter(|fanout| fanout.is_object())?;
    let (processed, total) = (count(fanout, "processed"), count(fanout, "total"));
    if fanout.get("running").and_then(Value::as_bool) == Some(true) {
        return Some(if total > 0 {
            FanoutView::Running {
                processed: processed.min(total),
                total,
            }
        } else {
            FanoutView::Preparing
        });
    }
    if !tmdb_configured || total == 0 {
        return None;
    }
    let finished_at = fanout
        .get("finishedAt")
        .and_then(Value::as_str)
        .and_then(parse_iso_ms)?;
    if processed < total {
        return Some(FanoutView::Interrupted {
            processed,
            total,
            finished_at,
        });
    }
    let failed = count(fanout, "failed").min(processed);
    Some(FanoutView::Done {
        up_to_date: processed - failed,
        failed,
        finished_at,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_running_pass_prepares_then_counts() {
        let preparing = json!({ "running": true, "processed": 0, "total": 0 });
        assert_eq!(fanout_view(Some(&preparing), false), Some(FanoutView::Preparing));
        let running = json!({ "running": true, "processed": 9, "total": 4 });
        assert_eq!(
            fanout_view(Some(&running), true),
            Some(FanoutView::Running { processed: 4, total: 4 })
        );
        assert!(fanout_view(Some(&running), true).is_some_and(|view| view.running()));
    }

    #[test]
    fn a_finished_pass_tells_its_outcome_only_with_a_key() {
        let done = json!({ "running": false, "processed": 5, "total": 5, "failed": 2,
            "finishedAt": "2026-11-24T12:00:00.000Z" });
        assert_eq!(
            fanout_view(Some(&done), true),
            Some(FanoutView::Done {
                up_to_date: 3,
                failed: 2,
                finished_at: 1_795_521_600_000
            })
        );
        assert_eq!(fanout_view(Some(&done), false), None);
        let cut = json!({ "running": false, "processed": 2, "total": 5, "finishedAt": "2026-11-24T12:00:00Z" });
        assert!(matches!(
            fanout_view(Some(&cut), true),
            Some(FanoutView::Interrupted {
                processed: 2,
                total: 5,
                ..
            })
        ));
    }

    #[test]
    fn an_older_server_or_an_empty_pass_says_nothing() {
        assert_eq!(fanout_view(None, true), None);
        let no_end = json!({ "running": false, "processed": 5, "total": 5 });
        assert_eq!(fanout_view(Some(&no_end), true), None);
        let empty = json!({ "running": false, "processed": 0, "total": 0, "finishedAt": "2026-11-24T12:00:00Z" });
        assert_eq!(fanout_view(Some(&empty), true), None);
    }
}
