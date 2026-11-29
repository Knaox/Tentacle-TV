//! Les essais du contrôle parental à l'écran — pendant de `parentalModel.test.ts` et
//! `guestParental.test.ts` (web).

use super::parental::{AccessScheduleDto, GuestParentalCeiling, guest_parental_none};
use super::parental_age::ParentalRating;
use super::parental_model::*;

fn rating(name: &str, score: i64, sub_score: Option<i64>) -> ParentalRating {
    ParentalRating {
        name: name.to_owned(),
        score,
        sub_score,
    }
}

fn table() -> Vec<ParentalRating> {
    vec![
        rating("FR-18", 18, None),
        rating("TV-Y", 0, None),
        rating("PG-13", 13, None),
        rating("FR-12", 12, None),
        rating("12", 12, None),
        rating("FR-12", 12, None),
        rating("TV-14 V", 14, Some(1)),
        rating("TV-14", 14, None),
    ]
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|item| (*item).to_owned()).collect()
}

fn plage(day: &str, start: f64, end: f64) -> AccessScheduleDto {
    AccessScheduleDto {
        day_of_week: day.to_owned(),
        start_hour: start,
        end_hour: end,
    }
}

#[test]
fn l_echelle_regroupe_les_noms_d_un_niveau_du_plus_permissif_au_plus_strict() {
    let choices = rating_choices(&table());
    let keys: Vec<&str> = choices.iter().map(|choice| choice.key.as_str()).collect();
    assert_eq!(keys, ["0", "12", "13", "14", "14.1", "18"]);
    assert_eq!(choices[1].names, strings(&["FR-12", "12"]));
}

#[test]
fn le_niveau_pose_se_retrouve_et_une_note_inconnue_reste() {
    let choices = rating_choices(&table());
    assert_eq!(current_rating(&choices, None, None), None);
    assert_eq!(
        current_rating(&choices, Some(14), Some(1)).unwrap().names,
        strings(&["TV-14 V"])
    );
    let unknown = current_rating(&choices, Some(16), None).unwrap();
    assert_eq!((unknown.key.as_str(), unknown.names.len()), ("16", 0));
}

#[test]
fn les_noms_reunis_par_une_barre_et_raccourcis_pour_un_resume() {
    let choice = RatingChoice {
        key: "0".to_owned(),
        score: 0,
        sub_score: None,
        names: strings(&["0+", "Public Averti", "Tous Publics", "TP", "U"]),
    };
    assert_eq!(rating_label(&choice, None), "0+/Public Averti/Tous Publics/TP/U");
    assert_eq!(rating_label(&choice, Some(2)), "0+/Public Averti +3");
    let us = vec![
        rating("TV-14", 14, Some(0)),
        rating("TV-14-D", 14, Some(1)),
        rating("TV-14-L", 14, Some(1)),
        rating("21", 21, None),
    ];
    let labels: Vec<String> = rating_choices(&us)
        .iter()
        .map(|choice| rating_label(choice, None))
        .collect();
    assert_eq!(labels, ["TV-14", "TV-14-D/TV-14-L", "21"]);
}

#[test]
fn les_etiquettes_sans_doublon_ni_vide() {
    assert_eq!(add_tag(&strings(&["Horreur"]), "  horreur "), strings(&["Horreur"]));
    assert_eq!(add_tag(&strings(&["Horreur"]), "   "), strings(&["Horreur"]));
    assert_eq!(add_tag(&[], "  Gore   extrême "), strings(&["Gore extrême"]));
    assert_eq!(
        tag_suggestions(&strings(&["Horreur", "Gore", "Comédie"]), &strings(&["gore"]), "o", 6),
        strings(&["Horreur", "Comédie"])
    );
    assert_eq!(remove_tag(&strings(&["a", "b"]), "a"), strings(&["b"]));
}

#[test]
fn les_types_non_classes_dans_l_ordre_de_jellyfin_puis_les_autres() {
    let all = strings(&[
        "Movie",
        "Trailer",
        "Series",
        "Music",
        "Book",
        "LiveTvChannel",
        "LiveTvProgram",
        "ChannelContent",
        "Other",
    ]);
    assert_eq!(
        unrated_types_shown(&all, &[]),
        strings(&[
            "Book",
            "ChannelContent",
            "LiveTvChannel",
            "Movie",
            "Music",
            "Trailer",
            "Series"
        ])
    );
    assert_eq!(unrated_types_shown(&all, &strings(&["Other"])).last().unwrap(), "Other");
    assert!(unrated_types_shown(&[], &[]).is_empty());
    assert_eq!(toggle_in_list(&strings(&["a", "b"]), "a", true), strings(&["b", "a"]));
    assert_eq!(toggle_in_list(&strings(&["a", "b"]), "a", false), strings(&["b"]));
}

#[test]
fn les_plages_horaires_comme_jellyfin() {
    assert_eq!(format_hour(7.5), "7:30");
    assert_eq!(format_hour(20.0), "20:00");
    assert_eq!(format_hour(24.0), "0:00");
    assert_eq!(schedule_hours().len(), 49);
    let evening = plage("Weekday", 18.0, 21.0);
    assert!(!schedule_is_valid(&plage("Weekday", 18.0, 18.0)));
    assert_eq!(
        add_schedule(std::slice::from_ref(&evening), evening.clone()),
        vec![evening.clone()]
    );
    assert!(add_schedule(&[], plage("Weekday", 22.0, 21.0)).is_empty());
    assert!(remove_schedule(&add_schedule(&[], evening.clone()), 0).is_empty());
}

#[test]
fn jamais_se_dit_jamais_et_une_vraie_plage_le_remplace() {
    let never = vec![plage("Sunday", 24.0, 24.0)];
    assert!(is_never_schedule(&never));
    assert!(!is_never_schedule(&[]));
    assert!(!is_never_schedule(&[plage("Sunday", 20.0, 24.0)]));
    let evening = plage("Weekday", 18.0, 21.0);
    assert_eq!(add_schedule(&never, evening.clone()), vec![evening]);
}

#[test]
fn ce_qui_sera_en_vigueur() {
    let ceiling = GuestParentalCeiling {
        max_parental_rating: Some(16),
        max_parental_sub_rating: None,
        block_unrated_items: Vec::new(),
        blocked_tags: Vec::new(),
        allowed_tags: Vec::new(),
        access_schedules: vec![plage("Weekday", 0.0, 24.0)],
    };
    let choices = rating_choices(&[rating("16", 16, None)]);
    let mut wanted = guest_parental_none();
    assert!(!has_guest_parental(&wanted));
    let keys = |parts: Vec<ParentalSummaryPart>| parts.iter().map(|part| part.key).collect::<Vec<_>>();
    assert_eq!(
        keys(effective_parental_summary(&ceiling, &wanted, &choices)),
        ["summary.ratingMax", "summary.schedules"]
    );
    wanted.max_parental_rating = Some(18);
    wanted.access_schedules = vec![plage("Weekend", 9.0, 20.0)];
    assert!(has_guest_parental(&wanted));
    let parts = effective_parental_summary(&ceiling, &wanted, &choices);
    assert_eq!(parts[0].values, vec![("rating", "16".to_owned())]);
    assert_eq!(keys(parts), ["summary.ratingMax", "summary.scheduleNever"]);
    let open = GuestParentalCeiling {
        max_parental_rating: None,
        access_schedules: Vec::new(),
        ..ceiling
    };
    assert_eq!(
        keys(effective_parental_summary(&open, &guest_parental_none(), &choices)),
        ["summary.noParental"]
    );
}
