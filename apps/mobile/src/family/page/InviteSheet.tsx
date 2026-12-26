import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { FamilyGuestlistEntry } from "@tentacle-tv/core/generated/FamilyGuestlistEntry";
import { Button, EmptyLine, Lines, Row, SearchField, Spinner, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useDebouncedValue } from "@/hooks/useDebouncedValue";
import type { FamilyIntent } from "../askFamily";
import { ProfileFace } from "../face/ProfileFace";
import { useFamilyWords } from "./familyWords";
import { useFamilyGesture } from "./useFamilyGesture";

/** La saisie se pose avant d'interroger le serveur. */
const SEARCH_MS = 300;

type InviteIntent = Extract<FamilyIntent, { type: "familyInvite" }>;

/** Inviter un compte du serveur : la liste du moteur (jamais un invité, ni soi), la saisie l'affine. */
export function InviteSheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useFamilyWords();
  return (
    <Sheet visible={visible} onClose={onClose} label={t("familyWeb:invite.title")}>
      <Candidates />
    </Sheet>
  );
}

function Candidates() {
  const { t } = useFamilyWords();
  const [query, setQuery] = useState("");
  const settled = useDebouncedValue(query, SEARCH_MS).trim();
  const list = useCoreQuery({ domain: "family", type: "familyCandidates", query: settled } as const);
  const { run, pending, error } = useFamilyGesture<InviteIntent>({ inside: true });
  const invite = useCallback((userId: string) => void run({ domain: "family", type: "familyInvite", userId }), [run]);
  const entries = list.data ?? [];
  return (
    <SheetScroll>
      <Title size="card">{t("familyWeb:invite.title")}</Title>
      <Txt tone="ink2" style={st.lead}>{t("familyWeb:invite.hint")}</Txt>
      <SearchField
        value={query} onChange={setQuery} placeholder={t("familyWeb:invite.searchPlaceholder")} clearLabel={t("common:clear")}
        autoCapitalize="none" autoComplete="off" textContentType="none" style={st.search}
      />
      {error ? <Txt kind="note" tone="bad" accessibilityRole="alert" style={st.error}>{error}</Txt> : null}
      <View style={st.list}>
        {list.status === "refused" ? <EmptyLine>{t("familyWeb:invite.loadError")}</EmptyLine>
          : list.status === "loading" ? <View style={st.wait}><Spinner size={22} tone="ink3" /></View>
          : entries.length === 0 ? <EmptyLine>{settled ? t("familyWeb:invite.noMatch", { query: settled }) : t("familyWeb:invite.empty")}</EmptyLine>
          : <Lines>{entries.map((entry) => <Candidate key={entry.userId} entry={entry} busy={pending} onInvite={invite} />)}</Lines>}
      </View>
    </SheetScroll>
  );
}

const Candidate = memo(function Candidate({ entry, busy, onInvite }: { entry: FamilyGuestlistEntry; busy: boolean; onInvite: (userId: string) => void }) {
  const { t } = useFamilyWords();
  return (
    <Row
      title={entry.name} note={entry.noteKey ? t(entry.noteKey) : undefined} disabled={!entry.invitable}
      left={<ProfileFace name={entry.name} photoUrl={entry.photoUrl} size={40} />}
      right={entry.invitable ? <Button size="small" disabled={busy} onPress={() => onInvite(entry.userId)}>{t("familyWeb:invite.send")}</Button> : undefined}
    />
  );
});

const st = StyleSheet.create({
  lead: { marginTop: 8 },
  search: { marginTop: 18 },
  error: { marginTop: 12 },
  list: { marginTop: 10, minHeight: 200 },
  wait: { paddingVertical: 40, alignItems: "center" },
});
