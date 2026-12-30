import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { PillButton } from "../../controls/PillButton";
import { FocusAnchor } from "../../focus/FocusAnchor";
import type { IconName } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { fonts } from "../../theme/tokens";

/**
 * Ce qui remplace un écran quand il n'a rien à montrer : chargement, erreur,
 * vide. Une phrase qui dit ce qui se passe, une autre qui dit quoi faire, et
 * au plus deux actions. Une erreur fait pleurer la mascotte (`StatePage`) ; un
 * chargement n'a que son indicateur, au centre.
 *
 * SANS ACTION, le panneau tient lui-même le focus (`FocusAnchor`, sous
 * `STATUS_ANCHOR_KEY`) : aucune page n'a à y penser, aucune ne peut l'oublier.
 */

export interface StatusPanelProps {
  kind: "loading" | "error" | "empty";
  title: string;
  message?: string;
  primary?: { label: string; icon?: IconName; onPress?: () => void };
  secondary?: { label: string; icon?: IconName; onPress?: () => void };
  /** Le retrait à gauche : la place de la navigation, qu'un écran sans
   *  navigation (la fiche) ramène à 0. */
  inset?: number;
  /** La page tient déjà le focus elle-même, depuis avant ce panneau (l'accueil : son ancre précède l'indicateur). */
  held?: boolean;
}

export const StatusPanel = memo(function StatusPanel({ kind, title, message, primary, secondary, inset = TV_STAGE.contentLeft, held = false }: StatusPanelProps) {
  const skin = useSkin();
  const actions = primary || secondary ? (
    <>
      {primary ? <PillButton variant="primary" label={primary.label} icon={primary.icon} focusKey="status:primary" onPress={primary.onPress} /> : null}
      {secondary ? <PillButton label={secondary.label} icon={secondary.icon} focusKey="status:secondary" onPress={secondary.onPress} /> : null}
    </>
  ) : undefined;
  const anchor = actions || held ? null : <FocusAnchor label={title} />;
  if (kind === "loading") {
    return (
      <View style={[styles.center, { paddingLeft: inset }]}>
        <ActivitySpinner size="large" color={skin.ink} style={styles.spinner} />
        <Text style={[styles.waiting, { color: skin.ink2 }]}>{title}</Text>
        {actions ? <View style={styles.actions}>{actions}</View> : null}
        {anchor}
      </View>
    );
  }
  return (
    <View style={styles.fill}>
      <StatePage title={title} note={message} crying={kind === "error"} inset={inset === 0 ? STATE_BARE_INSET : inset}>
        {actions}
      </StatePage>
      {anchor}
    </View>
  );
});

const styles = StyleSheet.create({
  fill: { flex: 1 },
  center: { flex: 1, alignItems: "center", justifyContent: "center" },
  spinner: { transform: [{ scale: 1.6 }], marginBottom: 44 },
  waiting: { ...fonts.semibold, fontSize: 31, lineHeight: 42, textAlign: "center" },
  actions: { flexDirection: "row", gap: 16, marginTop: 40 },
});
