/**
 * LE CADRE des pages de « Moi » : le retour en haut, au nom de la page d'où l'on vient, un titre d'une ligne, puis ce qu'on y
 * fait. Une page ne choisit ni sa marge ni sa largeur : sur tablette, ce qu'on lit et ce qu'on règle ne s'étire pas.
 */
import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { GiantTitle, Gutter, GutterProvider, Txt, useContentWidth, useGutters } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { BackPage } from "@/kit/shell";

/** Un titre de page, moins grand que celui d'un film : il nomme, il ne repousse pas ce qu'on est venu faire. */
export const HEAD_MAX = 50;
/** La largeur d'une page de réglages sur un grand écran. */
export const READING = 640;

export function PageHead({ title, lead }: { title: string; lead?: string }) {
  return (
    <View style={st.head}>
      <GiantTitle size="page" max={HEAD_MAX}>{title}</GiantTitle>
      {lead ? <Txt tone="ink2" style={st.lead}>{lead}</Txt> : null}
    </View>
  );
}

interface MePageProps {
  title: string;
  lead?: string;
  /** D'où l'on vient ; d'office « Moi ». */
  from?: string;
  /** La page prend toute la largeur (les statistiques, les séances). */
  wide?: boolean;
  /** La page dessine son propre titre. */
  bare?: boolean;
  children: ReactNode;
}

export function MePage({ title, lead, from, wide = false, bare = false, children }: MePageProps) {
  const { t } = useTranslation("nav");
  const { back } = useScreenBack();
  return (
    <BackPage back={{ label: from ?? t("me"), onPress: back }}>
      <Column wide={wide}>
        {bare ? null : <PageHead title={title} lead={lead} />}
        {children}
      </Column>
    </BackPage>
  );
}

function Column({ wide, children }: { wide: boolean; children: ReactNode }) {
  const { left, right } = useGutters();
  const width = useContentWidth();
  const spare = wide ? 0 : Math.max(0, width - READING);
  return <GutterProvider left={left} right={right + spare}><Gutter>{children}</Gutter></GutterProvider>;
}

const st = StyleSheet.create({
  head: { marginBottom: 18 },
  lead: { marginTop: 8, maxWidth: 560 },
});
