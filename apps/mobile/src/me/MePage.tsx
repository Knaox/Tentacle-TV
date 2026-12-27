/**
 * MOI : qui je suis, ce que j'ai à portée, puis les réglages. Sur un téléphone, une page qui défile ; sur une tablette, la liste
 * des réglages reste à gauche et la page choisie se lit à droite.
 */
import { View } from "react-native";
import { useRouter } from "expo-router";
import { Gutter, PageBelow, SkinProvider, useKitSize, useLook } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { MeFootBlock } from "./head/MeFootBlock";
import { MeHead } from "./head/MeHead";
import { SectionList } from "./head/SectionList";
import { Tiles } from "./head/Tiles";
import { YearCard } from "./head/YearCard";
import { MeSplit } from "./MeSplit";
import { useHere } from "./useHere";

/** « Moi » porte le thème à pleine voix : c'est la page où on le choisit. */
export const OWN = { id: "", place: "own" } as const;

export function MePage() {
  const face = useLook(OWN);
  const { pad } = useKitSize();
  return <SkinProvider face={face}>{pad ? <MeSplit /> : <Phone />}</SkinProvider>;
}

function Phone() {
  const router = useRouter();
  const { here, has } = useHere();
  return (
    <ScreenScroll>
      <MeHead here={here} canSwitch={has("switchProfile")} />
      <PageBelow>
        <Gutter style={{ paddingTop: 14 }}>
          <Tiles />
          <YearCard />
          <View style={{ height: 14 }} />
          <SectionList here={here} has={has} onOpen={(id) => router.push(`/profile/${id}`)} />
          <MeFootBlock here={here} />
        </Gutter>
      </PageBelow>
    </ScreenScroll>
  );
}
