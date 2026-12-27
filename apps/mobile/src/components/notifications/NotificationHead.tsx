import { memo, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, RoundButton, Segmented, Title, Txt } from "@/kit";
import { Menu, type MenuItem } from "@/kit/shell";
import type { NotificationFilter } from "./useNotificationCenter";

interface NotificationHeadProps {
  filter: NotificationFilter;
  onFilter: (filter: NotificationFilter) => void;
  unread: number;
  /** Le nombre de lignes montrées. */
  shown: number;
  /** Combien de lignes choisies ; `null` : on ne choisit pas. */
  picked: number | null;
  onMarkAll: () => void;
  onPick: () => void;
  onPickAll: () => void;
  onUnpick: () => void;
  onRemovePicked: () => void;
  onRemoveAll: () => void;
}

/** Le haut du centre, fixe : son nom et « ⋯ », ce qu'on montre, « Tout marquer comme lu ». En sélection, ce qu'on en fait. */
export const NotificationHead = memo(function NotificationHead(p: NotificationHeadProps) {
  const { t } = useTranslation("notifications");
  const more = useRef<View>(null);
  const [open, setOpen] = useState(false);
  /** « Tout supprimer » se confirme ici même : la question prend la place des filtres. */
  const [sure, setSure] = useState(false);
  const { onPick } = p;
  const items = useMemo<MenuItem[]>(() => [
    { key: "pick", icon: "list_checks-regular", title: t("select"), onPress: onPick },
    { key: "all", icon: "trash-regular", title: t("deleteAll"), danger: true, apart: true, onPress: () => setSure(true) },
  ], [t, onPick]);
  const filters = useMemo(() => [
    { key: "all" as const, label: t("filterAll") }, { key: "unread" as const, label: p.unread > 0 ? `${t("filterUnread")}, ${p.unread}` : t("filterUnread") },
  ], [t, p.unread]);

  if (p.picked !== null) {
    return (
      <View style={st.head}>
        <View style={st.line}>
          <View style={st.name}><Title size="card" lines={1}>{t("selected", { count: p.picked })}</Title></View>
          <Button size="small" onPress={p.onUnpick}>{t("cancel")}</Button>
        </View>
        <View style={st.tools}>
          <Button size="small" icon="checks-regular" onPress={p.onPickAll}>{p.picked === p.shown ? t("deselectAll") : t("selectAll")}</Button>
          <Button size="small" icon="trash-regular" disabled={p.picked === 0} onPress={p.onRemovePicked}>{t("delete")}</Button>
        </View>
      </View>
    );
  }
  return (
    <View style={st.head}>
      <View style={st.line}>
        <View style={st.name}><Title size="card" lines={1}>{t("title")}</Title></View>
        {p.shown > 0 ? <RoundButton ref={more} size={42} icon="dots_three-bold" label={t("moreActions")} onPress={() => setOpen(true)} /> : null}
      </View>
      {sure ? (
        <View style={st.sure}>
          <Txt tone="ink2">{t("confirmDeleteAll")}</Txt>
          <View style={st.tools}>
            <Button size="small" onPress={() => setSure(false)}>{t("cancel")}</Button>
            <Button size="small" icon="trash-regular" onPress={() => { setSure(false); p.onRemoveAll(); }}>{t("deleteAll")}</Button>
          </View>
        </View>
      ) : (
        <View style={st.tools}>
          <Segmented options={filters} value={p.filter} onChange={p.onFilter} label={t("filtersA11y")} style={st.filters} />
          {p.unread > 0 ? <Button size="small" kind="quiet" icon="checks-regular" onPress={p.onMarkAll} style={st.markAll}>{t("markAllReadFull")}</Button> : null}
        </View>
      )}
      <Menu anchor={more} visible={open} onClose={() => setOpen(false)} label={t("moreActions")} items={items} />
    </View>
  );
});

const st = StyleSheet.create({
  head: { paddingTop: 14, paddingBottom: 8, gap: 12 },
  line: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 42 },
  name: { flex: 1, minWidth: 0 },
  // Trop étroit pour les deux (375 points, texte agrandi) : « Tout marquer comme lu » passe à la ligne, entier.
  tools: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", columnGap: 10, rowGap: 8 },
  filters: { flexGrow: 1, minWidth: 190, maxWidth: 260 },
  markAll: { paddingHorizontal: 6, marginLeft: "auto" },
  sure: { gap: 10 },
});
