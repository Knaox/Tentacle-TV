import { Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useFamilyWords } from "./familyWords";
import { PinSetup, type PinSetupProps } from "./PinSetup";

interface PinSheetProps extends Pick<PinSetupProps, "hasPin" | "guest"> {
  visible: boolean;
  onClose: () => void;
}

/** Le code en feuille : le sien, ou celui d'un invité. */
export function PinSheet({ visible, hasPin, guest, onClose }: PinSheetProps) {
  const { t } = useFamilyWords();
  const title = guest ? t("familyWeb:pin.titleGuest", { name: guest.name }) : t("familyWeb:pin.titleSelf");
  return (
    <Sheet visible={visible} onClose={onClose} label={title}>
      <SheetScroll>
        <Title size="card">{title}</Title>
        <Txt tone="ink2" style={LEAD}>{hasPin ? `${t("familyWeb:pin.hint")} ${t("familyWeb:pin.effect")}` : t("familyWeb:pin.hint")}</Txt>
        <PinSetup hasPin={hasPin} guest={guest} onDone={onClose} onBack={onClose} />
      </SheetScroll>
    </Sheet>
  );
}

/** Pour « Gérer les profils » d'Octave, qui la monte quand il la montre. */
export function OwnPinSheet({ hasPin, onClose }: { hasPin: boolean; onClose: () => void }) {
  return <PinSheet visible hasPin={hasPin} onClose={onClose} />;
}

const LEAD = { marginTop: 8, marginBottom: 22 };
