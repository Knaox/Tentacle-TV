import { Fragment, memo, useCallback, useMemo, useState } from "react";
import { StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import Animated from "react-native-reanimated";
import type { BillLine } from "@tentacle-tv/core/generated/BillLine";
import type { BillMention } from "@tentacle-tv/core/generated/BillMention";
import type { LibraryCastCredit } from "@tentacle-tv/core/generated/LibraryCastCredit";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { PersonCard, Rail, Section, useKitSize, useSkin } from "@/kit";
import { FAMILY } from "@/kit/text/type";

const WORDS = {
  film: "billFilm", series: "billSeries", episode: "billEpisode", cast: "billCast", music: "billMusic", writing: "billWriting", producer: "studios",
} as const satisfies Record<BillMention, string>;
const ELIDED = { film: "billFilm_elided", series: "billSeries_elided", episode: "billEpisode_elided" } as const;

/**
 * AU GÉNÉRIQUE : les noms composés comme au bas d'une affiche, chacun mène à sa page. « Toute la distribution » déplie les
 * visages, les métiers et les rôles.
 */
export const Bill = memo(function Bill({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation(["titleMobile", "media"]);
  const router = useRouter();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const [open, setOpen] = useState(false);
  // Qui signe, qui joue, et combien de noms : le moteur le compose.
  const credits = view.bill;
  const wordsOf = ({ mention, elided }: BillLine) => t(elided && mention in ELIDED ? ELIDED[mention as keyof typeof ELIDED] : WORDS[mention]);
  const everyone = useMemo(() => [...view.cast.crew, ...view.cast.actors], [view.cast]);
  const go = useCallback((one: Pick<LibraryCastCredit, "id" | "linkRole">) => router.push({ pathname: "/person/[personId]", params: { personId: one.id, role: one.linkRole } }), [router]);
  const noteOf = (one: LibraryCastCredit) => one.character ?? one.crewRoles.map((role) => (t as (key: string, fallback: string) => string)(`media:role${role}`, role)).join(", ");
  if (everyone.length === 0) return null;
  const named = pad ? st.namePad : st.name;
  return (
    <Section title={t("bill")} more={open ? t("hideCast") : t("wholeCast")} onMore={() => setOpen(!open)}>
      {credits.length > 0 ? (
        <Animated.Text style={[st.bill, named, styles.text.ink]} maxFontSizeMultiplier={1.2}>
          {credits.map((line) => {
            const words = wordsOf(line);
            return (
              <Fragment key={line.mention}>
                <Animated.Text style={[st.word, styles.text.ink3]}>{words.endsWith("'") ? words : `${words}\u00a0`}</Animated.Text>
                {line.names.map(({ id, name, linkRole }) => (
                  <Animated.Text key={id ?? name} accessibilityRole="link" suppressHighlighting onPress={id ? () => go({ id, linkRole }) : undefined}>{`${name.replace(/ /g, "\u00a0")}  `}</Animated.Text>
                ))}
              </Fragment>
            );
          })}
        </Animated.Text>
      ) : null}
      {open || credits.length === 0 ? (
        <Rail
          items={everyone} keyOf={(one) => `${one.id}:${one.linkRole}`} itemWidth={pad ? 112 : 92} style={credits.length > 0 ? st.faces : undefined}
          render={(one) => <PersonCard name={one.name} note={noteOf(one) || undefined} picture={one.imageUrl} origin={`person:${one.id}`} onPress={() => go(one)} />}
        />
      ) : null}
    </Section>
  );
});

const st = StyleSheet.create({
  bill: { fontFamily: "BricolageCondensedText-W700", textAlign: "center", paddingHorizontal: 8, paddingVertical: 4, includeFontPadding: false },
  name: { fontSize: 27, lineHeight: 33 },
  namePad: { fontSize: 34, lineHeight: 41 },
  word: { fontFamily: FAMILY.medium, fontSize: 14 },
  faces: { marginTop: 14 },
});
