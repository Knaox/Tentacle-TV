//! La table des routes, face au contrat TypeScript (`familyRoutes.parity.test.ts`).

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::*;
use crate::family::callers::FAMILY_CALLERS;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Op {
    Table,
    FamilyPath {
        name: String,
        #[serde(default)]
        params: BTreeMap<String, String>,
    },
    SplitFamilyPath {
        path: String,
    },
}

#[test]
fn matches_the_typescript_contract_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/routes.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::Table => json(FAMILY_ROUTES.as_slice()),
            Op::FamilyPath { name, params } => {
                let params: Vec<(&str, &str)> = params
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str()))
                    .collect();
                value!({ "path": family_path(&name, &params) })
            }
            Op::SplitFamilyPath { path } => json(split_family_path(&path)),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn every_caller_of_a_route_is_a_known_caller() {
    for route in FAMILY_ROUTES {
        assert!(!route.callers.is_empty(), "{} : une route sans appelant", route.name);
        for caller in route.callers {
            assert!(
                FAMILY_CALLERS.contains(caller),
                "{} : appelant inconnu « {caller} »",
                route.name
            );
        }
    }
    // Aucun jeton ni PIN dans une URL : seuls des identifiants de profil ou de famille.
    assert_eq!(
        family_path("setGuestPin", &[("userId", "a b")]).as_deref(),
        Some("/api/family/guests/a%20b/pin")
    );
    assert_eq!(family_path("setGuestPin", &[]), None);
}
