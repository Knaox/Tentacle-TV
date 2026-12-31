import React, { useState, useEffect, useMemo, useCallback } from "react";
import { Settings } from "react-native";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { NavigationContainer } from "@react-navigation/native";
import {
  JellyfinClient,
  JellyfinClientContext,
  TentacleConfigContext,
  hydrateQueryClient,
  attachQueryPersister,
  HOME_PERSIST_WHITELIST,
} from "@tentacle-tv/api-client";
import { initI18n, detectLanguage } from "@tentacle-tv/shared";
import type { BootIntroPlan } from "@tentacle-tv/tv-core/boot";
import { releaseHeldRevocations, resumeUnpair } from "@tentacle-tv/tv-core";
import { RNUuidGenerator, IS_TVOS, tvStorage } from "./storage/RNStorageAdapter";
import { installTvTypography } from "./lib/typography";
import { rehydrateStores } from "./lib/stores";
import { settleBootLanguage } from "./lib/bootLanguage";
import { useCardSizeSetting } from "./lib/cardSize";
import { useLiquidGlass } from "./lib/liquidGlass";
import { useThemeChoiceSetting } from "./lib/themeSetting";
import { CardSizeProvider } from "./redesign/cards/cardSizeMode";
import { LiquidGlassProvider } from "./redesign/glass/liquidGlassMode";
import { RemoteHintsProvider } from "./redesign/remote/remoteHints";
import { ThemeChoiceProvider, useSkin } from "./redesign/skin/SkinProvider";
import { REMOTE_BINDINGS } from "./platform/input";
import { PLATFORM_TRAITS } from "./platform/traits";
import { reloadNavigationState } from "./platform/renderTier";
import { initializeBackend, navFonts } from "./appBackend";
import { directMarkOf } from "./core/directSession";
import { bootEngine } from "./core/coreBoot";
import { TV_PERSIST_MAX, tvPersistStorage } from "./storage/queryPersistStorage";
import { AppNavigator, initialRouteOf } from "./navigation/AppNavigator";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { OfflineBanner } from "./components/OfflineBanner";
import { BootScreen } from "./components/BootScreen";
import { JELLYFIN_HEALTH_PATH, TENTACLE_HEALTH_PATH, useServerReachable } from "./hooks/useServerReachable";
import { MigrationCurtain, MigrationRedesign, useMigrationScreen } from "./redesignWiring/overlays/MigrationRedesign";
import { AccountAccessRedesign, useAccountAccessScreen } from "./redesignWiring/overlays/AccountAccessRedesign";
import { EngineDownRedesign } from "./redesignWiring/overlays/EngineDownRedesign";
import { navigationRef } from "./navigation/navigationRef";
import { VoiceSearchHost } from "./voice/VoiceSearchHost";
import { wakeRevocationDrain } from "./auth/revocationQueue";
import { leaveProfileAtBoot } from "./auth/profileSession";
import { ForegroundSessionValidator } from "./components/ForegroundSessionValidator";
import { TVSessionGuard } from "./components/TVSessionGuard";
import { TVFamilyLive } from "./components/TVFamilyLive";
import { DirectStreamingSync } from "./components/DirectStreamingSync";
import { TVSessionChannel } from "./components/TVSessionChannel";
import { TVPlaybackOutbox } from "./components/TVPlaybackOutbox";
import { TVProfilesBridge } from "./components/TVProfilesBridge";
import { TVColdStartLanding } from "./components/TVColdStartLanding";
import { TVSessionMessageHost } from "./components/TVSessionMessageHost";
import { ForegroundDataRefresher } from "./components/ForegroundDataRefresher";
import { QualityBadgeHost } from "./redesignWiring/cards/QualityBadgeHost";
import { TrailerPreviewHost } from "./redesignWiring/trailerPreview/TrailerPreviewHost";
import { ThemeProvider, useTheme } from "./theme";
import { BootHost } from "./redesignWiring/boot/BootHost";
import { bootIntroGate, useReportBlockedToBootIntro } from "@tentacle-tv/brand-intro-native";
import { BOOT_PLAN_AT_START, bootPlanOf, claimColdStart } from "./redesignWiring/boot/bootPlan";

// Instance unique, définie dans son module pour que le magasin d'épinglage du
// rail puisse s'y brancher sans dépendre de ce fichier.
const storage = tvStorage;
const uuid = new RNUuidGenerator();

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      refetchOnWindowFocus: false,
      staleTime: 5 * 60 * 1000,
      cacheTime: 30 * 60 * 1000, // TV est encore sur React Query v4 — `cacheTime` (renommé en `gcTime` à partir de v5)
    },
  },
});

// Cold start TV : le stockage du persister (plafond NSUserDefaults compris)
// vit dans `storage/queryPersistStorage.ts`.

// Le contenu des bibliothèques (potentiellement énorme) n'est pas persisté :
// `HOME_PERSIST_WHITELIST` ne liste que les hubs de la home. Il était le
// principal responsable du dépassement de la limite NSUserDefaults, d'où le
// filtre explicite qui vivait ici — désormais inutile, l'entrée morte a été
// retirée de la liste source. Le persister évince par fraîcheur sous
// `maxBytes`, donc un dépassement ne vide plus tout le cache.
const TV_HOME_WHITELIST = HOME_PERSIST_WHITELIST;

// Purge unique d'un blob déjà surdimensionné (laissé par l'ancien plafond 2 Mo)
// pour repartir d'un domaine NSUserDefaults sain. tvOS only : Settings n'existe
// pas sur Android (et le plafond y est appliqué à l'écriture).
if (IS_TVOS) {
  const existing = Settings.get("tentacle_query_cache_v1");
  if (typeof existing === "string" && existing.length > TV_PERSIST_MAX) {
    Settings.set({ tentacle_query_cache_v1: null });
  }
}

const cacheHydrated = hydrateQueryClient(queryClient, tvPersistStorage, {
  whitelist: TV_HOME_WHITELIST,
});
// Sans session, rien ne s'écrit : le cache d'un compte quitté ne revient pas
// sur le disque au tic suivant d'un déjumelage.
attachQueryPersister(queryClient, tvPersistStorage, {
  whitelist: TV_HOME_WHITELIST,
  maxBytes: TV_PERSIST_MAX,
  canSave: () => storage.getItem("tentacle_token") !== null,
});

/** Contenu principal — nécessite QueryClientProvider + ThemeProvider comme parents */
/** Le serveur à surveiller : celui d'une SESSION. Sans jeton, rien n'est « hors
 *  ligne » — le jumelage traite lui-même ses erreurs de serveur, et un voile
 *  bloquant l'empêcherait d'en choisir un autre (on y restait coincé derrière
 *  « Se déconnecter », sans jeton à effacer). */
const sessionServerUrl = (): string | null =>
  storage.getItem("tentacle_token") ? directMarkOf(storage)?.baseUrl ?? storage.getItem("tentacle_server_url") : null;

/** Les écrans où une vidéo JOUE : le voile hors ligne ne s'y pose pas. La
 *  lecture d'abord — un film en streaming direct continue sans Tentacle, et le
 *  voile le cachait, piégeait le focus, et son Menu quittait l'application.
 *  Le lecteur dit lui-même ce qui manque ; à la sortie, le voile paraît si la
 *  panne dure. */
const PLAYBACK_ROUTES = new Set(["Player", "Trailer"]);

/** Le serveur retenu, session ou jumelage en cours : la porte de la migration le relit. */
const currentServerUrl = (): string | null => storage.getItem("tentacle_server_url");

function AppContent() {
  // L'URL serveur peut changer en cours de session : déconnexion (supprimée du
  // storage) ou re-jumelage (nouvelle URL). On la relit à chaque changement de
  // navigation pour que la détection offline cible toujours le bon serveur ;
  // sans ça, l'overlay restait bloqué sur l'ancienne URL après un logout et
  // recouvrait l'écran de jumelage (« Se déconnecter » semblait sans effet).
  const [serverUrl, setServerUrl] = useState<string | null>(sessionServerUrl);
  // Sans serveur Tentacle, c'est le Jellyfin de la session qu'on surveille.
  const direct = directMarkOf(storage) !== null;
  const { isReachable, retry } = useServerReachable(serverUrl, direct ? JELLYFIN_HEALTH_PATH : TENTACLE_HEALTH_PATH);
  const { theme } = useTheme();
  const ground = useSkin().bg;
  const [playbackShown, setPlaybackShown] = useState(false);
  // La base du serveur en migration : un écran d'attente, jamais le voile hors ligne.
  const migration = useMigrationScreen({ serverUrl: currentServerUrl, playbackShown, onResume: retry });
  // Compte désactivé ou hors plage : sa page remplace l'application, la lecture coupée.
  const access = useAccountAccessScreen({ enabled: serverUrl !== null && !direct, playbackShown });
  // Android TV : la pile d'écrans quittée par un changement du mode Lite, si
  // l'app repart au même endroit ; sinon (et toujours sur l'Apple TV) rien.
  const [reloadState] = useState(() => reloadNavigationState(initialRouteOf(storage)));
  const syncNavState = useCallback(() => {
    // Seulement quand la nav est prête : une synchro transitoire
    // (isReady=false) ne dit rien de l'écran affiché.
    if (navigationRef.isReady()) {
      const state = navigationRef.getRootState();
      const route = state?.routes?.[state.index];
      setPlaybackShown(!!route && PLAYBACK_ROUTES.has(route.name));
      bootIntroGate.reportRoute(route?.name);
    }
    setServerUrl(sessionServerUrl());
  }, []);
  const offlineVeil = !isReachable && !playbackShown && migration.decision.offlineVeilAllowed && access.decision.offlineVeilAllowed;
  // L'ouverture du démarrage renonce devant ce qui doit se voir : hors ligne, migration, accès suspendu.
  useReportBlockedToBootIntro(offlineVeil || migration.decision.hideScreens || access.decision.hideScreens);
  // Thème de React Navigation : le fond des pages (le thème du profil), qu'on
  // voit entre deux écrans ; `#12121a` et `#1e1e2e` n'ont pas de jeton.
  const navTheme = useMemo(
    () => ({
      dark: true as const,
      colors: {
        primary: theme.tokens.color.brand.base,
        background: ground,
        card: "#12121a",
        text: theme.tokens.color.text.primary,
        border: "#1e1e2e",
        notification: theme.tokens.color.brand.base,
      },
      fonts: navFonts,
    }),
    [theme, ground],
  );
  return (
    <>
      <ForegroundSessionValidator />
      <TVSessionGuard />
      <TVFamilyLive />
      <ForegroundDataRefresher />
      <DirectStreamingSync storage={storage} />
      <TVSessionChannel storage={storage} />
      <TVPlaybackOutbox storage={storage} />
      <TVProfilesBridge />
      <TVColdStartLanding storage={storage} />
      {/* Chercher à la voix depuis n'importe quel écran (le micro de la télécommande). */}
      <VoiceSearchHost />
      {/* La qualité des titres, lue au focus des cartes de la refonte : une source pour toute l'app. */}
      <QualityBadgeHost>
      {/* L'aperçu de bande-annonce au focus des cartes de rangée : une session à la fois pour toute l'app. */}
      <TrailerPreviewHost>
        {/* Le rail vit dans chaque écran refondu (`NavRail`, prop `nav`). */}
        <NavigationContainer
          ref={navigationRef}
          initialState={reloadState}
          theme={navTheme}
          onReady={syncNavState}
          onStateChange={syncNavState}
        >
          <MigrationCurtain hidden={migration.decision.hideScreens || access.decision.hideScreens}>
            <AppNavigator />
          </MigrationCurtain>
          <OfflineBanner visible={offlineVeil} onRetry={retry} />
          <MigrationRedesign state={migration} />
          <AccountAccessRedesign state={access} />
          <EngineDownRedesign />
          <TVSessionMessageHost />
        </NavigationContainer>
      </TrailerPreviewHost>
      </QualityBadgeHost>
    </>
  );
}

export function App() {
  // Le verre de la refonte suit le réglage de l'appareil (onglet Apparence) :
  // un seul fournisseur, au-dessus de tout, frontière d'erreur comprise.
  const liquidGlass = useLiquidGlass();
  // De même la taille des cartes (onglet Apparence) : toutes changent aussitôt.
  const cardSize = useCardSizeSetting();
  // Le thème du profil, et ce que les films en font : tout l'écran change aussitôt.
  const themeChoice = useThemeChoiceSetting();
  const [ready, setReady] = useState(false);
  const [client, setClient] = useState<JellyfinClient | null>(null);
  // L'ouverture du démarrage, ou la mascotte d'attente (`bootPlan`) — décidée dès le stockage relu.
  const [bootPlan, setBootPlan] = useState<BootIntroPlan | "pending">(BOOT_PLAN_AT_START);
  // Décidée dès le montage, quel que soit le premier écran — au premier montage du processus seulement.
  useEffect(() => {
    if (BOOT_PLAN_AT_START === "pending") void bootPlanOf(claimColdStart()).then(setBootPlan);
  }, []);

  useEffect(() => {
    (async () => {
      await storage.hydrate();
      // Un déjumelage interrompu (app tuée en pleine purge) se termine AVANT
      // que quoi que ce soit lise la session : jamais un état à moitié jumelé.
      resumeUnpair(storage);
      // Apple TV (Famille) : la session d'un profil qui ne se reprend pas au
      // lancement est quittée avant que rien ne la lise — « Qui regarde ? ».
      leaveProfileAtBoot(storage);
      // Une session gardée par « Changer de profil » ne survit pas à l'app : sa révocation part.
      releaseHeldRevocations(storage, Date.now());
      // Sans session, le cache persisté n'est à personne : ni en mémoire, ni
      // sur le disque.
      await cacheHydrated;
      if (!storage.getItem("tentacle_token")) {
        queryClient.clear();
        storage.removeItem("tentacle_query_cache_v1");
      }
      wakeRevocationDrain();
      // Les magasins de réglages naissent avant cette hydratation : les relire
      // maintenant que le cache est rempli (voir `lib/stores.ts`).
      rehydrateStores();
      const tentacleUrl = storage.getItem("tentacle_server_url");
      const savedLang = storage.getItem("tentacle_language") ?? detectLanguage();
      initI18n({ lng: savedLang });
      installTvTypography();
      bootEngine(queryClient); // Après le stockage et les remises en ordre du lancement ; rien ne l'attend.
      const jfClient = initializeBackend(tentacleUrl, { storage, uuid, queryClient });

      // La langue du compte fait autorité, sans jamais retenir l'app (`lib/bootLanguage`).
      const token = storage.getItem("tentacle_token");
      // Une session directe n'a pas de serveur Tentacle à qui la demander.
      if (token && tentacleUrl) await settleBootLanguage(token, savedLang);

      setClient(jfClient);
      setReady(true);
    })();
  }, []);

  const app = ready && client ? (
    <LiquidGlassProvider enabled={PLATFORM_TRAITS.liquidGlass && liquidGlass}>
      <CardSizeProvider size={cardSize}>
        <RemoteHintsProvider hints={REMOTE_BINDINGS.hints}>
          <ErrorBoundary>
            <QueryClientProvider client={queryClient}>
              <ThemeProvider>
                <TentacleConfigContext.Provider value={{ storage, uuid }}>
                  <JellyfinClientContext.Provider value={client}>
                    <AppContent />
                  </JellyfinClientContext.Provider>
                </TentacleConfigContext.Provider>
              </ThemeProvider>
            </QueryClientProvider>
          </ErrorBoundary>
        </RemoteHintsProvider>
      </CardSizeProvider>
    </LiquidGlassProvider>
  ) : null;
  // L'app se monte SOUS l'ouverture (le film : dans l'écran du poulpe) ; sans elle, la mascotte jusqu'à ce qu'elle soit prête.
  const shown = bootPlan === "intro" ? <BootHost>{app}</BootHost> : app ?? <BootScreen waiting={bootPlan === "pending"} />;
  // Le thème au-dessus de l'ouverture : elle s'efface sur une page de la même couleur qu'elle.
  return <ThemeChoiceProvider choice={themeChoice}>{shown}</ThemeChoiceProvider>;
}
