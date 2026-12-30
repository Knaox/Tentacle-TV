import { memo } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import {
  RAIL_SETUP_ACTIONS_GROUP,
  RAIL_SETUP_CONTINUE_KEY,
  RAIL_SETUP_LIST_GROUP,
  RAIL_SETUP_SKIP_KEY,
  railSetupRowKey,
} from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { ListRow } from "../../list/ListRow";
import { NavRail } from "../../nav/NavRail";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import type { RailSetupModel, RailSetupViewProps } from "./railSetupTypes";

type LibrariesModel = Extract<RailSetupModel, { kind: "libraries" }>;

/**
 * « Quelles bibliothèques dans votre barre ? » (artefact « Mue TV »,
 * `votre-barre`) — à gauche, la VRAIE barre, ouverte et à sa place, où rien ne
 * se vise ; à droite, la question, les bibliothèques du profil (elles défilent
 * s'il y en a beaucoup), et le pied : « Continuer », l'action principale, puis
 * « Passer », la disposition d'avant. Ce que l'on coche paraît aussitôt dans la
 * barre.
 */
export const RailSetupLibraries = memo(function RailSetupLibraries({ model, onTogglePin, onContinue, onSkip }: {
  model: LibrariesModel;
} & Pick<RailSetupViewProps, "onTogglePin" | "onContinue" | "onSkip">) {
  const { t } = useTranslation("nav");
  const skin = useSkin();
  return (
    <View style={styles.fill}>
      <NavRail {...model.preview} still />
      <View style={styles.content}>
        <DisplayTitle width={CONTENT_WIDTH} max={116}>{t("railSetup.title")}</DisplayTitle>
        <Text style={[styles.subtitle, { color: skin.ink2 }]}>{t("railSetup.subtitle")}</Text>
        <FocusGroup focusKey={RAIL_SETUP_LIST_GROUP} style={styles.listBox}>
          <ScrollView showsVerticalScrollIndicator={false}>
            {model.libraries.map((library, index) => (
              <ListRow
                key={library.key}
                focusKey={railSetupRowKey(index)}
                title={library.label}
                note={library.note}
                icon={library.icon}
                checked={library.pinned}
                accessibilityLabel={`${library.label}, ${t(library.pinned ? "railSetup.pinned" : "railSetup.notPinned")}`}
                onPress={onTogglePin ? () => onTogglePin(library.key) : undefined}
              />
            ))}
          </ScrollView>
        </FocusGroup>
        <FocusGroup focusKey={RAIL_SETUP_ACTIONS_GROUP} style={styles.actions}>
          <PillButton variant="brand" label={t("railSetup.continue")} focusKey={RAIL_SETUP_CONTINUE_KEY} onPress={onContinue} />
          <PillButton label={t("railSetup.skip")} focusKey={RAIL_SETUP_SKIP_KEY} onPress={onSkip} />
        </FocusGroup>
      </View>
    </View>
  );
});

const CONTENT_LEFT = 560;
const CONTENT_WIDTH = 1920 - CONTENT_LEFT - TV_STAGE.safe.x;

const styles = StyleSheet.create({
  fill: { flex: 1 },
  content: { position: "absolute", left: CONTENT_LEFT, width: CONTENT_WIDTH, top: 110, bottom: TV_STAGE.safe.y },
  subtitle: { ...fonts.medium, fontSize: 28, lineHeight: 39, marginTop: 20.4, marginBottom: 34.4 },
  // Haute comme ses lignes, bornée par la page : le pied la suit, et elle défile quand elle déborde.
  listBox: { flexShrink: 1 },
  actions: { flexDirection: "row", gap: 16, alignItems: "center", marginTop: 34 },
});
