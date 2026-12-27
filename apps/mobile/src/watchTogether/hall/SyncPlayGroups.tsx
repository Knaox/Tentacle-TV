import { memo, useCallback, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtLobby } from "@tentacle-tv/core/generated/WtLobby";
import { Button, Caption, EmptyLine, Panel, Row } from "@/kit";
import { useAppInFront } from "@/core/appInFront";
import { enterRoom } from "../session/enterRoom";
import { askRoom } from "../session/roomDoor";

/** Jellyfin n'annonce pas un groupe qui naît : la liste se relit, tant qu'on la regarde. */
const AGAIN_MS = 10_000;

/** EN DIRECT, les groupes du serveur Jellyfin : qui y est, où il en est, le rejoindre. */
export const SyncPlayGroups = memo(function SyncPlayGroups() {
  const { t } = useTranslation("watchTogether");
  const inFront = useAppInFront();
  const [lobby, setLobby] = useState<WtLobby | null>(null);
  const [failed, setFailed] = useState(false);
  const [joining, setJoining] = useState<string | null>(null);
  const load = useCallback(async () => {
    const reply = await askRoom({ type: "syncplayLobby" });
    setFailed(!reply.ok);
    if (reply.ok) setLobby(reply.data);
  }, []);
  useEffect(() => {
    if (!inFront) return;
    void load();
    const timer = setInterval(() => void load(), AGAIN_MS);
    return () => clearInterval(timer);
  }, [inFront, load]);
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
