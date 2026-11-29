//! La FICHE d'un profil de la Famille SANS serveur — les gestes que le compte
//! ouvert y a, dans l'ordre où la fiche les montre. Règle PURE, la même forme
//! que la fiche de « Gérer les profils » avec serveur (tv-core
//! `familyManageSheet`) : un écran rend l'une ou l'autre sans rien décider.
//!
//! - Un INVITÉ que le compte gère (`can_manage_guest`) : son code PIN, le supprimer.
//! - Un MEMBRE, pour qui gère les membres : le nommer parent (qui règle les
//!   rôles), « Peut créer des invités » (un parent en crée d'office), le retirer.
//! - Le propriétaire, et le compte ouvert lui-même : rien (son code se règle
//!   dans ses réglages).
//!
//! Sans serveur, ni photo d'invité posée par un autre, ni contrôle parental,
//! ni « Peut demander » : aucun de ces gestes n'existe ici.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DirectFamilyGesture")]
pub enum SheetGesture {
    /// Son code : le poser, ou le changer et le retirer.
    Pin {
        has_pin: bool,
    },
    /// `blocked` : toujours faux sans serveur (aucun contrôle parental ne l'empêche).
    ParentRole {
        on: bool,
        blocked: bool,
    },
    CreateGuests {
        on: bool,
    },
    /// Supprimer l'invité (son compte Jellyfin caché part avec lui).
    Delete,
    /// Retirer le membre de la famille.
    Remove,
}

/// Ce que la fiche sait du profil et du compte ouvert.
pub(super) struct SheetInput {
    pub kind: crate::family::contract::FamilyProfileKind,
    /// Le compte ouvert peut le retirer (la vue l'a jugé : droits, écriture possible).
    pub manageable: bool,
    /// Le compte ouvert lui-même.
    pub current: bool,
    pub has_pin: bool,
    pub parent: bool,
    pub create_guests: bool,
    /// Le compte ouvert règle les rôles (le propriétaire).
    pub manage_roles: bool,
}

/// Les gestes de la fiche ; aucun : la ligne ne s'ouvre pas.
pub(super) fn sheet_gestures(input: &SheetInput) -> Vec<SheetGesture> {
    use crate::family::contract::FamilyProfileKind;
    if input.current || !input.manageable {
        return Vec::new();
    }
    match input.kind {
        FamilyProfileKind::Guest => vec![SheetGesture::Pin { has_pin: input.has_pin }, SheetGesture::Delete],
        FamilyProfileKind::Member => {
            let mut gestures = Vec::new();
            if input.manage_roles {
                gestures.push(SheetGesture::ParentRole {
                    on: input.parent,
                    blocked: false,
                });
            }
            if !input.parent {
                gestures.push(SheetGesture::CreateGuests {
                    on: input.create_guests,
                });
            }
            gestures.push(SheetGesture::Remove);
            gestures
        }
        FamilyProfileKind::Owner => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::contract::FamilyProfileKind;

    fn input(kind: FamilyProfileKind) -> SheetInput {
        SheetInput {
            kind,
            manageable: true,
            current: false,
            has_pin: false,
            parent: false,
            create_guests: false,
            manage_roles: true,
        }
    }

    #[test]
    fn a_guest_has_its_pin_then_its_removal() {
        let mut guest = input(FamilyProfileKind::Guest);
        guest.has_pin = true;
        assert_eq!(
            sheet_gestures(&guest),
            vec![SheetGesture::Pin { has_pin: true }, SheetGesture::Delete]
        );
    }

    #[test]
    fn a_member_for_the_owner_parent_rights_and_removal() {
        assert_eq!(
            sheet_gestures(&input(FamilyProfileKind::Member)),
            vec![
                SheetGesture::ParentRole {
                    on: false,
                    blocked: false
                },
                SheetGesture::CreateGuests { on: false },
                SheetGesture::Remove,
            ]
        );
        // Un parent crée des invités d'office : pas de case.
        let mut parent = input(FamilyProfileKind::Member);
        parent.parent = true;
        assert_eq!(
            sheet_gestures(&parent),
            vec![
                SheetGesture::ParentRole {
                    on: true,
                    blocked: false
                },
                SheetGesture::Remove
            ]
        );
    }

    #[test]
    fn nothing_on_the_owner_on_oneself_or_without_the_right() {
        assert!(sheet_gestures(&input(FamilyProfileKind::Owner)).is_empty());
        let mut me = input(FamilyProfileKind::Member);
        me.current = true;
        assert!(sheet_gestures(&me).is_empty());
        let mut not_mine = input(FamilyProfileKind::Guest);
        not_mine.manageable = false;
        assert!(sheet_gestures(&not_mine).is_empty());
    }

    #[test]
    fn the_shape_is_the_one_of_the_tv_sheet() {
        let json = serde_json::to_value(SheetGesture::Pin { has_pin: true }).expect("du JSON");
        assert_eq!(json, serde_json::json!({ "kind": "pin", "hasPin": true }));
        let json = serde_json::to_value(SheetGesture::ParentRole {
            on: true,
            blocked: false,
        })
        .expect("du JSON");
        assert_eq!(
            json,
            serde_json::json!({ "kind": "parentRole", "on": true, "blocked": false })
        );
    }
}
