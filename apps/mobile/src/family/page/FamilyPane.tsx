/**
 * Le CONTENU de la page « Famille », sans son cadre : « Gérer les profils » d'Octave le pose dans la sienne. Une seule
 * demande au moteur (`familyPage`) : l'écran ne sait ni les rôles, ni les limites, ni ce que le serveur a coupé.
 */
import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import type { FamilyPage } from "@tentacle-tv/core/generated/FamilyPage";
import { Bone, Button, Message, SkinProvider, Txt } from "@/kit";
import { useFamilyPage } from "../useFamilyPage";
import { FamilyAccount } from "./FamilyAccount";
import { FamilyGrowth } from "./FamilyGrowth";
import { FamilyInvitations } from "./FamilyInvitations";
import { FamilyPeople } from "./FamilyPeople";
import { FamilyPinAdvice } from "./FamilyPinAdvice";
import { useFamilyWords } from "./familyWords";

export function FamilyPane({ onGone }: { onGone: () => void }) {
  return <SkinProvider><FamilyBody onGone={onGone} /></SkinProvider>;
}

/** `onGone` : la page n'a rien à montrer (ce serveur n'a pas de Famille, ou rien à y faire) ; à l'hôte de partir. */
export function FamilyBody({ onGone }: { onGone: () => void }) {
  const { t, refusal } = useFamilyWords();
  const family = useFamilyPage();
  const gone = family.status === "ready" && (family.data === null || family.data?.empty === true);
  useEffect(() => { if (gone) onGone(); }, [gone, onGone]);

  if (family.status === "refused") return <Refused code={family.code ?? ""} say={refusal} title={t("familyWeb:loadError")} retry={t("familyWeb:retry")} onRetry={() => void family.reload()} />;
  if (family.status === "loading" || !family.data || gone) return <Waiting />;
  return <Content page={family.data} />;
}

function Content({ page }: { page: FamilyPage }) {
  const { t } = useFamilyWords();
  // Les visages montrés : une invitation en attente prend une place, elle n'est pas encore un profil.
  const guests = page.people.filter((person) => person.kind === "guest").length;
  const head = !page.joined
    ? t(page.direct ? "familyDirect:foundCaption" : "familyWeb:owned.emptyBody")
    : [
      page.ownerName ? t("familyWeb:shared.titleMember", { owner: page.ownerName }) : null,
      t("familyMobile:page.profiles", { count: page.people.length }), guests > 0 ? t("familyMobile:page.guests", { count: guests }) : null,
    ].filter(Boolean).join(", ");
  return (
    <View style={st.page}>
      <Txt tone="ink2" style={st.lead}>{head}</Txt>
      {page.ownPin?.advised ? <FamilyPinAdvice /> : null}
      <FamilyInvitations page={page} />
      <FamilyPeople page={page} />
      <FamilyGrowth page={page} />
      {page.notes.length > 0 ? (
        <View style={st.notes}>
          {page.notes.map((key) => <Txt key={key} kind="note" tone="ink3">{t(key, { owner: page.ownerName ?? "" })}</Txt>)}
        </View>
      ) : null}
      <FamilyAccount page={page} />
    </View>
  );
}

function Refused({ code, say, title, retry, onRetry }: { code: string; say: (code: string) => Promise<string>; title: string; retry: string; onRetry: () => void }) {
  const text = useSaid(code, say);
  // La règle a parlé (un invité, un membre) : redemander ne changerait rien.
  const final = code.startsWith("family.");
  return (
    <Message art="sad" title={title} text={text} style={st.message}>
      {final ? null : <Button kind="action" wide icon="arrow_clockwise-bold" onPress={onRetry}>{retry}</Button>}
    </Message>
  );
}

/** La place des visages, le temps de la première lecture : rien ne saute à l'arrivée. */
function Waiting() {
  return (
    <View style={st.waiting} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Bone width="56%" height={18} radius={9} />
      <View style={st.faces}>{[0, 1, 2].map((i) => <Bone key={i} height={104} radius={22} rank={i} style={st.face} />)}</View>
    </View>
  );
}

function useSaid(code: string, say: (code: string) => Promise<string>): string {
  const [text, setText] = useState("");
  useEffect(() => {
    let gone = false;
    void say(code).then((said) => { if (!gone) setText(said); });
    return () => { gone = true; };
  }, [code, say]);
  return text;
}

const st = StyleSheet.create({
  page: { marginTop: 10 },
  lead: { maxWidth: 560 },
  notes: { marginTop: 18, gap: 8, maxWidth: 620 },
  message: { marginTop: 24 },
  waiting: { marginTop: 16, gap: 24 },
  faces: { flexDirection: "row", gap: 12 },
  face: { flex: 1, maxWidth: 180 },
});
