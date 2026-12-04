import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  adminFamilyErrorFromApi,
  useAdminFamilies,
  useDissolveAdminFamily,
  useRemoveAdminFamilyMember,
  useSetAdminFamilyMember,
} from "@tentacle-tv/api-client";
import type { AdminFamilyDto, FamilyProfileDto } from "@tentacle-tv/shared";
import { cls } from "../../../../pages/adminUtils";
import { ConfirmDialog } from "../../../ui/ConfirmDialog";
import { AdminSection } from "../../kit";
import { AddMemberDialog } from "./AddMemberDialog";
import { AdminFamilyCard } from "./AdminFamilyCard";
import { ComposeFamilyDialog } from "./ComposeFamilyDialog";
import { refusalText } from "./composeModel";

/**
 * Admin › Famille › « Familles du serveur » (1.50.0, `family.adminFamilies` — la page la monte
 * derrière `ServerCapabilityGate`) : les familles du serveur, chacune retouchable, et
 * « Composer une famille », l'action principale de la section. Retirer et dissoudre se
 * confirment ; un refus du serveur se dit sous la liste, avec le compte qu'il nomme.
 */
export function AdminFamiliesSection() {
  const { t } = useTranslation("familyAdmin");
  const families = useAdminFamilies();
  const setMember = useSetAdminFamilyMember();
  const removeMember = useRemoveAdminFamilyMember();
  const dissolve = useDissolveAdminFamily();
  const [composing, setComposing] = useState(false);
  const [adding, setAdding] = useState<AdminFamilyDto | null>(null);
  const [removing, setRemoving] = useState<{ family: AdminFamilyDto; profile: FamilyProfileDto } | null>(null);
  const [dissolving, setDissolving] = useState<AdminFamilyDto | null>(null);

  const maxProfiles = families.data?.limits.maxProfiles ?? 6;
  const failed = [setMember, removeMember, dissolve].find((gesture) => gesture.isError);
  const refusal = failed ? refusalText(adminFamilyErrorFromApi(failed.error)) : null;
  const nameOf = (userId: string | null) =>
    families.data?.families.flatMap((family) => family.profiles).find((profile) => profile.userId === userId)?.name ?? t("someone");
  const busyId = [setMember, removeMember].find((gesture) => gesture.isPending)?.variables?.familyId ?? (dissolve.isPending ? dissolve.variables : null);
  const resetErrors = () => [setMember, removeMember, dissolve].forEach((gesture) => gesture.reset());

  return (
    <AdminSection
      scope="server"
      title={t("title")}
      description={t("description")}
      actions={<button type="button" className={cls.bp} onClick={() => setComposing(true)} disabled={!families.data}>{t("compose")}</button>}
    >
      {families.isError ? (
        <p role="alert" className="text-sm text-status-error-fg">{t("loadError")}</p>
      ) : !families.data ? (
        <div aria-hidden="true" className="skeleton-shimmer h-28 rounded-tile" />
      ) : families.data.families.length === 0 ? (
        <p className="text-sm text-content-tertiary">{t("empty")}</p>
      ) : (
        <div className="space-y-4">
          {families.data.families.map((family) => (
            <AdminFamilyCard
              key={family.id}
              family={family}
              maxProfiles={maxProfiles}
              busy={busyId === family.id}
              onSetMember={(userId, patch) => {
                resetErrors();
                setMember.mutate({ familyId: family.id, userId, patch });
              }}
              onRemoveMember={(profile) => setRemoving({ family, profile })}
              onAdd={() => setAdding(family)}
              onDissolve={() => setDissolving(family)}
            />
          ))}
        </div>
      )}
      {refusal && (
        <p role="alert" className="mt-4 text-sm text-status-error-fg">{t(refusal.key, { name: nameOf(refusal.userId) })}</p>
      )}
      <p className="mt-4 text-xs text-content-tertiary">{t("ownerFixed")}</p>

      <ComposeFamilyDialog open={composing} onClose={() => setComposing(false)} maxProfiles={maxProfiles} />
      <AddMemberDialog family={adding} onClose={() => setAdding(null)} />
      <ConfirmDialog
        open={removing !== null}
        title={t("removeTitle", { name: removing?.profile.name ?? "" })}
        message={t("removeMessage")}
        confirmLabel={t("remove")}
        cancelLabel={t("cancel")}
        danger
        pending={removeMember.isPending}
        onCancel={() => setRemoving(null)}
        onConfirm={() => {
          if (!removing) return;
          resetErrors();
          removeMember.mutate({ familyId: removing.family.id, userId: removing.profile.userId }, { onSettled: () => setRemoving(null) });
        }}
      />
      <ConfirmDialog
        open={dissolving !== null}
        title={t("dissolveTitle", { name: dissolving?.owner.name ?? "" })}
        message={t("dissolveMessage")}
        confirmLabel={t("dissolve")}
        cancelLabel={t("cancel")}
        danger
        pending={dissolve.isPending}
        onCancel={() => setDissolving(null)}
        onConfirm={() => {
          if (!dissolving) return;
          resetErrors();
          dissolve.mutate(dissolving.id, { onSettled: () => setDissolving(null) });
        }}
      />
    </AdminSection>
  );
}
