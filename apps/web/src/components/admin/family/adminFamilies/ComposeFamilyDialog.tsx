import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { adminFamilyErrorFromApi, useCreateAdminFamily } from "@tentacle-tv/api-client";
import { ADMIN_FAMILY_MEMBER_ROLES, type AdminFamilyCandidateDto, type AdminFamilyMemberRole, ADMIN_COMPOSE_EMPTY, adminComposeBody, adminComposeIssue, adminFamilyRefusalText, adminComposeSetMember, adminComposeSetOwner, adminComposeToggle, type AdminComposeDraft } from "@tentacle-tv/shared";
import { cls } from "../../../../pages/adminUtils";
import { Modal } from "../../../ui/Modal";
import { CHECKBOX } from "../../../parental/fieldStyles";
import { CandidateSearch } from "./CandidateSearch";

/**
 * « Composer une famille » : cocher les comptes, désigner le propriétaire (bouton radio, sur les
 * comptes cochés), puis le rôle et le droit de chacun. UNE action principale, « Créer la
 * famille », au pied ; ce qui l'empêche encore se dit à côté. Un refus du serveur nomme le compte.
 */
export function ComposeFamilyDialog({ open, onClose, maxProfiles }: { open: boolean; onClose: () => void; maxProfiles: number }) {
  const { t } = useTranslation("familyAdmin");
  const titleId = useId();
  const ownerGroup = useId();
  const [draft, setDraft] = useState<AdminComposeDraft>(ADMIN_COMPOSE_EMPTY);
  const [names, setNames] = useState<Record<string, string>>({});
  const create = useCreateAdminFamily();
  const issue = adminComposeIssue(draft, maxProfiles);
  const refusal = create.isError ? adminFamilyRefusalText(adminFamilyErrorFromApi(create.error)) : null;

  const close = () => {
    setDraft(ADMIN_COMPOSE_EMPTY);
    create.reset();
    onClose();
  };
  const submit = () => {
    const body = adminComposeBody(draft);
    if (body && !issue) create.mutate(body, { onSuccess: close });
  };
  const toggle = (candidate: AdminFamilyCandidateDto) => {
    setNames((known) => ({ ...known, [candidate.userId]: candidate.name }));
    setDraft((current) => adminComposeToggle(current, candidate.userId));
  };

  const controls = (candidate: AdminFamilyCandidateDto) => {
    const entry = draft.picked.find((picked) => picked.userId === candidate.userId);
    const isOwner = draft.ownerId === candidate.userId;
    return (
      <div className="flex flex-wrap items-center gap-3">
        {entry && (
          <label className="flex items-center gap-1.5 text-xs text-content-secondary">
            <input type="radio" name={ownerGroup} className="h-4 w-4 accent-[var(--accent)]" checked={isOwner}
              aria-label={t("makeOwnerOf", { name: candidate.name })} onChange={() => setDraft((current) => adminComposeSetOwner(current, candidate.userId))} />
            {t("makeOwner")}
          </label>
        )}
        {entry && !isOwner && (
          <>
            <select className={`${cls.inp} !w-auto py-1 text-xs`} value={entry.role} aria-label={t("roleLabel", { name: candidate.name })}
              onChange={(event) => setDraft((current) => adminComposeSetMember(current, candidate.userId, { role: event.target.value as AdminFamilyMemberRole }))}>
              {ADMIN_FAMILY_MEMBER_ROLES.map((role) => <option key={role} value={role}>{t(`role_${role}`)}</option>)}
            </select>
            <label className="flex items-center gap-1.5 text-xs text-content-secondary">
              <input type="checkbox" className={CHECKBOX} checked={entry.createGuests}
                onChange={(event) => setDraft((current) => adminComposeSetMember(current, candidate.userId, { createGuests: event.target.checked }))} />
              {t("createGuests")}
            </label>
          </>
        )}
        <input type="checkbox" className={CHECKBOX} checked={entry !== undefined} disabled={candidate.family !== null}
          aria-label={t("include", { name: candidate.name })} onChange={() => toggle(candidate)} />
      </div>
    );
  };

  const hint = issue === "pickOwner" ? t("pickOwner") : issue === "tooMany" ? t("tooMany", { max: maxProfiles }) : draft.picked.length > 0 ? t("selected", { count: draft.picked.length }) : null;
  return (
    <Modal open={open} onClose={close} maxWidth={720} labelledBy={titleId} dismissOnBackdrop={false}>
      <div className="flex max-h-[88vh] flex-col">
        <div className="space-y-4 overflow-y-auto p-6">
          <div>
            <h2 id={titleId} className="font-display text-heading-3 text-content-primary">{t("composeTitle")}</h2>
            <p className="mt-1.5 text-sm leading-relaxed text-content-tertiary">{t("composeHint")}</p>
          </div>
          <CandidateSearch renderControls={controls} isPicked={(userId) => draft.picked.some((entry) => entry.userId === userId)} />
        </div>
        <div className="flex flex-wrap items-center justify-end gap-3 border-t border-edge-subtle px-6 py-4">
          <p className="mr-auto text-sm text-content-secondary" aria-live="polite">
            {refusal ? (
              <span role="alert" className="text-status-error-fg">{t(refusal.key, { name: (refusal.userId && names[refusal.userId]) || t("someone") })}</span>
            ) : hint}
          </p>
          <button type="button" className={cls.bs} onClick={close}>{t("cancel")}</button>
          <button type="button" className={cls.bp} disabled={issue !== null || create.isPending} onClick={submit}>
            {create.isPending ? t("saving") : t("create")}
          </button>
        </div>
      </div>
    </Modal>
  );
}
