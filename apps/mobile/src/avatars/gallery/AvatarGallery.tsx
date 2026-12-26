/**
 * LA TROUPE : le portrait en grand, puis les personnages. On touche pour voir, on touche encore pour choisir ; sa propre
 * photo s'importe d'ici. Le même contenu en page, en feuille et au premier lancement.
 */
import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import { useCoreQuery, useTentacleConfig } from "@tentacle-tv/api-client";
import type { AvatarCharacter } from "@tentacle-tv/core/generated/AvatarCharacter";
import { Button, Grid, Press, Txt, useKitSize } from "@/kit";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { MyFace, ProfileFace } from "@/family/face/ProfileFace";
import { useFamilyWords } from "@/family/page/familyWords";
import { AVATAR_IMAGES } from "../avatarAssets.generated";
import { characterPhoto, pickLibraryPhoto } from "../photoSources";
import type { PhotoTarget } from "../photoTarget";
import { PHOTO_BUSY, useSendPhoto, type PhotoRefusal } from "../useSendPhoto";
import { AvatarTile } from "./AvatarTile";

interface AvatarGalleryProps {
  target: PhotoTarget;
  /** La photo est en place. */
  onDone?: () => void;
}

const PORTRAIT = 200;
/** Une photo importée pour un invité part plus légère : le serveur en borne le poids. */
const GUEST_QUALITY = 0.6;
const TROUPE = { domain: "accounts", type: "avatars" } as const;
const WARN = "warning_circle-regular";

export function AvatarGallery({ target, onDone }: AvatarGalleryProps) {
  const { t } = useTranslation(["avatars", "profile"]);
  const { refusal } = useFamilyWords();
  const { storage } = useTentacleConfig();
  const { pad } = useKitSize();
  const troupe = useCoreQuery(TROUPE).data?.characters ?? [];
  const { send, sending } = useSendPhoto(target);
  const [seen, setSeen] = useState<string | null>(null);

  const settle = useCallback((code: PhotoRefusal) => {
    if (code === PHOTO_BUSY) return;
    if (code === null) {
      haptic("success");
      toast({ text: t("profile:avatarUpdated") });
      setSeen(null);
      onDone?.();
      return;
    }
    haptic("notice");
    // Seule la Famille sait dire pourquoi ; le reste se retente.
    if (code.startsWith("family")) void refusal(code).then((text) => toast({ text, icon: WARN }));
    else toast({ text: t("profile:photoErrorMessage"), icon: WARN });
  }, [t, refusal, onDone]);

  const take = useCallback((id: string) => {
    haptic("commit");
    void send(() => characterPhoto(id, storage.getItem("tentacle_server_url") ?? "")).then(settle);
  }, [send, settle, storage]);
  const touch = useCallback((id: string) => {
    if (id === seen) return take(id);
    haptic("select");
    setSeen(id);
  }, [seen, take]);
  const pickOwn = useCallback(async () => {
    const picked = await pickLibraryPhoto(target.kind === "guest" ? GUEST_QUALITY : undefined);
    if (picked === "denied") toast({ text: t("profile:photoPermissionMessage"), icon: WARN, duration: 4200 });
    else if (picked) settle(await send(async () => picked));
  }, [send, settle, t, target.kind]);

  const render = useCallback((avatar: AvatarCharacter, size: number) => (
    <AvatarTile
      avatar={avatar} name={t(`avatars:characters.${avatar.id}.name`)} hint={t(avatar.id === seen ? "avatars:mobile.chosenHint" : "avatars:mobile.tileHint")}
      size={size} on={avatar.id === seen} disabled={sending} onPress={touch}
    />
  ), [t, seen, sending, touch]);

  return (
    <View>
      <Portrait target={target} seen={seen} sending={sending} onTake={take} />
      <View accessibilityLiveRegion="polite" style={st.said}>
        {seen ? <Txt kind="strong" center>{t(`avatars:characters.${seen}.name`)}</Txt> : null}
        <Txt tone="ink2" center kind={seen ? "note" : undefined}>
          {sending ? t("avatars:applying") : seen ? t(`avatars:characters.${seen}.story`) : t("avatars:mobile.pickHint")}
        </Txt>
      </View>
      <Grid items={troupe} keyOf={idOf} columns={4} min={pad ? 92 : undefined} gap={12} rowGap={12} render={render} />
      <Button wide icon="camera-regular" busy={sending} onPress={() => void pickOwn()} style={st.own} testID="avatar-import">{t("avatars:upload")}</Button>
    </View>
  );
}

const idOf = (avatar: AvatarCharacter) => avatar.id;

/** Le personnage désigné en grand, sinon la photo d'aujourd'hui. Le toucher le prend, comme sur la grille. */
function Portrait({ target, seen, sending, onTake }: { target: PhotoTarget; seen: string | null; sending: boolean; onTake: (id: string) => void }) {
  const { t } = useTranslation("avatars");
  const now = target.kind === "account"
    ? <MyFace size={PORTRAIT} />
    : <ProfileFace name={target.name} photoUrl={target.photoUrl} stops={target.stops} size={PORTRAIT} />;
  return (
    <Press
      label={seen ? t("choose", { name: t(`characters.${seen}.name`) }) : t("current")} role={seen ? "button" : "image"} disabled={!seen || sending}
      pales={false} onPress={seen ? () => onTake(seen) : undefined} style={st.portrait}
    >
      {now}
      {seen ? (
        <Animated.View key={seen} entering={FadeIn.duration(200)} exiting={FadeOut.duration(200)} style={st.shown}>
          <Image source={AVATAR_IMAGES[seen]} style={StyleSheet.absoluteFill} contentFit="cover" accessible={false} />
        </Animated.View>
      ) : null}
    </Press>
  );
}

const st = StyleSheet.create({
  portrait: { width: PORTRAIT, height: PORTRAIT, alignSelf: "center" },
  shown: { ...StyleSheet.absoluteFillObject, borderRadius: PORTRAIT / 2, overflow: "hidden" },
  // Deux lignes d'histoire au plus : la grille ne bouge pas quand on passe d'un personnage à l'autre.
  said: { minHeight: 66, marginTop: 14, marginBottom: 14, gap: 2, maxWidth: 460, alignSelf: "center" },
  own: { marginTop: 24 },
});
