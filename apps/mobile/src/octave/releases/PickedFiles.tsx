/** Des fichiers audio du téléphone : les choisir, dire combien et quelle place, en changer. */
import { useTranslation } from "react-i18next";
import { Button, Panel, RoundButton, Row } from "@/kit";

/** « 48 Mo », dans la langue de l'app. */
export function sizeLabel(bytes: number, locale: string): string {
  const units = locale.startsWith("fr") ? ["o", "Ko", "Mo", "Go"] : ["B", "KB", "MB", "GB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(value < 10 && unit > 0 ? 1 : 0)} ${units[unit]}`;
}

interface PickedFilesProps {
  files: readonly { size: number }[];
  /** « Choisir des fichiers », « Changer ». */
  choose: string;
  change: string;
  said: (count: number, size: string) => string;
  onChoose: () => void;
  onClear: () => void;
}

export function PickedFiles({ files, choose, change, said, onChoose, onClear }: PickedFilesProps) {
  const { i18n } = useTranslation();
  if (files.length === 0) return <Button wide icon="file_audio-regular" onPress={onChoose}>{choose}</Button>;
  const size = sizeLabel(files.reduce((sum, file) => sum + file.size, 0), i18n.language);
  return <Panel><Row icon="file_audio-regular" title={said(files.length, size)} right={<RoundButton kind="quiet" size={40} icon="x-bold" label={change} onPress={onClear} />} /></Panel>;
}
