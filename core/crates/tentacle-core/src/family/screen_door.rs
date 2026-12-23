//! Sur la porte : les règles que les ÉCRANS de la Famille rejouent sur un brouillon — le contrôle
//! parental (notes, types non classés, étiquettes, plages, résumé), l'ouverture de « Qui
//! regarde ? », la proposition du code PIN, la composition d'une famille par l'administration.
//! Règles pures (`parental_model`, `picker_opening`, `pin_startup`, `admin_families`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::admin_families::{ADMIN_CANDIDATES_SEARCH_DELAY_MS, AdminMemberDraft, ComposeProblem, compose_problem};
use super::client::profile_color_stops;
use super::parental::{AccessScheduleDto, GuestParentalCeiling, GuestParentalControls, guest_parental_none};
use super::parental_age::ParentalRating;
use super::parental_model::{self, RatingChoice};
use super::picker_opening::{
    LAUNCH_CHECK_BUDGET_MS, OpeningQuestion, SessionOrigin, late_answer_asks, opening_question,
};
use super::pin_reminder::FamilyPinReminder;
use super::pin_startup::{
    PIN_STARTUP_SETTLE_MS, PinStartupChoice, PinStartupEffect, PinStartupScene, PinStartupStep, pin_startup_effect,
    pin_startup_proposes, pin_startup_step,
};
use super::screen_answers::{
    FamilyDelays, ParentalHour, ParentalRatingRow, ParentalScale, ParentalScheduleChoices, ParentalScheduleGesture,
    ParentalScheduleRow, ParentalSchedules, ParentalSummary, ParentalSummaryLine, ParentalTagGesture, ParentalTags,
};

/// Les suggestions d'étiquettes montrées, sans borne demandée.
const TAG_SUGGESTIONS: usize = 6;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyScreenIntent {
    /// Un contrôle parental vide : le profil suit son plafond.
    ParentalNone,
    /// L'échelle des notes de Jellyfin, regroupée, et le niveau posé ; `labelMax` raccourcit les noms.
    ParentalScale {
        ratings: Vec<ParentalRating>,
        #[serde(default)]
        #[ts(optional, type = "number | null")]
        score: Option<i64>,
        #[serde(default)]
        #[ts(optional, type = "number | null")]
        sub_score: Option<i64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        label_max: Option<usize>,
    },
    /// Les cases des types non classés : celles de Jellyfin que le serveur offre, puis celles posées.
    ParentalUnratedTypes {
        offered: Vec<String>,
        value: Vec<String>,
    },
    /// Coche ou décoche un élément d'une liste (type, bibliothèque), sans doublon.
    ParentalListToggle {
        list: Vec<String>,
        id: String,
        on: bool,
    },
    ParentalTags {
        list: Vec<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        gesture: Option<ParentalTagGesture>,
        /// Les étiquettes connues du serveur, et ce qui est tapé : les suggestions.
        #[serde(default)]
        known: Vec<String>,
        #[serde(default)]
        query: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        max: Option<usize>,
    },
    /// Les plages horaires ; `draft` : celle en cours de saisie.
    ParentalSchedules {
        list: Vec<AccessScheduleDto>,
        #[serde(default)]
        #[ts(optional = nullable)]
        gesture: Option<ParentalScheduleGesture>,
        #[serde(default)]
        #[ts(optional = nullable)]
        draft: Option<AccessScheduleDto>,
    },
    ParentalScheduleChoices,
    /// Ce qui sera EN VIGUEUR : la règle du serveur rejouée sur le brouillon.
    ParentalSummary {
        ceiling: GuestParentalCeiling,
        wanted: GuestParentalControls,
        #[serde(default)]
        ratings: Vec<ParentalRating>,
    },
    /// Les deux teintes du dégradé de chaque couleur de profil (une couleur inconnue : celles du défaut).
    ProfileColors {
        colors: Vec<String>,
    },
    /// Ce qui empêche une famille composée de partir ; `null` : rien.
    ComposeProblem {
        #[serde(default)]
        #[ts(optional = nullable)]
        owner: Option<String>,
        members: Vec<AdminMemberDraft>,
        max_profiles: usize,
    },
    FamilyDelays,
    /// « Qui regarde ? » : la question se pose-t-elle pour cette session, et où lire la réponse ?
    OpeningQuestion {
        origin: SessionOrigin,
        with_server: bool,
    },
    /// L'app ouverte d'après le miroir : la réponse fraîche impose-t-elle encore la question ?
    LateAnswerAsks {
        fresh_asks: bool,
        elapsed_ms: i64,
        settled: bool,
    },
    /// La proposition d'un code PIN : que faire maintenant ?
    PinStartupStep {
        scene: PinStartupScene,
    },
    /// La lecture a répondu : la fenêtre paraît-elle ? `read` absent : la lecture a échoué.
    PinStartupProposes {
        #[serde(default)]
        #[ts(optional = nullable)]
        read: Option<FamilyPinReminder>,
    },
    PinStartupEffect {
        choice: PinStartupChoice,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyScreenAnswer {
    ParentalNone(GuestParentalControls),
    ParentalScale(ParentalScale),
    ParentalUnratedTypes(Vec<String>),
    ParentalListToggle(Vec<String>),
    ParentalTags(ParentalTags),
    ParentalSchedules(ParentalSchedules),
    ParentalScheduleChoices(ParentalScheduleChoices),
    ParentalSummary(ParentalSummary),
    ProfileColors(Vec<[String; 2]>),
    ComposeProblem(Option<ComposeProblem>),
    FamilyDelays(FamilyDelays),
    OpeningQuestion(OpeningQuestion),
    LateAnswerAsks(bool),
    PinStartupStep(PinStartupStep),
    PinStartupProposes(bool),
    PinStartupEffect(PinStartupEffect),
}

fn schedules(
    list: Vec<AccessScheduleDto>,
    gesture: Option<ParentalScheduleGesture>,
    draft: Option<&AccessScheduleDto>,
) -> ParentalSchedules {
    let list = match gesture {
        None => list,
        Some(ParentalScheduleGesture::Add { schedule }) => parental_model::add_schedule(&list, schedule),
        Some(ParentalScheduleGesture::Remove { index }) => parental_model::remove_schedule(&list, index),
    };
    ParentalSchedules {
        never: parental_model::is_never_schedule(&list),
        draft_valid: draft.is_some_and(parental_model::schedule_is_valid),
        draft_known: draft.is_some_and(|draft| list.iter().any(|known| parental_model::same_schedule(known, draft))),
        rows: list
            .into_iter()
            .map(|schedule| ParentalScheduleRow {
                from: parental_model::format_hour(schedule.start_hour),
                to: parental_model::format_hour(schedule.end_hour),
                schedule,
            })
            .collect(),
    }
}

pub fn handle(intent: FamilyScreenIntent) -> FamilyScreenAnswer {
    use FamilyScreenAnswer as A;
    use FamilyScreenIntent as I;
    match intent {
        I::ParentalNone => A::ParentalNone(guest_parental_none()),
        I::ParentalScale {
            ratings,
            score,
            sub_score,
            label_max,
        } => {
            let row = |choice: RatingChoice| ParentalRatingRow {
                label: parental_model::rating_label(&choice, label_max),
                choice,
            };
            let choices = parental_model::rating_choices(&ratings);
            A::ParentalScale(ParentalScale {
                current: parental_model::current_rating(&choices, score, sub_score).map(row),
                choices: choices.into_iter().map(row).collect(),
            })
        }
        I::ParentalUnratedTypes { offered, value } => {
            A::ParentalUnratedTypes(parental_model::unrated_types_shown(&offered, &value))
        }
        I::ParentalListToggle { list, id, on } => A::ParentalListToggle(parental_model::toggle_in_list(&list, &id, on)),
        I::ParentalTags {
            list,
            gesture,
            known,
            query,
            max,
        } => {
            let list = match gesture {
                None => list,
                Some(ParentalTagGesture::Add { tag }) => parental_model::add_tag(&list, &tag),
                Some(ParentalTagGesture::Remove { tag }) => parental_model::remove_tag(&list, &tag),
            };
            A::ParentalTags(ParentalTags {
                typed: parental_model::normalize_tag(&query),
                suggestions: parental_model::tag_suggestions(&known, &list, &query, max.unwrap_or(TAG_SUGGESTIONS)),
                list,
            })
        }
        I::ParentalSchedules { list, gesture, draft } => A::ParentalSchedules(schedules(list, gesture, draft.as_ref())),
        I::ParentalScheduleChoices => A::ParentalScheduleChoices(ParentalScheduleChoices {
            days: parental_model::SCHEDULE_DAYS.map(str::to_owned).to_vec(),
            hours: parental_model::schedule_hours()
                .into_iter()
                .map(|hour| ParentalHour {
                    label: parental_model::format_hour(hour),
                    hour,
                })
                .collect(),
        }),
        I::ParentalSummary {
            ceiling,
            wanted,
            ratings,
        } => {
            let choices = parental_model::rating_choices(&ratings);
            A::ParentalSummary(ParentalSummary {
                parts: parental_model::effective_parental_summary(&ceiling, &wanted, &choices)
                    .into_iter()
                    .map(ParentalSummaryLine::from)
                    .collect(),
                set: parental_model::has_guest_parental(&wanted),
            })
        }
        I::ProfileColors { colors } => A::ProfileColors(
            colors
                .iter()
                .map(|color| profile_color_stops(color).map(str::to_owned))
                .collect(),
        ),
        I::ComposeProblem {
            owner,
            members,
            max_profiles,
        } => A::ComposeProblem(compose_problem(owner.as_deref(), &members, max_profiles)),
        I::FamilyDelays => A::FamilyDelays(FamilyDelays {
            candidates_search_ms: ADMIN_CANDIDATES_SEARCH_DELAY_MS,
            launch_check_ms: LAUNCH_CHECK_BUDGET_MS,
            pin_settle_ms: PIN_STARTUP_SETTLE_MS,
        }),
        I::OpeningQuestion { origin, with_server } => A::OpeningQuestion(opening_question(origin, with_server)),
        I::LateAnswerAsks {
            fresh_asks,
            elapsed_ms,
            settled,
        } => A::LateAnswerAsks(late_answer_asks(fresh_asks, elapsed_ms, settled)),
        I::PinStartupStep { scene } => A::PinStartupStep(pin_startup_step(&scene)),
        I::PinStartupProposes { read } => A::PinStartupProposes(pin_startup_proposes(read.as_ref())),
        I::PinStartupEffect { choice } => A::PinStartupEffect(pin_startup_effect(choice)),
    }
}
