//! Le BANC DE PRÉCISION de Watch Together — le critère d'acceptation : deux
//! clients simulés, horloges décalées et gigue, doivent rester dans le même
//! écart qu'avec le moteur actuel, sur le canal du serveur Tentacle comme en
//! direct sur SyncPlay de Jellyfin.
//!
//! Tout est simulé (lecteurs, réseau, serveurs) : ce banc mesure le MOTEUR en
//! boucle fermée, pas de vrais appareils. Ses modèles sont ceux du banc
//! TypeScript (lecteur, réseau, serveur de salle) et, pour Jellyfin, une
//! transcription du code de son serveur (`syncplay_server`).

mod client;
mod client_gestures;
mod door_link;
mod door_precision;
mod net;
mod player;
mod player_tests;
mod precision;
mod real_jellyfin;
mod scenarios;
mod start_gaps;
mod syncplay_ready;
mod syncplay_server;
mod tentacle_apply;
mod tentacle_server;
mod world;
