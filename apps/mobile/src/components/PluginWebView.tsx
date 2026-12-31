import { useMemo, useCallback, useState, useEffect, useRef } from "react";
import { View, Text } from "react-native";
import { useFocusEffect, useRouter } from "expo-router";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { useAppStorage } from "@/providers/AppStorageContext";
import { useTranslation } from "react-i18next";
import { useExtensionList } from "@/extensionViews/pages/useExtensionList";
import { usePluginBundle, useSharedDeps } from "@/plugins/usePluginBundle";
import { buildPluginHtml } from "@/plugins/pluginHtmlTemplate";
import { createBridgeHandler } from "@/plugins/pluginBridge";
import { usePluginOverlay } from "@/plugins/usePluginOverlay";
import { useWebViewRevival } from "@/plugins/useWebViewRevival";
import { PluginLoadingOverlay } from "./PluginLoadingOverlay";
import { ExtensionProblem } from "./problems/ExtensionProblem";
import { typography, useTheme, useResponsive } from "@/theme";
import { useHeaderHeight } from "@/components/PersistentHeader";
import { useGlassTabBarHeight } from "@/components/navigation/GlassTabBar";
import { useScrollChromeSetter } from "@/components/navigation/scrollChrome";

function getWebView(): typeof import("react-native-webview").WebView | null {
  try {
    return require("react-native-webview").WebView;
  } catch {
    return null;
  }
}

interface PluginWebViewProps {
  /** Identifiant du plugin : la WebView n'existe que s'il est actif. */
  pluginId: string;
  /** Route du plugin à ouvrir (`/discover`…), telle que publiée par son manifeste. */
  path: string;
  /** Libellé déjà localisé, affiché par l'overlay de chargement. */
  label: string;
  /**
   * Vrai (défaut) : le cadre se décale du header flottant. Faux quand le
   * parent a déjà réservé cette place (bandeau de sections au-dessus).
   */
  padTop?: boolean;
  /**
   * Vrai (défaut) : le défilement de la page replie et redéploie le chrome
   * natif, comme un onglet. Faux pour un volet inactif, qui reste monté mais
   * ne doit pas parler au nom de la section affichée.
   */
  controlsChrome?: boolean;
  /** Hauteur que le parent pose SOUS le bord bas de l'écran (bandeau replié), en plus de la barre. */
  chromeBottomExtra?: number;
}

export function PluginWebView({
  pluginId, path, label, padTop = true, controlsChrome = true, chromeBottomExtra = 0,
}: PluginWebViewProps) {
  const router = useRouter();
  const theme = useTheme();
  const { colors } = theme;
  const headerH = useHeaderHeight();
  /* Le cadre du plugin descend jusqu'au bord de l'écran ; la barre d'onglets
   * flotte dessus. On lui dit de combien, pour qu'il en écarte ce qu'il ancre
   * en bas. En rail (tablette paysage) la nav occupe sa propre colonne : elle
   * ne recouvre rien. */
  const tabBarH = useGlassTabBarHeight();
  const insets = useSafeAreaInsets();
  const { isTablet, isLandscape } = useResponsive();
  const webRef = useRef<{ injectJavaScript: (js: string) => void } | null>(null);
  // Un panneau de la page est ouvert : la barre s'efface (voile du chrome), il
  // ne reste à écarter que l'indicateur d'accueil.
  const overlay = usePluginOverlay(webRef, controlsChrome);
  // Le processus de rendu repris (iOS, Android) : la page renaît à son retour
  // à l'écran au lieu de rester noire (cf. webViewRevival).
  const { generation, lost, crashed, onReady: markReady, onLost, retry: reviveNow } = useWebViewRevival(controlsChrome);
  const bottomBar = overlay.veiled
    ? Math.max(insets.bottom, 10)
    : (isTablet && isLandscape ? 0 : tabBarH);
  const chromeBottom = Math.round(bottomBar + chromeBottomExtra);
  const chromeRef = useRef(chromeBottom);
  const storage = useAppStorage();
  const { i18n } = useTranslation("common");
  const { t: te } = useTranslation("errors");
  const { list, established } = useExtensionList();

  // Le chrome suit le défilement de la page (message SCROLL_CHROME) — seul le
  // volet actif y a droit ; hors des onglets, le setter est nul : no-op.
  const setChrome = useScrollChromeSetter();
  const controlsRef = useRef(controlsChrome);
  controlsRef.current = controlsChrome;
  const onScrollChrome = useCallback(
    (collapsed: boolean) => { if (controlsRef.current) setChrome?.(collapsed); },
    [setChrome],
  );
  // Le natif vient de redéployer le chrome (focus, volet activé) : la page se
  // réaligne, sinon elle croirait le chrome encore replié.
  const resetPageChrome = useCallback(() => {
    webRef.current?.injectJavaScript("window.__tentacleScrollChrome && window.__tentacleScrollChrome.reset(); true;");
  }, []);
  useFocusEffect(resetPageChrome);
  useEffect(() => { if (controlsChrome) resetPageChrome(); }, [controlsChrome, resetPageChrome]);

  // Le plugin est adressé par son identifiant : un emplacement par index
  // n'est pas une identité (l'ordre des pages change avec le manifeste).
  const plugin = list.pages.some((page) => page.pluginId === pluginId);
  const { data: bundleCode, error: bundleError, refetch: refetchBundle } = usePluginBundle(plugin ? pluginId : undefined);
  const { data: sharedDepsCode, error: depsError, refetch: refetchDeps } = useSharedDeps();

  const serverUrl = storage.getItem("tentacle_server_url") ?? "";
  const token = storage.getItem("tentacle_token") ?? "";
  const userRaw = storage.getItem("tentacle_user") ?? "";
  const lang = i18n.language ?? "fr";
  // `openTrailerFor` ouvre l'écran des bandes-annonces de l'app : le serveur sert le catalogue.
  const trailerCatalog = useCoreFeature("discovery.trailerCatalog");

  const [webViewReady, setWebViewReady] = useState(false);
  const [showOverlay, setShowOverlay] = useState(true);
  const [webViewError, setWebViewError] = useState<string | null>(null);

  // Remise à zéro quand la page adressée change (retry implicite) ou renaît.
  const navKey = `${pluginId}:${path}`;
  const { resetOverlay } = overlay;
  useEffect(() => {
    setWebViewReady(false);
    setShowOverlay(true);
    setWebViewError(null);
    resetOverlay();
  }, [navKey, generation, resetOverlay]);

  // `theme` en dépendance : au switch clair/sombre la source HTML change et la
  // WebView recharge sa page re-thémée (événement rare, rechargement assumé).
  const htmlContent = useMemo(() => {
    if (!plugin || !bundleCode || !sharedDepsCode) return null;
    return buildPluginHtml({
      backendUrl: serverUrl,
      token,
      userJson: userRaw,
      lang,
      bundleCode,
      sharedDepsCode,
      pluginPath: path,
      trailerCatalog,
      appTheme: theme,
      chromeBottom: chromeRef.current,
    });
  }, [plugin, path, bundleCode, sharedDepsCode, serverUrl, token, userRaw, lang, theme, trailerCatalog]);

  /* La hauteur suit l'appareil : l'inset bas d'un iPhone n'est pas le même en
   * portrait et en paysage. On la RÉINJECTE plutôt que de la mettre dans les
   * dépendances du HTML — une rotation remonterait sinon la WebView entière,
   * et le plugin repartirait du haut de sa page. */
  useEffect(() => {
    chromeRef.current = chromeBottom;
    webRef.current?.injectJavaScript(
      `document.documentElement.style.setProperty('--tentacle-chrome-bottom','${chromeBottom}px');true;`,
    );
  }, [chromeBottom]);

  // Timeout 15s : si la WebView ne répond jamais, on retire l'overlay
  useEffect(() => {
    if (webViewReady || !htmlContent) return;
    const timer = setTimeout(() => {
      console.warn("[PluginWebView] Timeout 15s — dismissing overlay");
      setWebViewReady(true);
    }, 15_000);
    return () => clearTimeout(timer);
  }, [webViewReady, htmlContent, navKey, generation]);

  const onReady = useCallback(() => {
    setWebViewReady(true);
    markReady();
  }, [markReady]);

  // Un plugin qui plante garde sa place (onglet, section) : le cadre montre
  // l'erreur et « Réessayer » — le retirer de la navigation démonterait ce
  // cadre et laisserait l'utilisateur sans recours jusqu'au redémarrage.
  const onBridgeError = useCallback((msg: string) => {
    setWebViewReady(true);
    setWebViewError(msg);
  }, []);

  const { onOverlay } = overlay;
  const handleMessage = useMemo(
    () => createBridgeHandler(router, onReady, onBridgeError, onScrollChrome, onOverlay),
    [router, onReady, onBridgeError, onScrollChrome, onOverlay],
  );

  /* iOS (mémoire d'une WebView cachée, app en arrière-plan) et Android tuent
   * le processus de rendu : la page devenait noire pour toujours. Ses
   * panneaux sont morts avec elle — le voile du chrome tombe tout de suite
   * (sinon plus de barre d'onglets, et un voile qui parle à une page morte). */
  const onProcessGone = useCallback(() => {
    resetOverlay();
    onLost();
  }, [resetOverlay, onLost]);

  const handleRetry = useCallback(() => {
    setWebViewError(null);
    setWebViewReady(false);
    setShowOverlay(true);
    resetOverlay();
    reviveNow();
  }, [resetOverlay, reviveNow]);

  // Plantage, extension désactivée, code introuvable : le modèle commun le dit.
  if (webViewError || crashed) {
    return <ExtensionProblem kind="crashed" detail={webViewError ?? "render process gone"} onRetry={handleRetry} />;
  }
  // Plugin absent de la liste active (désactivé, désinstallé)
  if (!plugin && established) return <ExtensionProblem kind="missing" />;
  if (bundleError || depsError) {
    return <ExtensionProblem kind="load" error={bundleError ?? depsError} onRetry={() => { void refetchBundle(); void refetchDeps(); }} />;
  }

  const WebViewComponent = getWebView();
  if (!WebViewComponent) {
    return (
      <View style={{ flex: 1, backgroundColor: colors.surface.s0, justifyContent: "center", alignItems: "center", padding: 32 }}>
        <Text style={{ ...typography.body, color: colors.text.secondary, textAlign: "center" }}>
          {te("webViewNotAvailable")}
        </Text>
      </View>
    );
  }

  return (
    <View style={{ flex: 1, backgroundColor: colors.surface.s0, paddingTop: padTop ? headerH : 0 }}>
      {htmlContent && !lost ? (
        <WebViewComponent
          key={`${navKey}:${generation}`}
          ref={webRef as never}
          source={{ html: htmlContent, baseUrl: serverUrl }}
          onMessage={handleMessage}
          onContentProcessDidTerminate={onProcessGone}
          onRenderProcessGone={onProcessGone}
          style={{ flex: 1, backgroundColor: colors.surface.s0 }}
          javaScriptEnabled
          domStorageEnabled
          allowsInlineMediaPlayback
          // La barre « ‹ › OK » d'iOS au-dessus du clavier : sans objet dans
          // une page d'application, elle recouvrait la barre d'onglets.
          hideKeyboardAccessoryView
          originWhitelist={["*"]}
        />
      ) : null}
      {showOverlay && (
        <PluginLoadingOverlay
          visible={!webViewReady}
          label={label}
          onHidden={() => setShowOverlay(false)}
        />
      )}
    </View>
  );
}
