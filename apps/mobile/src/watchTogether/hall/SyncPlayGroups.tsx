import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { WtLobbyList } from "@tentacle-tv/core/generated/WtLobbyList";
import { Button, Caption, EmptyLine, Panel, Row } from "@/kit";
import { useAppInFront } from "@/core/appInFront";
import { enterRoom } from "../session/enterRoom";
import { askRoom } from "../session/roomDoor";

/** EN DIRECT, les groupes du serveur Jellyfin : qui y est, où il en est, le rejoindre. Jellyfin n'annonce pas un groupe qui naît : le moteur relit la liste tant qu'on la regarde. */
export const SyncPlayGroups = memo(function SyncPlayGroups() {
  const { t } = useTranslation("watchTogether");
  const inFront = useAppInFront();
  const [{ lobby, failed }, setList] = useState<WtLobbyList>({ lobby: null, failed: false });
  useCoreEvent("watchTogether", "lobby", (event) => setList(event.list));
  const [joining, setJoining] = useState<string | null>(null);
  useEffect(() => {
    if (!inFront) return undefined;
    void askRoom({ type: "lobbyFollow" });
    return () => void askRoom({ type: "lobbyLeave" });
  }, [inFront]);
  const join = async (groupId: string) => {
    setJoining(groupId);
    await enterRoom({ type: "syncplayJoin", groupId }, "direct.joinFailed");
    setJoining(null);
  };
  const groups = lobby?.groups ?? [];
  if (!lobby && !failed) return null;
  return (
    <View style={st.groups}>
      <Caption>{t("direct.groupsHeading")}</Caption>
      {failed && !lobby ? <EmptyLine title={t("direct.loadFailed")} /> : groups.length === 0 ? <EmptyLine title={t("direct.noGroups")} /> : (
        <Panel>
          {groups.map((group) => (
            <Row
              key={group.groupId} title={group.name || t("direct.unnamedGroup")}
              note={`${t(group.phaseLabelKey)} · ${group.participants.join(", ")}`}
              right={group.joinable ? <Button size="small" busy={joining === group.groupId} onPress={() => void join(group.groupId)}>{t("direct.join")}</Button> : undefined}
            />
          ))}
        </Panel>
      )}
    </View>
  );
});

const st = StyleSheet.create({ groups: { marginTop: 28, gap: 10 } });
