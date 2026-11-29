//! Le générique : les cas de `castCredits.test.ts` et d'`initials`.

use serde_json::{Value, json};

use super::cast_credits::{CastCredits, cast_credits as credits, initials};

/// Une photo pour qui a une étiquette, comme Jellyfin.
fn cast_credits(people: &[Value], max: usize) -> CastCredits {
    credits(people, max, &|id, tag| {
        tag.map(|tag| format!("/Items/{id}/Images/Primary?tag={tag}"))
    })
}

fn p(id: &str, kind: &str, role: Option<&str>) -> Value {
    json!({ "Id": id, "Name": format!("N-{id}"), "Type": kind, "Role": role, "PrimaryImageTag": format!("t-{id}") })
}

#[test]
fn l_equipe_reunit_les_metiers_d_une_meme_personne_dans_l_ordre_du_generique() {
    let cast = cast_credits(
        &[
            p("fd", "Writer", None),
            p("fd", "Director", None),
            p("nm", "Producer", None),
        ],
        30,
    );
    let crew: Vec<(&str, Vec<&str>, &str)> = cast
        .crew
        .iter()
        .map(|credit| {
            (
                credit.id.as_str(),
                credit.crew_roles.iter().map(String::as_str).collect(),
                credit.link_role.as_str(),
            )
        })
        .collect();
    assert_eq!(
        crew,
        [
            ("fd", vec!["Director", "Writer"], "Director"),
            ("nm", vec!["Producer"], "Producer")
        ]
    );
}

#[test]
fn chaque_metier_est_borne_deux_producteurs_au_plus() {
    let cast = cast_credits(
        &[
            p("a", "Producer", None),
            p("b", "Producer", None),
            p("c", "Producer", None),
        ],
        30,
    );
    let ids: Vec<&str> = cast.crew.iter().map(|credit| credit.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
}

#[test]
fn la_distribution_reunit_les_personnages_guest_star_compris_et_se_borne() {
    let cast = cast_credits(
        &[
            p("x", "Actor", Some("Red")),
            p("y", "GuestStar", Some("Tommy")),
            p("x", "Actor", Some("Narrateur")),
            p("z", "Actor", None),
        ],
        2,
    );
    let actors: Vec<(&str, Option<&str>)> = cast
        .actors
        .iter()
        .map(|credit| (credit.id.as_str(), credit.character.as_deref()))
        .collect();
    assert_eq!(actors, [("x", Some("Red / Narrateur")), ("y", Some("Tommy"))]);
}

#[test]
fn les_credits_qu_on_ne_montre_pas_restent_dehors() {
    let cast = cast_credits(&[p("q", "Lyricist", None)], 30);
    assert!(cast.crew.is_empty() && cast.actors.is_empty());
    let photo = cast_credits(&[p("a", "Actor", None)], 30);
    assert_eq!(
        photo.actors[0].image_url.as_deref(),
        Some("/Items/a/Images/Primary?tag=t-a")
    );
    let empty = cast_credits(&[], 30);
    assert!(empty.crew.is_empty() && empty.actors.is_empty());
}

#[test]
fn les_initiales_prennent_le_premier_et_le_dernier_mot() {
    assert_eq!(initials("Fritz Lang"), "FL");
    assert_eq!(initials("Brigitte Helm Von Test"), "BT");
    assert_eq!(initials("cher"), "C");
    assert_eq!(initials("  "), "");
}
