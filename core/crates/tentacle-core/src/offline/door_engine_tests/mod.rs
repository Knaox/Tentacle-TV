//! Le MOTEUR hors ligne, éprouvé PAR LA PORTE : des intentions JSON, des
//! évènements JSON, sur l'hôte de test du socle — une base et un disque en
//! mémoire, un réseau de doublure, une horloge qu'on avance.

mod direct;
mod flow;
mod gestures;
pub(super) mod kit;
mod open;
mod owner;
mod remove;
