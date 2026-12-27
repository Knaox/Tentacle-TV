import { memo, useCallback } from "react";
import { StyleSheet, useWindowDimensions, View } from "react-native";
import Animated, { LinearTransition } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { NotificationPeriod } from "@tentacle-tv/core/generated/NotificationPeriod";
import { Bone, Button, Caption, Gutter, Icon, Spinner, Title, Txt, useGutters, type IconName } from "@/kit";
import { TIME } from "@/kit/motion";
import { Sheet, SheetGuard, useSheetFoot, useSheetScroll } from "@/kit/shell";
import { NotificationHead } from "./NotificationHead";
import { NotificationLine } from "./NotificationLine";
import type { CenterLine } from "./centerRules";
import { useNotificationCenter } from "./useNotificationCenter";

const PERIODS: Record<NotificationPeriod, string> = { today: "groupToday", yesterday: "groupYesterday", week: "groupThisWeek", earlier: "groupEarlier" };
/** Une ligne partie, celles du dessous remontent. */
const CLOSE_UP = LinearTransition.duration(TIME.fade);

/** Le centre des notifications : une feuille de verre au pouce, un panneau de verre au bord droit d'une tablette. */
export const NotificationSheet = memo(function NotificationSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useTranslation("notifications");
  return (
    <Sheet visible={visible} onClose={onClose} placement="side" plain label={t("title")}>
      <Center open={visible} onClose={onClose} />
    </Sheet>
  );
});

function Center({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useTranslation("notifications");
  const c = useNotificationCenter({ open, onLeave: onClose });
  const { left, right } = useGutters();
  const onScroll = useSheetScroll();
  const foot = useSheetFoot();
  // La même hauteur vide, courte ou filtrée : changer de filtre ne déplace pas les filtres sous le doigt.
  const least = Math.round(useWindowDimensions().height * 0.42);
  const { picked, openOne, toggle, pick, markRead, remove } = c;
  const removeOne = useCallback((id: string) => remove([id]), [remove]);
  const renderItem = useCallback(({ item, index }: { item: CenterLine; index: number }) => ("row" in item ? (
    <NotificationLine
      row={item.row} picked={picked ? picked.has(item.row.id) : undefined}
      onOpen={openOne} onPick={toggle} onHold={pick} onRead={markRead} onRemove={removeOne}
    />
  ) : <View style={index === 0 ? st.first : null}><Caption>{t(PERIODS[item.period])}</Caption></View>), [t, picked, openOne, toggle, pick, markRead, removeOne]);
  return (
    <>
      <Gutter>
        <NotificationHead
          filter={c.filter} onFilter={c.setFilter} unread={c.unreadCount} shown={c.shown} picked={picked?.size ?? null}
          onMarkAll={c.markAll} onPick={pick} onPickAll={c.pickAll} onUnpick={c.unpick}
          onRemovePicked={() => { remove([...(picked ?? [])]); c.unpick(); }} onRemoveAll={() => remove(null)}
        />
      </Gutter>
      <SheetGuard>
        <Animated.FlatList
          data={c.lines} renderItem={renderItem} keyExtractor={({ key }) => key} itemLayoutAnimation={CLOSE_UP}
          onScroll={onScroll} scrollEventThrottle={1} bounces={false} overScrollMode="never" showsVerticalScrollIndicator={false}
          style={[st.list, { minHeight: least }]} contentContainerStyle={{ paddingLeft: left, paddingRight: right, paddingBottom: foot }}
          onEndReached={c.more} onEndReachedThreshold={0.6}
          ListFooterComponent={c.loadingMore ? <View style={st.more}><Spinner tone="ink3" /></View> : null}
          ListEmptyComponent={<Nothing center={c} />}
        />
      </SheetGuard>
    </>
  );
}

/** Rien à montrer : en attente, en panne, vide, ou tout est lu. */
function Nothing({ center: { center, filter, failure, loadingMore, reload, setFilter } }: { center: ReturnType<typeof useNotificationCenter> }) {
  const { t } = useTranslation("notifications");
  if (failure !== null) {
    return <Word icon="cloud_slash-regular" title={t("failedTitle")} text={t("failedHint")} action={t("updateRetry")} onAction={() => void reload()} />;
  }
  if (!center || loadingMore) {
    return <View style={st.waiting}>{[0, 1, 2, 3].map((rank) => <Bone key={rank} height={64} radius={14} rank={rank} />)}</View>;
  }
  if (filter === "unread") {
    return <Word icon="checks-regular" title={t("emptyUnreadTitle")} text={t("emptyUnreadHint")} action={t("showAll")} onAction={() => setFilter("all")} />;
  }
  return <Word icon="bell-regular" title={t("emptyTitle")} text={t("emptyHint")} />;
}

/** `Message` est à la taille d'une page : ici, la feuille a déjà son titre. */
function Word({ icon, title, text, action, onAction }: { icon: IconName; title: string; text: string; action?: string; onAction?: () => void }) {
  return (
    <View style={st.empty}>
      <Icon name={icon} size={34} tone="ink3" />
      <Title size="section">{title}</Title>
      <Txt tone="ink2">{text}</Txt>
      {action ? <Button size="small" onPress={onAction} style={st.action}>{action}</Button> : null}
    </View>
  );
}

const st = StyleSheet.create({
  list: { flexShrink: 1 },
  more: { alignItems: "center", paddingVertical: 16 },
  // Le nom d'une période s'écarte de ce qui précède ; la première suit les filtres.
  first: { marginTop: -12 },
  empty: { paddingTop: 34, gap: 10 },
  action: { alignSelf: "flex-start", marginTop: 8 },
  waiting: { gap: 10, paddingTop: 18 },
});
