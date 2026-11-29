//! Le débit mesuré porte-t-il le flux ? La règle (`networkShortfall.ts`,
//! tv-core) n'est portée qu'UNE fois, avec le sujet de l'appareil
//! (`playback/device/network_shortfall.rs`, parité
//! `device.networkShortfall.cases.json`) : la reprise après incident s'en sert
//! d'ici, sans la recopier.

pub use crate::playback::device::{NetworkShortfall, network_shortfall};
