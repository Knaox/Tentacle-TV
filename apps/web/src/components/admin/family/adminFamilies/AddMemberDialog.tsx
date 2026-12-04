import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { adminFamilyErrorFromApi, useAddAdminFamilyMember } from "@tentacle-tv/api-client";
import { ADMIN_FAMILY_MEMBER_ROLES, type AdminFamilyDto, type AdminFamilyMemberRole } from "@tentacle-tv/shared";
import { cls } from "../../../../pages/adminUtils";
import { Modal } from "../../../ui/Modal";
import { CHECKBOX } from "../../../parental/fieldStyles";
import { CandidateSearch } from "./CandidateSearch";
import { refusalText } from "./composeModel";

/**
 * « Ajouter un compte » à une famille existante : un compte libre, son rôle et son droit, puis
 * « Ajouter ». Membre aussitôt (aucune invitation) ; un refus du serveur nomme le compte.
 */
export function AddMemberDialog({ family, onClose }: { family: AdminFamilyDto | null; onClose: () => void }) {
  const { t } = useTranslation("familyAdmin");
  const titleId = useId();
  const [chosen, setChosen] = useState<{ userId: string; name: string } | null>(null);
  const [role, setRole] = useState<AdminFamilyMemberRole>("member");
  const [createGuests, setCreateGuests] = useState(false);
  const add = useAddAdminFamilyMember();
  const refusal = add.isError ? refusalText(adminFamilyErrorFromApi(add.error)) : null;

  const close = () => {
    setChosen(null);
    setRole("member");
    setCreateGuests(false);
    add.reset();
    onClose();
  };
  const submit = () => {
    if (family && chosen) add.mutate({ familyId: family.id, member: { userId: chosen.userId, role, createGuests } }, { onSuccess: close });
  };

  return (
    <Modal open={family !== null} onClose={close} maxWidth={640} labelledBy={titleId} dismissOnBackdrop={false}>
      <div className="flex max-h-[88vh] flex-col">
        <div className="space-y-4 overflow-y-auto p-6">
          <h2 id={titleId} className="font-display text-heading-3 text-content-primary">{t("addTitle", { name: family?.owner.name ?? "" })}</h2>
          <CandidateSearch
            isPicked={(userId) => chosen?.userId === userId}
            renderControls={(candidate) => (
              <input type="radio" name={titleId} className="h-4 w-4 accent-[var(--accent)]" disabled={candidate.family !== null}
                checked={chosen?.userId === candidate.userId} aria-label={t("include", { name: candidate.name })}
                onChange={() => setChosen({ userId: candidate.userId, name: candidate.name })} />
            )}
          />
          {chosen && (
            <div className="flex flex-wrap items-center gap-4">
              <label className="flex items-center gap-2 text-sm text-content-secondary">
                {t("roleLabel", { name: chosen.name })}
                <select className={`${cls.inp} !w-auto py-1`} value={role} onChange={(event) => setRole(event.target.value as AdminFamilyMemberRole)}>
                  {ADMIN_FAMILY_MEMBER_ROLES.map((value) => <option key={value} value={value}>{t(`role_${value}`)}</option>)}
                </select>
              </label>
              <label className="flex items-center gap-2 text-sm text-content-secondary">
                <input type="checkbox" className={CHECKBOX} checked={createGuests} onChange={(event) => setCreateGuests(event.target.checked)} />
                {t("createGuests")}
              </label>
            </div>
          )}
        </div>
        <div className="flex flex-wrap items-center justify-end gap-3 border-t border-edge-subtle px-6 py-4">
          {refusal && (
            <p role="alert" className="mr-auto text-sm text-status-error-fg">
              {t(refusal.key, { name: chosen?.name ?? t("someone") })}
            </p>
          )}
          <button type="button" className={cls.bs} onClick={close}>{t("cancel")}</button>
          <button type="button" className={cls.bp} disabled={!chosen || add.isPending} onClick={submit}>
            {add.isPending ? t("saving") : t("add")}
          </button>
        </div>
      </div>
    </Modal>
  );
}
