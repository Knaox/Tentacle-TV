import { useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useOfflineActivity } from "@/hooks/offline/useOfflineList";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { Icon, Press } from "@/kit";
import { Menu, type MenuItem } from "@/kit/shell";
import { HEADER } from "@/kit/shell/headerSize";
import { PulseDot } from "@/offline/entry/PulseDot";

/**
 * « Mes contenus » : Ma liste, Mes favoris et Sur cet appareil derrière UNE icône de l'en-tête — ce qu'on a mis de côté, ce
 * qu'on aime, ce qu'on garde sur le téléphone. Un menu de verre en sort. « Sur cet appareil », qui n'est pas une liste, y est
 * posé à part. Un transfert en cours se voit sur l'icône (le point qui bat) et se dit dans le menu.
 */
export function HeaderContentMenu() {
  const { t } = useTranslation(["nav", "offline"]);
  const router = useRouter();
  const { visible: onDeviceVisible } = useOfflineVisibility();
  const { active } = useOfflineActivity();
  const button = useRef<View>(null);
  const [open, setOpen] = useState(false);
  const busy = active > 0 ? t("offline:a11yTransferActive") : undefined;

  const items = useMemo<MenuItem[]>(() => {
    const go = (href: Href) => () => router.push(href);
    return [
      { key: "list", icon: "bookmark_simple-regular", title: t("nav:myList"), onPress: go("/watchlist") },
      { key: "favorites", icon: "heart-regular", title: t("nav:myFavorites"), onPress: go("/favorites") },
      ...(onDeviceVisible ? [{ key: "device", icon: "device_mobile-regular" as const, title: t("nav:onDevice"), note: busy, apart: true, onPress: go("/on-device") }] : []),
    ];
  }, [t, router, onDeviceVisible, busy]);

  return (
    <>
      <Press ref={button} label={busy ? `${t("nav:myContent")}, ${busy}` : t("nav:myContent")} state={{ expanded: open }} onPress={() => setOpen(true)} style={st.button}>
        <View collapsable={false} style={st.icon}>
          {/* Une pile : « ce qui est à moi », pas le signet de la seule Ma liste. */}
          <Icon name="stack-regular" size={23} />
          {busy ? <PulseDot size={8} /> : null}
        </View>
      </Press>
      <Menu anchor={button} visible={open} onClose={() => setOpen(false)} title={t("nav:myContent")} items={items} />
    </>
  );
}

const st = StyleSheet.create({
  button: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
  icon: { width: 24, height: 24, alignItems: "center", justifyContent: "center" },
});
