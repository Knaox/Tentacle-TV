//! Les FONCTIONS du domaine `session` au registre (`capabilities::registry`). Se connecter et reprendre sa
//! session existe dans les deux modes : seule la CONNEXION RAPIDE dépend du serveur.
//!
//! `account.quickConnect` — ce qu'un client lit pour NOMMER l'entrée du menu du compte (« Connexion rapide » au
//! lieu de « Jumeler la TV ») et l'ouvrir :
//! - avec un serveur Tentacle qui DÉCLARE `account.quickConnect` (ce que son code sait faire) : lui, domaine
//!   `rapid` ;
//! - en DIRECT : Jellyfin, son Quick Connect (`accounts::approve_code`, F-19) ;
//! - un serveur d'avant : absente — l'entrée reste « Jumeler la TV » (`account.pairTv`).
//!
//! Capacité ≠ réglage (`CLAUDE.md`) : une connexion rapide que l'ADMINISTRATION a coupée reste « disponible » ici ;
//! c'est `rapid/entry` qui le dit à la page, et la page rend alors le jumelage d'avant, avec ses mots.
//!
//! ⚠️ Les clés traversent la porte : elles ne se renomment pas.

use crate::capabilities::{Feature, Supply};

pub const ACCOUNT_QUICK_CONNECT: Feature = Feature::new(
    "account.quickConnect",
    &[Supply::TentacleWith("account.quickConnect"), Supply::JellyfinDirect],
);

/// L'autre sens (`rapid/invite`) : montrer ici un code qu'un téléphone lit. Un serveur Tentacle qui la déclare, et
/// lui seul : en direct, Jellyfin ne sait ni l'offrir sans risque ni la confirmer (essai du 26/12/2026).
pub const ACCOUNT_QUICK_CONNECT_INVITE: Feature = Feature::new(
    "account.quickConnectInvite",
    &[Supply::TentacleWith("account.quickConnectInvite")],
);

pub const FEATURES: &[Feature] = &[ACCOUNT_QUICK_CONNECT, ACCOUNT_QUICK_CONNECT_INVITE];
