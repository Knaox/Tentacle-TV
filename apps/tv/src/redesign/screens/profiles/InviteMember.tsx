import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { INVITE_RESULTS_GROUP, INVITE_SEARCH_BAR, INVITE_SEARCH_KEY, inviteCandidateFocusable, inviteCandidateKey } from "@tentacle-tv/tv-core";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { PairingField } from "../pairing/PairingField";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import type { InviteCandidateView, ManageNotice } from "./manageTypes";
import { NoticeLine } from "./NoticeLine";
import { ProfileAvatar } from "./ProfileAvatar";
import { StaticRow } from "./StaticRow";

/**
 * Inviter un membre : TOUS les comptes du serveur (v2), masqués compris,
 * affinés par la recherche (OK sur le champ : le clavier de la TV) — le
 * serveur seul en décide. OK sur un compte l'invite ; la personne accepte sur
 * son propre appareil, jamais ici. Un compte déjà dans une famille, ou qu'une
 * invitation attend, se lit en retrait, sans prendre le focus : sa ligne dit
 * pourquoi. Le portrait de droite est celui du compte désigné.
 *
 * Clés : `invite:search`, `invite:candidate:<i>` ; groupe `invite:results`.
 */
export const InviteMember = memo(function InviteMember({ query, candidates, more, notice, onQuery, onSearch, onInvite }: {
  query: string;
  candidates: InviteCandidateView[] | null;
  more: boolean;
  notice: ManageNotice | null;
  onQuery?: (query: string) => void;
  onSearch?: () => void;
  onInvite?: (id: string) => void;
}) {
  const { t } = useTranslation("familyTv");
  const skin = useSkin();
  const [shownId, setShownId] = useState<string | null>(null);
  const shown = candidates?.find((candidate) => candidate.id === shownId) ?? candidates?.[0];
  const empty = candidates?.length === 0;
  const foot = empty ? t(query.trim() ? "invite.noMatch" : "invite.none") : more ? t("invite.more") : null;
  return (
    <DuoStage top={150} subject={shown ? { id: shown.id, name: shown.name, color: null, uri: shown.avatarUri } : null}>
      <DisplayTitle key="title" max={116} width={DUO_WIDTH} lines={1}>{t("invite.title")}</DisplayTitle>
      <NoticeLine key="line" notice={notice} idle={t("invite.explain")} lines={2} style={styles.line} />
      {/* Pleine largeur : HAUT depuis n'importe quel résultat y remonte (tv-core `INVITE_SEARCH_BAR`). */}
      <FocusSection key="search" focusKey={INVITE_SEARCH_BAR} style={styles.search}>
        <PairingField
          focusKey={INVITE_SEARCH_KEY}
          icon="search"
          label={t("invite.searchLabel")}
          value={query}
          placeholder={t("invite.searchPlaceholder")}
          keyboard={{ returnKeyType: "search", textContentType: "username", autoComplete: "off" }}
          onChangeText={onQuery}
          onSubmitEditing={onSearch}
        />
      </FocusSection>
      {candidates === null ? <View key="wait" style={styles.wait}><ActivitySpinner size="large" color={skin.ink} /></View> : null}
      {candidates?.length ? (
        <FocusSection key="results" focusKey={INVITE_RESULTS_GROUP} list>
          {candidates.map((candidate, index) => (
            <Candidate key={candidate.id} candidate={candidate} focusKey={inviteCandidateKey(index)} onInvite={onInvite} onShow={setShownId} />
          ))}
        </FocusSection>
      ) : null}
      {foot ? <Text key="foot" style={[styles.foot, { color: empty ? skin.ink2 : skin.ink3 }]}>{foot}</Text> : null}
    </DuoStage>
  );
});

/**
 * Inviter, ou ce qui l'empêche. Seul un compte invitable prend le focus — et
 * l'invitation qu'on vient d'envoyer, qui le garde (tv-core
 * `inviteCandidateFocusable`).
 */
function Candidate({ candidate, focusKey, onInvite, onShow }: {
  candidate: InviteCandidateView;
  focusKey: string;
  onInvite?: (id: string) => void;
  onShow: (id: string) => void;
}) {
  const { t } = useTranslation("familyTv");
  const avatar = <ProfileAvatar name={candidate.name} color={null} uri={candidate.avatarUri} size={64} />;
  if (!candidate.sent && !inviteCandidateFocusable(candidate)) {
    return <StaticRow quiet leading={avatar} title={candidate.name} value={t(candidate.status === "invited" ? "invite.pendingInvite" : "invite.inFamily")} />;
  }
  return (
    <ListRow
      focusKey={focusKey}
      leading={avatar}
      title={candidate.name}
      value={candidate.sent ? t("invite.sentShort") : t("invite.invite")}
      valueActive={candidate.sent}
      onPress={!candidate.sent && onInvite ? () => onInvite(candidate.id) : undefined}
      onFocusChange={(focused) => {
        if (focused) onShow(candidate.id);
      }}
    />
  );
}

const styles = StyleSheet.create({
  line: { marginTop: 18, marginBottom: 36 },
  search: { alignSelf: "stretch", marginBottom: 26 },
  wait: { alignItems: "flex-start", marginTop: 22, marginLeft: 26 },
  foot: { ...fonts.medium, fontSize: 24, lineHeight: 34.08, marginTop: 24 },
});
