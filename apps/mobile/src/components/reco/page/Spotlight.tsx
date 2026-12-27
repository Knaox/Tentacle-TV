import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryRecoSpotlightItem } from "@tentacle-tv/core/generated/DiscoveryRecoSpotlightItem";
import { Button, FilmTitle, RoundButton, Scene, Txt, useKitSize, useSceneHeight } from "@/kit";
import { useOpenFrom } from "@/kit/navigation";
import { openPlayer, aimPlayer } from "@/player/openPlayer";
import { usePhrases } from "@/components/titles/usePhrases";
import { matchText, whyText } from "@/components/titles/words";
import { useOpenReco } from "../useOpenReco";

interface SpotlightProps {
  item: DiscoveryRecoSpotlightItem;
  onDismiss: (key: string) => void;
}

const IMAGES = { posterHeight: 0, bannerHeight: 0, logoHeight: 300, quality: 90 } as const;

/** « Pour vous » s'ouvre sur UN titre : à quel point il est pour vous, pourquoi, et de quoi le lancer. */
export const Spotlight = memo(function Spotlight({ item, onDismiss }: SpotlightProps) {
  const { t } = useTranslation();
  const { pad } = useKitSize();
  const height = useSceneHeight("page");
  const openFrom = useOpenFrom();
  const { open, canOpen } = useOpenReco();
  const { jellyfinItemId: id, key, title } = item;
  const ids = useMemo(() => (id ? [id] : null), [id]);
  const card = useCoreQuery(ids ? { domain: "library", type: "cardsByIds", ids, imageSizes: IMAGES } : null).data?.[0];
  const [why] = usePhrases([whyText(t, item.why, item.reason)]);
  const story = pad ? card?.item.Overview?.replace(/\s+/g, " ").trim() : undefined;
  return (
    <Scene origin={id ? `media:${id}` : undefined} picture={item.backdropUrl} height={height}>
      <Txt kind="strong" tone="key">{matchText(t, item.matchPercent) ?? t("reco:spotlightKicker")}</Txt>
      <FilmTitle title={title} logo={card?.logoUrl} max={pad ? 150 : 118} width={pad ? 640 : undefined} style={st.title} />
      {why ? <Txt tone="ink2" lines={2} style={story ? st.whyThen : st.why}>{why}</Txt> : null}
      {story ? <Txt tone="ink2" lines={3} style={st.why}>{story}</Txt> : null}
      <View style={st.actions}>
        {id ? (
          <Button kind="action" icon="play-fill" label={t("homeMobile:playSpoken", { title })} onPressIn={() => aimPlayer(id)} onPress={() => openPlayer(id)}>
            {t(card && card.progressPercent > 0 && card.progressPercent < 100 ? "reco:spotlightResume" : "reco:spotlightPlay")}
          </Button>
        ) : null}
        {id ? <Button kind="glass" onPress={() => openFrom(`media:${id}`, `/media/${id}`)}>{t("reco:heroOpenDetail")}</Button>
          : canOpen(item) ? <Button kind="action" onPress={() => open(item)}>{t("reco:heroOpenVigie")}</Button> : null}
        <RoundButton kind="glass" icon="prohibit-regular" label={t("reco:dismissAction")} onPress={() => onDismiss(key)} />
      </View>
    </Scene>
  );
});

const st = StyleSheet.create({
  title: { marginTop: 4, marginBottom: 10 },
  why: { marginBottom: 16, maxWidth: 560 },
  whyThen: { marginBottom: 6, maxWidth: 560 },
  actions: { flexDirection: "row", gap: 10 },
});
