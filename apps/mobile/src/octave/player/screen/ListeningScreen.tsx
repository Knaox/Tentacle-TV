/**
 * « À L'ÉCOUTE » : la musique en grand, aux couleurs de sa pochette. Un écran de l'app, au-dessus des deux modes : l'ouvrir
 * depuis les films n'en change pas. On le tire vers le bas pour le quitter ; la musique, elle, continue. Au téléphone la
 * file est une feuille ; sur tablette elle est là, à droite ou dessous.
 */
import { memo, useCallback, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { Button, GutterProvider, RoundButton, SkinFade, SkinProvider, useKitSize, useSkin } from "@/kit";
import { useScreenBack, useScreenScroll } from "@/kit/navigation";
import { Sheet } from "@/kit/shell";
import { NoticeHost } from "../../pages/actions/NoticeHost";
import { FadeButton, FadeSheet } from "../fade/FadeSheet";
import { TrackMenu } from "../menu/TrackMenu";
import { musicView } from "../music";
import { QueuePanel, QueueSheet } from "../queue/QueuePanel";
import { stopMusic } from "../stopMusic";
import { useMusic, useMusicHere } from "../useMusic";
import { useMusicFace } from "../useMusicFace";
import { CoverStage } from "./CoverStage";
import { NowTitle } from "./NowTitle";
import { SourceLine } from "./SourceLine";
import { Timeline } from "./Timeline";
import { Transport } from "./Transport";
import { useBreath } from "./useBreath";

type Open = "menu" | "fade" | "queue" | null;

export function ListeningScreen() {
  return (
    <SkinProvider face={useMusicFace()}>
      <Page />
      {/* Les avis d'Octave (« Ajouté à Route de nuit ») se posent sous cet écran : il les redit ici. */}
      <NoticeHost />
    </SkinProvider>
  );
}

function Page() {
  const { t } = useTranslation("music");
  const { pad, wide } = useKitSize();
  const { styles } = useSkin();
  const safe = useSafeAreaInsets();
  const here = useMusicHere();
  const { back } = useScreenBack();
  // Rien ne défile ici : l'écran se dit « en haut », et se tire donc de partout.
  useScreenScroll();
  const [open, setOpen] = useState<Open>(null);
  const close = useCallback(() => setOpen(null), []);

  // La musique s'arrête (« Arrêter la musique », un autre profil) : il n'y a plus rien à écouter ici.
  useEffect(() => {
    if (here) return undefined;
    const wait = setTimeout(() => { if (!musicView.get().snapshot.current) back(); }, 250);
    return () => clearTimeout(wait);
  }, [here, back]);

  const edge = pad ? 60 : 24;
  const foot = Math.max(safe.bottom, 16) + 8;
  return (
    <Animated.View style={[st.fill, styles.fill.bg]}>
      <Ground />
      <GutterProvider left={0} right={0}>
        <View style={[st.fill, { paddingTop: Math.max(safe.top, 14) + 4, paddingHorizontal: edge }]}>
          <View style={st.top}>
            <RoundButton kind="quiet" size={46} icon="caret_down-bold" label={t("player.close")} onPress={back} />
            <SourceLine />
            <RoundButton kind="quiet" size={46} icon="dots_three-bold" label={t("listening.more")} onPress={() => setOpen("menu")} />
          </View>
          <View style={[st.body, wide && st.beside]}>
            {/* Sur tablette, la file va jusqu'au bord de l'écran : ce qui est posé au bas de la page garde seul sa marge. */}
            <View style={pad && !wide ? st.above : [wide ? st.left : st.fill, { paddingBottom: foot }]}>
              <CoverStage radius={28} />
              <Controls pad={pad} onOpen={setOpen} />
            </View>
            {pad ? <View style={wide ? st.right : st.below}><QueuePanel foot={foot + 12} /></View> : null}
          </View>
        </View>
      </GutterProvider>
      <Sheet visible={open === "menu"} onClose={close} label={t("listening.more")}><Menu onDone={close} /></Sheet>
      <Sheet visible={open === "fade"} onClose={close} label={t("listening.fade")}><FadeSheet /></Sheet>
      <Sheet visible={open === "queue"} onClose={close} label={t("queue.title")}><QueueSheet /></Sheet>
    </Animated.View>
  );
}

const Controls = memo(function Controls({ pad, onOpen }: { pad: boolean; onOpen: (sheet: Open) => void }) {
  const { t } = useTranslation("music");
  const breath = useBreath();
  return (
    <View style={st.controls}>
      <NowTitle />
      <Timeline bars={pad ? 90 : 62} height={56} breath={breath} />
      <Transport />
      <View style={st.foot}>
        <FadeButton onPress={() => onOpen("fade")} />
        <Button size="small" icon="stop-regular" label={t("listening.stop")} onPress={stopMusic}>{t("listening.stopShort")}</Button>
        {pad ? null : <Button size="small" icon="queue-regular" label={t("queue.title")} onPress={() => onOpen("queue")}>{t("listening.queue")}</Button>}
      </View>
    </View>
  );
});

function Menu({ onDone }: { onDone: () => void }) {
  const track = useMusic((view) => view.snapshot.current);
  return track ? <TrackMenu track={track} onDone={onDone} /> : null;
}

/** Le haut de la page prend le ton de la pochette, et s'efface dans la page : jamais du noir au clair. */
const Ground = memo(function Ground() {
  const { mode } = useSkin();
  return mode === "light"
    ? <SkinFade key="light" role="lip" alphas={LIGHT} at={AT} style={StyleSheet.absoluteFill} />
    : <SkinFade key="dark" role="bg3" alphas={DARK} at={AT} style={StyleSheet.absoluteFill} />;
});

const LIGHT = [1, 0.7, 0] as const;
const DARK = [0.95, 0.5, 0] as const;
const AT = [0, 0.28, 0.62] as const;

const st = StyleSheet.create({
  fill: { flex: 1 },
  top: { flexDirection: "row", alignItems: "center", marginHorizontal: -10 },
  body: { flex: 1, gap: 26 },
  beside: { flexDirection: "row", gap: 56 },
  left: { flex: 1.1 },
  right: { flex: 1, paddingTop: 20 },
  // Tablette debout : la pochette et ses commandes en haut, la file dans ce qui reste.
  above: { flex: 1.5 },
  below: { flex: 1 },
  controls: { gap: 14, paddingTop: 14 },
  foot: { flexDirection: "row", justifyContent: "space-between", alignItems: "center", marginTop: 4 },
});
