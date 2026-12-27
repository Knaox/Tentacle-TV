import { memo, useCallback, useRef, useState } from "react";
import { StyleSheet, View, type FlatList, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { WtChatView } from "@tentacle-tv/core/generated/WtChatView";
import type { WtThreadRow } from "@tentacle-tv/core/generated/WtThreadRow";
import { Button, Divider, EmptyLine, Txt } from "@/kit";
import { SheetGuard, useSheetScroll } from "@/kit/shell";
import { ChatLine } from "./ChatLine";

/** À tant de points du bas, on suit la conversation ; plus haut, on relit, et rien ne nous y arrache. */
const AT_END = 60;

/** Le fil, rangé en suites par le moteur. Il reste en bas tant qu'on y est ; sinon une pilule compte ce qui arrive. */
export const ChatThread = memo(function ChatThread({ chat, sheet }: { chat: WtChatView | null; sheet?: boolean }) {
  const { t } = useTranslation("watchTogether");
  const list = useRef<FlatList<WtThreadRow>>(null);
  const following = useRef(true);
  const [away, setAway] = useState(false);
  /** Le dernier message vu en bas. */
  const [seen, setSeen] = useState<string | null>(null);
  const rows = chat?.rows ?? [];
  const last = rows[rows.length - 1];
  const from = away && seen ? rows.findIndex((row) => row.message.id === seen) : -1;
  const fresh = from < 0 ? 0 : rows.slice(from + 1).filter((row) => !row.isSelf).length;

  const toEnd = useCallback((animated: boolean) => list.current?.scrollToEnd({ animated }), []);
  const settle = useCallback(({ nativeEvent: { contentOffset, contentSize, layoutMeasurement } }: NativeSyntheticEvent<NativeScrollEvent>) => {
    const end = contentSize.height - layoutMeasurement.height - contentOffset.y < AT_END;
    following.current = end;
    setAway(!end);
    setSeen((was) => (end ? null : was ?? last?.message.id ?? null));
  }, [last]);
  // Un message de plus, le clavier, un tiroir : en bas, on y reste ; et le mien ramène toujours en bas.
  const grew = useCallback(() => { if (following.current || last?.isSelf) toEnd(true); }, [toEnd, last]);
  const resized = useCallback(() => { if (following.current) toEnd(false); }, [toEnd]);

  const onSheetScroll = useSheetScroll();
  const thread = (
    <Animated.FlatList
      ref={list}
      data={rows}
      keyExtractor={(row) => row.message.id}
      renderItem={({ item }) => (
        <>
          {item.message.id === chat?.firstUnreadId ? <NewMark /> : null}
          <ChatLine row={item} />
        </>
      )}
      extraData={chat?.firstUnreadId}
      onScroll={sheet ? onSheetScroll : undefined}
      scrollEventThrottle={16}
      onScrollEndDrag={settle}
      onMomentumScrollEnd={settle}
      onContentSizeChange={grew}
      onLayout={resized}
      keyboardShouldPersistTaps="handled"
      bounces={!sheet}
      overScrollMode="never"
      showsVerticalScrollIndicator={false}
      style={st.list}
      contentContainerStyle={rows.length === 0 ? st.empty : st.content}
      ListEmptyComponent={<EmptyLine title={t("chatQuiet")} text={t("chatQuietHint")} />}
    />
  );
  return (
    <View style={st.thread}>
      {sheet ? <SheetGuard>{thread}</SheetGuard> : thread}
      {away ? (
        <View pointerEvents="box-none" style={st.jump}>
          <Button kind="glass" size="small" icon="arrow_down-regular" onPress={() => { following.current = true; setAway(false); setSeen(null); toEnd(true); }}>
            {fresh > 0 ? t("chatJump", { count: fresh }) : t("chatJumpLatest")}
          </Button>
        </View>
      ) : null}
    </View>
  );
});

function NewMark() {
  const { t } = useTranslation("watchTogether");
  return <View style={st.mark}><Divider style={st.grow} /><Txt kind="cardNote" tone="key">{t("chatNewDivider")}</Txt><Divider style={st.grow} /></View>;
}

const st = StyleSheet.create({
  thread: { flex: 1, minHeight: 0 },
  list: { flex: 1 },
  // Peu de messages : ils se tiennent en bas, près de la saisie.
  content: { flexGrow: 1, justifyContent: "flex-end", paddingTop: 12, paddingBottom: 4 },
  empty: { flexGrow: 1, justifyContent: "center" },
  jump: { position: "absolute", left: 0, right: 0, bottom: 6, alignItems: "center" },
  mark: { flexDirection: "row", alignItems: "center", gap: 10, marginVertical: 8 },
  grow: { flex: 1, alignSelf: "center" },
});
