import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { Caption } from "../profiles/Caption";
import { DuoStage } from "../profiles/DuoStage";
import { NoticeLine } from "../profiles/NoticeLine";
import { PageArrival } from "../shared/PageArrival";
import { StatusPanel } from "../shared/StatusPanel";
import { raised } from "../shared/typeset";
import { ParentalAgeSection } from "./ParentalAgeSection";
import { ParentalLibrariesSection } from "./ParentalLibrariesSection";
import type { ParentalViewModel, ParentalViewProps } from "./parentalTypes";

export type {
  ParentalAgeOptionView,
  ParentalAgeView,
  ParentalLibrariesView,
  ParentalLibraryView,
  ParentalNotice,
  ParentalViewModel,
  ParentalViewProps,
} from "./parentalTypes";

/**
 * Le CONTRÔLE PARENTAL simplifié d'un profil (`ParentalControls`, Apple TV et
 * Android TV) — ouvert depuis « Gérer les profils » par le propriétaire ou un
 * parent, sur un invité ou un membre mineur. Deux réglages, rien de plus :
 * l'âge maximal en quelques paliers (une ligne de pastilles), les bibliothèques
 * autorisées (des cases). Chaque geste part aussitôt au serveur, qui l'écrit
 * dans la politique Jellyfin du profil ; le reste se règle ailleurs, et la page
 * le dit au pied.
 *
 * Le portrait du profil tient la droite de l'écran. Sous le titre : ce que
 * Jellyfin applique, ou l'état du dernier geste (enregistrement, enregistré,
 * refus) — et, sinon, le plafond qui l'emporterait sur le palier retenu. Retour
 * ramène à la gestion : rien n'est à valider.
 *
 * Clés : celles des deux sections ; `status:primary`, `status:secondary`.
 */
export const ParentalView = memo(function ParentalView(props: ParentalViewProps) {
  const { model } = props;
  const { t } = useTranslation(["parentalTv", "common"]);
  const skin = useSkin();
  const leave = { label: t("common:back"), onPress: props.onBack };
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      <PageArrival key={model.kind}>
        {model.kind === "loading" ? <StatusPanel kind="loading" title={t("parentalTv:kicker")} inset={0} /> : null}
        {model.kind === "error" ? (
          <StatusPanel
            kind="error"
            title={t("parentalTv:kicker")}
            message={model.message}
            inset={0}
            primary={model.retry ? { label: t("common:retry"), icon: "refresh", onPress: props.onRetry } : leave}
            secondary={model.retry ? leave : undefined}
          />
        ) : null}
        {model.kind === "ready" ? <Ready model={model} onAge={props.onAge} onLibrary={props.onLibrary} /> : null}
        {model.kind === "ready" && !model.age && !model.libraries?.rows.length ? <FocusAnchor /> : null}
      </PageArrival>
    </View>
  );
});

function Ready({ model, onAge, onLibrary }: {
  model: Extract<ParentalViewModel, { kind: "ready" }>;
  onAge?: (key: string) => void;
  onLibrary?: (id: string) => void;
}) {
  const { t } = useTranslation("parentalTv");
  const skin = useSkin();
  return (
    <DuoStage top={110} width={WIDTH} subject={{ id: "parental", name: model.name, color: model.color, uri: model.avatarUri }}>
      <DisplayTitle key="title" max={116} width={WIDTH} lines={2}>{t("title", { name: model.name })}</DisplayTitle>
      <NoticeLine key="line" notice={model.notice} idle={model.age?.ceilingNote ?? t("subtitle")} style={styles.line} />
      {model.age ? <Caption key="age">{t("age.title")}</Caption> : null}
      {model.age ? <ParentalAgeSection key="ages" age={model.age} onAge={onAge} /> : null}
      {model.libraries ? <Caption key="libraries">{t("libraries.title")}</Caption> : null}
      {model.libraries ? <ParentalLibrariesSection key="rows" libraries={model.libraries} onLibrary={onLibrary} /> : null}
      <Text key="more" style={[styles.more, { color: skin.ink3 }]} numberOfLines={1}>{t("more.line")}</Text>
    </DuoStage>
  );
}

const WIDTH = 860;

const styles = StyleSheet.create({
  root: { flex: 1 },
  line: { marginTop: 16, marginBottom: 26 },
  more: raised({ ...fonts.medium, fontSize: 24, lineHeight: 34.08, marginTop: 26 }),
});
