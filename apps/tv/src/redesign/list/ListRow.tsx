import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { CheckMark } from "../controls/CheckMark";
import { FocusTarget } from "../focus/FocusTarget";
import { Icon, type IconName } from "../icons/Icon";
import { pressScale, usePressProgress } from "../motion/pressProgress";
import { alpha, DANGER_INK, FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";

/**
 * LA ligne : une seule pour les réglages, les listes, les choix, les profils et
 * les saisons. Un signe à gauche (`icon`, ou `leading` : un avatar, une
 * vignette), un titre et sa précision, une valeur à droite — un texte
 * (`value`), une case (`checked`), une coche nue (`trailingIcon`), un chevron.
 *
 * Au focus : un aplat blanc, tout le texte passe au sombre, d'un coup. Elle ne
 * grossit pas ; seul l'appui l'enfonce d'un cran. `form="row"` : sur Apple TV,
 * elle glisse sous le pouce sans s'incliner.
 */
export interface ListRowProps {
  focusKey?: string;
  title: string;
  note?: string;
  icon?: IconName;
  /** Le pictogramme plein : un état posé (Ma liste, favori, vu). */
  iconFilled?: boolean;
  /** À la place de l'icône : un avatar, une vignette, une pastille. */
  leading?: ReactNode;
  value?: string;
  /** La valeur dit un état posé (« Activé ») : à la couleur vive. */
  valueActive?: boolean;
  /** Une case à droite, cochée ou vide (plusieurs choix à la fois) ; absent : aucune. */
  checked?: boolean;
  /** Un signe nu à droite : à la couleur vive sur la ligne RETENUE (la coche d'un choix unique), en retrait sur une autre (un épisode vu). */
  trailingIcon?: IconName;
  chevron?: boolean;
  /** Ce qui est retenu, ou ouvert à côté : un fond léger. */
  selected?: boolean;
  /** Un geste qui efface. */
  danger?: boolean;
  disabled?: boolean;
  /** 84 par défaut ; 100,8 avec une précision (`.ln` : 14 + 39,76 + 2 + 31,05 + 14). */
  minHeight?: number;
  accessibilityLabel?: string;
  onPress?: () => void;
  onLongPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}

export const LIST_ROW = { minHeight: 84, noteHeight: 100.8, radius: 26, padX: 26 } as const;

export const ListRow = memo(function ListRow(props: ListRowProps) {
  const spoken = [props.title, props.value].filter(Boolean).join(", ");
  return (
    <FocusTarget
      focusKey={props.focusKey}
      form="row"
      onPress={props.onPress}
      onLongPress={props.onLongPress}
      onFocusChange={props.onFocusChange}
      disabled={props.disabled}
      accessibilityLabel={props.accessibilityLabel ?? spoken}
    >
      {(focused) => <Body {...props} focused={focused} />}
    </FocusTarget>
  );
});

function Body({
  title, note, icon, iconFilled = false, leading, value, valueActive = false, checked, trailingIcon, chevron = false, selected = false, danger = false, disabled = false,
  minHeight = note ? LIST_ROW.noteHeight : LIST_ROW.minHeight, focused,
}: ListRowProps & { focused: boolean }) {
  const skin = useSkin();
  const press = usePressProgress();
  const sink = useAnimatedStyle(() => ({ transform: [{ scale: 1 - (1 - pressScale(press ? press.value : 0)) * 0.5 }] }));
  const main = focused ? FOCUS_INK : danger ? DANGER_INK : skin.ink;
  const soft = focused ? FOCUS_INK_SOFT : skin.ink3;
  const side = focused ? FOCUS_INK_SOFT : valueActive || selected ? skin.key : skin.ink2;
  return (
    <Animated.View
      // Une ligne estompée (`disabled`) : l'opacité passe à chaque dessin, sans surface hors écran.
      needsOffscreenAlphaCompositing={false}
      style={[styles.row, { minHeight, backgroundColor: focused ? FOCUS_WHITE : selected ? skin.fill : undefined }, disabled && !focused && styles.disabled, sink]}
    >
      {leading ?? (icon ? <View style={styles.icon}><Icon name={icon} size={35} color={alpha(main, ICON_ALPHA)} filled={iconFilled} /></View> : null)}
      <View style={note ? styles.textsWithNote : styles.texts}>
        <Text style={[styles.title, { color: main }]} numberOfLines={1}>{title}</Text>
        {note ? <Text style={[styles.note, { color: soft }]}>{note}</Text> : null}
      </View>
      {value ? <Text style={[styles.value, { color: side }]} numberOfLines={1}>{value}</Text> : null}
      {trailingIcon ? <Icon name={trailingIcon} size={30} color={focused ? FOCUS_INK_SOFT : selected ? skin.key : skin.ink2} /> : null}
      {checked !== undefined ? <CheckMark checked={checked} /> : null}
      {chevron ? <Icon name="chevronRight" size={30} color={focused ? FOCUS_INK_SOFT : skin.ink2} /> : null}
    </Animated.View>
  );
}

/** L'icône, un ton sous le texte (`.ln > .i`) : dans sa COULEUR — une opacité posée sur sa vue coûtait une passe
 *  hors écran par ligne, et une page n'en a que vingt. */
export const ICON_ALPHA = 0.85;

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 22, paddingVertical: 14, paddingHorizontal: LIST_ROW.padX, borderRadius: LIST_ROW.radius, borderCurve: "circular" },
  disabled: { opacity: 0.5 },
  // Des boîtes PAIRES, d'un point plus hautes que leur contenu : centrées dans la ligne, elles tombent sur un
  // point entier — à 24,5, l'icône et le texte descendaient d'un point.
  icon: { height: 36 },
  texts: { flex: 1, paddingBottom: 2 },
  textsWithNote: { flex: 1, paddingBottom: 1 },
  // Des interlignes ENTIERS : la boîte d'un texte s'arrondit au point supérieur, et les lignes d'une page
  // dérivaient d'un point chacune. La hauteur exacte de l'artefact est celle de la ligne (`minHeight`).
  title: { ...fonts.semibold, fontSize: 28, lineHeight: 38 },
  note: { ...fonts.medium, fontSize: 23, lineHeight: 31, marginTop: 3 },
  value: { ...fonts.semibold, fontSize: 25, lineHeight: 35, paddingBottom: 1, maxWidth: "46%", textAlign: "right" },
});
