import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Icon, RoundButton, SkinProvider, Txt, useKitSize, type IconName, type SkinMode, type StatusInk } from "..";
import { TabBar } from "../shell/bar/TabBar";
import { ColumnRow } from "../shell/column/ColumnRow";
import { COLUMN } from "../shell/columnGeometry";
import { MorphGlass } from "../shell/MorphGlass";
import type { ShellTab, ShellTabs } from "../shell/shellTypes";
import { COLUMN_SHADOW, useSkin } from "../theme";

/**
 * La coquille posée sur une page de la galerie : la vraie barre et le vrai verre, des onglets factices. Pour juger ce qui
 * flotte au-dessus d'une image sombre, puis d'une page claire. Elle porte la peau du thème, comme dans l'app.
 */
const nothing = () => {};
const tab = (key: string, label: string, icon: string, more?: Partial<ShellTab>): ShellTab => ({
  key, label, onPress: nothing, icon: (on, size) => <Icon name={`${icon}-${on ? "fill" : "regular"}` as IconName} size={size} tone={on ? "key" : "ink2"} />, ...more,
});
const TABS: ShellTab[] = [
  tab("home", "Accueil", "house"), tab("for-you", "Pour vous", "sparkle"), tab("library", "Bibliothèque", "film_strip"), tab("list", "Listes", "bookmark_simple", { count: 3 }), tab("me", "Moi", "user"),
];
const ICONS: IconName[] = ["house-fill", "sparkle-regular", "film_strip-regular", "bookmark_simple-regular", "user-regular"];
const SHELL: ShellTabs = { tabs: TABS, active: "home", openSearch: nothing, searchLabel: "Rechercher", searchHint: "Titre, acteur, genre" };

export function ShellPreview({ mode, head }: { mode: SkinMode; head: StatusInk }) {
  const { pad } = useKitSize();
  return (
    <>
      <SkinProvider mode={mode}>{pad ? <Column /> : <TabBar shell={SHELL} searching={false} gone={false} />}</SkinProvider>
      {/* Les petits verres du haut suivent ce qui est dessous : sombres sur l'image, clairs sur la page, en fondu. */}
      <SkinProvider mode={head === "light" ? "dark" : mode}>{pad ? null : <Head />}</SkinProvider>
    </>
  );
}

function Head() {
  const { top } = useSafeAreaInsets();
  return (
    <View pointerEvents="box-none" style={[st.head, { top: top + 6 }]}>
      <RoundButton kind="glass" size={42} icon="arrow_left-bold" label="Retour" />
      <RoundButton kind="glass" size={42} icon="bell-regular" label="Notifications" dot />
    </View>
  );
}

function Column() {
  const { wide } = useKitSize();
  const { mode } = useSkin();
  const { top, bottom } = useSafeAreaInsets();
  return (
    <View style={[st.column, { top: Math.max(COLUMN.margin, top + 4), bottom: Math.max(COLUMN.margin, bottom - 8), width: wide ? COLUMN.wide : COLUMN.thin, boxShadow: COLUMN_SHADOW[mode] }]}>
      <MorphGlass radius={COLUMN.radius} weight="tall" />
      {wide ? <Txt kind="strong" style={st.brand}>Tentacle TV</Txt> : null}
      {TABS.map((one, i) => <ColumnRow key={one.key} label={one.label} icon={(on, size) => <Icon name={ICONS[i]} size={size} tone={on ? "ink" : "ink2"} />} count={one.count} on={i === 0} thin={!wide} onPress={nothing} />)}
      {wide ? <Txt kind="note" tone="ink3" style={st.caption}>Bibliothèques</Txt> : null}
      {["Films", "Séries", "Animés"].map((label) => <ColumnRow key={label} label={label} icon={(on, size) => <Icon name="film_slate-regular" size={size} tone={on ? "ink" : "ink2"} />} thin={!wide} onPress={nothing} />)}
    </View>
  );
}

const st = StyleSheet.create({
  head: { position: "absolute", left: 16, right: 16, flexDirection: "row", justifyContent: "space-between" },
  column: { position: "absolute", left: COLUMN.margin, borderRadius: COLUMN.radius, paddingVertical: 14, paddingHorizontal: 10 },
  brand: { paddingHorizontal: 12, paddingBottom: 14 },
  caption: { paddingHorizontal: 12, paddingTop: 13, paddingBottom: 4 },
});
