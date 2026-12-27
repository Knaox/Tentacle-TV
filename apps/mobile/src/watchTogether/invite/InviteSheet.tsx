import { memo, useCallback, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtInvitableUser } from "@tentacle-tv/core/generated/WtInvitableUser";
import type { WtInviteCandidate } from "@tentacle-tv/core/generated/WtInviteCandidate";
import { Bone, Button, EmptyLine, Face, Gutter, Icon, Lines, Press, SearchField, Title, Txt } from "@/kit";
import { Sheet, SheetScroll, toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { askRoom, doInRoom } from "../session/roomDoor";

/** Au-delà, on cherche un nom ; en deçà, tout se voit. */
const SEARCH_FROM = 8;
/** La recherche attend que le doigt se taise. */
const TYPING_MS = 250;
/** Qui est en ligne change pendant qu'on regarde. */
const AGAIN_MS = 30_000;

/** INVITER : ceux qu'on peut inviter, en ligne d'abord ; on en coche un ou plusieurs, l'invitation leur arrive tout de suite. */
export const InviteSheet = memo(function InviteSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useTranslation("watchTogether");
  return (
    <Sheet visible={visible} onClose={onClose} label={t("inviteTitle")}>
      <Invite onClose={onClose} />
    </Sheet>
  );
});

/** Montée avec la feuille : rien ne se demande tant qu'on ne l'ouvre pas. */
function Invite({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation("watchTogether");
  const [query, setQuery] = useState("");
  const [people, setPeople] = useState<readonly WtInviteCandidate[] | null>(null);
  const [many, setMany] = useState(false);
  const [failed, setFailed] = useState(false);
  const [chosen, setChosen] = useState<ReadonlyMap<string, WtInvitableUser>>(new Map());
  const [sending, setSending] = useState(false);

  const load = useCallback(async (words: string, alive: () => boolean) => {
    const reply = await askRoom({ type: "inviteCandidates", query: words });
    if (!alive()) return;
    setFailed(!reply.ok);
    if (!reply.ok) return;
    setPeople(reply.data);
    if (!words) setMany(reply.data.length > SEARCH_FROM);
  }, []);
  useEffect(() => {
    let here = true;
    const alive = () => here;
    const first = setTimeout(() => void load(query, alive), query ? TYPING_MS : 0);
    const again = setInterval(() => void load(query, alive), AGAIN_MS);
    return () => { here = false; clearTimeout(first); clearInterval(again); };
  }, [query, load]);

  const toggle = useCallback((user: WtInvitableUser) => {
    haptic("select");
    setChosen((was) => {
      const next = new Map(was);
      if (!next.delete(user.id)) next.set(user.id, user);
      return next;
    });
  }, []);
  const send = async () => {
    setSending(true);
    const sent = await doInRoom({ type: "sessionInvite", users: [...chosen.values()] });
    setSending(false);
    if (!sent) return;
    toast({ text: t("invitesSent", { count: chosen.size }), icon: "check-bold" });
    onClose();
  };

  return (
    <>
      <SheetScroll>
        <Title size="card">{t("inviteTitle")}</Title>
        {many || query ? <View style={st.search}><SearchField value={query} onChange={setQuery} placeholder={t("searchUsers")} clearLabel={t("common:clearSearch")} /></View> : <View style={st.gap} />}
        {failed ? <EmptyLine title={t("errorGeneric")} /> : people === null ? [0, 1, 2].map((rank) => <Bone key={rank} height={48} radius={14} rank={rank} style={st.bone} />)
          : people.length === 0 ? <EmptyLine title={t("noUsersFound")} />
          : <Lines>{people.map((person) => <Person key={person.user.id} person={person} on={chosen.has(person.user.id)} onToggle={toggle} />)}</Lines>}
      </SheetScroll>
      {/* Le geste reste sous le pouce, la liste défile derrière. */}
      <Gutter style={st.foot}>
        <Button kind="action" wide busy={sending} disabled={chosen.size === 0} onPress={() => void send()}>
          {chosen.size > 0 ? t("sendInvitesCount", { count: chosen.size }) : t("sendInvites")}
        </Button>
      </Gutter>
    </>
  );
}

const Person = memo(function Person({ person, on, onToggle }: { person: WtInviteCandidate; on: boolean; onToggle: (user: WtInvitableUser) => void }) {
  const { t } = useTranslation("watchTogether");
  const { user, invited, face } = person;
  const note = invited ? t("alreadyInvited") : t(user.isOnline ? "online" : "offline");
  return (
    <Press
      role="checkbox" label={`${user.name}, ${note}`} state={{ checked: on }} disabled={invited} scale={0.985}
      onPress={() => onToggle(user)} style={st.person} testID={`wt-invite-user-${user.id}`}
    >
      <Face picture={face.photo} name={user.name} size={44} selected={on} />
      <View style={st.words}>
        <Txt kind="row" lines={1}>{user.name}</Txt>
        <Txt kind="note" tone={user.isOnline && !invited ? "ok" : "ink3"} lines={1}>{note}</Txt>
      </View>
      {invited ? null : <Icon name={on ? "check_circle-fill" : "plus-bold"} size={on ? 26 : 18} tone={on ? "key" : "ink3"} />}
    </Press>
  );
});

const st = StyleSheet.create({
  gap: { height: 10 },
  search: { marginTop: 14, marginBottom: 8 },
  bone: { marginVertical: 8 },
  person: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 64 },
  words: { flex: 1, minWidth: 0, gap: 2 },
  foot: { paddingTop: 8, paddingBottom: 20 },
});
