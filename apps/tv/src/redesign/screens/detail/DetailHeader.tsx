import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip } from "../../controls/Chip";
import { MetaLine } from "../../hero/MetaLine";
import { useRiseDelay } from "../../motion/ArrivalPage";
import { Rise, RiseGroup } from "../../motion/rise";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { DetailActions } from "./DetailActions";
import { DETAIL_WIDTH } from "./detailLayout";
import { usePageFocus } from "./DetailStage";
import { giantSize, GiantTitle } from "./GiantTitle";
import type { DetailActionsModel, DetailCallbacks, DetailHeaderModel } from "./detailTypes";

/**
 * L'en-tête de la fiche, posé au pied de l'image comme le titre d'une affiche
 * (artefact « Mue TV », `topf`) : le titre en GÉANT, jamais un logo ; une seule
 * ligne d'infos ; trois lignes de résumé ; les boutons. Un épisode porte
 * au-dessus de son titre la pastille qui mène à sa série.
 *
 * Deux phrases de l'app peuvent suivre le résumé, jamais focalisables : le
 * rappel des bandes-annonces et le titre que Jellyfin n'a pas trouvé.
 */

type Props = Pick<
  DetailCallbacks,
  "onPlay" | "onTrailer" | "onToggleWatchlist" | "onToggleFavorite" | "onToggleWatched" | "onRate" | "onOpenSeries"
> & {
  header: DetailHeaderModel;
  actions?: DetailActionsModel;
  /** L'affiche est calée à droite (aucune image de fond) : la colonne se resserre. */
  narrow?: boolean;
  /** La scène est tassée : le générique, dessous, ferme la page. */
  short?: boolean;
  showTrailerHint?: boolean;
  /** Titre que Jellyfin n'a pas trouvé : une phrase, rien de focalisable. */
  showMetadataHint?: boolean;
};

/** La colonne, et la largeur sur laquelle le titre se cale. */
const WIDE = { column: 1240, title: 1240 } as const;
const NARROW = { column: 1000, title: 980 } as const;
const TITLE_MAX = 230;
/** Sur une scène tassée (`SCENE_HEIGHT_SHORT`), le titre et trois lignes de résumé tiennent sous la marge du haut. */
const SHORT_TITLE = { oneLine: 200, twoLines: 108 } as const;

/**
 * Le résumé : l'artefact avance de 39,76 par ligne, iOS d'un nombre entier de
 * points. On écrit à 39 et on rend le reste au-dessus et au-dessous, selon les
 * lignes qu'il prend (à une près, d'après sa longueur) : le titre et les infos
 * restent à la place exacte de l'artefact.
 */
const SYNOPSIS = { width: 1008, lines: 3, line: 39, letters: 75 } as const;
const SYNOPSIS_ROOM = [
  { marginTop: 11.6, marginBottom: 1.2 },
  { marginTop: 12, marginBottom: 1.8 },
  { marginTop: 11.8, marginBottom: 2.2 },
] as const;
const synopsisRoom = (words: string) => SYNOPSIS_ROOM[Math.min(SYNOPSIS.lines, Math.max(1, Math.ceil(words.length / SYNOPSIS.letters))) - 1];

export const DetailHeader = memo(function DetailHeader({ header, actions, narrow = false, short = false, showTrailerHint, showMetadataHint, onOpenSeries, ...callbacks }: Props) {
  const { t } = useTranslation();
  const { ink2, ink3 } = useSkin();
  const onFocusChange = usePageFocus();
  const { column, title } = narrow ? NARROW : WIDE;
  // 30 dans l'artefact, au demi-point près : iOS pose le plus grand corps un point plus haut que les autres.
  const max = short ? SHORT_TITLE.oneLine : TITLE_MAX;
  const gap = giantSize(header.title, max, title) < TITLE_MAX ? 30.5 : 29.5;
  return (
    <RiseGroup delayMs={useRiseDelay()}>
      <View style={{ width: column }}>
        {header.seriesLink ? (
          <Rise index={0} style={styles.seriesLink}>
            <Chip label={header.seriesLink} icon="tv" selected focusKey="detail:series" onFocusChange={onFocusChange} onPress={onOpenSeries} />
          </Rise>
        ) : null}
        <Rise index={1}>
          <GiantTitle title={header.title} max={max} twoLines={short ? SHORT_TITLE.twoLines : undefined} width={title} />
        </Rise>
        {/* Les infos courent jusqu'à la marge plutôt que de passer à la ligne ; une affiche à droite les tient dans la colonne. */}
        <Rise index={2} style={{ marginTop: gap, width: narrow ? column : DETAIL_WIDTH }}>
          <MetaLine items={header.meta} singleLine />
        </Rise>
        <Rise index={3}>
          {header.synopsis ? <Text style={[styles.synopsis, synopsisRoom(header.synopsis), { color: ink2 }]} numberOfLines={SYNOPSIS.lines}>{header.synopsis}</Text> : null}
          {showTrailerHint ? <Text style={[styles.hint, { color: ink3 }]} numberOfLines={2}>{t("trailerHelp:hintTv")}</Text> : null}
          {/* Une TV jumelée n'administre pas Jellyfin : la phrase seule, sans bouton. */}
          {showMetadataHint ? <Text style={[styles.hint, { color: ink3 }]} numberOfLines={3}>{t("metadataHint:bodyTv")}</Text> : null}
        </Rise>
        {actions ? (
          <Rise index={4} style={styles.actions}>
            <DetailActions actions={actions} {...callbacks} />
          </Rise>
        ) : null}
      </View>
    </RiseGroup>
  );
});

const styles = StyleSheet.create({
  seriesLink: { flexDirection: "row", marginBottom: 26 },
  synopsis: { ...text.body, lineHeight: SYNOPSIS.line, maxWidth: SYNOPSIS.width },
  hint: { ...text.small, maxWidth: 1008, marginTop: 12 },
  actions: { marginTop: 36 },
});
