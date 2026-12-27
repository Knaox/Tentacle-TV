/** Sa biographie, repliée : ses premiers paragraphes, puis tout. */
import { memo, useState } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryPersonProfile } from "@tentacle-tv/core/generated/LibraryPersonProfile";
import { Section, TextLink, Txt } from "@/kit";

const LINES = 5;

export const PersonStory = memo(function PersonStory({ profile }: { profile: LibraryPersonProfile }) {
  const { t } = useTranslation(["media", "common"]);
  const [open, setOpen] = useState(false);
  const { biography, folded, foldable } = profile;
  if (biography.length === 0) return null;
  const shown = open ? biography : biography.slice(0, folded);
  return (
    <Section title={t("media:personBiography")}>
      {shown.map((paragraph, i) => (
        <Txt key={i} kind="lead" tone="ink2" lines={!open && foldable && i === shown.length - 1 ? LINES : undefined} style={i > 0 ? st.next : null}>{paragraph}</Txt>
      ))}
      {foldable ? <TextLink tone="key" onPress={() => setOpen((was) => !was)}>{t(open ? "common:showLess" : "common:showMore")}</TextLink> : null}
    </Section>
  );
});

const st = StyleSheet.create({ next: { marginTop: 12 } });
