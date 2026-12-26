/**
 * Ce que la plateforme règle pour les transferts du moteur : combien ensemble, s'ils peuvent partir sur ce
 * réseau, comment une coupure se relance. Relu et redit au moteur à chaque changement (`pushEngineLimits`).
 */
import type { OfflineEngineLimits } from "@tentacle-tv/core/generated/OfflineEngineLimits";
import { transferImmediateRetries, transferMusicParallelLimit, transferParallelLimit } from "./backgroundParallel";
import { canStartTransfers } from "./transferGate";

/** Marge d'espace libre sur un téléphone : 750 Mio (2 Gio sur un ordinateur). */
export const OFFLINE_SPACE_MARGIN_BYTES = 750 * 1024 * 1024;

export const engineLimits = (): OfflineEngineLimits => ({
  parallel: transferParallelLimit(),
  musicParallel: transferMusicParallelLimit(),
  canTransfer: canStartTransfers(),
  immediateNetworkRetries: transferImmediateRetries(),
  // Le fichier Allégé est un MP4 fragmenté : son index est refait par le module natif.
  finalizesLight: true,
  marginBytes: OFFLINE_SPACE_MARGIN_BYTES,
});
