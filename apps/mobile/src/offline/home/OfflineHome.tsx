import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { useReportScreenToBootIntro } from "@tentacle-tv/brand-intro-native";
import type { OfflineHomeView } from "@tentacle-tv/core/generated/OfflineHomeView";
import { Bone, Button, Gutter, Message, PageBelow, RoundButton, SkinProvider, useGutters, useKitSize, useLook } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";
import { SilentPage } from "../away/SilentPage";
import { backdropOf, posterOf } from "../parts/localArt";
import { whenOfflineReady } from "../engineRuntime";
import { useOfflineMode } from "../useOfflineMode";
import { HomeHero } from "./HomeHero";
import { KeptWorks } from "./KeptWorks";
import { MusicOnly, useKeptSongs } from "./MusicOnly";
import { MusicRail } from "./MusicRail";
import { ResumeRails } from "./ResumeRails";
import { StatePanel } from "./StatePanel";
import { useOfflineHome, type OfflineHomeState } from "./useOfflineHome";

interface Props {
  /** Ouvert comme une page, depuis « Sur cet appareil » : avec son retour, sans l'en-tête des onglets. */
  standalone?: boolean;
}

/**
 * L'ACCUEIL HORS LIGNE. En haut, ce qu'on reprend, sur l'image gardée avec lui ; dessous, le reste. Tout se lit sur
 * l'appareil : ni requête, ni attente. Jamais un voile ici : la cause de la coupure se dit dans la page.
 */
export function OfflineHome({ standalone = false }: Props) {
  const home = useOfflineHome();
  const hero = home.query.data?.heroes[0];
  const pictures = hero ? [backdropOf(hero.itemId), posterOf(hero.itemId)].filter((uri): uri is string => uri !== null) : [];
  const face = useLook({ id: hero ? `kept:${hero.itemId}` : "", pictures });
  // L'en-tête des onglets prend les couleurs de cette image, pas celles de l'accueil en ligne d'avant la coupure.
  useHeaderFace(standalone ? "on-device" : "index", face);
  useReportScreenToBootIntro("/", home.query.status === "loading" ? "loading" : "ready");
  return <SkinProvider face={face}><Page home={home} standalone={standalone} /></SkinProvider>;
}

function Page({ home, standalone }: { home: OfflineHomeState; standalone: boolean }) {
  const { t } = useTranslation("offline");
  const offline = useOfflineMode();
  const { query } = home;
  if (query.status === "loading") return <ScreenScroll belowHeader><Gutter><Waiting /></Gutter></ScreenScroll>;
  if (query.status === "refused") {
    return (
      <ScreenScroll belowHeader>
        <Gutter>
          {offline ? <StatePanel /> : null}
          <Message title={t("unreadableTitle")} text={t("unreadableText")} style={st.message}>
            <Button wide onPress={() => void whenOfflineReady().then(query.reload)}>{t("retry")}</Button>
          </Message>
        </Gutter>
        <Back shown={standalone} />
      </ScreenScroll>
    );
  }
  if (query.data.titles === 0) return <NoFilm standalone={standalone} />;
  return <Shelves home={home} view={query.data} standalone={standalone} />;
}

/** Ni film ni série : la musique gardée se dit et s'ouvre ; sans elle non plus, il n'y a rien ici. */
function NoFilm({ standalone }: { standalone: boolean }) {
  const songs = useKeptSongs();
  if (songs === null) return <ScreenScroll belowHeader><Gutter><Waiting /></Gutter></ScreenScroll>;
  if (songs === 0) return <SilentPage standalone={standalone} />;
  return <View style={st.fill}><MusicOnly songs={songs} /><Back shown={standalone} /></View>;
}

function Shelves({ home, view, standalone }: { home: OfflineHomeState; view: OfflineHomeView; standalone: boolean }) {
  const hero = view.heroes[0];
  const searching = home.search.trim().length > 0;
  const content = (
    <Gutter style={st.first}>
      <StatePanel />
      {searching ? null : <ResumeRails resume={view.resume} nextUp={view.nextUp} heroId={hero?.itemId ?? null} />}
      <KeptWorks home={home} view={view} />
      {searching ? null : <MusicRail />}
    </Gutter>
  );
  return (
    <View style={st.fill}>
      <ScreenScroll belowHeader={!hero}>
        {hero ? <HomeHero card={hero} /> : null}
        {hero ? <PageBelow>{content}</PageBelow> : content}
      </ScreenScroll>
      <Back shown={standalone} />
    </View>
  );
}

function Back({ shown }: { shown: boolean }) {
  const { t } = useTranslation("common");
  const safe = useSafeAreaInsets().top;
  const { pad } = useKitSize();
  const { left } = useGutters();
  const { canGoBack, back } = useScreenBack();
  if (!shown || !canGoBack) return null;
  return (
    <View pointerEvents="box-none" style={[st.back, { top: headerFootprint(safe, false) - HEADER.height - HEADER.foot, left: pad ? left - 8 : 16 }]}>
      <RoundButton kind="glass" size={HEADER.height} icon="arrow_left-bold" label={t("back")} onPress={back} />
    </View>
  );
}

function Waiting() {
  return (
    <View style={st.waiting} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Bone height={360} radius={22} />
      <Bone height={72} radius={22} />
    </View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  first: { paddingTop: 12 },
  message: { marginTop: 24 },
  waiting: { gap: 18, marginTop: 8 },
  back: { position: "absolute", zIndex: 21 },
});
