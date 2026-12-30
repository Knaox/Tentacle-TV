import { recoItemReasonText, recoMatchOf, type RecoRowItem } from "@tentacle-tv/api-client";
import { tvRecoLead } from "@tentacle-tv/tv-core";

type Translate = Parameters<typeof recoItemReasonText>[1];

/**
 * « 94 % pour vous, parce que vous avez aimé Tears of Steel » : la
 * correspondance estimée par le moteur (`match`) et sa raison (`why`, sinon les
 * raisons d'avant), comme sur le web, le bureau et le mobile. Rien quand le
 * serveur ne donne ni l'une ni l'autre.
 */
export function recoLeadOf(item: RecoRowItem, t: Translate, locale: string): string | undefined {
  const match = recoMatchOf(item);
  return tvRecoLead(match === null ? null : t("spotlightMatch", { match }), recoItemReasonText(item, t, { locale }));
}
