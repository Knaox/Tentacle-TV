//! Les DEMANDES de « Qui regarde ? » au moteur (`family/who…`) : la question de l'ouverture, les
//! profils, en ouvrir un (avec son code), les touches du pavé. L'EFFET d'un refus est déjà décidé ;
//! ici, il devient des mots.
use tentacle_client::{
    Client, FamilyAnswer, FamilyIntent, FamilyRulesAnswer, FamilyRulesIntent, FamilyWhoAnswer, FamilyWhoIntent,
    PinEntry, PinPhase, PinPress, SessionAnswer, SessionIntent, SessionView, WhoFresh, WhoMessage, WhoOpening,
    WhoPicked,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::t;

use super::clock::clock_time;
use super::model::{Listing, Tile, listing_of};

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

pub async fn who(client: &Client, intent: FamilyWhoIntent) -> Result<FamilyWhoAnswer, Refused> {
    match client.ask(FamilyIntent::Who(Box::new(intent))).await? {
        FamilyAnswer::Who(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

/// Les profils vus de la session de l'app (« Changer de profil »).
pub async fn session_listing(client: Client) -> Result<Listing, Refused> {
    match who(&client, FamilyWhoIntent::WhoBoard).await? {
        FamilyWhoAnswer::WhoBoard(board) => Ok(listing_of(&board)),
        _ => Err(Refused::internal()),
    }
}

/// La question de l'ouverture ; `wait` : attendre le serveur s'il le faut.
pub async fn opening(client: &Client, wait: bool) -> Result<WhoOpening, Refused> {
    match who(client, FamilyWhoIntent::WhoOpening { wait, quiet: false }).await? {
        FamilyWhoAnswer::WhoOpening(opening) => Ok(*opening),
        _ => Err(Refused::internal()),
    }
}

/// Le serveur redemandé en fond : la liste fraîche, et s'il impose la question à l'app ouverte.
pub async fn fresh(client: &Client) -> Result<WhoFresh, Refused> {
    match who(client, FamilyWhoIntent::WhoFresh).await? {
        FamilyWhoAnswer::WhoFresh(fresh) => Ok(*fresh),
        _ => Err(Refused::internal()),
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

/// Un avis du moteur, en mots.
fn said(message: &WhoMessage) -> String {
    match message.count {
        Some(count) => t!(message.key, count = count),
        None => t!(message.key, time = clock_time(message.until_ms)),
    }
}

/// Ouvre un profil ; `entry` : le pavé tel qu'il était quand le code est parti.
pub async fn open(
    client: &Client,
    tile: &Tile,
    code: Option<String>,
    entry: Option<PinEntry>,
    stay: Option<bool>,
) -> Opened {
    let intent = FamilyWhoIntent::WhoPick {
        id: tile.id.clone(),
        pin: code,
        entry,
        stay,
        device_name: None,
    };
    let picked = match who(client, intent).await {
        Ok(FamilyWhoAnswer::WhoPick(picked)) => *picked,
        _ => {
            return Opened::Notice {
                text: t!("profilePicker:refusal.failed"),
                reload: false,
            };
        }
    };
    match picked {
        WhoPicked::Opened { switched } => Opened::In { switched },
        WhoPicked::Pin { entry, message, reload } => Opened::Pin {
            entry,
            message: message.as_ref().map(said),
            reload,
        },
        WhoPicked::Notice { message, reload } => Opened::Notice {
            text: said(&message),
            reload,
        },
        WhoPicked::Offline { entry, message } => {
            let text = said(&message);
            Opened::Offline(Box::new(match entry {
                Some(entry) => Opened::Pin {
                    entry,
                    message: Some(text),
                    reload: false,
                },
                None => Opened::Notice { text, reload: false },
            }))
        }
        WhoPicked::SignIn { server_url, .. } => Opened::SignIn(server_url),
        WhoPicked::Ended => Opened::Ended,
    }
}

/// La session telle que le moteur la tient après l'ouverture d'un profil.
pub async fn current_session(client: &Client) -> Option<SessionView> {
    match client.ask(SessionIntent::Current).await {
        Ok(SessionAnswer::Current(view)) => view,
        _ => None,
    }
}
