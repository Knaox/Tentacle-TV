/** Octave (mobile) — le VISAGE en tête des racines : il ouvre le compte et les réglages d'Octave (`octavePaths.account`). */
import { memo, useCallback } from "react";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { MyFace } from "@/family/face/ProfileFace";
import { useMyFace } from "@/family/face/useMyFace";
import { Press } from "@/kit";

const SIZE = 38;

export const OctaveAccountButton = memo(function OctaveAccountButton() {
  const { t } = useTranslation("octaveShell");
  const router = useRouter();
  const name = useMyFace()?.name;
  const open = useCallback(() => router.push(octavePaths.account as Href), [router]);
  return (
    <Press label={name ? `${t("account.open")}, ${name}` : t("account.open")} hint={t("account.openHint")} hitSlop={4} pales={false} onPress={open}>
      <MyFace size={SIZE} />
    </Press>
  );
});
