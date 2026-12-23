//! Sur la porte : les règles que les PAGES d'administration rejouent en dessinant — la recherche
//! d'un pays, les adresses de l'accès à distance, le minutage et les boutons des sessions, les
//! rubriques « Famille » et « Octave » de la fiche d'un compte. Pures, et par lot.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::invites_page::{INVITE_EXPIRY_HOURS_LIMIT, INVITE_MAX_USES_LIMIT};
use super::metadata::{CountryOption, filter_country_options};
use super::remote::is_private_ipv4;
use super::screen_answers::{
    AdminAccountFamily, AdminAccountOctave, AdminBitrates, AdminFamilyPlace, AdminFamilyRight, AdminInviteLimits,
    AdminLivePosition, AdminLivePositionAsk,
};
use super::session_rules::feedback::{ButtonStatus, CommandKind, Feedback, button_status};
use super::session_rules::format::{format_clock, humanize_reason, live_position_ticks};
use super::urls::is_http_url;
use super::user_sheet::NamedLibrary;
use super::user_sheet::family_group;
use super::user_sheet::octave_group;
use super::user_sheet::summary::{bits_from_mbps, mbps_from_bits};
use super::users_list::medium_date_time;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AdminScreenIntent {
    /// Les pays qui répondent à une saisie.
    CountrySearch {
        options: Vec<CountryOption>,
        query: String,
    },
    /// Ces adresses sont-elles celles d'un réseau domestique ?
    PrivateAddresses {
        hosts: Vec<String>,
    },
    /// Ces adresses sont-elles des adresses http(s) complètes ?
    HttpUrls {
        values: Vec<String>,
    },
    InviteLimits,
    /// L'état du bouton qui porte `commands`, d'après le retour de la dernière commande.
    SessionButton {
        #[serde(default)]
        #[ts(optional = nullable)]
        feedback: Option<Feedback>,
        commands: Vec<CommandKind>,
    },
    /// Où en sont les lectures à l'instant `now` (horloge de l'appareil), minutées.
    LivePositions {
        items: Vec<AdminLivePositionAsk>,
        now: f64,
        #[serde(default)]
        clock_offset_ms: f64,
    },
    /// Des durées en ticks de Jellyfin, minutées.
    TickClocks {
        ticks: Vec<f64>,
    },
    /// Des raisons de conversion sans traduction, rendues lisibles.
    ReasonTexts {
        reasons: Vec<String>,
    },
    /// Des dates moyennes : « 15 nov. 2026, 17:30 ».
    MediumDates {
        instants: Vec<i64>,
        locale: String,
        tz_offset_minutes: i32,
    },
    Bitrates {
        #[serde(default)]
        bits: Vec<f64>,
        #[serde(default)]
        mbps: Vec<f64>,
    },
    /// Le type à dire à côté du nom d'une bibliothèque ; `null` : aucun.
    LibraryTypeKeys {
        collection_types: Vec<Option<String>>,
    },
    /// `dto` : les droits de famille du compte, tels que le serveur les rend.
    AccountFamily {
        #[ts(type = "unknown")]
        dto: Value,
        /// Le serveur déclare `family.guestRequestsAdmin`.
        #[serde(default)]
        guest_requests_admin: bool,
    },
    /// `rights` : les droits du compte ; `access` absent : « Accès à Octave » pas encore lu.
    AccountOctave {
        #[ts(type = "unknown")]
        rights: Value,
        libraries: Vec<NamedLibrary>,
        #[serde(default)]
        #[ts(optional = nullable)]
        access: Option<bool>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AdminScreenAnswer {
    CountrySearch(Vec<CountryOption>),
    PrivateAddresses(Vec<bool>),
    HttpUrls(Vec<bool>),
    InviteLimits(AdminInviteLimits),
    SessionButton(ButtonStatus),
    LivePositions(Vec<AdminLivePosition>),
    TickClocks(Vec<String>),
    ReasonTexts(Vec<String>),
    MediumDates(Vec<String>),
    Bitrates(AdminBitrates),
    LibraryTypeKeys(Vec<Option<String>>),
    AccountFamily(AdminAccountFamily),
    AccountOctave(AdminAccountOctave),
}

fn account_family(dto: &Value, guest_requests_admin: bool) -> AdminAccountFamily {
    AdminAccountFamily {
        editable: family_group::is_editable(dto),
        place: family_group::family_place(dto).map(|(key, owner)| AdminFamilyPlace {
            key: key.to_owned(),
            owner,
        }),
        restricted_by: family_group::restricted_by(dto),
        summary: family_group::family_rights_summary(dto, guest_requests_admin),
        rights: family_group::right_keys_of(dto, guest_requests_admin)
            .into_iter()
            .map(|key| AdminFamilyRight {
                value: family_group::right_value(dto, key).to_owned(),
                allowed: family_group::is_allowed(dto, key),
                inherits: family_group::inherit_value(dto, key),
                note: family_group::creation_note(dto, key).map(str::to_owned),
                key: key.to_owned(),
            })
            .collect(),
        choices: family_group::CREATION_RIGHT_VALUES.map(str::to_owned).to_vec(),
    }
}

fn account_octave(rights: &Value, libraries: &[NamedLibrary], access: Option<bool>) -> AdminAccountOctave {
    let music = octave_group::music_libraries(libraries);
    AdminAccountOctave {
        summary: octave_group::octave_summary(access, rights, &music),
        bitrate_mbps: octave_group::bitrate_mbps(rights["remoteClientBitrateLimit"].as_f64().unwrap_or(0.0)),
        music_libraries: music,
    }
}

pub fn handle(intent: AdminScreenIntent) -> AdminScreenAnswer {
    use AdminScreenAnswer as A;
    use AdminScreenIntent as I;
    match intent {
        I::CountrySearch { options, query } => A::CountrySearch(filter_country_options(&options, &query)),
        I::PrivateAddresses { hosts } => A::PrivateAddresses(hosts.iter().map(|host| is_private_ipv4(host)).collect()),
        I::HttpUrls { values } => A::HttpUrls(values.iter().map(|value| is_http_url(value)).collect()),
        I::InviteLimits => A::InviteLimits(AdminInviteLimits {
            max_uses: INVITE_MAX_USES_LIMIT,
            expiry_hours: INVITE_EXPIRY_HOURS_LIMIT,
        }),
        I::SessionButton { feedback, commands } => A::SessionButton(button_status(feedback, &commands)),
        I::LivePositions {
            items,
            now,
            clock_offset_ms,
        } => A::LivePositions(
            items
                .iter()
                .map(|item| {
                    let ticks = live_position_ticks(
                        item.position_ticks,
                        item.position_at,
                        item.is_paused,
                        now,
                        clock_offset_ms,
                        item.run_time_ticks,
                    );
                    AdminLivePosition {
                        ticks,
                        text: format_clock(ticks),
                    }
                })
                .collect(),
        ),
        I::TickClocks { ticks } => A::TickClocks(ticks.into_iter().map(format_clock).collect()),
        I::ReasonTexts { reasons } => A::ReasonTexts(reasons.iter().map(|reason| humanize_reason(reason)).collect()),
        I::MediumDates {
            instants,
            locale,
            tz_offset_minutes,
        } => A::MediumDates(
            instants
                .into_iter()
                .map(|ms| medium_date_time(ms, &locale, tz_offset_minutes))
                .collect(),
        ),
        I::Bitrates { bits, mbps } => A::Bitrates(AdminBitrates {
            mbps: bits.into_iter().map(mbps_from_bits).collect(),
            bits: mbps.into_iter().map(bits_from_mbps).collect(),
        }),
        I::LibraryTypeKeys { collection_types } => A::LibraryTypeKeys(
            collection_types
                .iter()
                .map(|kind| octave_group::library_type_key(kind.as_deref()).map(str::to_owned))
                .collect(),
        ),
        I::AccountFamily {
            dto,
            guest_requests_admin,
        } => A::AccountFamily(account_family(&dto, guest_requests_admin)),
        I::AccountOctave {
            rights,
            libraries,
            access,
        } => A::AccountOctave(account_octave(&rights, &libraries, access)),
    }
}
