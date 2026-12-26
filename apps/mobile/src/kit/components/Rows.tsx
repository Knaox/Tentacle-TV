import { Children, Fragment, memo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { haptic } from "@/utils/haptics";
import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { NoGutters, useSkin } from "../theme";
import { Segmented, SwitchFace, type Choice } from "./Choice";
import { Fade } from "./Fade";
import { Press } from "./Press";
import { Spinner } from "./Waiting";

/** Un trait d'un cheveu, de la peau. */
export function Divider({ style }: { style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return <Animated.View style={[st.divider, style, styles.fill.line]} />;
}

/** Un panneau : des lignes, un trait entre chacune. `loose` : un contenu libre, sans trait. */
export const Panel = memo(function Panel({ children, loose, style }: { children: ReactNode; loose?: boolean; style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return (
    <Animated.View style={[st.panel, loose && st.loose, style, styles.fill.bg1]}>
      <NoGutters>{loose ? children : <Lines>{children}</Lines>}</NoGutters>
    </Animated.View>
  );
});

/** Des lignes séparées d'un trait, sans panneau autour : une recherche récente, une distribution. */
export function Lines({ children }: { children: ReactNode }) {
  return Children.toArray(children).map((child, i) => <Fragment key={i}>{i > 0 ? <Divider /> : null}{child}</Fragment>);
}

/** Le titre discret au-dessus d'un panneau, et ce qui le précise à droite. */
export const Caption = memo(function Caption({ children, aside }: { children: string; aside?: ReactNode }) {
  return (
    <View style={st.caption}>
      <Txt kind="caption" tone="ink3" accessibilityRole="header" style={st.grow}>{children}</Txt>
      {aside}
    </View>
  );
});

export interface RowProps {
  title: string;
  /** Une précision sous le titre. */
  note?: string;
  /** La valeur en cours, à droite : « Français ». */
  value?: string;
  icon?: IconName;
  /** À la place de l'icône : un visage, une affiche. */
  left?: ReactNode;
  /** À droite, avant le chevron : une étiquette, un bouton. */
  right?: ReactNode;
  /** La ligne mène quelque part : elle porte un chevron. */
  onPress?: () => void;
  onLongPress?: () => void;
  holdLabel?: string;
  /** Un geste sur place (« Se déconnecter ») : pas de chevron. */
  plain?: boolean;
  /** Un geste qui détruit ou qui quitte : son texte le dit, sa couleur aussi. */
  danger?: boolean;
  /** La ligne choisie d'un volet. */
  selected?: boolean;
  busy?: boolean;
  disabled?: boolean;
  hint?: string;
  testID?: string;
}

/** Une ligne : ce qu'elle dit, ce qui la précise, ce qu'elle ouvre. 60 points au moins, davantage si le texte le demande. */
export const Row = memo(function Row({
  title, note, value, icon, left, right, onPress, onLongPress, holdLabel, plain, danger, selected, busy, disabled, hint, testID,
}: RowProps) {
  const { styles } = useSkin();
  const tone = danger ? "bad" : selected ? "key" : "ink";
  const content = (
    <>
      {selected ? <Animated.View style={[st.selected, styles.fill.soft]} /> : null}
      {left ?? (icon ? <Icon name={icon} size={20} tone={danger ? "bad" : selected ? "key" : "ink3"} /> : null)}
      <View style={st.words}>
        <Fade disabled={disabled}><Txt kind="row" tone={tone}>{title}</Txt></Fade>
        {note ? <Txt kind="note" tone="ink3" style={st.note}>{note}</Txt> : null}
      </View>
      {value ? <Txt kind="meta" tone="ink3" lines={2} style={st.value}>{value}</Txt> : null}
      {right}
      {busy ? <Spinner size={18} tone="ink3" /> : onPress && !plain ? <Icon name="caret_right-bold" size={13} tone="ink3" /> : null}
    </>
  );
  if (!onPress && !onLongPress) return <View testID={testID} style={st.row}>{content}</View>;
  return (
    <Press
      testID={testID} label={[title, note, value].filter(Boolean).join(", ")} hint={hint} state={{ selected }}
      disabled={disabled} pales={false} busy={busy} scale={0.985} onPress={onPress} onLongPress={onLongPress} holdLabel={holdLabel} style={st.row}
    >
      {content}
    </Press>
  );
});

export interface SwitchRowProps {
  title: string;
  note?: string;
  icon?: IconName;
  on: boolean;
  onChange: (on: boolean) => void;
  disabled?: boolean;
}

/** Un réglage qui s'allume : toute la ligne répond, pas seulement l'interrupteur. */
export const SwitchRow = memo(function SwitchRow({ title, note, icon, on, onChange, disabled }: SwitchRowProps) {
  return (
    <Press
      role="switch" label={note ? `${title}, ${note}` : title} state={{ checked: on }} disabled={disabled} pales={false} scale={0.985}
      onPress={() => { haptic("select"); onChange(!on); }} style={st.row}
    >
      {icon ? <Icon name={icon} size={20} tone="ink3" /> : null}
      <View style={st.grow}>
        <Fade disabled={disabled}><Txt kind="row">{title}</Txt></Fade>
        {note ? <Txt kind="note" tone="ink3" style={st.note}>{note}</Txt> : null}
      </View>
      <SwitchFace on={on} disabled={disabled} />
    </Press>
  );
});

/** Un réglage à deux, trois ou quatre choix, montrés d'un coup. */
export function SegmentRow<K extends string>({ title, note, options, value, onChange }: { title: string; note?: string; options: readonly Choice<K>[]; value: K; onChange: (key: K) => void }) {
  return (
    <View style={st.stacked}>
      <Txt kind="row">{title}</Txt>
      {note ? <Txt kind="note" tone="ink3" style={st.note}>{note}</Txt> : null}
      <Segmented options={options} value={value} onChange={onChange} label={title} style={st.segments} />
    </View>
  );
}

export interface OptionRowProps {
  title: string;
  note?: string;
  icon?: IconName;
  on?: boolean;
  danger?: boolean;
  disabled?: boolean;
  onPress: () => void;
}

/** Une ligne d'une feuille : un choix qu'on coche, ou un geste. */
export const OptionRow = memo(function OptionRow({ title, note, icon, on, danger, disabled, onPress }: OptionRowProps) {
  const tone = danger ? "bad" : on ? "key" : "ink";
  return (
    <Press
      role={on === undefined ? "button" : "radio"} label={note ? `${title}, ${note}` : title} state={on === undefined ? undefined : { checked: on }}
      disabled={disabled} pales={false} scale={0.985} onPress={() => { if (on === false) haptic("select"); onPress(); }} style={st.option}
    >
      {icon ? <Icon name={icon} size={19} tone={danger ? "bad" : on ? "key" : "ink3"} /> : null}
      <View style={st.grow}>
        <Fade disabled={disabled}><Txt kind="row" tone={tone}>{title}</Txt></Fade>
        {note ? <Txt kind="note" tone="ink3">{note}</Txt> : null}
      </View>
      {on ? <Icon name="check-bold" size={16} tone="key" /> : null}
    </Press>
  );
});

const st = StyleSheet.create({
  divider: { height: StyleSheet.hairlineWidth * 2, alignSelf: "stretch" },
  panel: { borderRadius: 22, paddingHorizontal: 18, paddingVertical: 6 },
  loose: { paddingHorizontal: 20, paddingVertical: 20 },
  caption: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 28, marginBottom: 10, marginHorizontal: 2 },
  grow: { flex: 1 },
  // Une valeur ou une étiquette trop longue se coupe ; le titre garde toujours sa place.
  words: { flexGrow: 1, flexShrink: 1, flexBasis: "45%", minWidth: "38%" },
  row: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 60, paddingVertical: 11 },
  selected: { position: "absolute", top: 2, bottom: 2, left: -10, right: -10, borderRadius: 14 },
  note: { marginTop: 2 },
  value: { maxWidth: "46%", flexShrink: 1, textAlign: "right" },
  stacked: { paddingVertical: 14 },
  segments: { marginTop: 12 },
  option: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 54, paddingVertical: 8 },
});
