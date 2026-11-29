//! Les personnes aimées d'un générique : la correspondance se fait sur le NOM, sans casse
//! (le casting Jellyfin ne connaît que lui), une clé par nom, dans l'ordre.

use super::reco_people::{LikedPerson, liked_ids};

fn liked(person_id: f64, name: &str) -> LikedPerson {
    LikedPerson {
        person_id,
        name: name.to_owned(),
        profile_path: None,
        profile_url: None,
    }
}

#[test]
fn chaque_nom_du_generique_recoit_sa_cle_ou_rien() {
    let people = [liked(31.0, "Keanu Reeves"), liked(7.0, "Carrie-Anne Moss")];
    let names = ["keanu reeves", "Laurence Fishburne", "Carrie-Anne Moss", ""].map(str::to_owned);
    assert_eq!(liked_ids(&people, &names), [Some(31.0), None, Some(7.0), None]);
}
