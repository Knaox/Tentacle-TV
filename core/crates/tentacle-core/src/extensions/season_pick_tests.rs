//! La feuille des saisons à demander — les cas de `seasonPick.test.ts`.
use super::season_pick::*;
use super::text::{ExtBadge, ExtTone};
use super::title_seasons::{TitleSeason, TitleSeasonsAnswer};

fn season(number: i64) -> TitleSeason {
    TitleSeason {
        number,
        name: Some(format!("Saison {number}")),
        episode_count: Some(10.0),
        badge: None,
        requestable: true,
    }
}

fn stated(number: i64, label: &str, tone: ExtTone) -> TitleSeason {
    TitleSeason {
        badge: Some(ExtBadge {
            label: label.to_owned(),
            tone,
        }),
        requestable: false,
        ..season(number)
    }
}

fn answer(seasons: Vec<TitleSeason>) -> TitleSeasonsAnswer {
    TitleSeasonsAnswer { seasons, failure: None }
}

#[test]
fn what_the_library_has_is_never_checked_even_when_the_extension_still_offers_it() {
    let seasons = answer(vec![
        stated(1, "Disponible", ExtTone::Success),
        season(2),
        season(3),
        stated(4, "Demandée", ExtTone::Info),
        season(5),
    ]);
    let pick = season_pick(Some(&seasons), false, &[3, 5], &[1, 2]);
    let rows = pick.rows.unwrap_or_default();
    let seen: Vec<_> = rows
        .iter()
        .map(|row| (row.number, row.status.clone(), row.selected))
        .collect();
    let pending = SeasonPickStatus::Stated {
        label: "Demandée".to_owned(),
        tone: SeasonPickTone::Pending,
    };
    assert_eq!(
        seen,
        [
            (1, Some(SeasonPickStatus::InLibrary), false),
            (2, Some(SeasonPickStatus::InLibrary), false),
            (3, None, true),
            (4, Some(pending), false),
            (5, None, true),
        ]
    );
    assert_eq!(pick.requestable, [3, 5]);
    assert_eq!(pick.chosen, [3, 5]);
    assert_eq!(pick.message, None);
}

#[test]
fn only_what_can_be_checked_counts() {
    let seasons = answer(vec![season(1), season(2)]);
    let pick = season_pick(Some(&seasons), false, &[1], &[1]);
    assert!(pick.chosen.is_empty());
    assert_eq!(requestable_season_numbers(Some(&seasons), &[1]), [2]);
}

#[test]
fn it_says_reading_failing_and_nothing_left_to_request() {
    let reading = season_pick(None, false, &[], &[]);
    assert_eq!(reading.message, Some(SeasonPickMessage::Loading));
    assert_eq!(reading.rows, None);
    assert_eq!(
        season_pick(None, true, &[], &[]).message,
        Some(SeasonPickMessage::Failed)
    );
    let refused = TitleSeasonsAnswer {
        seasons: Vec::new(),
        failure: Some(String::new()),
    };
    assert_eq!(
        season_pick(Some(&refused), false, &[], &[]).message,
        Some(SeasonPickMessage::Failed)
    );
    let done = answer(vec![stated(1, "", ExtTone::Neutral)]);
    assert_eq!(
        season_pick(Some(&done), false, &[], &[1]).message,
        Some(SeasonPickMessage::Nothing)
    );
}

#[test]
fn three_numbered_seasons_one_has_fit_on_one_line_and_specials_stay_apart() {
    let mut specials = season(0);
    specials.name = None;
    let seasons = answer(vec![specials, season(1), season(2), season(3), season(4), season(6)]);
    let pick = season_pick(Some(&seasons), false, &[], &[0, 1, 2, 3, 6]);
    let rows = pick.rows.unwrap_or_default();
    let labels: Vec<_> = rows.iter().map(|row| (row.number, row.label.clone())).collect();
    assert_eq!(
        labels,
        [
            (0, SeasonPickLabel::Number { number: 0 }),
            (
                1,
                SeasonPickLabel::Group {
                    count: 4,
                    parts: vec!["1–3".to_owned(), "6".to_owned()],
                }
            ),
            (
                4,
                SeasonPickLabel::Name {
                    text: "Saison 4".to_owned()
                }
            ),
        ]
    );
    // Les spéciaux qu'on a : leur propre ligne, « Dans la bibliothèque ».
    assert_eq!(rows[0].status, Some(SeasonPickStatus::InLibrary));
    assert_eq!(pick.requestable, [4]);
    // Deux saisons qu'on a ne se regroupent pas.
    let two = season_pick(
        Some(&answer(vec![season(1), season(2), season(3)])),
        false,
        &[],
        &[1, 2],
    );
    assert_eq!(two.rows.map(|rows| rows.len()), Some(3));
}
