import { memo, useMemo, useRef } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { KeyHint } from "../controls/KeyHint";
import { Rise, RiseGroup, type RiseOptions } from "../motion/rise";
import { FlapSynopsis } from "../openRow/FlapSynopsis";
import { useRemoteHints } from "../remote/remoteHints";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import type { HeroModel, HeroPress } from "./heroTypes";
import { hintParts } from "./hintParts";
import { MetaLine } from "./MetaLine";
import { SCENE, sceneTitleSize } from "./sceneLayout";

/**
 * Ce que la SCÈNE écrit (artefact « Mue TV », `told`) : la raison dans la
 * couleur vive, le titre géant condensé — jamais son logo —, la ligne d'infos,
 * deux lignes de résumé, ce que font OK et OK maintenu. Rien d'autre.
 *
 * Le texte change d'un coup avec le titre ; sur Apple TV, ses morceaux montent
 * l'un après l'autre (`motion/rise`) pendant que l'image et la couleur fondent :
 * de plus loin quand la page arrive, de tout près d'un titre au suivant.
 */
const ARRIVAL: RiseOptions = { delayMs: 60, dy: 34, stepMs: 42 };
const NEXT: RiseOptions = { delayMs: 0, dy: 22, stepMs: 36 };
/** Les morceaux du texte, au plus : ceux de la bande montent à leur suite. */
export const SCENE_TEXT_PARTS = 5;

const OK_LABEL: Record<HeroPress, string> = { play: "sceneResume", detail: "sceneDetails", request: "sceneRequest" };

export const SceneText = memo(function SceneText({ hero }: { hero: HeroModel }) {
  const { t } = useTranslation("cards");
  const { ink2, key } = useSkin();
  const remote = useRemoteHints();
  const hints = useMemo(() => [{ key: "OK", label: t(OK_LABEL[hero.press]) }, hintParts(t(remote.holdForOptions))], [t, hero.press, remote]);
  const { reason, title, meta, synopsis } = hero;
  // La page vient d'arriver tant qu'elle montre son premier titre.
  const first = useRef(hero.id);
  const arriving = first.current === hero.id;
  if (!arriving) first.current = "";
  const lead = reason ? 1 : 0;
  return (
    <RiseGroup trigger={hero.id} {...(arriving ? ARRIVAL : NEXT)}>
      <View style={styles.text}>
        {reason ? <Rise index={0} style={styles.lead}><Text style={[styles.reason, { color: key }]} numberOfLines={1}>{reason}</Text></Rise> : null}
        <Rise index={lead}><DisplayTitle width={SCENE.textWidth} max={sceneTitleSize(title)} lines={1}>{title}</DisplayTitle></Rise>
        {meta.length > 0 ? <Rise index={lead + 1} style={styles.meta}><MetaLine items={meta} singleLine /></Rise> : null}
        {synopsis ? <Rise index={lead + 2}><FlapSynopsis synopsis={synopsis} lines={2} width={SCENE.synopsisWidth} style={{ ...styles.synopsis, color: ink2 }} /></Rise> : null}
        <Rise index={lead + 3} style={styles.hint}><KeyHint hints={hints} /></Rise>
      </View>
    </RiseGroup>
  );
});

const styles = StyleSheet.create({
  text: { width: SCENE.textWidth, alignItems: "flex-start" },
  lead: { marginBottom: 14 },
  reason: { ...fonts.bold, fontSize: 30, lineHeight: 43 },
  meta: { marginTop: 26, marginBottom: 12, alignSelf: "stretch" },
  synopsis: { fontSize: 28, lineHeight: 40 },
  hint: { marginTop: 22 },
});
