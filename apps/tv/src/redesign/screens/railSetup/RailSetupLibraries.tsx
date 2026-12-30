import { memo, useCallback, useState } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import {
  RAIL_SETUP_ACTIONS_GROUP,
  RAIL_SETUP_CONTINUE_KEY,
  RAIL_SETUP_LIST_GROUP,
  RAIL_SETUP_SKIP_KEY,
} from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { MIN_EXPANDED_WIDTH, RAIL_LEFT } from "../../nav/navGeometry";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { LibraryRow } from "./LibraryRow";
import { RailPreview } from "./RailPreview";
import type { RailSetupModel, RailSetupViewProps } from "./railSetupTypes";

type LibrariesModel = Extract<RailSetupModel, { kind: "libraries" }>;

/**
 * « Quelles bibliothèques dans votre barre ? » — à gauche, la barre OUVERTE, à
 * sa place réelle et dans son dessin ; à droite, la question, la liste des
 * bibliothèques du profil (elle défile s'il y en a beaucoup), et le pied :
 * « Continuer » (l'action principale), « Passer » (la disposition d'avant).
 * La bibliothèque que le focus vise s'éclaire dans la barre.
 */
export const RailSetupLibraries = memo(function RailSetupLibraries({ model, onTogglePin, onMove, onContinue, onSkip }: {
  model: LibrariesModel;
} & Pick<RailSetupViewProps, "onTogglePin" | "onMove" | "onContinue" | "onSkip">) {
  const { t } = useTranslation("nav");
  const [focusedKey, setFocusedKey] = useState<string | null>(null);
  const onRowFocus = useCallback((key: string, focused: boolean) => {
    if (focused) setFocusedKey(key);
    else setFocusedKey((current) => (current === key ? null : current));
  }, []);
  const skin = useSkin();
  const kicker = model.profileName ? t("railSetup.kickerFor", { name: model.profileName }) : t("railSetup.kicker");

  return (
    <View style={styles.fill}>
      <RailPreview entries={model.preview} focusedKey={focusedKey} movingKey={model.movingKey} />
      <View style={styles.content}>
        <Text style={[styles.kicker, { color: skin.key }]} numberOfLines={1}>{kicker}</Text>
        <DisplayTitle width={CONTENT_WIDTH} max={116}>{t("railSetup.title")}</DisplayTitle>
        <Text style={[styles.subtitle, { color: skin.ink2 }]}>{t("railSetup.subtitle")}</Text>
        <FocusGroup focusKey={RAIL_SETUP_LIST_GROUP} style={styles.listBox}>
          <ScrollView contentContainerStyle={styles.list} showsVerticalScrollIndicator={false}>
            {model.libraries.map((library, index) => (
              <LibraryRow
                key={`slot:${index}`}
                index={index}
                library={library}
                moving={library.key === model.movingKey}
                onToggle={onTogglePin}
                onMove={onMove}
                onFocusChange={onRowFocus}
              />
            ))}
          </ScrollView>
        </FocusGroup>
        <FocusGroup focusKey={RAIL_SETUP_ACTIONS_GROUP} style={styles.actions}>
          <PillButton variant="primary" label={t("railSetup.continue")} focusKey={RAIL_SETUP_CONTINUE_KEY} onPress={onContinue} />
          <PillButton label={t("railSetup.skip")} focusKey={RAIL_SETUP_SKIP_KEY} onPress={onSkip} />
        </FocusGroup>
      </View>
    </View>
  );
});

/** Le bord gauche du contenu : la barre ouverte et un large souffle. */
const CONTENT_LEFT = RAIL_LEFT + MIN_EXPANDED_WIDTH + 90;
const CONTENT_WIDTH = 1920 - CONTENT_LEFT - TV_STAGE.safe.x;
/** La marge de texte d'une ligne : la ligne déborde à gauche, son texte tombe sous le titre. */
const GUTTER = 26;

const styles = StyleSheet.create({
  fill: { flex: 1 },
  content: { position: "absolute", left: CONTENT_LEFT, width: CONTENT_WIDTH, top: 84, bottom: TV_STAGE.safe.y },
  kicker: { ...fonts.bold, fontSize: 25, lineHeight: 34, marginBottom: 14 },
  subtitle: { ...fonts.medium, fontSize: 28, lineHeight: 40, maxWidth: 1080, marginTop: 20, marginBottom: 26 },
  // Haute comme ses lignes, bornée par la page : le pied la suit, et elle défile quand elle déborde.
  listBox: { flexShrink: 1, marginLeft: -GUTTER },
  list: { paddingVertical: 4 },
  // De la place pour un bouton qui grossit au focus.
  actions: { flexDirection: "row", gap: 16, alignItems: "center", paddingTop: 30, paddingBottom: 8 },
});
