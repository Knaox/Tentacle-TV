//! Chaque intention de domaine connaît la réponse de son domaine : `ask`
//! rend `SessionAnswer` pour une `SessionIntent`, sans `match` sur l'enveloppe.

use tentacle_core::door::{Answer, Intent};

use crate::types::*;

/// Une intention d'UN domaine, et la réponse qui lui revient.
pub trait DomainIntent {
    type Answer;
    /// L'enveloppe qui traverse la porte (`{ "domain": … }`).
    fn into_intent(self) -> Intent;
    /// La réponse du domaine, si l'enveloppe est bien la sienne.
    fn from_answer(answer: Answer) -> Option<Self::Answer>;
}

/// Une ligne par domaine de la porte (`door/message.rs`).
macro_rules! domains {
    ($($variant:ident: $intent:ty => $answer:ty;)*) => {$(
        impl DomainIntent for $intent {
            type Answer = $answer;
            fn into_intent(self) -> Intent {
                Intent::$variant(self)
            }
            fn from_answer(answer: Answer) -> Option<$answer> {
                match answer {
                    Answer::$variant(answer) => Some(answer),
                    _ => None,
                }
            }
        }
    )*};
}

domains! {
    Capabilities: CapabilitiesIntent => CapabilitiesAnswer;
    Session: SessionIntent => SessionAnswer;
    Library: LibraryIntent => LibraryAnswer;
    Playback: PlaybackIntent => PlaybackAnswer;
    Offline: OfflineIntent => OfflineAnswer;
    Accounts: AccountsIntent => AccountsAnswer;
    Family: FamilyIntent => FamilyAnswer;
    Discovery: DiscoveryIntent => DiscoveryAnswer;
    WatchTogether: WatchTogetherIntent => WatchTogetherAnswer;
    Extensions: ExtensionsIntent => ExtensionsAnswer;
    Octave: OctaveIntent => OctaveAnswer;
    Connect: ConnectIntent => ConnectAnswer;
    TvServer: TvServerIntent => TvServerAnswer;
    Connectivity: ConnectivityIntent => ConnectivityAnswer;
    Community: CommunityIntent => CommunityAnswer;
    Admin: AdminIntent => AdminAnswer;
    Setup: SetupIntent => SetupAnswer;
    AppUpdate: AppUpdateIntent => AppUpdateAnswer;
    Rapid: RapidIntent => RapidAnswer;
    Freshness: FreshnessIntent => FreshnessAnswer;
    Appearance: AppearanceIntent => AppearanceAnswer;
}
