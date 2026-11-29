//! La lecture TOLÉRANTE d'une réponse de Jellyfin.
//!
//! Le TypeScript d'avant lisait du JSON sans le valider : un champ absent,
//! `null` ou du mauvais type valait « rien », jamais une erreur. Les modèles
//! gardent ce comportement — un champ illisible est `None`, le reste du titre
//! est lu. Une rangée de 200 titres ne tombe pas pour un champ.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

/// Les champs d'un objet ; tout ce qui n'est pas un objet n'en a aucun.
pub fn object<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Map<String, Value>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::Object(fields) => fields,
        _ => Map::new(),
    })
}

/// Un champ : absent, `null` ou illisible → `None`.
pub fn take<T: DeserializeOwned>(fields: &mut Map<String, Value>, name: &str) -> Option<T> {
    fields.remove(name).and_then(|value| serde_json::from_value(value).ok())
}

/// Déclare un modèle de Jellyfin. Chaque champ dit SON NOM DANS L'API (il
/// traverse le réseau et la porte : il ne se renomme pas), est FACULTATIF et
/// lu avec tolérance ; rien d'absent n'est réécrit, pour qu'un client reçoive
/// la forme qu'il recevait de Jellyfin. Les champs de `always` sont toujours
/// rendus (illisibles, ils valent leur défaut).
macro_rules! jellyfin_model {
    (
        $(#[$outer:meta])*
        pub struct $name:ident {
            $(always { $( $(#[$rmeta:meta])* $rapi:literal => $rfield:ident : $rty:ty ),* $(,)? })?
            $( $(#[$meta:meta])* $api:literal => $field:ident : $ty:ty ),* $(,)?
        }
    ) => {
        $(#[$outer])*
        #[derive(Clone, Debug, Default, PartialEq, serde::Serialize, ts_rs::TS)]
        #[ts(export)]
        pub struct $name {
            $($(
                $(#[$rmeta])*
                #[serde(rename = $rapi)]
                pub $rfield: $rty,
            )*)?
            $(
                $(#[$meta])*
                #[serde(rename = $api, skip_serializing_if = "Option::is_none")]
                #[ts(optional)]
                pub $field: Option<$ty>,
            )*
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[allow(unused_mut)]
                let mut fields = $crate::jellyfin::models::lenient::object(deserializer)?;
                Ok(Self {
                    $($(
                        $rfield: $crate::jellyfin::models::lenient::take(&mut fields, $rapi).unwrap_or_default(),
                    )*)?
                    $( $field: $crate::jellyfin::models::lenient::take(&mut fields, $api), )*
                })
            }
        }
    };
}

pub(crate) use jellyfin_model;
