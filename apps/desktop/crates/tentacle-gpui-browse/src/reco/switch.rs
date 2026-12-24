//! « Pour vous · Affiner » : les deux sections des recommandations, en tête de page. Des LIENS : chacune a
//! son adresse, et passer de l'une à l'autre REMPLACE l'adresse (un aller-retour n'empile pas l'historique).
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{i18n, route};

/// Les deux sections, et leurs adresses (`lib/recoSections.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoSection {
    ForYou,
    Refine,
}

pub const RECO_PATH: &str = "/recommendations";
pub const RECO_REFINE_PATH: &str = "/recommendations/refine";

pub fn section_switch(current: RecoSection) -> Segmented {
    let path = match current {
        RecoSection::ForYou => RECO_PATH,
        RecoSection::Refine => RECO_REFINE_PATH,
    };
    Segmented::new("reco.section")
        .option(RECO_PATH, i18n::tr("swipe:sectionForYou"))
        .option(RECO_REFINE_PATH, i18n::tr("swipe:sectionRefine"))
        .selected(path)
        .on_select(|path, _, cx| route::replace(path.to_owned(), cx))
}
