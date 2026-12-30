import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { railSetupMoveKey, railSetupRowKey } from "@tentacle-tv/tv-core";
import { CheckMark } from "../../controls/CheckMark";
import { FocusTarget } from "../../focus/FocusTarget";
import { Icon } from "../../icons/Icon";
import { LIST_ROW } from "../../list/ListRow";
import { useRemoteHints } from "../../remote/remoteHints";
import { FOCUS_INK, FOCUS_INK_SOFT } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { NavRowSurface } from "../settings/NavOrderRow";
import type { RailSetupLibrary } from "./railSetupTypes";

/**
 * Une bibliothèque de la préconfiguration : la ligne, puis à droite
 * « Déplacer ».
 *
 * - la ligne (le pictogramme, le nom, la coche) : OK l'ÉPINGLE ou la retire —
 *   la coche prend la couleur vive, le nom s'éteint quand elle n'est pas dans
 *   la barre ;
 * - « Déplacer » la SOULÈVE : la ligne prend le liseré de la couleur vive et dit
 *   ses touches ; HAUT / BAS la déplacent, OK la pose (la même surface et les
 *   mêmes mots que Réglages › Navigation).
 *
 * Clés de focus : `railSetup:row:<i>` et `railSetup:row:<i>:move` — par
 * POSITION : une bibliothèque déplacée change de case, pas de cible. Pendant
 * un déplacement, l'intégration verrouille les lignes (tv-core
 * `railSetupLockedKeys`) : HAUT / BAS restent dans la colonne des pastilles.
 */

const LIBRARY_ROW_HEIGHT = LIST_ROW.minHeight;
const MOVE_WIDTH = 230;

export const LibraryRow = memo(function LibraryRow({ index, library, moving, onToggle, onMove, onFocusChange }: {
  index: number;
  library: RailSetupLibrary;
  /** Cette bibliothèque est soulevée. */
  moving: boolean;
  onToggle?: (key: string) => void;
  onMove?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
}) {
  const { t } = useTranslation("nav");
  const state = library.pinned ? t("railSetup.pinned") : t("railSetup.notPinned");
  return (
    <View style={styles.line}>
      <FocusTarget
        focusKey={railSetupRowKey(index)}
        form="row"
        onPress={onToggle ? () => onToggle(library.key) : undefined}
        onFocusChange={(focused) => onFocusChange?.(library.key, focused)}
        accessibilityLabel={`${library.label}, ${state}`}
        style={styles.main}
      >
        {(focused) => <MainBody library={library} moving={moving} focused={focused} />}
      </FocusTarget>
      <FocusTarget
        focusKey={railSetupMoveKey(index)}
        onPress={onMove ? () => onMove(library.key) : undefined}
        onFocusChange={(focused) => onFocusChange?.(library.key, focused)}
        accessibilityLabel={`${t("railSetup.move")} : ${library.label}`}
      >
        {(focused) => <MoveBody label={t("railSetup.move")} focused={focused} />}
      </FocusTarget>
    </View>
  );
});

function MainBody({ library, moving, focused }: { library: RailSetupLibrary; moving: boolean; focused: boolean }) {
  const { t } = useTranslation("preferences");
  const hints = useRemoteHints();
  const skin = useSkin();
  return (
    <NavRowSurface focused={focused} moving={moving}>
      {(dark) => {
        const main = dark ? FOCUS_INK : library.pinned || moving ? skin.ink : skin.ink3;
        return (
          <View style={styles.row}>
            <Icon name={moving ? "moveVertical" : library.icon} size={35} color={main} />
            <Text style={[styles.label, { color: main }]} numberOfLines={1}>{library.label}</Text>
            {moving ? (
              <Text style={[styles.hint, { color: dark ? FOCUS_INK_SOFT : skin.ink2 }]} numberOfLines={1}>{t(hints.navigationMoving)}</Text>
            ) : null}
            <CheckMark checked={library.pinned} focused={dark} />
          </View>
        );
      }}
    </NavRowSurface>
  );
}

/** La coche des lignes d'avant (le contrôle parental la lit encore) : celle du socle. */
export function CheckBox({ checked, dark }: { checked: boolean; dark: boolean }) {
  return <CheckMark checked={checked} focused={dark} />;
}

function MoveBody({ label, focused }: { label: string; focused: boolean }) {
  const skin = useSkin();
  return (
    <View style={styles.move}>
      <NavRowSurface focused={focused}>
        {(dark) => {
          const color = dark ? FOCUS_INK : skin.ink2;
          return (
            <View style={[styles.row, styles.moveRow]}>
              <Icon name="moveVertical" size={32} color={color} />
              <Text style={[styles.moveLabel, { color }]} numberOfLines={1}>{label}</Text>
            </View>
          );
        }}
      </NavRowSurface>
    </View>
  );
}

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  main: { flex: 1 },
  row: { height: LIBRARY_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: LIST_ROW.padX },
  label: { ...fonts.semibold, fontSize: 28, lineHeight: 38, flex: 1 },
  hint: { ...fonts.medium, fontSize: 23 },
  move: { width: MOVE_WIDTH },
  moveRow: { gap: 14, justifyContent: "center" },
  moveLabel: { ...fonts.semibold, fontSize: 25, lineHeight: 34 },
});
