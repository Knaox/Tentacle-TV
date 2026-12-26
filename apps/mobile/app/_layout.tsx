import "react-native-reanimated";
// Avant toute requête : la page reco se demande avec sa tête des tendances.
import "@/reco/recoTrendingHead";
import { useEffect, useState, useCallback, useMemo, type ComponentProps } from "react";
import { View, StyleSheet } from "react-native";
import { GestureHandlerRootView } from "react-native-gesture-handler";
import { SplashScreen } from "expo-router";
import { ShellStatusBar } from "@/kit/shell/ShellStatusBar";
import { SafeAreaProvider } from "react-native-safe-area-context";
import { initI18n, detectLanguage, i18n } from "@tentacle-tv/shared";
import { setPreferencesBackendUrl, fetchInterfaceLanguage } from "@tentacle-tv/api-client";
import { ErrorBoundary } from "@/providers/ErrorBoundary";
import { withScreenBoundary } from "@/components/problems/ScreenErrorBoundary";
import { AppProviders } from "@/providers/AppProviders";
import { bootCore } from "@/core/coreBoot";
import { WatchTogetherProvider } from "@/watchTogether/WatchTogetherProvider";
import { ServerUrlContext, useServerUrl } from "@/providers/ServerUrlContext";
import { BrandSpinner } from "@/components/ui";
import { RNStorageAdapter, RNUuidGenerator } from "@/storage/RNStorageAdapter";
import { AuthRedirect } from "@/auth/AuthRedirect";
import { OfflineShell } from "@/offline/OfflineShell";
import { SessionMessageHost } from "@/session/SessionMessageHost";
import { DatabaseMigrationHost } from "@/databaseMigration/DatabaseMigrationHost";
import { NoticeHost } from "@/notices/NoticeHost";
import { MutationFailureBinding } from "@/notices/MutationFailureBinding";
import { ProblemJournalBinding } from "@/problems/ProblemJournalBinding";
import { FamilyInvitationHost } from "@/family/FamilyInvitationHost";
import { FamilyLaunchHosts } from "@/family/profiles/FamilyLaunchHosts";
import { RightsLiveHost } from "@/rights/RightsLiveHost";
import { AccountAccessHost } from "@/accountAccess/AccountAccessHost";
import { AvatarInviteHost } from "@/avatars/invite/AvatarInviteHost";
import { FamilyPinStartupHost } from "@/family/pinSuggest/FamilyPinStartupHost";
import { CardSheetScope } from "@/components/cards/sheet/CardSheetScope";
import { IS_TABLET_DEVICE, useTheme } from "@/theme";
import { useAppFonts } from "@/theme/fonts";
import { useBootIntroLanded } from "@tentacle-tv/brand-intro-native";
import { BootIntroShell } from "@/bootIntro/BootIntroShell";
import { BootIntroRouteReporter } from "@/bootIntro/BootIntroRouteReporter";
import { bootDecision } from "@/bootIntro/bootPlan";
import { configureBootIntroSettings } from "@/bootIntro/bootIntroSettings";
import { configureOctaveSettings } from "@/octave/settings/deviceSetting";
import { markBoot } from "@/bootIntro/bootTimeline";
import { octaveLaunchDecision } from "@/octave/launch/octaveLaunch";
import { configureOctaveMode } from "@/octave/mode/octaveModeStore";
import { useTentacleHeld } from "@/octave/launch/tentacleHold";
import { OctaveLaunchRedirect } from "@/octave/launch/OctaveLaunchRedirect";
import { startupOverlayAllowed } from "@/octave/launch/tentacleOverlays";
import { MotionStack } from "@/kit/navigation/MotionStack";
import { ROUTE_MOTION, routeOptions } from "@/kit/navigation/routeMotion";
import type { MotionStackOptions } from "@/kit/navigation/motionTypes";
import { BesideColumn } from "@/kit/shell/BesideColumn";
import { ShellLayout } from "@/kit/shell/ShellLayout";
import { ShellMotionProvider } from "@/kit/shell/ShellMotion";

// Prevent splash screen from auto-hiding
SplashScreen.preventAutoHideAsync();

// Module-level singletons
const storage = new RNStorageAdapter();
const uuid = new RNUuidGenerator();

// Init i18n immediately so useTranslation works on first render.
// Language will be corrected after storage hydration if needed.
// Au premier lancement rien n'est stocké : la langue de l'appareil, pas un
// français en dur — la mention légale s'affichait en français sur un
// téléphone anglais.
initI18n({ lng: detectLanguage() });

/** Tous les écrans, chacun avec son mouvement : une seule table (`kit/navigation/routeMotion.ts`). */
const ROUTES = Object.entries(ROUTE_MOTION).map(([name, motion]) => [name, routeOptions(motion, IS_TABLET_DEVICE)] as const);

/** La barre, la colonne, les feuilles et les avis vivent autour de la pile, au-dessus de tous les écrans. */
const inShell = (shell: ComponentProps<typeof ShellLayout>) => <ShellLayout {...shell} />;

/** Chaque écran dans sa limite d'erreur, et à côté de la colonne d'une tablette s'il ne la connaît pas. */
const onShell = (screen: Parameters<typeof withScreenBoundary>[0] & { options: MotionStackOptions }) => (
  <BesideColumn options={screen.options} root={screen.route.name === "(tabs)"}>{withScreenBoundary(screen)}</BesideColumn>
);

export default function RootLayout() {
  const [ready, setReady] = useState(false);
  const [serverUrl, setServerUrl] = useState<string | null>(null);
  const [fontsLoaded, fontError] = useAppFonts();

  // Hydrate storage, read persisted values, init i18n
  // Timeout 5s to prevent infinite splash on real iPhone if AsyncStorage hangs
  useEffect(() => {
    let mounted = true;

    async function init() {
      try {
        await Promise.race([
          storage.hydrate(),
          new Promise((_, reject) =>
            setTimeout(() => reject(new Error("hydration_timeout")), 5000)
          ),
        ]);
        bootCore(storage); // Le moteur Rust : une fois le stockage relu, sans que rien ne l'attende (`src/core/coreBoot.ts`).
      } catch (e) {
        console.warn("[RootLayout] Hydration failed:", e);
      }
      markBoot("hydrated");
      // L'ouverture du démarrage est décidée (quelques millisecondes, partie au
      // chargement) : la navigation ne se monte jamais avant qu'on sache si
      // l'app vit dans l'écran du poulpe.
      await bootDecision();
      configureBootIntroSettings(storage);
      configureOctaveSettings(storage);
      // Le lancement en Octave est décidé avec l'ouverture (même lecture du disque, déjà finie).
      await octaveLaunchDecision();
      configureOctaveMode(storage);

      if (!mounted) return;

      const url = storage.getItem("tentacle_server_url");
      const lang = storage.getItem("tentacle_language");
      if (lang && lang !== i18n.language) i18n.changeLanguage(lang);

      // Langue d'interface stockée en BASE (synchronisée entre appareils) :
      // rattrape un changement fait depuis le web/TV. Fire-and-forget — le
      // repli local ci-dessus couvre le hors-ligne, on ne bloque pas le splash.
      const token = storage.getItem("tentacle_token");
      if (url && token) {
        setPreferencesBackendUrl(url);
        void fetchInterfaceLanguage(token).then((dbLang) => {
          if (dbLang && dbLang !== i18n.language) {
            i18n.changeLanguage(dbLang);
            storage.setItem("tentacle_language", dbLang);
          }
        });
      }

      setServerUrl(url);
      setReady(true);
      markBoot("ready");
    }

    init();
    return () => { mounted = false; };
  }, []);

  // Hide splash only when storage hydrated AND fonts loaded (or font error —
  // fallback system font is acceptable). Prevents flash of unstyled text.
  useEffect(() => {
    if (fontsLoaded || fontError) markBoot("fonts");
    if (ready && (fontsLoaded || fontError)) {
      SplashScreen.hideAsync().catch(() => {});
    }
  }, [ready, fontsLoaded, fontError]);

  // Callback exposed to server-setup + changeServer flows
  const handleSetServerUrl = useCallback((url: string | null) => {
    if (url) {
      storage.setItem("tentacle_server_url", url);
    } else {
      storage.removeItem("tentacle_server_url");
    }
    setServerUrl(url);
  }, []);
  // Valeur stable : un objet neuf à chaque rendu faisait re-rendre tous ses
  // consommateurs (cartes de recommandation, épisodes, accueil…).
  const serverUrlValue = useMemo(() => ({ serverUrl, setServerUrl: handleSetServerUrl }), [serverUrl, handleSetServerUrl]);

  return (
    <GestureHandlerRootView style={styles.root}>
    <ErrorBoundary>
      <SafeAreaProvider>
        <ServerUrlContext.Provider value={serverUrlValue}>
          <AuthRedirect storage={storage} ready={ready} />
          {/* Lancement en Octave : la page gardée, une fois (jamais un <Redirect> qui se relance). */}
          <OctaveLaunchRedirect storage={storage} ready={ready} />
          <AppProviders storage={storage} uuid={uuid} serverUrl={serverUrl} storageReady={ready}>
            {/* Watch Together : TOUJOURS monté (porte fermée, la séance est inerte). */}
            <WatchTogetherProvider>
              <ThemedShell showLoading={!ready || (!fontsLoaded && !fontError)} />
            </WatchTogetherProvider>
          </AppProviders>
        </ServerUrlContext.Provider>
      </SafeAreaProvider>
    </ErrorBoundary>
    </GestureHandlerRootView>
  );
}

/**
 * Shell thémé — rendu SOUS AppProviders pour consommer le thème d'apparence :
 * barre d'état (`ShellStatusBar`), fond de scène et overlay de chargement thémés.
 */
function ThemedShell({ showLoading }: { showLoading: boolean }) {
  const theme = useTheme();
  const { serverUrl } = useServerUrl();
  const surface = theme.colors.surface.s0;
  // Ce qui s'ouvre en MODALE au lancement sort de l'écran du poulpe : il attend l'arrivée de l'ouverture.
  const introLanded = useBootIntroLanded();
  // En mode Octave (et au lancement en Octave) : les recouvrements de démarrage de Tentacle attendent
  // le retour dans Tentacle — leurs hôtes ne sont pas montés (`octave/launch/tentacleOverlays.ts`).
  const tentacleHeld = useTentacleHeld();
  const allowed = (key: Parameters<typeof startupOverlayAllowed>[0]) => startupOverlayAllowed(key, tentacleHeld);
  const screenOptions = useMemo(() => ({
    contentStyle: { backgroundColor: surface },
    // Défaut de l'app : portrait sur téléphone, libre sur tablette (iPad ET tablette Android). Le lecteur,
    // la bande-annonce et « Qui regarde ? » tournent aussi sur téléphone (`ROUTE_MOTION`).
    orientation: IS_TABLET_DEVICE ? "all" as const : "portrait_up" as const,
  }), [surface]);
  return (
    <>
      {/* L'ouverture du démarrage : l'app entière est montée DANS l'écran du poulpe. */}
      <BootIntroShell screenColor={surface}>
        <BootIntroRouteReporter appReady={!showLoading} />
        {/* La feuille d'appui long des cartes, pour tous les écrans empilés (la
            recherche, modale, a la sienne). */}
        <CardSheetScope>
          <ShellMotionProvider>
            <ShellStatusBar />
            <MotionStack screenOptions={screenOptions} screenLayout={onShell} layout={inShell}>
              {ROUTES.map(([name, options]) => <MotionStack.Screen key={name} name={name} options={options} />)}
            </MotionStack>
          </ShellMotionProvider>
        </CardSheetScope>
        <OfflineShell />
        {/* Les avertissements (serveur, TMDB, clé d'administration) : un à la fois, jamais sur le lecteur. */}
        <NoticeHost />
        <MutationFailureBinding />
        {/* Le journal local des erreurs (écran, version du serveur, erreurs non attrapées). */}
        <ProblemJournalBinding />
        {/* L'affiche d'invitation de la Famille : au lancement et en direct, jamais sur le
            lecteur. Montée une fois le stockage relu ET le serveur connu : plus tôt, sa
            lecture de `/api/config` partait sans hôte et ne réessayait jamais. */}
        {serverUrl && !showLoading && introLanded && allowed("family") ? <FamilyInvitationHost /> : null}
        {/* « Qui regarde ? » et son code, puis le premier lancement du profil (code PIN, accueil, photo) :
            montés PENDANT l'ouverture — nés pendant elle, ils se rendent dans l'écran du poulpe
            (`BootAwareModal`), et c'est dans eux que la caméra plonge, jamais dans l'accueil qu'ils cachent. */}
        {serverUrl && !showLoading ? <FamilyLaunchHosts firstRun={allowed("firstRun")} /> : null}
        {/* Un droit changé au bureau s'applique ici sans redémarrage (`rights:changed`). */}
        {serverUrl && !showLoading ? <RightsLiveHost /> : null}
        {/* L'invitation unique aux avatars : après tous les recouvrements du démarrage
            (l'affiche de la Famille d'abord), jamais sur le lecteur. */}
        {serverUrl && !showLoading && introLanded && allowed("avatars") ? <AvatarInviteHost /> : null}
        {/* « Action recommandée : posez votre code PIN » : après l'invitation aux avatars. */}
        {serverUrl && !showLoading && introLanded && allowed("familyPin") ? <FamilyPinStartupHost /> : null}
        {/* Les messages de l'administrateur, au-dessus de tout — lecteur compris. */}
        <SessionMessageHost />
        {/* Compte désactivé ou hors de ses heures : la page remplace l'app, lecteur fermé. */}
        {serverUrl && !showLoading ? <AccountAccessHost /> : null}
        {/* La migration de la base du serveur : au-dessus de tout, jamais un « hors ligne ». */}
        {!showLoading ? <DatabaseMigrationHost serverUrl={serverUrl} /> : null}
        {showLoading && (
          <View style={[styles.loading, { backgroundColor: theme.colors.surface.s0 }]}>
            <BrandSpinner size="large" />
          </View>
        )}
      </BootIntroShell>
    </>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
  loading: {
    ...StyleSheet.absoluteFillObject,
    justifyContent: "center",
    alignItems: "center",
    zIndex: 100,
  },
});
