//! Watch Together AVEC un serveur Tentacle, tenu par le CŒUR — pour les clients
//! qui n'ont que lui (le web et le bureau Dioxus) : la séance (REST
//! `/api/watch-together/*`, messages `wt:*` du canal du serveur), sa vue
//! (`view` : la même forme qu'en direct), les gestes (`actions`).
//!
//! Portage de `useWatchTogetherSession`, `wtMessages`, `reconnectResync`,
//! `usePendingInvites` et `joinPlayback` (api-client), à l'identique.

pub mod actions;
#[cfg(test)]
mod back_tests;
pub mod door;
pub mod inbound;
#[cfg(test)]
mod program_tests;
pub mod rest;
pub mod runtime;
pub mod state;
#[cfg(test)]
mod tests;
pub mod view;
