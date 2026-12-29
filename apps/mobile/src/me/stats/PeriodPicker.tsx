import { useWindowDimensions } from "react-native";
import { useTranslation } from "react-i18next";
import { Chips, Segmented } from "@/kit";
import { PERIODS, type Period } from "./periods";

/** Au-delà, « Depuis le début » ne tient plus dans son tiers. */
const LARGE_TEXT = 1.1;

/** 30 jours, l'année, depuis le début. En grand texte, des puces qui passent à la ligne : un mot coupé ne dit plus la période. */
export function PeriodPicker({ label, value, onChange }: { label: string; value: Period; onChange: (period: Period) => void }) {
  const { t } = useTranslation("stats");
  const options = PERIODS.map((key) => ({ key, label: t(`period_${key}`) }));
  const large = useWindowDimensions().fontScale > LARGE_TEXT;
  return large ? <Chips wrap label={label} value={value} onChange={onChange} options={options} /> : <Segmented label={label} value={value} onChange={onChange} options={options} />;
}
