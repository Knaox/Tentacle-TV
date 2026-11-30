import { startRecoJobs } from "./reco/jobs";
import { startSearchJobs } from "./search/jobs";
import { startPairingCleanup } from "./pairingCleanup";
import { startFamilySweep } from "./family/familySweep";
import { startGuestPolicyWatch } from "./family/guestPolicySync";
import { startMemberParentalWatch } from "./family/memberParentalSync";
import { startJellyfinPoller } from "./jellyfinPoller";
import { startJellyfinWs } from "./jellyfinWs";
import { startNotificationPushWorker } from "./notificationPushWorker";
import { startTicketLifecycleWorker } from "./ticketLifecycle";
import { startLibraryAddedNotifier } from "./libraryAddedNotifier";
import { backfillSwipeFavorites } from "./swipe/swipeFavoritesBackfill";
import { startAnnouncedPurge } from "./announcedRegistry";
import { startNotificationPurge } from "./notificationPurge";
import { purgeObsoleteTailRows } from "./tailAnalysis/tailStore";
import { startWatchTime } from "./watchTime/collector";
import { startSegmentPluginsWatch } from "./segmentPlugins/segmentPluginsWatch";
import { startJellyfinCorsSync } from "./jellyfinCorsSync";
import { whenCachesReady } from "../dbMigration/cache/cacheCopyGate";
import { startMusicIndex } from "../music/musicService";
import { isCapabilityDeclared } from "../serverCapabilities/declaredCapabilities";
import { startDiscoveryResponder } from "../quickConnect/discoveryResponder";

/**
 * Les tâches de fond d'un serveur INSTALLÉ, lancées une seule fois par
 * processus, d'où qu'on les demande : au démarrage, à la reprise d'une base
 * revenue, ou à la fin de l'assistant — sans redémarrage. (Les modules
 * serveur des plugins, eux, ne se chargent qu'au démarrage : Fastify n'ajoute
 * plus de route une fois à l'écoute.)
 */
let started = false;

export function startBackgroundServices(): void {
  if (started) return;
  started = true;
  startPairingCleanup();
  startFamilySweep();
  // Le contrôle parental des invités suit leur créateur, même réglé dans Jellyfin.
  startGuestPolicyWatch();
  // Le contrôle parental des membres mineurs tient, et leur base se rend si Jellyfin s'était tu.
  startMemberParentalWatch();
  startJellyfinPoller();
  startJellyfinWs();
  startNotificationPushWorker();
  startTicketLifecycleWorker();
  startLibraryAddedNotifier();
  // Une fois par serveur : les likes d'Affiner d'avant le cœur deviennent des cœurs.
  void backfillSwipeFavorites();
  startAnnouncedPurge();
  startNotificationPurge();
  // Analyse de fin de média : ce qui a été rangé sans rien avoir trouvé (on
  // ne range plus que les trouvailles), et les versions périmées.
  void purgeObsoleteTailRows();
  startWatchTime();
  // Greffons de passages : Intro Skipper sans écoute (une fois), réglages en attente.
  startSegmentPluginsWatch();
  // Les CorsHosts de Jellyfin : nos origines inscrites, maintenant et à chaque retour de Jellyfin.
  startJellyfinCorsSync();
  // Après une migration, la reco attend le cache TMDB copié en fond (30 min au
  // plus) : sans lui, elle redemanderait à TMDB des milliers de fiches.
  void whenCachesReady().then(() => startRecoJobs());
  // Le moteur de recherche : son index se construit peu après le démarrage.
  startSearchJobs();
  // Octave : l'index local de la musique (passage complet, puis évènements des comptes) — seulement
  // sur un serveur qui déclare `music.library` (sa version l'atteint) : sinon, rien n'est relevé.
  if (isCapabilityDeclared("music.library")) startMusicIndex();
  // La connexion rapide : le serveur répond à la détection du réseau local (UDP 7360).
  if (isCapabilityDeclared("account.quickConnect")) startDiscoveryResponder();
}

export function backgroundServicesStarted(): boolean {
  return started;
}
