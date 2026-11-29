//! Copie de `tentacle-gpui-offline/src/format.rs` (les zones ne se lisent pas entre elles) :
//! les TAILLES écrites comme `downloads/presets.ts` → `formatBytes`.
//!
//! Les TAILLES écrites (`downloads/presets.ts` → `formatBytes`) : Gio au-delà d'un Gio (une
//! décimale sous dix, au séparateur de la langue), sinon Mio, sinon Kio ; « — » quand on ne sait pas.

/// `formatBytes(bytes)` ; `decimal_comma` : la langue écrit « 4,3 » (français), sinon « 4.3 ».
pub fn bytes(value: Option<i64>, decimal_comma: bool) -> String {
    let Some(value) = value.filter(|value| *value >= 0) else {
        return "—".to_owned();
    };
    let value = value as f64;
    let gib = value / (1024.0 * 1024.0 * 1024.0);
    if gib >= 1.0 {
        if gib >= 10.0 {
            return format!("{} Gio", gib.round());
        }
        let text = format!("{gib:.1}");
        return format!("{} Gio", if decimal_comma { text.replace('.', ",") } else { text });
    }
    let mib = value / (1024.0 * 1024.0);
    if mib >= 1.0 {
        return format!("{} Mio", mib.round());
    }
    format!("{} Kio", (value / 1024.0).round().max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_tailles_s_ecrivent_comme_le_web() {
        assert_eq!(bytes(None, true), "—");
        assert_eq!(bytes(Some(-1), true), "—");
        assert_eq!(bytes(Some(14 * 1024 * 1024 + 300_000), true), "14 Mio");
        assert_eq!(bytes(Some(4_617_089_843), true), "4,3 Gio");
        assert_eq!(bytes(Some(4_617_089_843), false), "4.3 Gio");
        assert_eq!(bytes(Some(293_131_517_952), true), "273 Gio");
        assert_eq!(bytes(Some(512), true), "1 Kio");
    }
}
