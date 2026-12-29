/**
 * Les clés du stockage de l'app : ce qui se relit en mémoire au démarrage, ce que la copie native
 * tient pour le moteur, et ce qui est un secret. Des clés qui TRAVERSENT : jamais renommées.
 */

/**
 * ⚠️ Liste FERMÉE, et c'est le piège du fichier : `hydrate()` ne remet en mémoire que ces clés. Une
 * clé absente s'écrit très bien, mais n'est jamais relue au démarrage — le réglage a l'air de tenir, et
 * repart à son défaut au prochain lancement. Toute nouvelle clé persistée doit donc atterrir ici.
 */
export const STORAGE_KEYS: readonly string[] = [
  "tentacle_device_id", "tentacle_token", "tentacle_user", "tentacle_server_url",
  // La marque d'une session DIRECTE (un Jellyfin, sans serveur Tentacle) et le mode de la dernière
  // session ouverte, écrites par le moteur (`core/…/session/store.rs`).
  "tentacle_direct_session", "tentacle_last_session_mode",
  // L'identité d'appareil ADOPTÉE du token Jellyfin (adoptJellyfinDeviceId) :
  // sans elle ici, l'adoption s'écrivait mais n'était jamais relue au
  // démarrage — l'appareil changeait d'identité à chaque lancement.
  "tentacle_device_id_jf",
  "tentacle_language", "tentacle_credentials", "tentacle_theme_mode", "tentacle_liquid_glass",
  // Réglages de lecture : le cache local du magasin de compte, qui répond
  // AVANT le serveur (et à sa place, hors ligne).
  "tentacle_playback_settings",
  // « Vous regardez encore ? » — la copie du réglage du COMPTE
  // (`STILL_WATCHING_CACHE_KEY`) : sans elle ici, le lecteur hors ligne
  // oublierait le choix (et que le serveur le connaît) à chaque lancement.
  "tentacle_still_watching",
  // Les trois clés d'appareil héritées : elles ne sont plus écrites, mais le
  // magasin les lit UNE fois pour semer les réglages d'un compte qui n'en a
  // pas encore. Sans elles au préchargement, le semis ne verrait rien.
  "tentacle_auto_skip_intro", "tentacle_up_next_card", "tentacle_up_next_countdown",
  // L'accusé du démarrage à froid des recommandations (par compte, sur cet
  // appareil) : lu au premier rendu de « Pour vous ».
  "tentacle_coldstart_ack",
  // Le hors ligne — réglages D'APPAREIL, comme le thème (mêmes clés que le
  // web) : mode hors ligne manuel, économie de données, notification « prêt »,
  // accusé « continuer en données mobiles ». Les caches de langues et
  // « Wi-Fi seulement » vivent, eux, dans la base locale du hors ligne.
  "tentacle_offline_manual", "tentacle_data_saver", "tentacle_offline_notify_ready", "tentacle_offline_live_activity",
  "tentacle_offline_cellular_ack",
  // Le dernier mot du serveur sur le droit `keepOffline` de chaque compte de
  // l'appareil (`OFFLINE_KEEP_RIGHT_KEY`, offline-core) : hors ligne, il fait foi.
  "tentacle_offline_keep_right",
  // Le lecteur — réglages D'APPAREIL (`player/engine/engineSettings.ts`) :
  // moteur vidéo, Atmos du système, sous-titres stylés, taille et position des
  // sous-titres, fréquence de l'écran calée sur le film. Un téléphone décode
  // ce que l'autre ne décode pas : pas de compte.
  "tentacle_video_engine", "tentacle_prefer_system_atmos", "tentacle_mpv_styled_subs",
  "tentacle_sub_scale", "tentacle_sub_pos", "tentacle_match_frame_rate",
  // Le tri de chaque bibliothèque, écrit par le moteur (`core/…/library/wall/sort.rs`).
  "tentacle_library_sorts",
  // Les recherches récentes de films et séries, écrites par le moteur (`core/…/library/search/history.rs`).
  "tentacle_recent_searches",
  // Ma liste en grille ou en liste — préférence d'appareil, même clé que le web.
  "tentacle_watchlist_view",
  // Les comptes déjà invités à choisir un avatar sur cet appareil
  // (`AVATAR_INVITE_SEEN_KEY`, même clé que le web) : absente d'ici,
  // l'invitation unique reviendrait à chaque lancement.
  "tentacle_avatar_invite_seen",
  // Le tour de l'invitation (`AVATAR_INVITE_ROUND_KEY`) : absent d'ici, elle repasserait à chaque lancement.
  "tentacle_avatar_invite_round",
  // La session de PROFIL de la Famille (`@tentacle-tv/shared` › `profileSessionStore`) :
  // la marque du profil actif, la réserve de la session du compte (un SECRET :
  // trousseau), le dernier profil choisi (`MOBILE_PROFILE_STAY_KEY`), le choix
  // « Qui regarde ? » au démarrage (`MOBILE_PROFILE_LAUNCH_KEY`) et
  // le premier lancement déjà vu par profil (`FIRST_RUN_SEEN_KEY`). Absentes d'ici,
  // l'app rouvrirait au nom du profil sans pouvoir revenir au compte.
  "tentacle_profile_session", "tentacle_account_session", "tentacle_mobile_profile_stay",
  "tentacle_mobile_profile_launch",
  "tentacle_profile_picker_mirror", "tentacle_profile_launch_refused",
  "tentacle_first_run_seen",
  // « Reproposer le code PIN et la photo » : la dernière demande du serveur honorée ici (`PROMPTS_RESET_SEEN_KEY`).
  "tentacle_prompts_reset_seen",
  // Les réglages d'appareil de l'ouverture du démarrage (src/bootIntro/bootIntroSettings.ts).
  "tentacle_boot_intro", "tentacle_boot_sound",
  // Les invitations de Watch Together que la boîte a déjà présentées d'elle-même
  // (`WT_INVITES_SHOWN_KEY`, shared, même clé que le web) : absente d'ici,
  // une invitation refermée sans réponse reviendrait à chaque lancement.
  "tentacle_wt_invites_shown",
  // Octave — réglages d'APPAREIL (`src/octave/settings/`, mêmes clés que le bureau) : transition douce, tenue à
  // jour des playlists gardées, « ne pas demander le code PIN au démarrage », « au démarrage, ouvrir »,
  // apparence et Liquid Glass d'Octave.
  "tentacle_octave_crossfade", "tentacle_octave_offline_autosync", "tentacle_octave_skip_launch_pin",
  "tentacle_octave_startup", "tentacle_octave_theme", "tentacle_octave_liquid_glass",
  // Octave — le mode musique (mêmes clés que le web et le bureau, `@tentacle-tv/shared/octave/mode`) :
  // le mode, « Au démarrage, ouvrir », le miroir de sa disponibilité, la page où l'on était.
  "tentacle_octave_mode", "tentacle_octave_launch", "tentacle_octave_page",
  // Octave (pages) : la mémoire de l'appareil — recherches récentes, « déjà écouté », albums et artistes
  // consultés, dernière playlist du « + », tri des albums (@tentacle-tv/shared/octave › pages, api-client).
  "tentacle_octave_recent_searches", "tentacle_octave_search_listens", "tentacle_octave_recent_visits",
  "tentacle_octave_last_playlist", "tentacle_octave_album_sort", "tentacle_octave_order_outbox",
  // Octave : les titres récemment recherchés et le versement unique de l'historique au compte (`searchHistoryDevice`).
  "tentacle_octave_recent_search_tracks", "tentacle_octave_search_history_synced",
  // Octave : la répétition et l'aléatoire retenus par l'appareil, la « Lecture continue » (M-17, shared › playModes).
  "tentacle_octave_play_modes", "tentacle_octave_continuous",
  // La dernière écoute, que le widget reprend app fermée (`src/octave/widget/lastListening.ts`).
  "tentacle_octave_widget",
  // Ce que la coquille montrait la dernière fois à chaque compte (`kit/shell/lastShell.ts`) : elle naît ainsi.
  "tentacle_shell_last",
];

/** Au trousseau (iOS), chiffrés par le Keystore (Android) — jamais dans la copie native ni dans AsyncStorage. */
export const SECRET_KEYS: ReadonlySet<string> = new Set(["tentacle_token", "tentacle_credentials", "tentacle_account_session"]);

/**
 * Ce que la copie native ne porte pas : le moteur n'en a pas l'usage, et ces textes sont lourds (le
 * cache des écrans) ou réécrits à côté de l'adaptateur (journal, images de l'ouverture, encodage).
 */
const NOT_COPIED: ReadonlySet<string> = new Set([
  "tentacle_query_cache_v1",
  "tentacle_problem_journal",
  "tentacle_debug_boot_intro_frames",
  "tentacle_encodage_en_cours",
  "tentacle_push_presented",
  "tentacle_install_marker",
]);

/**
 * Ce que l'app n'écrit plus et que plus rien ne lit : effacé au premier lancement qui le retrouve. Le cache des écrans d'avant
 * (jusqu'à la 1.50.0) : le moteur garde lui-même la dernière réponse du premier écran (`freshness/launch.rs`).
 */
export const FORMER_KEYS: ReadonlySet<string> = new Set(["tentacle_query_cache_v1"]);

/** Une clé d'AsyncStorage que la copie native tient aussi. */
export function isCopiedKey(key: string): boolean {
  return key.startsWith("tentacle_") && !NOT_COPIED.has(key) && !SECRET_KEYS.has(key);
}
