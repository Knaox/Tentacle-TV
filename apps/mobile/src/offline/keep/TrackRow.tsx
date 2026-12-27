import { useState } from "react";
import type { OfflineKeepTrack } from "@tentacle-tv/core/generated/OfflineKeepTrack";
import { OptionRow, Row, Title } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

interface Props {
  title: string;
  /** Ce qui vaut sans choix : la piste d'office, ou « Aucun ». */
  none: string;
  tracks: readonly OfflineKeepTrack[];
  value: string | null;
  onChange: (id: string | null) => void;
}

/** Une piste à choisir : la ligne dit laquelle, sa feuille les montre toutes. */
export function TrackRow({ title, none, tracks, value, onChange }: Props) {
  const [open, setOpen] = useState(false);
  const pick = (id: string | null) => () => {
    onChange(id);
    setOpen(false);
  };
  return (
    <>
      <Row title={title} value={tracks.find((track) => track.id === value)?.label ?? none} onPress={() => setOpen(true)} />
      <Sheet visible={open} onClose={() => setOpen(false)} label={title}>
        <SheetScroll>
          <Title size="card">{title}</Title>
          <OptionRow title={none} on={value === null} onPress={pick(null)} />
          {tracks.map((track) => <OptionRow key={track.id} title={track.label} on={track.id === value} onPress={pick(track.id)} />)}
        </SheetScroll>
      </Sheet>
    </>
  );
}
