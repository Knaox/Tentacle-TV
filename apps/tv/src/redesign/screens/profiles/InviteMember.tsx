import { memo, useState } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import { INVITE_RESULTS_GROUP, INVITE_SEARCH_BAR, INVITE_SEARCH_KEY, inviteCandidateFocusable, inviteCandidateKey } from "@tentacle-tv/tv-core";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, text } from "../../theme/tokens";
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
  const [shownId, setShownId] = useState<string | null>(null);
  const shown = candidates?.find((candidate) => candidate.id === shownId) ?? candidates?.[0];
  return (
    <DuoStage subject={shown ? { id: shown.id, name: shown.name, color: null, uri: shown.avatarUri } : null}>
      <DisplayTitle max={116} width={DUO_WIDTH} lines={1}>{t("invite.title")}</DisplayTitle>
      <NoticeLine notice={notice} idle={t("invite.explain")} />
      {/* Pleine largeur : HAUT depuis n'importe quel résultat y remonte (tv-core `INVITE_SEARCH_BAR`). */}
      <FocusSection focusKey={INVITE_SEARCH_BAR} style={styles.searchBar}>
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
      <Text style={styles.hidden} numberOfLines={1}>{more ? t("invite.more") : t("invite.hiddenHint")}</Text>
      {candidates === null ? (
        <ActivitySpinner size="large" color={colors.text} style={styles.spinner} />
      ) : candidates.length === 0 ? (
        <Text style={styles.empty}>{query.trim() ? t("invite.noMatch") : t("invite.none")}</Text>
      ) : (
        <FocusSection focusKey={INVITE_RESULTS_GROUP} list style={styles.results}>
          {candidates.map((candidate, index) => (
            <Candidate key={candidate.id} candidate={candidate} focusKey={inviteCandidateKey(index)} onInvite={onInvite} onShow={setShownId} />
          ))}
        </FocusSection>
      )}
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
  searchBar: { alignSelf: "stretch", marginTop: 30 },
  hidden: { ...text.small, marginTop: 16 },
  spinner: { marginTop: 48, alignSelf: "flex-start" },
  empty: { ...text.body, marginTop: 40 },
  results: { marginTop: 18, marginLeft: -26, marginRight: -26 },
});
