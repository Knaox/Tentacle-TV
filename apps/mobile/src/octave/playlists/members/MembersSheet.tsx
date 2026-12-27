/**
 * Octave mobile — les PERSONNES d'une playlist partagée entre comptes. Son propriétaire ajoute quelqu'un, règle ce qu'il peut faire
 * (un menu sur sa ligne) ou le retire ; un membre voit qui l'a, et peut la quitter.
 */
import { useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { usePathname, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useMusicPlaylistMembers, useMusicShareCandidates } from "@tentacle-tv/api-client";
import { MUSIC_PLAYLIST_MEMBER_RIGHTS, type MusicPlaylist, type MusicPlaylistMemberRight, type MusicPlaylistPerson } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { Button, Caption, Chips, Panel, RoundButton, Row, Spinner, Txt } from "@/kit";
import { Menu, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { SheetHead } from "../../pages/ui/SheetHead";
import { ConfirmBody } from "../sheets/ConfirmSheet";
import { closePlaylistSheet } from "../sheets/playlistSheetStore";
import { PersonFace } from "./PersonFace";

export function MembersBody({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("musicPlaylistMembers");
  const router = useRouter();
  const pathname = usePathname();
  const members = useMusicPlaylistMembers(playlist.jellyfinId);
  const { sharing } = members;
  const owner = sharing?.role === "owner";
  const people = useMusicShareCandidates(owner);
  const [asRight, setAsRight] = useState<MusicPlaylistMemberRight>("add");
  const [leaving, setLeaving] = useState(false);
  const taken = new Set(sharing?.members.map((one) => one.userId) ?? []);
  const free = (people.candidates ?? []).filter((one) => !taken.has(one.userId));
  const busy = members.busy !== null;
  const rights = MUSIC_PLAYLIST_MEMBER_RIGHTS.map((key) => ({ key, label: t(`rights.${key}`) }));

  const leave = () => void members.leave().then((left) => {
    if (!left) return;
    closePlaylistSheet();
    if (pathname === octavePaths.playlist(playlist.jellyfinId)) router.back();
  });
  if (leaving) {
    return (
      <ConfirmBody
        title={t("leaveTitle", { name: playlist.name })} text={t("leaveMessage", { owner: sharing?.owner.name ?? "" })} confirm={t("leaveConfirm")} icon="sign_out-regular"
        busy={busy} onConfirm={leave} onCancel={() => setLeaving(false)}
      />
    );
  }
  return (
    <SheetScroll>
      <SheetHead title={owner ? t("title", { name: playlist.name }) : t("peopleTitle", { name: playlist.name })} />
      {owner ? <Txt tone="ink2">{t("intro")}</Txt> : null}
      {members.loading ? <Spinner /> : null}
      {members.unreadable ? <Txt kind="note" tone="ink2">{t("unavailable")}</Txt> : null}
      {sharing ? (
        <>
          <Caption>{t("members")}</Caption>
          {sharing.members.length === 0 && owner ? <Txt kind="note" tone="ink3">{t("empty")}</Txt> : (
            <Panel>
              {owner ? null : <Row left={<PersonFace person={sharing.owner} size={40} />} title={sharing.owner.name} note={t("owner")} />}
              {sharing.members.map((one) => (owner
                ? <Member key={one.userId} person={one} right={one.right} disabled={busy} onRight={(next) => void members.setRight(one.userId, next)} onRemove={() => void members.remove(one.userId)} />
                : <Row key={one.userId} left={<PersonFace person={one} size={40} />} title={one.name} note={t(`rights.${one.right}`)} />))}
            </Panel>
          )}
        </>
      ) : null}
      {owner ? (
        <>
          <Caption>{t("addTitle")}</Caption>
          {free.length > 0 ? (
            <>
              <Txt kind="note" tone="ink3" style={st.as}>{t("addAs")}</Txt>
              <Chips options={rights} value={asRight} onChange={setAsRight} label={t("addAs")} wrap />
            </>
          ) : null}
          <View style={st.free}>
            {people.loading ? <Spinner /> : free.length === 0 ? <Txt kind="note" tone="ink3">{t("noCandidates")}</Txt> : (
              <Panel>
                {free.map((person) => (
                  <Row
                    key={person.userId} left={<PersonFace person={person} size={40} />} title={person.name}
                    right={<RoundButton size={40} icon="plus-bold" label={t("addPerson", { name: person.name })} disabled={busy} onPress={() => { haptic("commit"); void members.add(person.userId, asRight); }} />}
                  />
                ))}
              </Panel>
            )}
          </View>
        </>
      ) : null}
      {members.failed ? <Txt kind="note" tone="bad" accessibilityLiveRegion="polite">{t("failed")}</Txt> : null}
      {sharing?.role === "member" ? <View style={st.free}><Button wide icon="sign_out-regular" disabled={busy} onPress={() => setLeaving(true)}>{t("leave")}</Button></View> : null}
    </SheetScroll>
  );
}

interface MemberProps {
  person: MusicPlaylistPerson;
  right: MusicPlaylistMemberRight;
  disabled: boolean;
  onRight: (right: MusicPlaylistMemberRight) => void;
  onRemove: () => void;
}

/** Un membre, côté propriétaire : un appui ouvre ses droits, et « Retirer ». */
function Member({ person, right, disabled, onRight, onRemove }: MemberProps) {
  const { t } = useTranslation("musicPlaylistMembers");
  const anchor = useRef<View>(null);
  const [open, setOpen] = useState(false);
  return (
    <View ref={anchor} collapsable={false}>
      <Row left={<PersonFace person={person} size={40} />} title={person.name} note={t(`rights.${right}`)} hint={t("rightOf", { name: person.name })} disabled={disabled} onPress={() => setOpen(true)} />
      <Menu
        anchor={anchor} visible={open} onClose={() => setOpen(false)} title={t("rightOf", { name: person.name })}
        items={[
          ...MUSIC_PLAYLIST_MEMBER_RIGHTS.map((one) => ({ key: one, title: t(`rights.${one}`), on: one === right, onPress: () => onRight(one) })),
          { key: "remove", title: t("removeMember", { name: person.name }), icon: "user_minus-regular", danger: true, apart: true, onPress: onRemove },
        ]}
      />
    </View>
  );
}

const st = StyleSheet.create({
  as: { marginBottom: 10 },
  free: { marginTop: 14 },
});
