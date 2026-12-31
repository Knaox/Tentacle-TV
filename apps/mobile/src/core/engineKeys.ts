/**
 * Les clés de l'app que le MOTEUR écrit — et qu'il est alors SEUL à écrire. Donnée au natif avant le
 * démarrage (`TentacleHost` refuse toute autre écriture), lue par l'adaptateur (`RNStorageAdapter` ne
 * prend plus celles du JavaScript).
 *
 * Deux maîtres pour une clé de session, c'est un compte déconnecté sans raison : vu le 23/12, deux 401
 * du moteur effaçaient le jeton d'une app qui se portait bien. Brancher un domaine sur le moteur, c'est
 * donc ouvrir SES clés ici ET retirer l'écriture TypeScript, dans le même commit.
 *
 * Une clé finie par « : » ouvre une FAMILLE (une par compte, une par profil). L'app ne la recopie pas d'elle-même au
 * changement de session (`followEngine`) : ce que le moteur y range, seul le moteur le relit.
 */
export const ENGINE_KEYS: ReadonlySet<string> = new Set([
  // La session (`core/…/session/store.rs`) : par un serveur Tentacle ou en direct chez un Jellyfin.
  "tentacle_token",
  "tentacle_user",
  "tentacle_server_url",
  "tentacle_credentials",
  "tentacle_device_id",
  "tentacle_device_id_jf",
  "tentacle_direct_session",
  "tentacle_last_session_mode",
  // Héritées : plus jamais écrites, seulement effacées au changement de serveur.
  "tentacle_jellyfin_token",
  "tentacle_jellyfin_url",
  // La session d'un profil de la Famille, et la réserve du compte pendant ce temps.
  "tentacle_profile_session",
  "tentacle_account_session",
  // Les comptes directs de l'appareil et la dernière famille directe lue (`core/…/accounts/direct`).
  "tentacle_device_accounts",
  "tentacle_direct_family",
  // « Qui regarde ? » (`core/…/family/who`) : le dernier profil choisi et le choix de l'appareil, la dernière famille lue, et
  // le serveur qui a refusé pour de bon de la dire.
  "tentacle_mobile_profile_stay",
  "tentacle_mobile_profile_launch",
  "tentacle_profile_picker_mirror",
  "tentacle_profile_launch_refused",
  // Le premier lancement d'un profil ici, « Reproposer » du serveur, l'invitation aux avatars (`family/startup`).
  "tentacle_first_run_seen",
  "tentacle_prompts_reset_seen",
  "tentacle_avatar_invite_seen",
  "tentacle_avatar_invite_round",
  // Le hors ligne choisi à la main (`core/…/connectivity/monitor.rs`).
  "tentacle_offline_manual",
  // Le premier choix des goûts, montré une fois par compte et par appareil (`core/…/discovery/door_cold.rs`), et le temps de
  // la soirée (`core/…/discovery/time_budget`).
  "tentacle_coldstart_ack",
  "tentacle_reco_time_budget",
  // Le dernier mot du serveur sur le droit de garder (`core/…/offline/runtime/surface.rs`).
  "tentacle_offline_keep_right",
  // L'économie de données (`core/…/connectivity/data_saver.rs`).
  "tentacle_data_saver",
  // Le sous-titre retenu d'une bande-annonce à la suivante, par compte (`core/…/discovery/trailer_show.rs`).
  "tentacle_trailer_subtitle:",
  // Octave : la transition douce, la lecture continue, la répétition et l'aléatoire retenus (`core/…/octave`).
  "tentacle_octave_crossfade",
  "tentacle_octave_continuous",
  "tentacle_octave_play_modes",
  // Ses réglages d'appareil, le mode où l'on est, et la photographie que lit le prochain lancement (`core/…/octave/mode`).
  "tentacle_octave_offline_autosync",
  "tentacle_octave_skip_launch_pin",
  "tentacle_octave_startup",
  "tentacle_octave_theme",
  "tentacle_octave_liquid_glass",
  "tentacle_octave_album_sort",
  "tentacle_octave_mode",
  "tentacle_octave_launch",
  // Les ordres changés sans réseau, à rejouer (`core/…/octave/lists/outbox_driver.rs`).
  "tentacle_octave_order_outbox",
  // La dernière playlist où ce compte a ajouté un titre (`core/…/octave/gestures/add.rs`).
  "tentacle_octave_last_playlist",
  // La dernière écoute, que le widget reprend app fermée (`core/…/octave/listening/last.rs`).
  "tentacle_octave_widget",
  // La recherche d'Octave : son historique et son versement au compte, ce qu'on a écouté depuis elle (`core/…/octave/search`), et les
  // pages d'albums et d'artistes consultées (`core/…/octave/entity/visits.rs`).
  "tentacle_octave_recent_searches",
  "tentacle_octave_recent_search_tracks",
  "tentacle_octave_search_history_synced",
  "tentacle_octave_search_listens",
  "tentacle_octave_recent_visits",
  // Le tri choisi pour chaque bibliothèque (`core/…/library/wall/sort.rs`) et les recherches récentes (`library/search/history.rs`).
  "tentacle_library_sorts",
  "tentacle_recent_searches",
  // Les invitations à une soirée déjà présentées sur cet appareil (`core/…/watch_together/inbox_shown.rs`).
  "tentacle_wt_invites_shown",
  // Le débit mesuré de chaque lien, pour la qualité automatique (`core/…/playback/session/link.rs`).
  "tentacle_player_links",
  // La conversion en cours, à libérer au lancement si l'app est tuée en pleine lecture (`core/…/session/leftover.rs`).
  "tentacle_encodage_en_cours",
  // Les réglages de cet appareil (`core/…/accounts/handheld/device.rs`) : l'app les relit à l'ouverture, avant le moteur.
  "tentacle_language",
  "tentacle_theme_mode",
  "tentacle_liquid_glass",
  "tentacle_boot_intro",
  "tentacle_boot_sound",
  "tentacle_video_engine",
  "tentacle_prefer_system_atmos",
  "tentacle_mpv_styled_subs",
  "tentacle_sub_scale",
  "tentacle_sub_pos",
  "tentacle_match_frame_rate",
  "tentacle_offline_notify_ready",
  "tentacle_offline_live_activity",
  // « Vos couleurs » : le thème de chaque profil, et ce qu'un film en fait (`core/…/appearance/choice.rs`).
  "tentacle_theme_skin:",
  "tentacle_theme_film:",
  // Les réglages du compte gardés pour le hors ligne : la lecture, « Vous regardez encore ? », les langues par bibliothèque.
  "tentacle_playback_kept",
  "tentacle_still_watching",
  "tentacle_track_prefs",
  "tentacle_account_prefs",
  "tentacle_home_extension_rows:",
  // Les derniers échecs montrés (`core/…/playback/problems/journal.rs`).
  "tentacle_problem_journal",
  // La clé d'essai du banc (`coreBench.ts`).
  "tentacle_core_bench",
]);

const FAMILIES = [...ENGINE_KEYS].filter((key) => key.endsWith(":"));

/** Cette clé est-elle au moteur ? Même règle que `TentacleStore` (iOS, Android). */
export const isEngineKey = (key: string): boolean => ENGINE_KEYS.has(key) || FAMILIES.some((family) => key.startsWith(family));
