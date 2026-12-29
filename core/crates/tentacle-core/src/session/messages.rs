//! Les MESSAGES du domaine session — ce qu'un client demande, ce que le cœur
//! répond, ce qu'il dit de lui-même. ⚠️ Ces noms traversent la porte : ils ne
//! se renomment pas. Le jeton ne figure dans AUCUN d'eux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::account_card::UserRefresh;
use super::admin_messages::ShownAdminMessage;
use super::pairing::{PairingCode, PairingState, PairingVia};
use super::remote::RemoteGesture;
use super::route::JellyfinRouteView;
use super::server_info::PublicInfo;
use super::state::SessionView;
use super::validate::SessionVerdict;
use super::verify::ServerCheck;
use crate::accounts::access::AccountConnectRefusalBody;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SessionIntent {
    /// L'identité publique d'un Jellyfin, sans jeton (`GET /System/Info/Public`).
    #[serde(rename = "serverInfo", rename_all = "camelCase")]
    ServerInfo { base_url: String },
    /// Ce que l'app sait de sa plateforme et que le cœur ne peut pas deviner.
    /// Un champ absent ne change rien.
    #[serde(rename = "configure", rename_all = "camelCase")]
    Configure {
        /// Client web : l'adresse du serveur Tentacle (l'origine de la page).
        #[serde(default)]
        server_url: Option<String>,
        /// La langue de l'interface (`Accept-Language`) ; vide : aucune.
        #[serde(default)]
        language: Option<String>,
        /// Le délai d'une tentative (30 s par défaut ; le bureau pousse 12 s).
        #[serde(default)]
        request_timeout_ms: Option<u32>,
        /// L'app se SAIT hors ligne : plus aucune reprise ne retarde un échec.
        #[serde(default)]
        offline: Option<bool>,
    },
    /// Relit la session laissée par un lancement précédent (sans réseau).
    #[serde(rename = "restore")]
    Restore,
    /// La session en cours, s'il y en a une.
    #[serde(rename = "current")]
    Current,
    /// Se connecter à Jellyfin EN DIRECT, par le nom et le mot de passe.
    #[serde(rename = "loginDirect", rename_all = "camelCase")]
    LoginDirect {
        base_url: String,
        username: String,
        password: String,
    },
    /// Se connecter à Jellyfin EN DIRECT par un code à approuver (Quick
    /// Connect) : rend le code ; la suite arrive par évènements.
    #[serde(rename = "quickConnectStart", rename_all = "camelCase")]
    QuickConnectStart { base_url: String },
    /// L'écran du code est quitté : on arrête de demander.
    #[serde(rename = "quickConnectCancel")]
    QuickConnectCancel,
    /// Ferme la session : le serveur est prévenu, tout est effacé ici.
    #[serde(rename = "logout")]
    Logout,
    /// Est-ce un serveur Tentacle ? Rend l'adresse qui marche, protocole compris.
    #[serde(rename = "verifyServer")]
    VerifyServer { url: String },
    /// Se connecter PAR LE SERVEUR TENTACLE, comme aujourd'hui (web, mobile,
    /// bureau). `serverUrl` absent : l'adresse déjà connue de l'app.
    #[serde(rename = "loginServer", rename_all = "camelCase")]
    LoginServer {
        #[serde(default)]
        server_url: Option<String>,
        username: String,
        password: String,
    },
    /// La session vit-elle encore ? Demande un verdict au serveur ; une fin
    /// CONFIRMÉE (deux refus à 5 s) la ferme. `throttled` : au retour sur
    /// l'app, pas plus d'une vérification par minute.
    #[serde(rename = "validate")]
    Validate {
        #[serde(default)]
        throttled: bool,
    },
    /// Quitte ce serveur Tentacle pour un autre : session fermée, adresse et
    /// identité adoptée oubliées.
    #[serde(rename = "changeServer")]
    ChangeServer,
    /// TV : demander un code de jumelage à afficher. Par le RELAIS (le code
    /// apporte aussi l'adresse du serveur) ou par le SERVEUR déjà connu
    /// (`serverUrl`, sinon celui de l'app). La suite arrive par évènements.
    #[serde(rename = "pairStart", rename_all = "camelCase")]
    PairStart {
        via: PairingVia,
        #[serde(default)]
        server_url: Option<String>,
        /// Le nom sous lequel la TV se présente (« Apple TV », « Android TV »).
        #[serde(default)]
        device_name: Option<String>,
    },
    /// L'écran du code est quitté : on arrête de relever.
    #[serde(rename = "pairCancel")]
    PairCancel,
    /// Par où parler à Jellyfin pour la session en cours (adresse, forme de
    /// l'autorisation) — ce que le TypeScript qui reste applique.
    #[serde(rename = "jellyfinRoute")]
    JellyfinRoute,
    /// Le réseau de l'appareil a changé (Wi-Fi, données mobiles, VPN) : la
    /// route se revoit.
    #[serde(rename = "networkChanged")]
    NetworkChanged,
    /// L'app passe en arrière-plan (`active: false`) ou revient au premier plan :
    /// derrière, plus aucune sonde ne part ; au retour, la route se revoit.
    #[serde(rename = "appActive")]
    AppActive { active: bool },
    /// Une requête du client vers Jellyfin EN DIRECT n'a pas trouvé Jellyfin :
    /// le relais, tout de suite.
    #[serde(rename = "jellyfinRouteFailed")]
    JellyfinRouteFailed,
    /// Le dernier contenu connu d'une demande du premier écran, pour la
    /// séance en cours (`launch_mirror` : liste fermée, quatorze jours).
    #[serde(rename = "mirrorRead")]
    MirrorRead { slot: String },
    /// La réponse fraîche de cette demande, gardée pour le prochain lancement.
    #[serde(rename = "mirrorWrite")]
    MirrorWrite { slot: String, body: String },
    /// L'adresse du serveur Tentacle choisi, gardée avant toute connexion (mobile).
    #[serde(rename = "setServer", rename_all = "camelCase")]
    SetServer { server_url: String },
    /// Relit le compte de la session chez Jellyfin : nom, droits, photo.
    #[serde(rename = "refreshUser")]
    RefreshUser,
    /// La photo du compte ouvert (`null` : retirée), dite par « Qui regarde ? » pour un profil.
    #[serde(rename = "setPhoto", rename_all = "camelCase")]
    SetPhoto {
        #[serde(default)]
        image_tag: Option<String>,
    },
    /// La réponse du serveur au choix d'un profil (`POST /api/family/picker/sessions`) devient la
    /// session ; pour en revenir, `family/profileFallback`.
    #[serde(rename = "openProfile")]
    OpenProfile {
        #[ts(type = "unknown")]
        picked: serde_json::Value,
    },
    /// La version du serveur Tentacle, telle que sa configuration la dit ; relue avec elle.
    #[serde(rename = "serverVersion")]
    ServerVersion,
    /// Des adresses de serveur telles qu'on les montre : l'hôte et son chemin, sans le protocole.
    #[serde(rename = "serverAddressLabels")]
    ServerAddressLabels { urls: Vec<String> },
    /// Les messages de l'administrateur montrés maintenant ; leur suite arrive par évènements.
    #[serde(rename = "adminMessages")]
    AdminMessages,
    /// On tient celui-ci (le doigt, le curseur) : son temps s'arrête. Ou plus.
    #[serde(rename = "adminMessageHold")]
    AdminMessageHold { id: u64, held: bool },
    #[serde(rename = "adminMessageClose")]
    AdminMessageClose { id: u64 },
}

/// Le code à afficher pendant qu'un compte l'approuve.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QuickConnectCode {
    pub code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SessionAnswer {
    #[serde(rename = "serverInfo")]
    ServerInfo(PublicInfo),
    #[serde(rename = "configure")]
    Configure(()),
    /// `null` : aucune session à reprendre.
    #[serde(rename = "restore")]
    Restore(Option<SessionView>),
    #[serde(rename = "current")]
    Current(Option<SessionView>),
    #[serde(rename = "loginDirect")]
    LoginDirect(SessionView),
    #[serde(rename = "quickConnectStart")]
    QuickConnectStart(QuickConnectCode),
    #[serde(rename = "quickConnectCancel")]
    QuickConnectCancel(()),
    #[serde(rename = "logout")]
    Logout(()),
    #[serde(rename = "verifyServer")]
    VerifyServer(ServerCheck),
    #[serde(rename = "loginServer")]
    LoginServer(SessionView),
    #[serde(rename = "validate")]
    Validate(SessionVerdict),
    #[serde(rename = "changeServer")]
    ChangeServer(()),
    #[serde(rename = "pairStart")]
    PairStart(PairingCode),
    #[serde(rename = "pairCancel")]
    PairCancel(()),
    #[serde(rename = "jellyfinRoute")]
    JellyfinRoute(JellyfinRouteView),
    #[serde(rename = "networkChanged")]
    NetworkChanged(JellyfinRouteView),
    #[serde(rename = "appActive")]
    AppActive(JellyfinRouteView),
    #[serde(rename = "jellyfinRouteFailed")]
    JellyfinRouteFailed(JellyfinRouteView),
    /// `null` : rien de gardé (ou trop vieux, ou une autre séance).
    #[serde(rename = "mirrorRead")]
    MirrorRead(Option<String>),
    /// `false` : la réponse n'entre pas au miroir (demande hors liste, trop grande).
    #[serde(rename = "mirrorWrite")]
    MirrorWrite(bool),
    /// L'adresse gardée, sans barre finale.
    #[serde(rename = "setServer")]
    SetServer(String),
    #[serde(rename = "refreshUser")]
    RefreshUser(UserRefresh),
    /// Vrai si quelque chose a changé.
    #[serde(rename = "setPhoto")]
    SetPhoto(bool),
    /// Faux : son propre profil, rien n'a basculé.
    #[serde(rename = "openProfile")]
    OpenProfile(bool),
    /// `null` : pas de serveur Tentacle, ou il n'a pas encore répondu.
    #[serde(rename = "serverVersion")]
    ServerVersion(Option<String>),
    #[serde(rename = "serverAddressLabels")]
    ServerAddressLabels(Vec<String>),
    #[serde(rename = "adminMessages")]
    AdminMessages(Vec<ShownAdminMessage>),
    #[serde(rename = "adminMessageHold")]
    AdminMessageHold(()),
    #[serde(rename = "adminMessageClose")]
    AdminMessageClose(()),
}

/// Où en est un code Quick Connect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum QuickConnectState {
    /// Un compte a approuvé : la session est ouverte (`session/changed` suit).
    Authorized,
    /// Le code n'a pas été approuvé à temps.
    Expired,
    /// Le serveur a refusé, ou l'échange du code contre le jeton a échoué.
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum SessionEvent {
    /// Un Jellyfin vient d'être identifié (ou vu en train de démarrer).
    #[serde(rename = "serverIdentified", rename_all = "camelCase")]
    ServerIdentified {
        base_url: String,
        server_id: Option<String>,
        ready: bool,
    },
    /// La session a changé : ouverte, reprise, ou fermée (`null`).
    #[serde(rename = "changed")]
    Changed { session: Option<SessionView> },
    /// Un code Quick Connect a abouti, expiré ou échoué.
    #[serde(rename = "quickConnect")]
    QuickConnect { state: QuickConnectState },
    /// La session a pris fin sans que personne se déconnecte (jeton révoqué,
    /// confirmé par le serveur) ; `session/changed` suit.
    #[serde(rename = "expired")]
    Expired,
    /// La session d'un PROFIL a pris fin (mobile) : « Qui regarde ? » s'impose, et celle du compte
    /// revient aussitôt (`session/changed` suit).
    #[serde(rename = "profileEnded")]
    ProfileEnded,
    /// Le serveur Tentacle a refusé une connexion : son statut, et la raison quand il la nomme (compte
    /// désactivé, bloqué, hors de ses heures, trop d'appareils). Dit AVANT le refus de `loginServer`.
    #[serde(rename = "loginRefused")]
    LoginRefused {
        status: u16,
        refusal: Option<AccountConnectRefusalBody>,
    },
    /// Un code de jumelage a été confirmé, a expiré ou a échoué.
    #[serde(rename = "pairing")]
    Pairing { state: PairingState },
    /// La route vers Jellyfin a changé (direct ↔ relais).
    #[serde(rename = "jellyfinRoute")]
    JellyfinRoute { route: JellyfinRouteView },
    /// Un tableau de bord commande le lecteur en cours de cet appareil (`remote.rs`).
    #[serde(rename = "remote")]
    Remote { gesture: RemoteGesture },
    /// Les messages de l'administrateur à montrer sur cet appareil : la pile entière (`admin_messages.rs`).
    #[serde(rename = "adminMessages")]
    AdminMessages { messages: Vec<ShownAdminMessage> },
}
