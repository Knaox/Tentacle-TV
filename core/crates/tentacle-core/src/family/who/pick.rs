//! CHOISIR un profil : une seule réponse pour les deux modes, l'EFFET déjà décidé — ouvert, pavé à
//! remontrer, avis, connexion, fin. Le code part au serveur, seul juge ; en direct, l'appareil le vérifie.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::iso_date::js_date_parse;
use super::super::picker_door::{PickOutcome, pick_profile};
use super::super::pin_entry::{PinEntry, pin_entry_start, pin_refused};
use super::super::profile_refusal::ProfileRefusal;
use super::listing::{device_accounts, with_server};
use super::memory::WhoMemory;
use crate::accounts::ask_direct;
use crate::accounts::direct::DirectAccountsIntent;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::listening::{MusicMoment, happens};

/// Un avis : sa clé, et ce qu'elle cite (les essais restants, une heure en ms).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoMessage {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[ts(type = "number | null")]
    pub count: Option<i64>,
    #[ts(type = "number | null")]
    pub until_ms: Option<i64>,
}

impl WhoMessage {
    fn of(key: &'static str) -> Self {
        Self {
            key,
            count: None,
            until_ms: None,
        }
    }
}

/// Ce que l'écran fait du choix.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WhoPicked {
    /// La session est à ce profil (`switched`), ou y était déjà.
    Opened { switched: bool },
    /// Le pavé du code, à montrer ou à remontrer ; `reload` : la liste a changé.
    Pin {
        entry: PinEntry,
        message: Option<WhoMessage>,
        reload: bool,
    },
    /// Un avis sur l'écran des profils.
    Notice { message: WhoMessage, reload: bool },
    /// Le serveur ne répond pas : l'avis, ou le pavé rouvert si un code venait d'être tapé.
    Offline {
        entry: Option<PinEntry>,
        message: WhoMessage,
    },
    /// En direct : ce compte n'a plus de jeton ici — sa connexion, déjà remplie.
    SignIn { server_url: String, name: String },
    /// La session est finie (appareil retiré, famille dissoute) : la connexion.
    Ended,
}

/// Un avis, ou le pavé rouvert avec ces mots si un code venait d'être tapé.
fn say(typed: bool, message: WhoMessage) -> WhoPicked {
    if typed {
        WhoPicked::Pin {
            entry: pin_entry_start(),
            message: Some(message),
            reload: false,
        }
    } else {
        WhoPicked::Notice { message, reload: false }
    }
}

fn whole(attempts_left: f64) -> Option<i64> {
    // Un petit compte d'essais, jamais négatif (`profile_refusal_of`).
    Some(attempts_left.max(0.0) as i64)
}

/// Le refus du serveur → ce que l'écran fait. Règle PURE.
pub(super) fn after_refusal(refusal: ProfileRefusal, until_ms: Option<i64>, typed: bool) -> WhoPicked {
    match refusal {
        ProfileRefusal::PinInvalid { attempts_left } => WhoPicked::Pin {
            entry: pin_refused(&pin_entry_start(), &ProfileRefusal::PinInvalid { attempts_left }),
            message: Some(WhoMessage {
                count: whole(attempts_left),
                ..WhoMessage::of("profilePicker:pin.wrong")
            }),
            reload: false,
        },
        ProfileRefusal::Locked { until } => WhoPicked::Pin {
            entry: pin_refused(&pin_entry_start(), &ProfileRefusal::Locked { until }),
            message: Some(WhoMessage {
                until_ms,
                ..WhoMessage::of("profilePicker:pin.locked")
            }),
            reload: true,
        },
        ProfileRefusal::PinRequired => WhoPicked::Pin {
            entry: pin_entry_start(),
            message: None,
            reload: true,
        },
        ProfileRefusal::Unavailable => WhoPicked::Notice {
            message: WhoMessage::of("profilePicker:refusal.unavailable"),
            reload: true,
        },
        ProfileRefusal::Disabled { code } => WhoPicked::Notice {
            message: WhoMessage::of(if code == "family.guests_disabled" {
                "profilePicker:refusal.guestsDisabled"
            } else {
                "profilePicker:refusal.disabled"
            }),
            reload: true,
        },
        ProfileRefusal::Ended | ProfileRefusal::Unpaired => WhoPicked::Ended,
        ProfileRefusal::Offline => WhoPicked::Offline {
            entry: typed.then(pin_entry_start),
            message: WhoMessage::of("profilePicker:refusal.offline"),
        },
        _ => say(typed, WhoMessage::of("profilePicker:refusal.failed")),
    }
}

/// Ce qu'un écran donne pour ouvrir un profil.
pub struct Pick<'a> {
    pub id: &'a str,
    pub pin: Option<&'a str>,
    /// Le pavé tel qu'il était quand le code est parti.
    pub entry: Option<PinEntry>,
    /// La case « Ne plus proposer » ; absente : rien ne change.
    pub stay: Option<bool>,
    pub device_name: Option<&'a str>,
}

pub async fn pick(context: &CoreContext, wanted: Pick<'_>) -> Result<WhoPicked, Refusal> {
    let before = context.session.user_id();
    let typed = wanted.pin.is_some();
    let picked = if with_server(context) {
        with_the_server(context, &wanted).await
    } else {
        on_device(context, wanted).await?
    };
    if matches!(picked, WhoPicked::Opened { .. }) {
        context.with_state(|memory: &mut WhoMemory| memory.settle());
        // Un code passé pour revenir sur le même compte arrête la musique. Un AUTRE compte l'a déjà arrêtée en
        // s'ouvrant (`session::install`), et vient peut-être de retrouver la sienne, en pause : on n'y touche plus.
        if typed && context.session.user_id() == before {
            happens(context, MusicMoment::CodePassed);
        }
    }
    Ok(picked)
}

async fn with_the_server(context: &CoreContext, wanted: &Pick<'_>) -> WhoPicked {
    match pick_profile(context, wanted.id, wanted.pin, wanted.device_name, wanted.stay).await {
        Ok(PickOutcome::Stay) => WhoPicked::Opened { switched: false },
        Ok(PickOutcome::Switched) => WhoPicked::Opened { switched: true },
        Ok(PickOutcome::Refused {
            refusal,
            locked_until_ms,
        }) => after_refusal(refusal, locked_until_ms, wanted.pin.is_some()),
        Err(_) => after_refusal(ProfileRefusal::Offline, None, wanted.pin.is_some()),
    }
}

async fn on_device(context: &CoreContext, wanted: Pick<'_>) -> Result<WhoPicked, Refusal> {
    let failed = || WhoPicked::Notice {
        message: WhoMessage::of("profilePicker:direct.failed"),
        reload: false,
    };
    let state = device_accounts(context).await?;
    let Some(profile) = state.picker.profiles.iter().find(|profile| profile.key == wanted.id) else {
        return Ok(failed());
    };
    let intent = DirectAccountsIntent::DirectOpen {
        account: profile.account.clone(),
        pin: wanted.pin.map(str::to_owned),
        // La case vaut toujours : cochée elle retient ce compte, décochée elle l'oublie.
        remember: wanted.stay.unwrap_or(false),
    };
    let was_current = profile.current;
    let Ok(next) = ask_direct(context, intent).await else {
        return Ok(failed());
    };
    if let Some(prompt) = next.sign_in {
        return Ok(WhoPicked::SignIn {
            server_url: prompt.server_url,
            name: prompt.name,
        });
    }
    let Some(refusal) = next.refusal else {
        return Ok(WhoPicked::Opened { switched: !was_current });
    };
    let message = match &refusal {
        ProfileRefusal::PinRequired => None,
        ProfileRefusal::PinInvalid { attempts_left } => Some(WhoMessage {
            count: whole(*attempts_left),
            ..WhoMessage::of("familyTv:pin.wrong")
        }),
        ProfileRefusal::Locked { until } => Some(WhoMessage {
            until_ms: until.as_deref().and_then(js_date_parse),
            ..WhoMessage::of("profilePicker:pin.locked")
        }),
        _ => Some(WhoMessage::of("profilePicker:direct.failed")),
    };
    Ok(WhoPicked::Pin {
        entry: pin_refused(&wanted.entry.unwrap_or_else(pin_entry_start), &refusal),
        message,
        reload: false,
    })
}
