/**
 * En haut de l'onglet d'une extension : ses rubriques, et sa recherche derrière une loupe. Deux verres qui flottent, la page
 * défile dessous. Ouverte, la recherche prend toute la ligne ; la croix rend les rubriques.
 */
import { memo, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, useReducedMotion } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { RoundButton, SearchField, useGutters, useKitSize } from "@/kit";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";
import { textOf } from "../fields/values";
import { TabCapsule } from "../pieces/TabCapsule";
import { usePageHead, type PageHead } from "./headStore";

/** Celui de l'onglet : la page le nourrit par `headStore`. */
export const ExtensionHeader = memo(function ExtensionHeader() {
  const head = usePageHead();
  return head ? <HeadRow head={head} /> : null;
});

export function HeadRow({ head, back }: { head: PageHead; back?: { label: string; onPress: () => void } }) {
  const safe = useSafeAreaInsets();
  const { pad } = useKitSize();
  const gutters = useGutters();
  const height = headerFootprint(safe.top, pad) + (pad ? HEADER.height : 0);
  const { search } = head;
  const [open, setOpen] = useState(false);
  const typed = search ? textOf(search.field.value) !== "" : false;
  // Quitter la recherche, ou changer de page, rend les rubriques.
  useEffect(() => setOpen(false), [head.owner, head.value]);
  return (
    <View pointerEvents="box-none" style={[st.wrap, { height, paddingLeft: pad ? gutters.left : 16, paddingRight: pad ? gutters.right : 16 }]}>
      <View pointerEvents="box-none" style={st.row}>
        {back ? <RoundButton kind="glass" size={HEADER.height} icon="arrow_left-bold" label={back.label} onPress={back.onPress} /> : null}
        {search && (open || typed) ? <SearchLine search={search} autoFocus={open} onClose={() => setOpen(false)} /> : (
          <>
            <TabCapsule tabs={head.tabs} value={head.value} onChange={head.choose} label={head.title} />
            <View style={st.grow} pointerEvents="none" />
            {search ? <RoundButton kind="glass" size={HEADER.height} icon="magnifying_glass-regular" label={search.field.label} onPress={() => setOpen(true)} /> : null}
          </>
        )}
      </View>
    </View>
  );
}

function SearchLine({ search, autoFocus, onClose }: { search: NonNullable<PageHead["search"]>; autoFocus: boolean; onClose: () => void }) {
  const { t } = useTranslation("extensionViews");
  const still = useReducedMotion();
  const { field, change } = search;
  const [text, setText] = useState(textOf(field.value));
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const type = (next: string) => {
    setText(next);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => change(next.trim()), field.debounceMs ?? 250);
  };
  const close = () => { clearTimeout(timer.current); if (text) change(""); onClose(); };
  return (
    <Animated.View entering={still ? undefined : FadeIn.duration(160)} style={st.search}>
      <SearchField value={text} onChange={type} autoFocus={autoFocus} placeholder={field.placeholder ?? field.label} clearLabel={t("clear")} style={st.field} />
      <RoundButton kind="glass" size={HEADER.height} icon="x-bold" label={t("close")} onPress={close} />
    </Animated.View>
  );
}

const st = StyleSheet.create({
  wrap: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20, justifyContent: "flex-end", paddingBottom: HEADER.foot },
  row: { flexDirection: "row", alignItems: "center", gap: 10 },
  grow: { flex: 1 },
  search: { flex: 1, flexDirection: "row", alignItems: "center", gap: 10 },
  field: { flex: 1, height: HEADER.height, paddingLeft: 16 },
});
