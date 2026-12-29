//! Les comptes, les traits du spectateur, les records, et d'où viennent ces chiffres.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::dates::day;
use super::{Writer, number, say, text};
use crate::community::stats_view::page::StatsPage;
use crate::text::said::Said;

/// Sous deux heures, le profil n'est pas encore net ; et un film en dure deux.
pub(super) const LITTLE_S: f64 = 7_200.0;
const DAY_S: f64 = 86_400.0;
/// Sous une minute, une lecture d'essai n'est pas un record ; une suite commence à deux jours.
const RECORD_S: f64 = 60.0;
const STREAK_DAYS: f64 = 2.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetFigure {
    pub key: String,
    pub value: String,
    pub label: Said,
}

/// Un trait du profil, avec le chiffre qui le justifie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetTrait {
    /// `genre`, ou le trait (`nightOwl`…) : son dessin.
    pub key: String,
    pub title: Said,
    /// À dire à la suite, séparés d'une virgule.
    pub detail: Vec<Said>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetRecord {
    pub key: String,
    pub title: Said,
    pub value: Said,
    pub detail: Said,
}

pub(super) fn cells(page: &StatsPage) -> Vec<SheetFigure> {
    let cell = |key: &str, value: &str, label: &str, count: f64| SheetFigure {
        key: key.to_owned(),
        value: value.to_owned(),
        label: say(label).with("count", count),
    };
    if page.empty {
        return Vec::new();
    }
    vec![
        cell("movies", &page.movies, "kpiMovies", page.counts.movies),
        cell("episodes", &page.episodes, "kpiEpisodes", page.counts.episodes),
        cell("series", &page.series, "kpiSeries", page.counts.series),
        cell("days", &page.active_days, "kpiDays", page.counts.active_days),
    ]
}

/// « 13 jours entiers », ou « 4 films » ; puis d'où vient la mesure.
pub(super) fn note(writer: &Writer<'_>) -> Vec<Said> {
    let totals = &writer.stats["totals"];
    let seconds = number(&totals["seconds"]);
    let (days, movies) = ((seconds / DAY_S).floor(), (seconds / LITTLE_S).floor());
    let like = if days >= 1.0 {
        Some(say("heroDays").with("count", days))
    } else {
        (movies >= 2.0).then(|| say("heroMovies").with("count", movies))
    };
    let source = if number(&totals["measuredSeconds"]) <= 0.0 {
        say("sourceEstimated")
    } else {
        let mixed = number(&totals["estimatedSeconds"]) > 0.0;
        let since = text(&writer.stats["measuredSince"]).and_then(|since| writer.iso_day(since, true));
        say(if mixed { "sourceMixed" } else { "sourceMeasured" }).with("date", since.unwrap_or(Said::text("")))
    };
    like.into_iter().chain([source]).collect()
}

pub(super) fn traits(page: &StatsPage) -> Vec<SheetTrait> {
    let genre = page.genres.first().map(|genre| SheetTrait {
        key: "genre".to_owned(),
        title: Said::text(genre.label.clone()),
        detail: vec![
            say("favoriteGenre"),
            say("favoriteGenreDetail").with("share", genre.percent.clone()),
        ],
    });
    let badges = page.badges.iter().map(|badge| SheetTrait {
        key: badge.key.to_owned(),
        title: say(&format!("badge_{}", badge.key)),
        detail: vec![
            say(&format!("badgeDetail_{}", badge.key))
                .with("share", badge.share.clone())
                .with("count", badge.count)
                .with("label", badge.label.clone())
                .with("duration", badge.duration.clone()),
        ],
    });
    genre.into_iter().chain(badges).collect()
}

pub(super) fn records(writer: &Writer<'_>) -> Vec<SheetRecord> {
    let records = &writer.stats["records"];
    let on = |record: &serde_json::Value| day(text(&record["date"]).unwrap_or_default(), true);
    let lasting = |key: &str, least: f64| {
        let record = &records[key];
        let seconds = number(&record["seconds"]);
        (record.is_object() && seconds >= least).then(|| (record, Said::text(writer.duration(seconds))))
    };
    let made = |key: &str, value: Said, detail: Said| SheetRecord {
        key: key.to_owned(),
        title: say(&format!("record_{key}")),
        value,
        detail,
    };
    let biggest = lasting("biggestDay", RECORD_S).map(|(record, time)| made("biggestDay", time, on(record)));
    let streak = &records["longestStreak"];
    let days = number(&streak["days"]);
    let streak = (days >= STREAK_DAYS).then(|| {
        let edge = |field: &str, with_year: bool| day(text(&streak[field]).unwrap_or_default(), with_year);
        let span = say("streakSpan")
            .with("from", edge("from", false))
            .with("to", edge("to", true));
        made(
            "longestStreak",
            say("recordDetail_longestStreak").with("count", days),
            span,
        )
    });
    let binge = lasting("binge", f64::MIN_POSITIVE).map(|(record, time)| {
        let detail = say("bingeDetail")
            .with("series", text(&record["seriesName"]).unwrap_or_default())
            .with("count", number(&record["episodes"]))
            .with("date", on(record));
        made("binge", time, detail)
    });
    let session = lasting("longestSession", RECORD_S).map(|(record, time)| {
        let title = text(&record["title"]).unwrap_or_default();
        made(
            "longestSession",
            time,
            say("recordSessionDetail").with("title", title).with("date", on(record)),
        )
    });
    [biggest, streak, binge, session].into_iter().flatten().collect()
}

/// Ce qui est mesuré, ce qui est estimé, et ce qui n'est pas su.
pub(super) fn about(writer: &Writer<'_>) -> Vec<Said> {
    let stats = writer.stats;
    let dated = |key: &str, at: &serde_json::Value| {
        let date = writer.iso_day(text(at)?, true)?;
        Some(say(key).with("date", date))
    };
    let measured = dated("aboutMeasured", &stats["measuredSince"]);
    let estimated = if measured.is_some() {
        "aboutEstimated"
    } else {
        "aboutNoMeasure"
    };
    let zone = text(&stats["timeZone"]).unwrap_or("UTC");
    let origins = stats["origins"]["countries"]
        .as_array()
        .is_some_and(|countries| !countries.is_empty());
    let lines = [
        measured,
        Some(say(estimated)),
        Some(say("aboutCounts")),
        Some(say("aboutTimeZone").with("timeZone", zone)),
        dated("aboutTaste", &stats["taste"]["computedAt"]),
        origins.then(|| say("aboutOrigins")),
        dated("aboutListening", &stats["listening"]["since"]),
        Some(say("aboutRecords")),
    ];
    lines.into_iter().flatten().collect()
}
