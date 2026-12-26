import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import type { FamilyPage } from "@tentacle-tv/core/generated/FamilyPage";
import type { FamilyPagePerson } from "@tentacle-tv/core/generated/FamilyPagePerson";
import { Icon, Press, Txt, useGrid, useKitSize, useSkin } from "@/kit";
import { ProfileFace } from "../face/ProfileFace";
import { useFamilyWords } from "./familyWords";
import { GuestSheet } from "./GuestSheet";
import { PersonSheet } from "./PersonSheet";

/** Toute la famille en grands visages : le propriétaire, les membres, les invités ; puis de quoi en ajouter un. */
export function FamilyPeople({ page }: { page: FamilyPage }) {
  const { t } = useFamilyWords();
  const { pad, wide } = useKitSize();
  const { cell, gap, rowGap } = useGrid({ columns: pad ? (wide ? 6 : 4) : 3, gap: 12, rowGap: 18 });
  const [open, setOpen] = useState<FamilyPagePerson | null>(null);
  const [adding, setAdding] = useState(false);
  const close = useCallback(() => setOpen(null), []);
  const { addGuest } = page;
  if (page.people.length === 0 && !addGuest.shown) return null;
  return (
    <>
      <View style={[st.grid, { columnGap: gap, rowGap }]}>
        {page.people.map((person) => <Person key={person.userId} person={person} size={cell} onOpen={setOpen} />)}
        {addGuest.shown ? <Add size={cell} title={t("familyMobile:page.add")} note={t("familyMobile:page.addGuest")} label={t("familyWeb:owned.addGuest")} disabled={addGuest.blocked !== null} onPress={() => setAdding(true)} /> : null}
      </View>
      {addGuest.shown && addGuest.blocked && page.direct ? <Txt kind="note" tone="ink3" style={st.why}>{t(addGuest.blocked)}</Txt> : null}
      <PersonSheet person={open} direct={page.direct} onClose={close} />
      <GuestSheet visible={adding} colors={page.guestColors} onClose={() => setAdding(false)} />
    </>
  );
}

const Person = memo(function Person({ person, size, onOpen }: { person: FamilyPagePerson; size: number; onOpen: (person: FamilyPagePerson) => void }) {
  const { t, caption } = useFamilyWords();
  const said = person.own ? t("familyMobile:page.you", { role: caption(person.caption) }) : caption(person.caption);
  const content = (
    <>
      <ProfileFace name={person.name} photoUrl={person.photoUrl} stops={person.colorStops} size={size} radius={22} />
      <View style={st.name}>
        <Txt kind="card" lines={1} style={st.grow}>{person.name}</Txt>
        {person.hasPin ? <Icon name="lock-fill" size={12} tone="ink3" /> : null}
      </View>
      <Txt kind="cardNote" tone="ink3" lines={2}>{said}</Txt>
    </>
  );
  const label = [person.name, said, person.hasPin ? t("familyWeb:owned.pinOn") : null].filter(Boolean).join(", ");
  if (!person.opens) return <View style={{ width: size }} accessible accessibilityLabel={label}>{content}</View>;
  return <Press testID={`family-${person.userId}`} label={label} hint={t("familyMobile:openProfileHint")} onPress={() => onOpen(person)} style={{ width: size }}>{content}</Press>;
});

function Add({ size, title, note, label, disabled, onPress }: { size: number; title: string; note: string; label: string; disabled: boolean; onPress: () => void }) {
  const { styles } = useSkin();
  return (
    <Press testID="family-add" label={label} disabled={disabled} onPress={onPress} style={{ width: size }}>
      <Animated.View style={[st.add, { width: size, height: size }, styles.fill.fill]}><Icon name="plus-bold" size={24} /></Animated.View>
      <View style={st.name}><Txt kind="card" lines={1}>{title}</Txt></View>
      <Txt kind="cardNote" tone="ink3" lines={2}>{note}</Txt>
    </Press>
  );
}

const st = StyleSheet.create({
  grid: { flexDirection: "row", flexWrap: "wrap", marginTop: 22 },
  name: { flexDirection: "row", alignItems: "center", gap: 6, marginTop: 8 },
  grow: { flexShrink: 1 },
  add: { borderRadius: 22, alignItems: "center", justifyContent: "center" },
  why: { marginTop: 14 },
});
