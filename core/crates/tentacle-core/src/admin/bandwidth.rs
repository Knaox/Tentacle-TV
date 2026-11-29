//! ADMIN › TÉLÉCHARGEMENTS › PLAFOND DE DÉBIT — le débit que le serveur
//! consacre aux transferts hors ligne, un pour les clients extérieurs, un pour
//! le réseau local, et les adresses à traiter comme locales. Réglage du
//! SERVEUR (`/api/admin/downloads/bandwidth`), pas de Jellyfin.
//! Portage de `apps/web/src/pages/adminBandwidthUnits.ts` (gelé : règles et
//! tests transcrits).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;

pub const MIB: f64 = 1024.0 * 1024.0;
/// Bornes de saisie, en Mio/s : 0,1 (≈ 100 Kio/s) à 10 240 (10 Gio/s).
pub const MIN_MIB_PER_S: f64 = 0.1;
pub const MAX_MIB_PER_S: f64 = 10_240.0;
const PATH: &str = "/api/admin/downloads/bandwidth";

/// Un plafond tel que le formulaire le tient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCapDraft")]
pub struct CapDraft {
    pub enabled: bool,
    /// Le texte du champ, tel que saisi — la virgule est acceptée.
    pub mib: String,
}

/// Le réglage lu : les deux plafonds en brouillon, les adresses locales.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminBandwidth")]
pub struct BandwidthView {
    pub external: CapDraft,
    pub internal: CapDraft,
    pub internal_ips: Vec<String>,
}

/// Une décimale au plus, sans zéro inutile : 6 → « 6 », 6,5 → « 6.5 ».
pub fn format_mib(bps: f64) -> String {
    let value = (bps / MIB * 10.0).round() / 10.0;
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

pub fn to_draft(bps: Option<f64>) -> CapDraft {
    CapDraft {
        enabled: bps.is_some(),
        mib: bps.map(format_mib).unwrap_or_default(),
    }
}

/// `Ok(None)` = illimité ; `Err(())` = saisie invalide, rien à envoyer.
#[allow(clippy::result_unit_err)]
pub fn to_bps(draft: &CapDraft) -> Result<Option<f64>, ()> {
    if !draft.enabled {
        return Ok(None);
    }
    let text = draft.mib.trim().replace(',', ".");
    // `Number("1e9")` passe en JavaScript, et la borne le refuse ensuite : même verdict.
    let value: f64 = text.parse().map_err(|_| ())?;
    if !value.is_finite() || !(MIN_MIB_PER_S..=MAX_MIB_PER_S).contains(&value) {
        return Err(());
    }
    Ok(Some((value * MIB).round()))
}

fn is_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 4
        && parts.iter().all(|part| {
            (1..=3).contains(&part.len())
                && part.bytes().all(|b| b.is_ascii_digit())
                && part.parse::<u16>().is_ok_and(|n| n <= 255)
        })
}

/// Une adresse IPv4 ou IPv6, ou une plage IPv4 `a.b.c.d/n` — la même règle que le serveur.
pub fn is_valid_ip_or_cidr(entry: &str) -> bool {
    let value = entry.trim();
    if let Some((ip, bits)) = value.split_once('/') {
        return is_ipv4(ip)
            && !bits.is_empty()
            && bits.bytes().all(|b| b.is_ascii_digit())
            && bits.parse::<u8>().is_ok_and(|n| n <= 32);
    }
    is_ipv4(value)
        || (value.contains(':') && value.len() >= 2 && value.bytes().all(|b| b.is_ascii_hexdigit() || b == b':'))
}

fn read_view(raw: &Value) -> BandwidthView {
    BandwidthView {
        external: to_draft(raw.get("external").and_then(Value::as_f64)),
        internal: to_draft(raw.get("internal").and_then(Value::as_f64)),
        internal_ips: raw
            .get("internalIps")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default(),
    }
}

/// `admin.bandwidth` — le réglage lu.
pub async fn read_bandwidth(context: &CoreContext) -> Result<BandwidthView, Refusal> {
    Ok(read_view(&admin_call(context, CallMethod::Get, PATH, None).await?))
}

/// `admin.bandwidthSave` — validé ici (refus `bandwidth_invalid`, `bandwidth_ip_invalid`), écrit, relu.
pub async fn save_bandwidth(
    context: &CoreContext,
    external: &CapDraft,
    internal: &CapDraft,
    ips: &[String],
) -> Result<BandwidthView, Refusal> {
    let (Ok(external), Ok(internal)) = (to_bps(external), to_bps(internal)) else {
        return Err(Refusal("bandwidth_invalid"));
    };
    if !ips.iter().all(|ip| is_valid_ip_or_cidr(ip)) {
        return Err(Refusal("bandwidth_ip_invalid"));
    }
    let ips: Vec<&str> = ips.iter().map(|ip| ip.trim()).collect();
    let body = json!({ "external": external, "internal": internal, "internalIps": ips });
    Ok(read_view(
        &admin_call(context, CallMethod::Put, PATH, Some(&body)).await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(mib: &str) -> CapDraft {
        CapDraft {
            enabled: true,
            mib: mib.into(),
        }
    }

    #[test]
    fn brouillons_et_debits() {
        assert_eq!(
            to_draft(None),
            CapDraft {
                enabled: false,
                mib: String::new()
            }
        );
        assert_eq!(to_draft(Some(6.0 * MIB)).mib, "6");
        assert_eq!(to_draft(Some(6.5 * MIB)).mib, "6.5");
        assert_eq!(to_draft(Some(104_857.0)).mib, "0.1");
        assert_eq!(
            to_bps(&CapDraft {
                enabled: false,
                mib: "abc".into()
            }),
            Ok(None)
        );
        assert_eq!(to_bps(&on("6")), Ok(Some(6.0 * MIB)));
        assert_eq!(to_bps(&on(" 6,5 ")), Ok(Some((6.5 * MIB).round())));
        for bad in ["", "abc", "0", "0.05", "-3", "10241", "1e9"] {
            assert_eq!(to_bps(&on(bad)), Err(()), "{bad}");
        }
        for bps in [6.0 * MIB, (2.5 * MIB).round(), 10_240.0 * MIB] {
            assert_eq!(to_bps(&to_draft(Some(bps))), Ok(Some(bps)));
        }
    }

    #[test]
    fn adresses_et_plages() {
        for ok in [
            "203.0.113.5",
            " 203.0.113.5 ",
            "2001:db8::1",
            "::1",
            "203.0.113.0/24",
            "10.0.0.0/8",
        ] {
            assert!(is_valid_ip_or_cidr(ok), "{ok}");
        }
        for bad in [
            "",
            "203.0.113",
            "203.0.113.256",
            "203.0.113.0/33",
            "2001:db8::/64",
            "maison",
            "1.2.3.4/abc",
        ] {
            assert!(!is_valid_ip_or_cidr(bad), "{bad}");
        }
    }
}
