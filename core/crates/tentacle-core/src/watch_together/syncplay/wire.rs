//! Les MESSAGES de SyncPlay tels que Jellyfin les écrit — lus dans le code
//! du serveur (10.11.11, commit `1fbd8739`) :
//! `MediaBrowser.Model/SyncPlay/{SendCommand,GroupUpdate,GroupStateUpdate,
//! PlayQueueUpdate,GroupInfoDto,UtcTimeResponse}.cs`,
//! `Jellyfin.Api/Models/SyncPlayDtos/*.cs`, `Jellyfin.Api/Controllers/
//! {SyncPlayController,TimeSyncController}.cs`.
//!
//! Noms en PascalCase, énumérations écrites en TEXTE (`JsonStringEnumConverter`
//! de `JsonDefaults`), champs nuls absents. Les commandes arrivent par le
//! WebSocket de la session (`SyncPlayCommand`, `SyncPlayGroupUpdate`) ; les
//! demandes partent en `POST /SyncPlay/…`, avec le jeton de l'UTILISATEUR.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::time::parse_utc_ms;

/// Une commande datée du serveur (`SyncPlayCommand`).
#[derive(Clone, Debug, PartialEq)]
pub struct SendCommand {
    pub playlist_item_id: String,
    /// L'heure du SERVEUR à laquelle exécuter la commande (ms). Pour une
    /// reprise, elle est dans le futur : c'est la reprise planifiée.
    pub when_ms: f64,
    pub position_ticks: Option<f64>,
    pub kind: CommandKind,
    /// L'heure du serveur à l'émission (ms).
    pub emitted_at_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Unpause,
    Pause,
    Stop,
    Seek,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawCommand {
    playlist_item_id: String,
    when: String,
    position_ticks: Option<f64>,
    command: String,
    emitted_at: String,
}

impl SendCommand {
    /// Lit le `Data` d'un message `SyncPlayCommand` ; rien s'il est illisible
    /// ou d'une sorte inconnue (serveur plus récent) : jamais une erreur.
    pub fn parse(data: &Value) -> Option<Self> {
        let raw = RawCommand::deserialize(data).ok()?;
        let kind = match raw.command.as_str() {
            "Unpause" => CommandKind::Unpause,
            "Pause" => CommandKind::Pause,
            "Stop" => CommandKind::Stop,
            "Seek" => CommandKind::Seek,
            _ => return None,
        };
        Some(Self {
            playlist_item_id: raw.playlist_item_id,
            when_ms: parse_utc_ms(&raw.when)?,
            position_ticks: raw.position_ticks,
            kind,
            emitted_at_ms: parse_utc_ms(&raw.emitted_at)?,
        })
    }
}

/// L'état d'un groupe (`GroupStateType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupState {
    /// Rien n'est lancé.
    #[default]
    Idle,
    /// Le groupe attend que tous ses appareils soient prêts.
    Waiting,
    Paused,
    Playing,
}

impl GroupState {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "Idle" => Self::Idle,
            "Waiting" => Self::Waiting,
            "Paused" => Self::Paused,
            "Playing" => Self::Playing,
            _ => return None,
        })
    }
}

/// Une mise à jour de groupe (`SyncPlayGroupUpdate` : `{ GroupId, Type, Data }`).
#[derive(Clone, Debug, PartialEq)]
pub enum GroupUpdate {
    /// Cet appareil est entré dans le groupe.
    GroupJoined {
        group_id: String,
        /// Le nom donné par son créateur.
        group_name: String,
        state: GroupState,
        participants: Vec<String>,
    },
    UserJoined {
        username: String,
    },
    UserLeft {
        username: String,
    },
    /// `reason` : la demande qui a changé l'état (`PlaybackRequestType`, en texte).
    StateUpdate {
        state: GroupState,
        reason: String,
    },
    /// La file de lecture : le titre joué et où le prendre.
    PlayQueue {
        item_id: Option<String>,
        playlist_item_id: Option<String>,
        /// La position à l'ENVOI de la mise à jour (aucune heure ne l'accompagne).
        start_position_ticks: f64,
        is_playing: bool,
        /// Un titre LANCÉ (`NewPlaylist`) ; faux : la file d'avant, redite ou corrigée.
        new_playlist: bool,
    },
    /// Cet appareil n'est plus dans un groupe (quitté, dissous, accès refusé).
    Gone,
}

impl GroupUpdate {
    /// Lit le `Data` d'un message `SyncPlayGroupUpdate` ; rien s'il est
    /// illisible ou d'un type inconnu.
    pub fn parse(message: &Value) -> Option<Self> {
        let data = message.get("Data");
        let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_owned);
        Some(match message.get("Type")?.as_str()? {
            "GroupJoined" => {
                let info = data?;
                Self::GroupJoined {
                    group_id: text(info.get("GroupId"))?,
                    group_name: text(info.get("GroupName")).unwrap_or_default(),
                    state: GroupState::parse(info.get("State")?.as_str()?)?,
                    participants: info
                        .get("Participants")
                        .and_then(Value::as_array)
                        .map(|names| names.iter().filter_map(|name| text(Some(name))).collect())
                        .unwrap_or_default(),
                }
            }
            "UserJoined" => Self::UserJoined { username: text(data)? },
            "UserLeft" => Self::UserLeft { username: text(data)? },
            "StateUpdate" => {
                let update = data?;
                Self::StateUpdate {
                    state: GroupState::parse(update.get("State")?.as_str()?)?,
                    reason: text(update.get("Reason")).unwrap_or_default(),
                }
            }
            "PlayQueue" => {
                let queue = data?;
                let playing = queue
                    .get("PlayingItemIndex")
                    .and_then(Value::as_u64)
                    .and_then(|index| queue.get("Playlist")?.as_array()?.get(usize::try_from(index).ok()?));
                Self::PlayQueue {
                    item_id: text(playing.and_then(|item| item.get("ItemId"))),
                    playlist_item_id: text(playing.and_then(|item| item.get("PlaylistItemId"))),
                    start_position_ticks: queue.get("StartPositionTicks").and_then(Value::as_f64).unwrap_or(0.0),
                    is_playing: queue.get("IsPlaying").and_then(Value::as_bool).unwrap_or(false),
                    new_playlist: queue.get("Reason").and_then(Value::as_str) == Some("NewPlaylist"),
                }
            }
            "GroupLeft" | "NotInGroup" | "GroupDoesNotExist" | "LibraryAccessDenied" => Self::Gone,
            _ => return None,
        })
    }
}

/// Une demande à SyncPlay : `POST <path>` avec ce corps, jeton de l'utilisateur.
#[derive(Clone, Debug, PartialEq)]
pub struct SyncPlayCall {
    pub path: &'static str,
    pub body: Value,
}

impl SyncPlayCall {
    pub(super) fn new(path: &'static str, body: Value) -> Self {
        Self { path, body }
    }

    /// « Je charge » (`Buffering`) ou « je suis prêt » (`Ready`) : la position
    /// de CE lecteur, datée à l'heure du serveur.
    pub(super) fn report(path: &'static str, when: String, position_ticks: f64, playlist_item_id: &str) -> Self {
        Self::new(
            path,
            json!({ "When": when, "PositionTicks": position_ticks as i64, "IsPlaying": false, "PlaylistItemId": playlist_item_id }),
        )
    }
}

/// `GET /GetUtcTime` → les deux heures du serveur (réception, émission), en ms.
pub fn parse_utc_time_response(body: &Value) -> Option<(f64, f64)> {
    let read = |key: &str| parse_utc_ms(body.get(key)?.as_str()?);
    Some((read("RequestReceptionTime")?, read("ResponseTransmissionTime")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dated_command_is_read_with_its_two_server_times() {
        let command = SendCommand::parse(&json!({
            "GroupId": "0d3c1b54-0000-4000-8000-000000000001", "PlaylistItemId": "5f0e7c2a-0000-4000-8000-000000000002",
            "When": "2026-11-06T21:20:01.0000000Z", "PositionTicks": 6000000000_i64, "Command": "Unpause",
            "EmittedAt": "2026-11-06T21:20:00.5Z"
        }))
        .unwrap();
        assert_eq!(command.kind, CommandKind::Unpause);
        assert_eq!(
            (command.when_ms, command.emitted_at_ms),
            (1_794_000_001_000.0, 1_794_000_000_500.0)
        );
        assert_eq!(command.position_ticks, Some(6_000_000_000.0));
        // Sans position (champ nul, donc absent), d'une sorte inconnue, ou mal daté.
        assert_eq!(SendCommand::parse(&json!({ "PlaylistItemId": "p", "When": "2026-11-06T21:20:01Z", "Command": "Stop", "EmittedAt": "2026-11-06T21:20:01Z" })).unwrap().position_ticks, None);
        assert_eq!(
            SendCommand::parse(
                &json!({ "PlaylistItemId": "p", "When": "2026-11-06T21:20:01Z", "Command": "Rewind", "EmittedAt": "2026-11-06T21:20:01Z" })
            ),
            None
        );
        assert_eq!(
            SendCommand::parse(
                &json!({ "PlaylistItemId": "p", "When": "demain", "Command": "Pause", "EmittedAt": "2026-11-06T21:20:01Z" })
            ),
            None
        );
    }

    #[test]
    fn group_updates_are_read_by_their_type() {
        let joined = GroupUpdate::parse(&json!({ "GroupId": "g", "Type": "GroupJoined", "Data": {
            "GroupId": "g", "GroupName": "Salon", "State": "Waiting", "Participants": ["Alice", "Bob"], "LastUpdatedAt": "2026-11-06T21:20:00Z"
        } }));
        assert_eq!(
            joined,
            Some(GroupUpdate::GroupJoined {
                group_id: "g".into(),
                group_name: "Salon".into(),
                state: GroupState::Waiting,
                participants: vec!["Alice".into(), "Bob".into()]
            })
        );
        assert_eq!(
            GroupUpdate::parse(&json!({ "Type": "UserLeft", "Data": "Bob" })),
            Some(GroupUpdate::UserLeft { username: "Bob".into() })
        );
        assert_eq!(
            GroupUpdate::parse(&json!({ "Type": "StateUpdate", "Data": { "State": "Playing", "Reason": "Ready" } })),
            Some(GroupUpdate::StateUpdate {
                state: GroupState::Playing,
                reason: "Ready".into()
            })
        );
        let queue = GroupUpdate::parse(&json!({ "Type": "PlayQueue", "Data": {
            "Reason": "NewPlaylist", "LastUpdate": "2026-11-06T21:20:00Z", "PlayingItemIndex": 1, "StartPositionTicks": 420, "IsPlaying": true,
            "Playlist": [{ "ItemId": "a", "PlaylistItemId": "pa" }, { "ItemId": "b", "PlaylistItemId": "pb" }]
        } }));
        assert_eq!(
            queue,
            Some(GroupUpdate::PlayQueue {
                item_id: Some("b".into()),
                playlist_item_id: Some("pb".into()),
                start_position_ticks: 420.0,
                is_playing: true,
                new_playlist: true
            })
        );
        assert_eq!(
            GroupUpdate::parse(&json!({ "Type": "NotInGroup" })),
            Some(GroupUpdate::Gone)
        );
        assert_eq!(GroupUpdate::parse(&json!({ "Type": "FutureThing", "Data": 1 })), None);
    }

    #[test]
    fn the_server_time_exchange_is_read() {
        let body = json!({ "RequestReceptionTime": "2026-11-06T21:20:00.0200000Z", "ResponseTransmissionTime": "2026-11-06T21:20:00.0200000Z" });
        assert_eq!(
            parse_utc_time_response(&body),
            Some((1_794_000_000_020.0, 1_794_000_000_020.0))
        );
        assert_eq!(parse_utc_time_response(&json!({ "RequestReceptionTime": 3 })), None);
    }
}
