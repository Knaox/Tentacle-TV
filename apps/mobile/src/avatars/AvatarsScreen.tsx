import { useTranslation } from "react-i18next";
import { Gutter, GutterProvider, useContentWidth, useGutters } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { BackPage } from "@/kit/shell";
import { AvatarGallery } from "./gallery/AvatarGallery";
import { ACCOUNT_TARGET } from "./photoTarget";

const ROOM = 720;

/** « Votre photo » : la page du compte ouvert, son portrait en tête. */
export function AvatarsScreen() {
  const { t } = useTranslation("nav");
  const { back } = useScreenBack();
  const { left, right } = useGutters();
  // Une page large se resserre au milieu : la troupe reste sous les yeux, pas d'un bord à l'autre.
  const spare = Math.max(0, (useContentWidth() - ROOM) / 2);
  return (
    <BackPage back={{ label: t("me"), onPress: back }}>
      <GutterProvider left={left + spare} right={right + spare}><Gutter><AvatarGallery target={ACCOUNT_TARGET} onDone={back} /></Gutter></GutterProvider>
    </BackPage>
  );
}
