import { useTranslation } from "react-i18next";
import { Tag } from "@/kit";
import { isStatus, STATUS_WORD, toneOf } from "./ticketWords";

export function StatusTag({ status }: { status: string }) {
  const { t } = useTranslation("tickets");
  return <Tag tone={toneOf(status)}>{isStatus(status) ? t(STATUS_WORD[status]) : status}</Tag>;
}
