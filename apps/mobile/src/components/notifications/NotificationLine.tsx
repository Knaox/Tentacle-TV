import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { Dot, Icon, Press, SwipeRow, Tag, Txt } from "@/kit";
import { useSwipeRow } from "@/kit/motion";
import { haptic } from "@/utils/haptics";
import { NotificationTile, TONES } from "./NotificationTile";
import { agoText, titleText } from "./notificationText";

interface NotificationLineProps {
  row: NotificationRow;
  /** On choisit des lignes : `undefined`, non. */
  picked?: boolean;
  onOpen: (row: NotificationRow) => void;
  onPick: (id: string) => void;
  onHold: (id: string) => void;
  onRead: (id: string) => void;
  onRemove: (id: string) => void;
}

/**
 * Une notification : de quoi elle parle, ce qu'elle dit, son état et quand. Un appui l'ouvre ; glissée à droite elle est lue,
 * à gauche elle s'en va ; un appui long commence une sélection. Chaque geste a son action pour VoiceOver.
 */
export const NotificationLine = memo(function NotificationLine({ row, picked, onOpen, onPick, onHold, onRead, onRemove }: NotificationLineProps) {
  const { t, i18n } = useTranslation(["notifications", "tickets"]);
  const choosing = picked !== undefined;
  const { id, read, state, displayBody } = row;
  const swipe = useSwipeRow({ onLeft: () => onRemove(id), removesLeft: true, onRight: read ? undefined : () => onRead(id), enabled: !choosing });
  const title = titleText(row.displayTitle, t);
  const ago = agoText(row.ago, t, i18n.language);
  const actions = choosing ? undefined : [...(read ? [] : [{ name: "read", label: t("markRead") }]), { name: "remove", label: t("delete") }];
  return (
    <View
      accessible accessibilityRole={choosing ? "checkbox" : "button"} accessibilityState={choosing ? { checked: picked } : undefined}
      accessibilityLabel={[read ? null : t("unreadA11y"), title, displayBody, state ? t(state.labelKey) : null, ago].filter(Boolean).join(", ")}
      accessibilityActions={actions} onAccessibilityTap={() => (choosing ? onPick(id) : onOpen(row))}
      onAccessibilityAction={({ nativeEvent: { actionName } }) => (actionName === "read" ? onRead(id) : onRemove(id))}
    >
      <SwipeRow clear swipe={swipe} leftIcon="check-bold">
        <Press
          scale={0.985} onPress={() => { if (choosing) { haptic("select"); onPick(id); } else onOpen(row); }}
          onLongPress={choosing ? undefined : () => { haptic("longPress"); onHold(id); }} style={st.row}
        >
          {choosing ? <View style={st.check}><Icon name={picked ? "check_circle-fill" : "circle_dashed-regular"} size={24} tone={picked ? "key" : "ink3"} /></View> : null}
          <NotificationTile row={row} />
          <View style={st.words}>
            <Txt kind="row" tone={read ? "ink2" : "ink"} lines={3}>{title}</Txt>
            {displayBody ? <Txt kind="note" tone="ink3" lines={2}>{displayBody}</Txt> : null}
            <View style={st.foot}>
              {state ? <Tag tone={TONES[state.tone]?.tag}>{t(state.labelKey)}</Tag> : null}
              <Txt kind="cardNote" tone="ink3">{ago}</Txt>
            </View>
          </View>
          {read ? null : <Dot />}
        </Press>
      </SwipeRow>
    </View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 72, paddingVertical: 10 },
  check: { width: 26, alignItems: "center" },
  words: { flex: 1, minWidth: 0, gap: 3 },
  foot: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", gap: 8, marginTop: 2 },
});
