import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { SearchNoticeModel } from "./searchViewModel";

/**
 * Une seule phrase au-dessus des résultats (`tvSearchNotice`) : la
 * correction (« Résultats pour « orgueil » », le terme retenu en clair),
 * la réponse partielle, ou l'index encore en préparation. Non focalisable :
 * du texte, sans fond — rien n'y ressemble à un bouton.
 */
export const SearchNotice = memo(function SearchNotice({ notice }: { notice: SearchNoticeModel }) {
  const { ink, ink2, ink3, key } = useSkin();
  const correction = notice.kind === "correction";
  return (
    <View style={styles.line}>
      <Icon name={correction ? "sparkles" : notice.kind === "indexing" ? "refresh" : "info"} size={28} color={correction ? key : ink3} />
      <Text style={[styles.text, { color: ink2 }]} numberOfLines={2}>
        {correction ? (
          <>
            {`${notice.lead} « `}
            <Text style={[styles.term, { color: ink }]}>{notice.correction}</Text>
            {" »"}
          </>
        ) : (
          notice.text
        )}
      </Text>
    </View>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 14, maxWidth: 1000 },
  text: { ...fonts.text[500], fontSize: 26, lineHeight: 36, flexShrink: 1 },
  term: { ...fonts.text[650] },
});
