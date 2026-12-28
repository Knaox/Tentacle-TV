import { memo, useCallback, useEffect, useMemo } from "react";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import type { HomeRowKind } from "@tentacle-tv/core/generated/HomeRowKind";
import type { HomeRowModel } from "@tentacle-tv/core/generated/HomeRowModel";
import type { HomeRowSource } from "@tentacle-tv/core/generated/HomeRowSource";
import { Rail, Section, WaitingRail } from "@/kit";
import { LibraryPoster, LibraryWide, usePosterWidth, useWideWidth, type CardDensity } from "@/components/titles/LibraryCard";
import { ROW_IMAGES } from "@/components/titles/imageSizes";
import { ExtensionSlot } from "@/extensionViews/pages/ExtensionSlot";
import { HomeRecoRow } from "./HomeRecoRow";

export interface HomeRowProps {
  row: HomeRowModel;
  density: CardDensity;
  /** Elle porte la puce du filtre de plateformes. */
  chip?: boolean;
  /** Elle n'a rien à montrer, ou de nouveau quelque chose : la suivante prend ou rend sa place. */
  onEmpty: (key: string, empty: boolean) => void;
}

/** Une rangée de l'accueil, à la place que le compte lui a donnée. Vide, elle ne se voit pas. */
export const HomeRow = memo(function HomeRow(props: HomeRowProps) {
  const { source } = props.row;
  if (source === "reco") return <HomeRecoRow {...props} />;
  if (source === "extension") return <ExtensionRow {...props} />;
  return isLibrary(source) ? <LibraryRow {...props} source={source} /> : null;
});

/** La rangée d'une extension : elle la dessine elle-même, à la place que le compte lui a donnée. */
function ExtensionRow({ row: { key, extension }, onEmpty }: HomeRowProps) {
  const empty = useCallback((is: boolean) => onEmpty(key, is), [key, onEmpty]);
  return extension ? <ExtensionSlot place="home" plugin={extension} onEmpty={empty} /> : null;
}

type LibrarySource = Extract<HomeRowSource, HomeRowKind>;
const LIBRARY: readonly HomeRowSource[] = ["resume", "nextUp", "watched", "watchlist", "favorites", "latest"];
const isLibrary = (source: HomeRowSource): source is LibrarySource => LIBRARY.includes(source);

const keyOf = (card: CardModel) => card.key;

function LibraryRow({ row, source, density, onEmpty }: HomeRowProps & { source: LibrarySource }) {
  const { t } = useTranslation();
  const router = useRouter();
  const cards = useCoreQuery({
    domain: "library", type: "homeRowCards", row: source, imageSizes: ROW_IMAGES,
    parentId: row.library?.id ?? null, collectionType: row.library?.collectionType ?? null,
  });
  const wide = row.shape === "landscape";
  const poster = usePosterWidth(density);
  const lying = useWideWidth(density);
  const width = wide ? lying : poster;
  const { status, data } = cards;
  const empty = status === "refused" || (data !== undefined && data.length === 0);
  useEffect(() => { if (status !== "loading") onEmpty(row.key, empty); }, [status, empty, onEmpty, row.key]);
  const seeAll = row.seeAll;
  const more = useCallback(() => { if (seeAll) router.push(seeAll as Href); }, [router, seeAll]);
  const render = useMemo(() => (card: CardModel) => (wide ? <LibraryWide card={card} density={density} /> : <LibraryPoster card={card} density={density} />), [wide, density]);
  if (empty) return null;
  return (
    <Section
      title={row.titleKey ? t(row.titleKey, { name: row.library?.name }) : ""}
      more={seeAll ? t("common:seeAll") : undefined} onMore={more}
    >
      {data
        ? <Rail items={data} keyOf={keyOf} render={render} itemWidth={width} />
        : <WaitingRail width={width} height={wide ? (width * 9) / 16 : width * 1.5} />}
    </Section>
  );
}
