/** L'appui long sur un élément : ce qu'il est, son geste principal, ses bascules, puis tous les autres. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { ActionRow, NamedAction, OptionRow, Tag, Title, Txt, useLook } from "@/kit";
import { SheetScroll } from "@/kit/shell";
import { useTranslation } from "react-i18next";
import { actionIcon, iconOf, markOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { ActionRound } from "../nodes/ActionButton";
import { releaseItem, useHeldItem, type HeldItem } from "../pieces/heldItem";
import { ViewPicture } from "../pieces/ViewPicture";
import type { ViewAction } from "../types";
import { ScopedSheet } from "./ScopedSheet";

export const HeldSheet = memo(function HeldSheet() {
  const { pane } = useViewScope();
  const held = useHeldItem(pane);
  const [shown, setShown] = useState<HeldItem | null>(null);
  useEffect(() => { if (held) setShown(held); }, [held]);
  useEffect(() => releaseItem, []);
  const item = held ?? shown;
  const image = item?.image ?? null;
  const face = useLook({ id: image ? `held:${image}` : "", pictures: image ? [image] : [] });
  return (
    <ScopedSheet visible={held !== null} onClose={releaseItem} label={item?.title} face={image ? face : undefined}>
      {item ? <SheetScroll><Body item={item} /></SheetScroll> : null}
    </ScopedSheet>
  );
});

function Body({ item }: { item: HeldItem }) {
  const { act } = useViewScope();
  const { t } = useTranslation("extensionViews");
  const { title, note, image, badges, open, primary, actions, at, from } = item;
  const run = (action: ViewAction) => () => { releaseItem(); act(action, { at, from: action === open ? from : undefined }); };
  const marks = actions.filter((action) => markOf(action));
  const others = actions.filter((action) => !markOf(action));
  // Une icône à chaque ligne, ou à aucune : sinon leurs mots ne s'alignent pas.
  const drawn = [...(primary ? [primary] : []), ...others].every((action) => actionIcon(action));
  return (
    <>
      <View style={st.head}>
        {image ? <ViewPicture image={image} name={title} style={st.poster} /> : null}
        <View style={st.words}>
          <Title size="card" lines={3}>{title}</Title>
          {note ? <Txt kind="note" tone="ink2" lines={3}>{note}</Txt> : null}
          {badges.length > 0 ? <View style={st.badges}>{badges.map((badge) => <Tag key={badge.label} tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag>)}</View> : null}
        </View>
      </View>
      {primary ? <OptionRow title={primary.label} icon={drawn ? actionIcon(primary) : undefined} disabled={primary.disabled} onPress={run(primary)} /> : null}
      {open ? <OptionRow title={open.label === title ? t("openPage") : open.label} icon={drawn ? "info-regular" : undefined} onPress={run(open)} /> : null}
      {others.map((action) => <OptionRow key={action.id} title={action.label} icon={drawn ? actionIcon(action) : undefined} danger={action.tone === "danger"} disabled={action.disabled} onPress={run(action)} />)}
      {marks.length > 0 ? (
        <View style={st.marks}><ActionRow>{marks.map((action) => <NamedAction key={action.id} name={action.label}><ActionRound action={action} at={at} size={54} /></NamedAction>)}</ActionRow></View>
      ) : null}
    </>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", gap: 16, alignItems: "flex-end", marginBottom: 14 },
  poster: { width: 92 },
  words: { flex: 1, minWidth: 0, gap: 5 },
  badges: { flexDirection: "row", flexWrap: "wrap", gap: 6, marginTop: 3 },
  marks: { marginTop: 16, paddingHorizontal: 34 },
});
