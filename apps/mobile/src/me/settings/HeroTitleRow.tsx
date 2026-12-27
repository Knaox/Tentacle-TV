import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { HandheldHeroTitle } from "@tentacle-tv/core/generated/HandheldHeroTitle";
import { Bone, EmptyLine, OptionRow, Picture, Press, Row, Title } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";

const SIZES = { posterHeight: 330, bannerHeight: 1, logoHeight: 1, quality: 80 } as const;

/** Le titre toujours à l'affiche, choisi parmi ses favoris. */
export function HeroTitleRow({ title, onPick }: { title: HandheldHeroTitle | null; onPick: (id: string | null) => void }) {
  const { t } = useTranslation(["homeSettings", "preferences"]);
  const [open, setOpen] = useState(false);
  const pick = useCallback((id: string | null) => { onPick(id); setOpen(false); }, [onPick]);
  return (
    <>
      <Row title={t("heroFixedPickTitle")} value={title?.name ?? (title ? undefined : t("preferences:persoHeroFixedNone"))} onPress={() => setOpen(true)} />
      <Sheet visible={open} onClose={() => setOpen(false)} label={t("heroFixedPickTitle")}>
        <SheetScroll>
          <Title size="card">{t("heroFixedPickTitle")}</Title>
          {open ? <Favorites chosen={title?.id ?? null} onPick={pick} /> : null}
        </SheetScroll>
      </Sheet>
    </>
  );
}

function Favorites({ chosen, onPick }: { chosen: string | null; onPick: (id: string | null) => void }) {
  const { t } = useTranslation(["homeSettings", "preferences"]);
  const { data } = useCoreQuery({ domain: "library", type: "userListCards", list: "favorites", imageSizes: SIZES } as const);
  if (!data) return <View style={st.grid}>{[0, 1, 2].map((i) => <Bone key={i} height={150} radius={12} rank={i} style={st.cell} />)}</View>;
  if (data.length === 0) return <EmptyLine title={t("heroFixedNoFavorites")} />;
  return (
    <>
      <OptionRow title={t("preferences:persoHeroFixedNone")} on={chosen === null} onPress={() => onPick(null)} />
      <View style={st.grid}>
        {data.map((card) => (
          <Press key={card.key} role="radio" state={{ checked: card.item.Id === chosen }} label={card.item.Name} onPress={() => onPick(card.item.Id)} style={st.cell}>
            <Picture source={card.posterUrl} name={card.item.Name} />
          </Press>
        ))}
      </View>
    </>
  );
}

const st = StyleSheet.create({ grid: { flexDirection: "row", flexWrap: "wrap", marginHorizontal: -5, marginTop: 12, rowGap: 10 }, cell: { width: "33.33%", paddingHorizontal: 5 } });
