//! Les DEMANDES de « Qui regarde ? » au moteur, dans les deux modes : lire les profils, en ouvrir
//! un (avec son code), les touches du pavé (`family/rules` : la règle des quatre chiffres est au
//! moteur). Un refus revient en `Opened`, déjà en mots.
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, DirectAccountsAnswer, DirectAccountsIntent, DirectAccountsState,
    FamilyAnswer, FamilyIntent, FamilyRulesAnswer, FamilyRulesIntent, FamilySessionAnswer, FamilySessionIntent,
    PickOutcome, PinEntry, PinPhase, PinPress, ProfileRefusal, SessionAnswer, SessionIntent, SessionView,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::t;

use super::clock::clock_time;
use super::model::{Listing, Tile, direct_listing, server_listing};

/// Le mode de la session : la Famille d'un serveur, ou les comptes de l'appareil en direct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Server,
    Direct,
}

/// Ce que donne l'ouverture d'un profil.
pub enum Opened {
    /// La session est à ce profil (`switched`), ou y reste (son propre profil, déjà ouvert).
    In { switched: bool },
    /// Le pavé du code : à montrer (ou à remontrer, avec son message).
    Pin {
        entry: PinEntry,
        message: Option<String>,
        reload: bool,
    },
    /// Un avis sur l'écran des profils.
    Notice { text: String, reload: bool },
    /// Le serveur ne répond pas : l'avis (ou le pavé rouvert), et la sonde du moteur relancée.
    Offline(Box<Opened>),
    /// En direct : ce compte n'a plus de jeton sur l'appareil — sa connexion.
    SignIn(String),
    /// La session est finie (appareil retiré, famille dissoute) : la connexion.
    Ended,
}

pub fn pin_start() -> PinEntry {
    PinEntry {
        digits: String::new(),
        phase: PinPhase::Typing,
        attempts_left: None,
        locked_until: None,
    }
}

fn state_of(answer: AccountsAnswer) -> Option<DirectAccountsState> {
    match answer {
        AccountsAnswer::Direct(answer) => Some(*match answer {
            DirectAccountsAnswer::DirectState(state)
            | DirectAccountsAnswer::DirectRemember(state)
            | DirectAccountsAnswer::DirectRefresh(state)
            | DirectAccountsAnswer::DirectForget(state)
            | DirectAccountsAnswer::DirectSignOut(state)
            | DirectAccountsAnswer::DirectForgetServer(state)
            | DirectAccountsAnswer::DirectForgetAll(state)
            | DirectAccountsAnswer::DirectLeave(state)
            | DirectAccountsAnswer::DirectSetStay(state)
            | DirectAccountsAnswer::DirectOpen(state)
            | DirectAccountsAnswer::DirectSetPin(state) => state,
        }),
        _ => None,
    }
}

pub async fn listing(client: Client, mode: Mode) -> Result<Listing, Refused> {
    match mode {
        Mode::Server => {
            let intent = FamilyIntent::Session(Box::new(FamilySessionIntent::PickerProfiles));
            match client.ask(intent).await? {
                FamilyAnswer::Session(FamilySessionAnswer::PickerProfiles(view)) => Ok(server_listing(&view)),
                _ => Err(Refused::internal()),
            }
        }
        Mode::Direct => {
            let answer = client
                .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectState))
                .await?;
            state_of(answer)
                .map(|state| direct_listing(&state))
                .ok_or_else(Refused::internal)
        }
    }
}

/// Les profils vus depuis la session de l'app (`Listing::for_session`).
pub async fn session_listing(client: Client, mode: Mode, user: Option<String>) -> Result<Listing, Refused> {
    Ok(listing(client, mode).await?.for_session(user.as_deref()))
}

/// La dernière famille gardée sur la machine (`family/pickerProfilesKept`) : l'ouverture décide
/// SANS ATTENDRE le serveur, qui est redemandé en fond. `None` : rien de gardé, ou en direct
/// (les comptes de l'appareil se lisent déjà sans réseau).
pub async fn kept_listing(client: &Client, mode: Mode) -> Option<Listing> {
    if mode != Mode::Server {
        return None;
    }
    let intent = FamilyIntent::Session(Box::new(FamilySessionIntent::PickerProfilesKept));
    match client.ask(intent).await {
        Ok(FamilyAnswer::Session(FamilySessionAnswer::PickerProfilesKept(Some(view)))) => {
            Some(server_listing(&view).at_launch())
        }
        _ => None,
    }
}

/// À L'OUVERTURE de l'app : les profils, et si la question se pose. En direct, quand elle se
/// pose, la session relue se referme d'abord (`directLeave` : son jeton reste au coffre) — le
/// code du dernier profil est exigé comme pour tout autre. Rend aussi « la session s'est fermée ».
pub async fn launch_listing(client: Client, mode: Mode) -> Result<(Listing, bool), Refused> {
    let listing = listing(client.clone(), mode).await?.at_launch();
    if mode == Mode::Server || !listing.wanted_at_launch {
        return Ok((listing, false));
    }
    let left = client
        .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectLeave))
        .await?;
    let after = state_of(left).map(|state| direct_listing(&state).at_launch());
    Ok((
        Listing {
            wanted_at_launch: true,
            ..after.unwrap_or(listing)
        },
        true,
    ))
}

/// Le pavé après un refus du code (`family/rules/pinRefused`).
async fn refused_entry(client: &Client, entry: PinEntry, refusal: ProfileRefusal) -> PinEntry {
    let intent = FamilyRulesIntent::PinRefused { entry, refusal };
    match client.ask(FamilyIntent::Rules(Box::new(intent))).await {
        Ok(FamilyAnswer::Rules(FamilyRulesAnswer::PinRefused(entry))) => entry,
        _ => pin_start(),
    }
}

pub async fn press(client: &Client, entry: PinEntry, digit: &str) -> Option<PinPress> {
    let intent = FamilyRulesIntent::PinPress {
        entry,
        digit: digit.to_owned(),
    };
    match client.ask(FamilyIntent::Rules(Box::new(intent))).await {
        Ok(FamilyAnswer::Rules(FamilyRulesAnswer::PinPress(press))) => Some(press),
        _ => None,
    }
}

pub async fn erase(client: &Client, entry: PinEntry) -> Option<PinEntry> {
    match client
        .ask(FamilyIntent::Rules(Box::new(FamilyRulesIntent::PinErase { entry })))
        .await
    {
        Ok(FamilyAnswer::Rules(FamilyRulesAnswer::PinErase(next))) => Some(next),
        _ => None,
    }
}

/// Un avis, ou le pavé rouvert avec ce message si un code venait d'être tapé.
fn say(typed: bool, text: String) -> Opened {
    if typed {
        Opened::Pin {
            entry: pin_start(),
            message: Some(text),
            reload: false,
        }
    } else {
        Opened::Notice { text, reload: false }
    }
}

async fn open_server(client: &Client, tile: &Tile, code: Option<String>, stay: Option<bool>) -> Opened {
    let typed = code.is_some();
    let intent = FamilySessionIntent::PickProfile {
        profile_id: tile.id.clone(),
        pin: code,
        device_name: None,
        stay,
    };
    let outcome = match client.ask(FamilyIntent::Session(Box::new(intent))).await {
        Ok(FamilyAnswer::Session(FamilySessionAnswer::PickProfile(outcome))) => outcome,
        _ => PickOutcome::Refused {
            refusal: ProfileRefusal::Offline,
            locked_until_ms: None,
        },
    };
    let (refusal, until) = match outcome {
        PickOutcome::Stay => return Opened::In { switched: false },
        PickOutcome::Switched => return Opened::In { switched: true },
        PickOutcome::Refused {
            refusal,
            locked_until_ms,
        } => (refusal, locked_until_ms),
    };
    match refusal {
        ProfileRefusal::PinInvalid { attempts_left } => Opened::Pin {
            entry: refused_entry(client, pin_start(), ProfileRefusal::PinInvalid { attempts_left }).await,
            message: Some(t!("profilePicker:pin.wrong", count = attempts_left)),
            reload: false,
        },
        ProfileRefusal::Locked { until: iso } => Opened::Pin {
            entry: refused_entry(client, pin_start(), ProfileRefusal::Locked { until: iso }).await,
            message: Some(t!("profilePicker:pin.locked", time = clock_time(until))),
            reload: true,
        },
        ProfileRefusal::PinRequired => Opened::Pin {
            entry: pin_start(),
            message: None,
            reload: true,
        },
        ProfileRefusal::Unavailable => Opened::Notice {
            text: t!("profilePicker:refusal.unavailable"),
            reload: true,
        },
        ProfileRefusal::Disabled { code } => Opened::Notice {
            text: if code == "family.guests_disabled" {
                t!("profilePicker:refusal.guestsDisabled")
            } else {
                t!("profilePicker:refusal.disabled")
            },
            reload: true,
        },
        ProfileRefusal::Ended | ProfileRefusal::Unpaired => Opened::Ended,
        ProfileRefusal::Offline => Opened::Offline(Box::new(say(typed, t!("profilePicker:refusal.offline")))),
        _ => say(typed, t!("profilePicker:refusal.failed")),
    }
}

async fn open_direct(
    client: &Client,
    tile: &Tile,
    code: Option<String>,
    entry: Option<PinEntry>,
    remember: bool,
) -> Opened {
    let Some(account) = tile.account.clone() else {
        return Opened::Notice {
            text: t!("profilePicker:direct.failed"),
            reload: false,
        };
    };
    let intent = DirectAccountsIntent::DirectOpen {
        account,
        pin: code,
        remember,
    };
    let Ok(Some(next)) = client.ask(AccountsIntent::Direct(intent)).await.map(state_of) else {
        return Opened::Notice {
            text: t!("profilePicker:direct.failed"),
            reload: false,
        };
    };
    if let Some(prompt) = next.sign_in {
        return Opened::SignIn(prompt.server_url);
    }
    let Some(refusal) = next.refusal else {
        return Opened::In {
            switched: !tile.current,
        };
    };
    let message = match &refusal {
        ProfileRefusal::PinRequired => None,
        ProfileRefusal::PinInvalid { attempts_left } => Some(t!("familyTv:pin.wrong", count = attempts_left)),
        _ => Some(t!("profilePicker:direct.failed")),
    };
    Opened::Pin {
        entry: refused_entry(client, entry.unwrap_or_else(pin_start), refusal).await,
        message,
        reload: false,
    }
}

/// Ouvre un profil ; `entry` : le pavé tel qu'il était quand le code est parti.
pub async fn open(
    client: &Client,
    mode: Mode,
    tile: &Tile,
    code: Option<String>,
    entry: Option<PinEntry>,
    stay: Option<bool>,
) -> Opened {
    match mode {
        Mode::Server => open_server(client, tile, code, stay).await,
        // En direct, la case vaut toujours : cochée elle retient ce compte, décochée elle l'oublie.
        Mode::Direct => open_direct(client, tile, code, entry, stay.unwrap_or(false)).await,
    }
}

/// La session telle que le moteur la tient après l'ouverture d'un profil.
pub async fn current_session(client: &Client) -> Option<SessionView> {
    match client.ask(SessionIntent::Current).await {
        Ok(SessionAnswer::Current(view)) => view,
        _ => None,
    }
}
