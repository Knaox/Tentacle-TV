import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { CheckMark } from "../../controls/CheckMark";
import { FocusTarget } from "../../focus/FocusTarget";
import { Icon } from "../../icons/Icon";
import { LIST_ROW } from "../../list/ListRow";
import { useRemoteHints } from "../../remote/remoteHints";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { NavigationSettingsEntry } from "./settingsTypes";

/**
 * Une ligne du réglage « Navigation » : l'entrée, et à droite sa visibilité —
 * le dessin de `list/ListRow`, en deux cibles.
 *
 * - la ligne elle-même (sa place, son pictogramme, son nom) : OK la SOULÈVE
 *   — elle prend le liseré de la couleur vive et la flèche double ; HAUT / BAS
 *   la déplacent, OK la pose. Au focus, elle dit « OK : déplacer » ;
 * - à droite, « Affichée » / « Masquée » et sa coche, OK bascule. Une entrée
 *   masquée garde sa place dans la liste, estompée.
 *
 * Clés de focus : `settings:nav:<i>` (la ligne) et `settings:nav:<i>:visibility`
 * — par POSITION : une entrée déplacée change de case, pas de cible.
 */

const VISIBILITY_WIDTH = 230;

export const NavOrderRow = memo(function NavOrderRow({ index, entry, moving, onMove, onToggle }: {
  index: number;
  entry: NavigationSettingsEntry;
  moving: boolean;
  onMove?: (key: string) => void;
  onToggle?: (key: string) => void;
}) {
  const { t } = useTranslation("preferences");
  const skin = useSkin();
  const state = entry.hidden ? t("navigationHidden") : t("navigationShown");
  return (
    <View style={styles.line}>
      <FocusTarget
        focusKey={`settings:nav:${index}`}
        form="row"
        onPress={onMove ? () => onMove(entry.key) : undefined}
        accessibilityLabel={`${index + 1}. ${entry.label}, ${state}`}
        style={styles.main}
      >
        {(focused) => <MainBody index={index} entry={entry} moving={moving} focused={focused} />}
      </FocusTarget>
      <FocusTarget
        focusKey={`settings:nav:${index}:visibility`}
        onPress={onToggle ? () => onToggle(entry.key) : undefined}
        accessibilityLabel={`${entry.label} : ${state}`}
      >
        {(focused) => (
          <View style={styles.visibility}>
            <NavRowSurface focused={focused}>
              {(dark) => (
                <View style={[styles.row, styles.visibilityRow]}>
                  <Text style={[styles.state, { color: dark ? FOCUS_INK : entry.hidden ? skin.ink3 : skin.ink2 }]} numberOfLines={1}>{state}</Text>
                  <CheckMark checked={!entry.hidden} focused={dark} />
                </View>
              )}
            </NavRowSurface>
          </View>
        )}
      </FocusTarget>
    </View>
  );
});

/**
 * La surface d'une ligne en deux cibles : rien au repos, un aplat blanc au
 * focus, le liseré de la couleur vive quand on la déplace. Partagée avec la
 * préconfiguration de la barre et le contrôle parental. `children(dark)` : sur
 * le blanc du focus, le texte passe au sombre.
 */
export function NavRowSurface({ focused, moving = false, children }: { focused: boolean; moving?: boolean; children: (dark: boolean) => ReactNode }) {
  const skin = useSkin();
  return (
    <View style={[styles.surface, { backgroundColor: focused ? FOCUS_WHITE : moving ? skin.fill2 : undefined }]}>
      {children(focused)}
      {moving ? <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.ring, { borderColor: skin.key }]} /> : null}
    </View>
  );
}

function MainBody({ index, entry, moving, focused }: { index: number; entry: NavigationSettingsEntry; moving: boolean; focused: boolean }) {
  const { t } = useTranslation("preferences");
  const hints = useRemoteHints();
  const skin = useSkin();
  return (
    <NavRowSurface focused={focused} moving={moving}>
      {(dark) => {
        const main = dark ? FOCUS_INK : entry.hidden ? skin.ink3 : skin.ink;
        const soft = dark ? FOCUS_INK_SOFT : skin.ink3;
        return (
          <View style={styles.row}>
            <Text style={[styles.position, { color: soft }]}>{index + 1}</Text>
            <Icon name={moving ? "moveVertical" : entry.icon} size={35} color={main} />
            <Text style={[styles.label, { color: main }]} numberOfLines={1}>{entry.label}</Text>
            {dark || moving ? (
              <Text style={[styles.hint, { color: soft }]} numberOfLines={1}>{moving ? t(hints.navigationMoving) : t(hints.navigationMove)}</Text>
            ) : null}
          </View>
        );
      }}
    </NavRowSurface>
  );
}

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  main: { flex: 1 },
  surface: { height: LIST_ROW.minHeight, borderRadius: LIST_ROW.radius },
  row: { height: LIST_ROW.minHeight, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: LIST_ROW.padX },
  position: { ...fonts.semibold, fontSize: 24, width: 34, textAlign: "right", fontVariant: ["tabular-nums"] },
  label: { ...fonts.semibold, fontSize: 28, lineHeight: 38, flex: 1 },
  hint: { ...fonts.medium, fontSize: 23 },
  visibility: { width: VISIBILITY_WIDTH },
  visibilityRow: { gap: 16, justifyContent: "flex-end" },
  state: { ...fonts.semibold, fontSize: 25, lineHeight: 34 },
  ring: { borderRadius: LIST_ROW.radius, borderWidth: 4 },
});
