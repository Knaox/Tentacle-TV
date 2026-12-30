import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { PARENTAL_BACK_BAR_KEY, PARENTAL_BACK_KEY } from "@tentacle-tv/tv-core";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { MOTION_ENABLED } from "../../motion/motion";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { DuoBack, DuoStage } from "../profiles/DuoStage";
import { StatusPanel } from "../shared/StatusPanel";
import { ParentalAgeSection } from "./ParentalAgeSection";
import { ParentalLibrariesSection } from "./ParentalLibrariesSection";
import type { ParentalNotice, ParentalViewModel, ParentalViewProps } from "./parentalTypes";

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
 * parent, sur un invité ou un membre mineur. Deux réglages, rien de plus, en
 * deux listes côte à côte : l'âge maximal en quelques paliers (choix unique),
 * les bibliothèques autorisées (cases). Chaque geste
 * part aussitôt au serveur, qui l'écrit dans la politique Jellyfin du profil ;
 * le reste se règle ailleurs, et la page le dit (« Plus d'options sur le bureau
 * ou le web »).
 *
 * Le portrait du profil tient la droite de l'écran. Sous le titre : ce que
 * Jellyfin applique, ou l'état du dernier geste (enregistrement, enregistré,
 * refus), à la même place. Au pied : le renvoi. La croix Retour, en haut à
 * gauche comme partout, ramène à la gestion : rien n'est à valider.
 *
 * Clés : `parental:back` et sa bande `parental:top` ; celles des deux sections ;
 * `status:primary`.
 */
export const ParentalView = memo(function ParentalView(props: ParentalViewProps) {
  const { model } = props;
  const { t } = useTranslation(["parentalTv", "common"]);
  return (
    <View style={styles.root}>
      <Animated.View key={model.kind} entering={MOTION_ENABLED ? FadeIn.duration(240) : undefined} style={styles.fill}>
        {model.kind === "loading" ? <StatusPanel kind="loading" title={t("parentalTv:kicker")} inset={0} /> : null}
        {model.kind === "error" ? (
          <StatusPanel
            kind="error"
            title={t("parentalTv:kicker")}
            message={model.message}
            inset={0}
            primary={model.retry ? { label: t("common:retry"), icon: "refresh", onPress: props.onRetry } : undefined}
          />
        ) : null}
        {model.kind === "ready" ? <Ready model={model} onAge={props.onAge} onLibrary={props.onLibrary} /> : null}
        {model.kind !== "loading" ? <DuoBack barKey={PARENTAL_BACK_BAR_KEY} backKey={PARENTAL_BACK_KEY} onBack={props.onBack} /> : null}
      </Animated.View>
    </View>
  );
});

function Ready({ model, onAge, onLibrary }: {
  model: Extract<ParentalViewModel, { kind: "ready" }>;
  onAge?: (key: string) => void;
  onLibrary?: (id: string) => void;
}) {
  const { t } = useTranslation("parentalTv");
  return (
    <DuoStage width={WIDTH} style={styles.page} subject={{ id: "parental", name: model.name, color: model.color, uri: model.avatarUri }}>
      <DisplayTitle max={104} width={WIDTH} lines={1}>{t("title", { name: model.name })}</DisplayTitle>
      <Notice notice={model.notice} idle={`${model.role}. ${t("subtitle")}`} />
      <View style={styles.body}>
        {model.age ? <View style={styles.ages}><ParentalAgeSection age={model.age} onAge={onAge} /></View> : null}
        {model.libraries ? <View style={styles.libraries}><ParentalLibrariesSection libraries={model.libraries} onLibrary={onLibrary} /></View> : null}
      </View>
      <Text style={styles.more} numberOfLines={2}>{`${t("more.title")}. ${t("more.detail")}`}</Text>
    </DuoStage>
  );
}

/** L'état du dernier geste, à la place du sous-titre ; la page ne saute pas. */
function Notice({ notice, idle }: { notice: ParentalNotice | null; idle: string }) {
  const color = notice?.tone === "error" ? colors.warningFg : notice?.tone === "success" ? colors.successFg : colors.textSecondary;
  return (
    <View style={styles.notice} accessibilityLiveRegion="polite">
      {notice?.tone === "progress" ? <ActivitySpinner color={colors.textSecondary} /> : null}
      <Text style={[styles.noticeText, { color }]} numberOfLines={1}>{notice?.text ?? idle}</Text>
    </View>
  );
}

const WIDTH = 960;

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  fill: { flex: 1 },
  page: { paddingBottom: TV_STAGE.safe.y },
  notice: { flexDirection: "row", alignItems: "center", gap: 14, height: 40, marginTop: 12 },
  noticeText: { ...fonts.medium, fontSize: 28, lineHeight: 40, flexShrink: 1 },
  body: { flex: 1, flexDirection: "row", gap: 50, marginTop: 24 },
  ages: { flex: 4 },
  libraries: { flex: 5 },
  more: { ...text.small, marginTop: 18 },
});
