//! Les CONSTANTES de Watch Together — celles de `types/watchTogether.ts`
//! (shared), valeur pour valeur. Les commentaires d'origine y disent le
//! pourquoi de chaque chiffre ; ici, seulement ce qu'il borne.

/// Ticks Jellyfin par seconde, par milliseconde.
pub const TICKS_PER_SECOND: f64 = 10_000_000.0;
pub const TICKS_PER_MS: f64 = 10_000.0;

/// Version du protocole annoncée par un lecteur (`wt:presence`).
pub const WT_PROTOCOL_VERSION: f64 = 2.0;

// ── Correction de dérive ──
/// Constante de temps du contrôleur proportionnel (secondes).
pub const WT_DRIFT_TAU_S: f64 = 3.0;
/// Écart maximal de la vitesse à 1.
pub const WT_RATE_MAX_DEV: f64 = 0.05;
/// Pas d'arrondi de la vitesse.
pub const WT_RATE_STEP: f64 = 0.005;
pub const WT_DRIFT_ENGAGE_WEB_S: f64 = 0.04;
pub const WT_DRIFT_SETTLE_WEB_S: f64 = 0.008;
pub const WT_DRIFT_ENGAGE_MPV_S: f64 = 0.045;
pub const WT_DRIFT_SETTLE_MPV_S: f64 = 0.025;
/// Au-dessus, on saute au lieu de rattraper à la vitesse (secondes).
pub const WT_DRIFT_HARD_S: f64 = 1.5;
/// Écart toléré en pause avant de se recaler (secondes).
pub const WT_DRIFT_PAUSED_S: f64 = 0.04;
/// Douceur non résorbée au bout de ce délai : on saute (ms).
pub const WT_SOFT_CORRECTION_TIMEOUT_MS: f64 = 15_000.0;
/// Avance d'un seek dur tant que la latence de seek n'est pas mesurée (s).
pub const WT_SEEK_LOOKAHEAD_S: f64 = 0.25;
pub const WT_SEEK_LATENCY_MIN_S: f64 = 0.05;
pub const WT_SEEK_LATENCY_MAX_S: f64 = 1.5;
/// Après une reprise planifiée, un départ décalé de plus que ça se corrige d'un seek (s).
pub const WT_LATE_START_SEEK_S: f64 = 0.25;
/// Période de la boucle de dérive (ms).
pub const WT_DRIFT_LOOP_MS: f64 = 200.0;

// ── Horloge ──
pub const WT_CLOCK_BURST_COUNT: u32 = 5;
pub const WT_CLOCK_BURST_SPACING_MS: f64 = 200.0;
pub const WT_CLOCK_SAMPLE_MS: f64 = 5_000.0;
pub const WT_CLOCK_WINDOW: usize = 24;
pub const WT_CLOCK_MAX_AGE_MS: f64 = 180_000.0;
pub const WT_CLOCK_JUMP_MS: f64 = 200.0;
/// Balise de position d'un lecteur en séance (ms).
pub const WT_TICK_INTERVAL_MS: f64 = 5_000.0;

// ── Intents, reprise planifiée, barrière ──
pub const WT_PENDING_INTENT_MIN_MS: f64 = 1_500.0;
pub const WT_PLAY_LATENCY_MAX_MS: f64 = 300.0;
pub const WT_PRESEEK_TOLERANCE_S: f64 = 0.04;
pub const WT_BARRIER_PRESEEK_MPV_S: f64 = 0.1;
pub const WT_BARRIER_CONFIRM_TIMEOUT_MS: f64 = 25_000.0;
pub const WT_SEEK_NOTIFY_DEBOUNCE_MS: f64 = 150.0;
pub const WT_OWN_SEEK_ECHO_MS: f64 = 3_000.0;
pub const WT_REQUEST_PLAY_WATCHDOG_MS: f64 = 2_000.0;
pub const WT_SCHEDULED_PLAY_SETTLE_MS: f64 = 2_000.0;

// ── « Tous prêts », placement ──
/// Au-delà, la position du lecteur n'est pas celle de la salle (secondes).
pub const WT_SKIP_ALIGN_TOLERANCE_S: f64 = 2.0;
/// Au-delà, un lecteur « prêt » n'est pas à sa position de départ (secondes).
pub const WT_READY_PLACEMENT_TOLERANCE_S: f64 = 12.0;

// ── Messages à l'écran ──
/// Deux messages de même clé de rafale à moins de ce délai : le second se tait.
pub const WT_TOAST_BURST_MS: f64 = 2_000.0;

// ── Chat ──
pub const WT_CHAT_MAX_LENGTH: usize = 500;
pub const WT_CHAT_HISTORY_SIZE: usize = 50;
pub const WT_REACTION_MAX_LENGTH: usize = 16;
pub const WT_GIF_URL_MAX_LENGTH: usize = 512;
pub const WT_TYPING_RESEND_MS: f64 = 2_000.0;
pub const WT_TYPING_IDLE_MS: f64 = 4_000.0;
pub const WT_TYPING_TTL_MS: f64 = 6_000.0;
/// Deux réactions identiques d'un même membre à moins de ce délai : une seule, comptée.
pub const WT_REACTION_GROUP_MS: f64 = 1_200.0;

// ── Groupe ──
pub const WT_GRACE_PERIOD_MS: f64 = 120_000.0;
pub const WT_MIN_SEEK_INTERVAL_MS: f64 = 200.0;
pub const WT_MAX_INVITES_PER_REQUEST: usize = 20;
