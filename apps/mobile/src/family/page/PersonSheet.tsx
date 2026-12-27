/** LA FICHE d'un profil de la famille : ce qui se règle d'ici, puis ce qui se dit seulement. Tout vient de `familyPerson`. */
import { useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { FamilyPagePerson } from "@tentacle-tv/core/generated/FamilyPagePerson";
import type { FamilyPersonSheet } from "@tentacle-tv/core/generated/FamilyPersonSheet";
import { Bone, Lines, Row, SwitchRow, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { AvatarGallerySheet } from "@/avatars/gallery/AvatarGallerySheet";
import type { PhotoTarget } from "@/avatars/photoTarget";
import { ProfileFace } from "../face/ProfileFace";
import type { FamilyIntent } from "../askFamily";
import { useConfirm } from "./ConfirmSheet";
import { useFamilyWords } from "./familyWords";
import { PersonAges, PersonLibraries, PersonSummary } from "./PersonLimits";
import { PinSheet } from "./PinSheet";
import { useFamilyGesture } from "./useFamilyGesture";

interface PersonSheetProps {
  person: FamilyPagePerson | null;
  direct: boolean;
  onClose: () => void;
}

export function PersonSheet({ person, direct, onClose }: PersonSheetProps) {
  // La fiche garde son sujet pendant qu'elle s'en va.
  const [kept, setKept] = useState(person);
  useEffect(() => { if (person) setKept(person); }, [person]);
  return (
    <Sheet visible={person !== null} onClose={onClose} label={kept?.name}>
      {kept ? <SheetScroll><PersonBody person={kept} direct={direct} onClose={onClose} /></SheetScroll> : null}
    </Sheet>
  );
}

function PersonBody({ person, direct, onClose }: { person: FamilyPagePerson; direct: boolean; onClose: () => void }) {
  const { t, caption, day } = useFamilyWords();
  const sheet = useCoreQuery({ domain: "family", type: "familyPerson", userId: person.userId } as const);
  // Retiré ailleurs pendant qu'on le regarde : sa fiche n'a plus lieu d'être.
  const gone = sheet.status === "ready" && sheet.data === null;
  useEffect(() => { if (gone) onClose(); }, [gone, onClose]);
  const shown = sheet.data?.person ?? person;
  const facts = [
    caption(shown.caption), shown.sinceMs === null ? null : t("familyMobile:page.since", { date: day(shown.sinceMs) }),
    shown.createdByName ? t("familyMobile:page.addedBy", { name: shown.createdByName }) : null,
  ].filter(Boolean).join(", ");
  return (
    <>
      <View style={st.head}>
        <ProfileFace name={shown.name} photoUrl={shown.photoUrl} stops={shown.colorStops} size={96} radius={22} />
        <View style={st.words}>
          <Title size="card">{shown.name}</Title>
          <Txt kind="note" tone="ink3">{facts}</Txt>
        </View>
      </View>
      {sheet.data ? <Settings sheet={sheet.data} direct={direct} onClose={onClose} />
        : sheet.status === "refused" ? <Txt tone="bad">{t("familyWeb:loadError")}</Txt>
        : <Bone height={132} radius={22} />}
    </>
  );
}

type RightIntent = Extract<FamilyIntent, { type: "familySetRight" }>;

function Settings({ sheet, direct, onClose }: { sheet: FamilyPersonSheet; direct: boolean; onClose: () => void }) {
  const { t } = useFamilyWords();
  const { person } = sheet;
  const { userId, name, photoUrl, colorStops } = person;
  const [pin, setPin] = useState(false);
  const [dressing, setDressing] = useState(false);
  const { ask, sheet: confirm } = useConfirm();
  const remove = useFamilyGesture({ onDone: onClose });
  const right = useFamilyGesture<RightIntent>({
    show: ({ right: changed, on }, cache) => cache.patch({ domain: "family", type: "familyPerson", userId }, (view) => (
      view && { ...view, rights: view.rights.map((row) => (row.right === changed ? { ...row, on } : row)) }
    )),
  });
  const guest = person.kind === "guest";
  const target = useMemo<PhotoTarget>(() => ({ kind: "guest", userId, name, photoUrl, stops: colorStops }), [userId, name, photoUrl, colorStops]);
  const hide = useCallback(() => setPin(false), []);
  const undress = useCallback(() => setDressing(false), []);
  const askRemove = () => ask({
    title: t(guest ? "familyWeb:confirm.deleteGuestTitle" : "familyWeb:confirm.removeTitle", { name }),
    text: t(!guest ? "familyWeb:confirm.removeBody" : direct ? "familyDirect:removeGuestConfirm" : "familyWeb:confirm.deleteGuestBody"),
    action: t(guest ? "familyWeb:confirm.deleteGuestAction" : "familyWeb:confirm.removeAction"),
    run: () => remove.run({ domain: "family", type: "familyRemove", userId, guest }),
  });
  return (
    <>
      {sheet.rights.length > 0 || sheet.pin !== null || sheet.canDress ? (
        <View>
          <Lines>
          {sheet.canDress ? <Row title={t("profile:changePhoto")} onPress={() => setDressing(true)} testID="person-photo" /> : null}
          {sheet.pin !== null ? <Row title={t("familyWeb:owned.setPin")} value={t(sheet.pin ? "familyMobile:page.pinActive" : "familyMobile:page.pinNone")} onPress={() => setPin(true)} testID="person-pin" /> : null}
          {sheet.rights.map((row) => (
            <SwitchRow
              key={row.right} title={t(row.labelKey)} note={t(row.hintKey)} on={row.on} disabled={row.blocked}
              onChange={(on) => void right.run({ domain: "family", type: "familySetRight", userId, right: row.right, on })}
            />
          ))}
          </Lines>
        </View>
      ) : null}
      {sheet.ages ? <PersonAges userId={userId} ages={sheet.ages} /> : null}
      {sheet.libraries ? <PersonLibraries userId={userId} libraries={sheet.libraries} /> : null}
      <PersonSummary sheet={sheet} />
      {sheet.canRemove ? <View style={st.last}><Row title={t(guest ? "familyWeb:confirm.deleteGuestAction" : "familyWeb:confirm.removeAction")} danger plain onPress={askRemove} testID="person-remove" /></View> : null}
      <PinSheet visible={pin} hasPin={sheet.pin === true} guest={target.kind === "guest" ? { userId, name } : undefined} onClose={hide} />
      <AvatarGallerySheet visible={dressing} target={target} onClose={undress} />
      {confirm}
    </>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 16, marginBottom: 22 },
  words: { flex: 1, gap: 4 },
  last: { marginTop: 24 },
});
