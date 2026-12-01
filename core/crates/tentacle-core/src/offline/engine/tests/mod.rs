//! Les tests du moteur — les scénarios de `core/*.test.ts` (offline-core),
//! rejoués sur le portage.

mod end;
mod engine_bench;
mod engine_direct;
mod engine_finalize;
mod engine_flow;
mod engine_gestures;
mod engine_prepare;
mod engine_session_ids;
mod enqueue;
mod enqueue_effects;
mod enqueue_parity;
mod file_lookup;
mod json;
mod kit;
mod listing;
mod listing_auto_delete;
mod local_kit;
mod local_playback_details;
mod local_playback_source;
mod local_playback_state;
mod meta;
mod profile_merge;
mod provider;
mod purge;
mod queue_retry;
mod reconcile;
mod reconcile_parse;
mod session;
mod store_paths;
mod subs;
mod transfer;
mod transfer_exits;
mod usage;
