/** Une sortie dans un fil : son affiche, son nom, son heure, où elle en est. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { Press, Tag, Title, Txt } from "@/kit";
import { iconOf, saidOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { originOf } from "../pieces/ViewCard";
import { ViewPicture } from "../pieces/ViewPicture";
import type { ViewCalendarEvent } from "../types";

export function useEventPress(event: ViewCalendarEvent, at: string) {
  const { act, aim, pluginId } = useViewScope();
  const { open, subject } = event;
  const press = useCallback(() => {
    if (open) act(open, { at: `${at}/${event.id}`, from: { seed: { title: event.title, image: event.image?.url, backdrop: event.backdrop?.url, note: event.subtitle, badges: event.badges }, subject } });
  }, [open, act, at, event, subject]);
  return { touch: open ? () => aim(open, event.image?.url) : undefined, press: open ? press : undefined, origin: originOf(pluginId, open, subject), label: [event.time, event.title, event.subtitle, saidOf(event.badges)].filter(Boolean).join(", ") };
}

export const EventLine = memo(function EventLine({ event, at }: { event: ViewCalendarEvent; at: string }) {
  const { touch, press, origin, label } = useEventPress(event, at);
  return (
    <Press label={label} scale={0.985} onPressIn={touch} onPress={press} style={st.line}>
      <ViewPicture image={event.image?.url} name={event.title} radius={10} origin={origin} style={st.poster} />
      <View style={st.words}>
        <Title size="item" lines={2}>{event.title}</Title>
        <Txt kind="note" tone="ink3" lines={2}>{event.time ? <Txt kind="note" tone="key" num>{event.time}  </Txt> : null}{event.subtitle}</Txt>
        {event.badges.length > 0 ? <View style={st.badges}>{event.badges.map((badge) => <Tag key={badge.label} tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag>)}</View> : null}
      </View>
    </Press>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 14, paddingVertical: 8 },
  poster: { width: 62 },
  words: { flex: 1, minWidth: 0, gap: 3 },
  badges: { flexDirection: "row", flexWrap: "wrap", gap: 6, marginTop: 5 },
});
