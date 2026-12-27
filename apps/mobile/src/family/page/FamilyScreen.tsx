import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { GiantTitle, Gutter } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { BackPage } from "@/kit/shell";
import { FamilyBody } from "./FamilyPane";

/** « Famille » : qui en fait partie, et tout ce qu'on peut y faire. La même page avec un serveur et en direct. */
export function FamilyScreen() {
  const { t } = useTranslation(["familyWeb", "nav"]);
  const { back } = useScreenBack();
  const gone = useCallback(() => back(), [back]);
  return (
    <BackPage back={{ label: t("nav:me"), onPress: back }}>
      <Gutter>
        <GiantTitle size="page">{t("familyWeb:nav")}</GiantTitle>
        <FamilyBody onGone={gone} />
      </Gutter>
    </BackPage>
  );
}
