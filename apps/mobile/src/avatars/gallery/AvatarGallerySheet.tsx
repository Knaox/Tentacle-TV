import { useTranslation } from "react-i18next";
import { Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { ACCOUNT_TARGET, type PhotoTarget } from "../photoTarget";
import { AvatarGallery } from "./AvatarGallery";

interface AvatarGallerySheetProps {
  visible: boolean;
  target?: PhotoTarget;
  /** L'invitation du lancement : elle dit pourquoi elle est là. */
  invite?: boolean;
  onClose: () => void;
}

/** La galerie en feuille : pour un invité depuis sa fiche, et pour l'invitation du lancement. La page du compte est `/avatars`. */
export function AvatarGallerySheet({ visible, target = ACCOUNT_TARGET, invite = false, onClose }: AvatarGallerySheetProps) {
  const { t } = useTranslation("avatars");
  const title = target.kind === "guest" ? t("guest.title", { name: target.name }) : t(invite ? "invite.title" : "title");
  const text = target.kind === "guest" ? t("guest.subtitle", { name: target.name }) : t("mobile.follows");
  return (
    <Sheet visible={visible} onClose={onClose} label={title}>
      <SheetScroll>
        <Title size="card">{title}</Title>
        <Txt tone="ink2" style={LEAD}>{text}</Txt>
        <AvatarGallery target={target} onDone={onClose} />
      </SheetScroll>
    </Sheet>
  );
}

const LEAD = { marginTop: 8, marginBottom: 20 };
