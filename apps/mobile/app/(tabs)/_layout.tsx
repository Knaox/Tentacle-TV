import { useMemo, type ReactElement } from "react";
import { Tabs } from "expo-router";
import { Easing, View } from "react-native";
import type { BottomTabNavigationOptions } from "@react-navigation/bottom-tabs";
import { useIsFocused } from "@react-navigation/native";
import { CoreScreenActive } from "@tentacle-tv/api-client";
import { usePrefetchPluginBundles } from "@/plugins/usePluginBundle";
import { withScreenBoundary } from "@/components/problems/ScreenErrorBoundary";
import { BesideColumn } from "@/kit/shell/BesideColumn";
import { ShellHeader } from "@/kit/shell/ShellHeader";
import { HARDLY } from "@/kit/motion/springConfig";
import { TIME, useCalm } from "@/kit/motion";
import { useKitSize } from "@/kit/theme";
import { useTheme } from "@/theme";
import { ForYouHeader } from "@/components/reco/page/ForYouHeader";
import { ExtensionHeader } from "@/extensionViews/pages/ExtensionHeader";
import { useHasHead } from "@/extensionViews/pages/headStore";
import { useOctaveLaunchRedirectPending } from "@/octave/launch/octaveLaunch";

/**
 * Les onglets : accueil, pour vous, bibliothèque, extensions, moi. Ils ne dessinent ni barre ni colonne :
 * c'est la coquille (`kit/shell`), qui vit autour de toute la pile et décide lesquels se montrent. Ici, les
 * écrans, et l'en-tête du téléphone, qui recule avec eux quand une fiche s'ouvre.
 *
 * Lancement en Octave (l'app quittée en mode musique) : rien ne se peint tant que la redirection du
 * lancement (partie de la racine, une fois : `OctaveLaunchRedirect`) n'est pas tranchée — ni accueil des
 * films, ni ses requêtes, avant la musique. Jamais un `<Redirect>` ici : expo-router le relancerait à
 * chaque rendu.
 */
export default function TabsLayout() {
  const theme = useTheme();
  if (useOctaveLaunchRedirectPending()) return <View style={{ flex: 1, backgroundColor: theme.colors.surface.s0 }} />;
  return <TentacleTabs />;
}

const noBar = () => null;

/**
 * Les onglets refaits passent sous la colonne d'iPad et posent leurs marges eux-mêmes. Les autres se posent à côté d'elle,
 * comme avant : un onglet refait s'ajoute ici.
 */
const BLEED_TABS: ReadonlySet<string> = new Set(["index", "for-you", "libraries", "profile", "extensions"]);
const BESIDE = {} as const;

/** Un onglet quitté reste monté : il ne redemande rien au moteur tant qu'on ne le regarde pas. */
function Watched({ children }: { children: ReactElement }) {
  return <CoreScreenActive active={useIsFocused()}>{children}</CoreScreenActive>;
}
function tabLayout(screen: Parameters<typeof withScreenBoundary>[0] & { route: { name: string } }) {
  const bounded = withScreenBoundary(screen);
  return <Watched>{BLEED_TABS.has(screen.route.name) ? bounded : <BesideColumn options={BESIDE} root>{bounded}</BesideColumn>}</Watched>;
}

/** L'en-tête à soi d'un onglet : il prend la place du commutateur et de la cloche. */
const HEADERS = { "for-you": ForYouHeader } as const;
/** Une page d'extension qui a des rubriques les met là ; sans elles, l'en-tête d'ordinaire. */
const HEADERS_WITH_TABS = { ...HEADERS, extensions: ExtensionHeader } as const;

/** De quel côté arrive l'onglet : celui où il est dans la barre. À peine, le temps d'un fondu. */
const SHIFT = 14;

function useTabOptions(ground: string): BottomTabNavigationOptions {
  const calm = useCalm();
  return useMemo(() => ({
    headerShown: false,
    sceneStyle: { backgroundColor: ground },
    transitionSpec: { animation: "timing", config: { duration: TIME.tab, easing: Easing.bezier(0.23, 1, 0.32, 1) } },
    sceneStyleInterpolator: ({ current }) => ({
      sceneStyle: {
        opacity: current.progress.interpolate({ inputRange: [-1, 0, 1], outputRange: [HARDLY, 1, HARDLY] }),
        transform: [{ translateX: current.progress.interpolate({ inputRange: [-1, 0, 1], outputRange: calm ? [0, 0, 0] : [-SHIFT, 0, SHIFT] }) }],
      },
    }),
    animation: "shift",
  }), [calm, ground]);
}

function TentacleTabs() {
  const theme = useTheme();
  const { pad } = useKitSize();
  const options = useTabOptions(theme.colors.surface.s0);
  usePrefetchPluginBundles();
  const headed = useHasHead();
  return (
    <View style={{ flex: 1, backgroundColor: theme.colors.surface.s0 }}>
      {/* Chaque onglet dans sa limite d'erreur : un onglet qui plante laisse la barre et les autres. */}
      <Tabs tabBar={noBar} screenOptions={options} screenLayout={tabLayout}>
        <Tabs.Screen name="index" />
        <Tabs.Screen name="for-you" />
        <Tabs.Screen name="libraries" />
        <Tabs.Screen name="extensions" />
        <Tabs.Screen name="profile" />
      </Tabs>
      {pad ? null : <ShellHeader pieces={headed ? HEADERS_WITH_TABS : HEADERS} />}
    </View>
  );
}
