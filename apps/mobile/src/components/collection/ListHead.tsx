/** La tête d'une liste : son nom, ses nombres, ses gestes. */
import { memo, useRef, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { UserList } from "@tentacle-tv/core/generated/UserList";
import { GiantTitle, RoundButton, Txt, useKitSize } from "@/kit";
import { useShareList } from "./useShareList";

export const ListHead = memo(function ListHead({ list, name, facts, lead, onFilters, bare }: {
  list: UserList;
  name: string;
  /** « 7 titres, 8 h 57 » ; vide tant qu'on ne sait pas : la ligne garde sa place. */
  facts: string;
  /** Le geste principal, à gauche des boutons ronds. */
  lead?: ReactNode;
  onFilters: () => void;
  /** Rien dans la liste : son nom suffit. */
  bare?: boolean;
}) {
  const { t } = useTranslation(["common", "mue"]);
  const from = useRef<View>(null);
  const { pad } = useKitSize();
  const sharing = useShareList(list, from);
  return (
    <View>
      <GiantTitle size="page">{name}</GiantTitle>
      <Txt tone="ink2" num style={st.facts}>{facts || " "}</Txt>
      {bare ? null : (
        <View style={st.actions}>
          {lead ? <View style={pad ? undefined : st.lead}>{lead}</View> : null}
          {sharing ? <View ref={from} collapsable={false}><RoundButton icon="share_network-regular" busy={sharing.busy} label={t(list === "watchlist" ? "common:shareMyList" : "common:shareMyFavorites")} onPress={sharing.share} /></View> : null}
          <RoundButton icon="funnel-regular" label={t("common:sortAndFilter")} onPress={onFilters} />
        </View>
      )}
    </View>
  );
});

const st = StyleSheet.create({
  facts: { marginTop: 10 },
  actions: { flexDirection: "row", gap: 10, marginTop: 20 },
  lead: { flex: 1 },
});
