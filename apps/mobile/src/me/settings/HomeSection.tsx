/** ACCUEIL ET RECOMMANDATIONS : ce que l'accueil montre et dans quel ordre, puis ce que Tentacle a le droit de proposer. */
import { useCallback } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { HandheldHome } from "@tentacle-tv/core/generated/HandheldHome";
import type { HandheldHomeChange } from "@tentacle-tv/core/generated/HandheldHomeChange";
import type { HandheldReco } from "@tentacle-tv/core/generated/HandheldReco";
import { HomeRowsStep } from "@/family/firstRun/HomeRowsStep";
import { useConfirm } from "@/family/page/ConfirmSheet";
import { Bone, Button, Caption, Message, Panel, Row, SegmentRow, SwitchRow } from "@/kit";
import { toast } from "@/kit/shell";
import { ChoiceRow } from "../parts/ChoiceSheet";
import { ScopeCaption } from "../parts/ScopeTag";
import { SliderRow } from "../parts/SliderRow";
import { useRefused } from "../parts/useRefused";
import { HeroTitleRow } from "./HeroTitleRow";
import { LinkedAccountsPanel } from "./LinkedAccountsPanel";
import type { SectionProps } from "./SectionBody";

const READ = { domain: "accounts", type: "handheldHome" } as const;
type RecoChange = Extract<HandheldHomeChange, { setting: "reco" }>["value"];

function withReco(reco: HandheldReco, change: RecoChange): HandheldReco {
  switch (change.setting) {
    case "personalized": return { ...reco, personalized: change.value };
    case "outsideLibrary": return { ...reco, outsideLibrary: change.value };
    case "community": return { ...reco, community: change.value };
    case "shareHistory": return { ...reco, shareHistory: change.value };
    case "balance": return { ...reco, balance: change.value };
    case "trending": return { ...reco, trending: change.value };
  }
}

function shown(view: HandheldHome, change: HandheldHomeChange): HandheldHome {
  switch (change.setting) {
    case "hero": return { ...view, hero: change.value };
    case "density": return { ...view, density: change.value };
    case "heroTitle": return { ...view, heroTitle: change.value ? { id: change.value, name: null } : null };
    case "reco": return { ...view, reco: view.reco && withReco(view.reco, change.value) };
  }
}

export function HomeSection({ here }: SectionProps) {
  const { t } = useTranslation(["settingsMobile", "homeSettings", "preferences"]);
  const home = useCoreQuery(READ);
  const refused = useRefused();
  const { run } = useCoreGesture({
    ask: (change: HandheldHomeChange) => ({ domain: "accounts", type: "handheldHomeSet", change }),
    show: (change, cache) => cache.patch(READ, (view) => shown(view, change)),
    refused,
  });
  const set = useCallback((change: HandheldHomeChange) => void run(change), [run]);
  const { data } = home;
  if (home.status === "refused") {
    return <Message art="sad" title={t("me.homeSilent")} text={t("me.homeSilentText")}><Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void home.reload()}>{t("me.again")}</Button></Message>;
  }
  if (!data) return <Panel loose style={st.waiting}>{[0, 1, 2, 3].map((i) => <Bone key={i} height={34} rank={i} />)}</Panel>;
  return (
    <>
      <Panel>
        <ChoiceRow
          title={t("homeSettings:heroTitle")} lead={`${t("homeSettings:heroCaption")} ${t("homeSettings:heroFallbackNote")}`} value={data.hero} onChange={(value) => set({ setting: "hero", value })}
          options={data.heroes.map((one) => ({ key: one.mode, label: t(one.labelKey as "homeSettings:heroResume"), note: t(one.hintKey as "homeSettings:heroResumeHint") }))}
        />
        {data.hero === "fixed" ? <HeroTitleRow title={data.heroTitle} onPick={(value) => set({ setting: "heroTitle", value })} /> : null}
        <SegmentRow
          title={t("homeSettings:densityTitle")} value={data.density as "normal"} onChange={(value: "compact" | "normal" | "large") => set({ setting: "density", value })}
          options={[{ key: "compact", label: t("preferences:persoDensityCompact") }, { key: "normal", label: t("preferences:persoDensityNormal") }, { key: "large", label: t("preferences:persoDensityLarge") }]}
        />
      </Panel>
      <Caption>{t("homeSettings:rowsTitle")}</Caption>
      <Panel><HomeRowsStep /></Panel>
      {data.reco ? <Recommendations reco={data.reco} set={(value) => set({ setting: "reco", value })} scope={here.entries.personalization} /> : null}
      {data.linked ? <LinkedAccountsPanel accounts={data.linked} /> : null}
    </>
  );
}

function Recommendations({ reco, set, scope }: { reco: HandheldReco; set: (change: RecoChange) => void; scope: Parameters<typeof ScopeCaption>[0]["scope"] }) {
  const { t } = useTranslation(["preferences", "settingsMobile"]);
  const { ask, sheet } = useConfirm();
  const { run: reset } = useCoreGesture({ ask: () => ({ domain: "accounts", type: "resetTasteProfile" }), done: () => toast({ text: t("settingsMobile:me.tasteReset") }), refused: useRefused() });
  return (
    <>
      <ScopeCaption scope={scope}>{t("persoRecoTitle")}</ScopeCaption>
      <Panel>
        <SwitchRow title={t("persoRecoPersonalized")} note={t("persoRecoPersonalizedHint")} on={reco.personalized} onChange={(value) => set({ setting: "personalized", value })} />
        {reco.outsideLibrary !== null ? <SwitchRow title={t("persoRecoVigie")} note={t("settingsMobile:me.outsideNote")} on={reco.outsideLibrary} onChange={(value) => set({ setting: "outsideLibrary", value })} /> : null}
        <SwitchRow title={t("persoRecoCommunity")} note={t("persoRecoCommunityHint")} on={reco.community} onChange={(value) => set({ setting: "community", value })} />
        <SwitchRow title={t("settingsMobile:me.shareHistory")} note={t("persoRecoShareHistoryHint")} on={reco.shareHistory} onChange={(value) => set({ setting: "shareHistory", value })} />
        {reco.trending !== null ? <SwitchRow title={t("settingsMobile:playback.trendingNow")} note={t("settingsMobile:playback.trendingNowHint")} on={reco.trending} onChange={(value) => set({ setting: "trending", value })} /> : null}
        <SliderRow
          title={t("persoBalance")} note={t("persoBalanceHint")} value={reco.balance} min={0} max={100} step={10} say={(value) => t("persoBalanceValue", { value })}
          ends={[t("persoBalanceAdventurous"), t("persoBalanceSafe")]} onDone={(value) => set({ setting: "balance", value })}
        />
        <Row
          title={t("persoResetProfile")} plain danger
          onPress={() => ask({ title: t("persoResetProfile"), text: t("persoResetProfileBody"), action: t("persoResetProfileConfirm"), run: () => reset(undefined) })}
        />
      </Panel>
      {sheet}
    </>
  );
}

const st = StyleSheet.create({ waiting: { gap: 18 } });
