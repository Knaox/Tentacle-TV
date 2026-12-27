import { memo, type ReactNode } from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { CardStatusKind } from "@tentacle-tv/core/generated/CardStatusKind";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { Button, FilmTitle, Meta, RoundButton, Scene, Star, ToggleButton, Txt, useKitSize } from "@/kit";
import { useOpenFrom } from "@/kit/navigation";
import { usePlay } from "@/player/openPlayer";
import { lengthText } from "@/title/titleWords";
import { episodeText, leftText, matchText, noteText } from "@/components/titles/words";

export interface SceneSlideProps {
  title: SceneTitle;
  /** Pourquoi ce titre, quand c'est une recommandation. */
  why?: string;
  artStyle: object;
  height: number;
  /** La place laissée sous le texte (« Là où vous en étiez »). */
  bottom?: number;
  watched: boolean;
  listed: boolean;
  liked: boolean;
  onMark: (title: SceneTitle, kind: CardStatusKind, on: boolean) => void;
  onDismiss: (title: SceneTitle) => void;
  /** Sous les boutons : les points, quand aucune rangée ne les porte. */
  foot?: ReactNode;
}

/** Un titre de la scène : son décor plein cadre, son nom, ce qu'il en reste, et les gestes. */
export const SceneSlide = memo(function SceneSlide({
  title, why, artStyle, height, bottom, watched, listed, liked, onMark, onDismiss, foot,
}: SceneSlideProps) {
  const { t, i18n } = useTranslation();
  const { t: tl } = useTranslation("titleMobile");
  const { pad } = useKitSize();
  const open = useOpenFrom();
  const play = usePlay(title.id);
  const { reco, name, started } = title;
  const left = leftText(t, title.left);
  const minutes = Math.round((title.card.item.RunTimeTicks ?? 0) / TICKS_PER_MINUTE);
  const note = noteText(title.communityRating, i18n.language);
  const facts = title.episode
    ? [episodeText(t, title.episode)]
    : [left || !title.year ? null : String(title.year), title.genres.slice(0, pad ? 3 : 2).join(", "), left || !minutes ? null : lengthText(minutes, tl)];
  const detail = () => open(`media:${title.detailId}`, `/media/${title.detailId}`);
  const mark = (kind: CardStatusKind) => (on: boolean) => onMark(title, kind, on);
  const story = title.card.item.Overview?.replace(/\s+/g, " ").trim();
  return (
    <Scene origin={`media:${title.detailId}`} picture={title.backdropUrl} height={height} artStyle={artStyle} bottom={bottom} lift={pad ? 0 : LIFT}>
      {/* Le nom et l'image ouvrent la fiche. VoiceOver a le rond « Voir la fiche » : il ne le lit pas deux fois. */}
      <Pressable accessible={false} importantForAccessibility="no" onPress={detail} style={[st.reach, { height }]} />
      <View pointerEvents="none">
        {reco?.matchPercent != null ? <Txt kind="strong" tone="key" style={st.match}>{matchText(t, reco.matchPercent)}</Txt> : null}
        <FilmTitle title={name} logo={title.logoUrl} max={pad ? 128 : 76} width={pad ? 640 : undefined} />
        <Meta strong={left} items={facts} style={st.meta}>{note ? <Star value={note} /> : null}</Meta>
        {why ? <Txt kind={pad ? "lead" : "body"} tone="ink2" lines={2} style={st.story}>{why}</Txt>
          : pad && story ? <Txt kind="lead" tone="ink2" lines={2} style={st.story}>{story}</Txt> : null}
      </View>
      <View style={st.actions}>
        {/* Sur téléphone, lire prend toute la place que laissent deux ronds : c'est pour lui qu'on ouvre l'app. */}
        <Button kind="action" size={pad ? "normal" : "big"} style={!pad && st.play} icon="play-fill" label={t(started ? "homeMobile:resumeSpoken" : "homeMobile:playSpoken", { title: name })} onPressIn={play.aim} onPress={play.open}>
          {t(started ? "reco:spotlightResume" : "reco:spotlightPlay")}
        </Button>
        {pad ? <Button kind="glass" onPress={detail}>{t("reco:heroOpenDetail")}</Button>
          : <RoundButton kind="glass" size={ROUND} icon="info-regular" label={t("reco:heroOpenDetail")} onPress={detail} />}
        {pad ? <ToggleButton kind="glass" icon="bookmark_simple" label={t("homeMobile:list")} on={listed} onChange={mark("watchlist")} /> : null}
        {pad ? <ToggleButton kind="glass" icon="heart" label={t("homeMobile:favorite")} on={liked} onChange={mark("favorite")} /> : null}
        {/* Une recommandation s'écarte ; un titre commencé se dit vu. Sur téléphone, il n'y a la place que d'un des deux. */}
        {pad || !reco ? <ToggleButton kind="glass" size={pad ? undefined : ROUND} icon="check_circle" label={t("homeMobile:seenSpoken")} on={watched} onChange={mark("watched")} /> : null}
        {reco ? <RoundButton kind="glass" size={pad ? undefined : ROUND} icon="prohibit-regular" label={t("reco:dismissAction")} onPress={() => onDismiss(title)} /> : null}
      </View>
      {foot}
    </Scene>
  );
});

const TICKS_PER_MINUTE = 600_000_000;
/** La hauteur du grand bouton, à côté de lui. */
const ROUND = 56;
/** Sur téléphone, le titre est au milieu de l'écran : l'image monte pour lui laisser les visages. */
const LIFT = 72;

const st = StyleSheet.create({
  match: { marginBottom: 4 },
  meta: { marginTop: 12, marginBottom: 14 },
  story: { maxWidth: 560, marginBottom: 16 },
  actions: { flexDirection: "row", gap: 10 },
  play: { flex: 1 },
  // Sous les mots et les boutons : tout ce que l'image montre encore.
  reach: { position: "absolute", left: 0, right: 0, bottom: 0 },
});
