import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import { PERSON_ROW_KEY } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { CardModel } from "../../cards/cardTypes";
import { PillButton } from "../../controls/PillButton";
import { ArrivalPage } from "../../motion/ArrivalPage";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { OpenRow } from "../../openRow/OpenRow";
import type { Skin } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { StatePage } from "../../state/StatePage";
import { text } from "../../theme/tokens";
import { DetailCardRow } from "../detail/DetailCardRow";
import { DETAIL_LEFT, DETAIL_WIDTH } from "../detail/detailLayout";
import { DetailStage } from "../detail/DetailStage";
import { GiantTitle } from "../detail/GiantTitle";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";

/**
 * Une personne (artefact « Mue TV », page 36) : son nom en géant, une phrase —
 * ce qu'elle fait, et combien de ses titres sont là —, puis ses titres dans
 * l'ordre où elle les a faits, en une rangée d'affiches qui s'ouvrent et disent
 * son rôle. La page est dans la couleur du premier. Ni portrait, ni croix : la
 * touche Retour recule.
 *
 * Contrat — tout arrive résolu : `useSearchBrowse` (les titres), `cards` dans
 * l'ordre, chacune portant son rôle (`focusNote`). Clés : `person:<i>`,
 * `status:primary`, `empty:primary`.
 */
export interface PersonViewProps {
  nav: NavRailProps;
  name: string;
  /** « Interprétation, 3 titres dans la bibliothèque. » */
  summary?: string;
  /** « Du plus ancien au plus récent ». */
  rowTitle: string;
  cards: CardModel[];
  skin: Skin;
  loading?: boolean;
  empty?: { message: string; actionLabel: string } | null;
  status?: StatusPanelProps | null;
  onEmptyAction?: () => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  /** Le focus approche de cette carte : ce qui l'accompagne peut se lire. */
  onFocusCard?: (card: CardModel) => void;
}

/** Un point au-dessus de l'artefact (84) : iOS pose ces lignes un point plus bas. */
const TOP = 83;
const NAME_MAX = 280;

export const PersonView = memo(function PersonView({ skin, ...page }: PersonViewProps) {
  return (
    <SkinProvider skin={skin}>
      <PersonPage {...page} />
    </SkinProvider>
  );
});

function PersonPage({ nav, ...page }: Omit<PersonViewProps, "skin">) {
  const { bg } = useSkin();
  const { name, status, empty, onEmptyAction } = page;
  return (
    <ArrivalPage ground={bg}>
      <PageBody pushed={nav.expanded}>
        {status ? (
          <StatusPanel {...status} />
        ) : empty ? (
          <StatePage title={name} note={empty.message}>
            <PillButton label={empty.actionLabel} focusKey="empty:primary" onPress={onEmptyAction} />
          </StatePage>
        ) : (
          <Titles {...page} />
        )}
      </PageBody>
      <NavRail {...nav} />
    </ArrivalPage>
  );
}

/** Son nom, ce qu'elle fait, ses titres. */
function Titles({ name, summary, rowTitle, cards, loading, onPressCard, onLongPressCard, onFocusCard }: Omit<PersonViewProps, "skin" | "nav">) {
  const { ink2 } = useSkin();
  const metrics = useOpenCardMetrics();
  // Un nom long se resserre et la rangée remonte : la bande-annonce de sa carte la suit.
  const [rowTop, setRowTop] = useState(0);
  const onRowLayout = useCallback((event: LayoutChangeEvent) => setRowTop(Math.round(event.nativeEvent.layout.y)), []);
  return (
    <DetailStage>
      <RiseGroup>
        <Rise index={0} style={styles.name}>
          <GiantTitle title={name} max={NAME_MAX} width={DETAIL_WIDTH} />
        </Rise>
        <Rise index={1} style={styles.summary}>
          <Text style={[text.body, { color: ink2 }]} numberOfLines={1}>{summary ?? " "}</Text>
        </Rise>
        <View style={styles.row} onLayout={onRowLayout}>
          <Rise index={2}>
            {loading ? (
              <OpenRow rowKey={PERSON_ROW_KEY} title={rowTitle} cards={cards} metrics={metrics} inset={DETAIL_LEFT} pending />
            ) : (
              <DetailCardRow
                rowKey={PERSON_ROW_KEY}
                section="person:row"
                title={rowTitle}
                cards={cards}
                top={rowTop}
                onPressCard={onPressCard}
                onLongPressCard={onLongPressCard}
                onFocusCard={onFocusCard}
              />
            )}
          </Rise>
        </View>
      </RiseGroup>
    </DetailStage>
  );
}

const styles = StyleSheet.create({
  name: { marginTop: TOP, marginLeft: DETAIL_LEFT },
  summary: { marginTop: 30, marginLeft: DETAIL_LEFT, marginRight: TV_STAGE.safe.x },
  row: { marginTop: TV_STAGE.row.spacing + 1 },
});
