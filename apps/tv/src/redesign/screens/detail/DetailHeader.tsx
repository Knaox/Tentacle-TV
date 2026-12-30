import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { formatUserScore } from "@tentacle-tv/shared";
import { Chip } from "../../controls/Chip";
import { MetaLine, type MetaItem } from "../../hero/MetaLine";
import { TitleArt } from "../../hero/TitleArt";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { DetailActions } from "./DetailActions";
import { GiantTitle } from "./GiantTitle";
import { HeaderRise } from "./HeaderRise";
import type { DetailActionsModel, DetailCallbacks, DetailHeaderModel } from "./detailTypes";

/**
 * L'en-tête de la fiche, posé au pied de l'image comme le titre d'une
 * affiche : le logo de l'œuvre, sinon son titre en GÉANT ; les faits et la
 * qualité sur une même ligne ; le résumé ; les actions — et, sous condition,
 * la phrase du rappel « bandes-annonces », jamais focalisable.
 *
 * Fiche d'épisode : la pastille « One Piece — S1 · E2 › » qui mène à la
 * série, puis le titre de l'épisode en géant.
 *
 * Contrat : `useMediaItem` (titre, images, métadonnées), `extractMediaQuality`
 * (pastilles), `useCardRatingTarget` (note perso), `useTrailerHint` (rappel).
 */

type Props = Pick<
  DetailCallbacks,
  "onPlay" | "onTrailer" | "onToggleWatchlist" | "onToggleFavorite" | "onToggleWatched" | "onRate" | "onOpenSeries"
> & {
  header: DetailHeaderModel;
  actions?: DetailActionsModel;
  /** L'affiche est calée à droite (aucune image de fond) : la colonne se resserre. */
  narrow?: boolean;
  showTrailerHint?: boolean;
  /** Titre que Jellyfin n'a pas trouvé : une phrase, rien de focalisable. */
  showMetadataHint?: boolean;
  onFocusChange?: (focused: boolean) => void;
};

const WIDTH = 1240;
const NARROW_WIDTH = 980;
const TITLE_MAX = 230;
const LOGO = { width: 760, height: 210 };

const isRating = (item: MetaItem) => typeof item === "object" && "rating" in item;

/** Les faits, puis la qualité et les langues, puis la note globale : une seule ligne. */
function useFacts(header: DetailHeaderModel): MetaItem[] {
  const { meta, badges } = header;
  return useMemo(() => [...meta.filter((item) => !isRating(item)), ...(badges ?? []), ...meta.filter(isRating)], [meta, badges]);
}

/** La note perso du compte : l'étoile à la couleur du titre, sur un fond à peine teinté. */
function UserScore({ score }: { score: number }) {
  const { t } = useTranslation();
  const skin = useSkin();
  return (
    <View style={[styles.userScore, { backgroundColor: skin.soft }]} accessibilityLabel={t("media:detailYourScoreValue", { score })}>
      <Icon name="star" size={22} color={skin.key} />
      <Text style={[styles.userScoreText, { color: skin.ink }]}>{formatUserScore(score)}</Text>
    </View>
  );
}

export const DetailHeader = memo(function DetailHeader({
  header,
  actions,
  narrow = false,
  showTrailerHint,
  showMetadataHint,
  onFocusChange,
  onOpenSeries,
  ...callbacks
}: Props) {
  const { t } = useTranslation();
  const skin = useSkin();
  const facts = useFacts(header);
  const width = narrow ? NARROW_WIDTH : WIDTH;
  const episode = header.kind === "episode";
  return (
    <View style={{ width }}>
      <HeaderRise index={0}>
        {episode && header.seriesLink ? (
          <View style={styles.seriesLink}>
            <Chip label={header.seriesLink} icon="tv" selected trailingIcon="chevronRight" focusKey="detail:series" onPress={onOpenSeries} onFocusChange={onFocusChange} />
          </View>
        ) : null}
        {header.logoUri && !episode ? (
          <TitleArt title={header.title} logoUri={header.logoUri} maxWidth={LOGO.width} maxHeight={LOGO.height} />
        ) : (
          <GiantTitle title={header.title} max={TITLE_MAX} width={width} />
        )}
      </HeaderRise>
      <HeaderRise index={1} style={styles.meta}>
        <MetaLine items={facts} size={28} />
        {header.userScore ? <UserScore score={header.userScore} /> : null}
      </HeaderRise>
      <HeaderRise index={2}>
        {header.synopsis ? <Text style={[styles.synopsis, { color: skin.ink2 }]} numberOfLines={3}>{header.synopsis}</Text> : null}
        {showTrailerHint ? <Text style={[styles.hint, { color: skin.ink3 }]} numberOfLines={2}>{t("trailerHelp:hintTv")}</Text> : null}
        {/* Une TV jumelée n'administre pas Jellyfin : la phrase seule, sans bouton. */}
        {showMetadataHint ? <Text style={[styles.hint, { color: skin.ink3 }]} numberOfLines={3}>{t("metadataHint:bodyTv")}</Text> : null}
      </HeaderRise>
      {actions ? (
        <HeaderRise index={3} style={styles.actions}>
          <DetailActions actions={actions} onFocusChange={onFocusChange} {...callbacks} />
        </HeaderRise>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  seriesLink: { flexDirection: "row", marginBottom: 26 },
  meta: { flexDirection: "row", alignItems: "center", flexWrap: "wrap", columnGap: 24, rowGap: 12, marginTop: 30, marginBottom: 12 },
  userScore: { flexDirection: "row", alignItems: "center", gap: 8, height: 40, paddingHorizontal: 14, borderRadius: 12 },
  userScoreText: { ...fonts.text[650], fontSize: 24 },
  synopsis: { ...text.body, maxWidth: 1008 },
  hint: { ...text.small, maxWidth: 1008, marginTop: 10 },
  actions: { marginTop: 36 },
});
