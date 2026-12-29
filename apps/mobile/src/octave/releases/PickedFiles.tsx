/** Des fichiers audio du téléphone : les choisir, dire combien et quelle place, en changer. */
import { Button, Panel, RoundButton, Row } from "@/kit";

interface PickedFilesProps {
  /** Le lot choisi, sa place déjà écrite ; `null` : rien encore. */
  lot: { files: readonly unknown[]; size: string } | null;
  /** « Choisir des fichiers », « Changer ». */
  choose: string;
  change: string;
  said: (count: number, size: string) => string;
  onChoose: () => void;
  onClear: () => void;
}

export function PickedFiles({ lot, choose, change, said, onChoose, onClear }: PickedFilesProps) {
  if (!lot || lot.files.length === 0) return <Button wide icon="file_audio-regular" onPress={onChoose}>{choose}</Button>;
  return <Panel><Row icon="file_audio-regular" title={said(lot.files.length, lot.size)} right={<RoundButton kind="quiet" size={40} icon="x-bold" label={change} onPress={onClear} />} /></Panel>;
}
