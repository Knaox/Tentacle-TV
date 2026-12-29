//! Une intention, un geste.

use serde_json::{Value, json};

use super::super::direct::DirectFamilyIntent;
use super::super::limits::FAMILY_GUEST_PHOTO_MAX_BASE64;
use super::super::parental::guest_parental_none;
use super::super::pin_setup;
use super::super::server::call_route;
use super::refusal_text::refusal_text;
use super::send::{
    candidates, direct, last_refusal, libraries_of, on_device, own_pin_on_device, parental_options, send, set_right,
    toggle_library,
};
use super::{
    FamilyGestureAnswer, FamilyGestureIntent, FamilyInvitationReply, REFUSAL_NOT_HERE, REFUSAL_PHOTO_TOO_LARGE,
};
use crate::context::CoreContext;
use crate::door::Refusal;

pub async fn handle_gesture(
    context: &CoreContext,
    intent: FamilyGestureIntent,
) -> Result<FamilyGestureAnswer, Refusal> {
    use FamilyGestureAnswer as A;
    use FamilyGestureIntent as I;
    let on_device = on_device(context);
    let server_only = |_: ()| {
        if on_device {
            Err(Refusal(REFUSAL_NOT_HERE))
        } else {
            Ok(())
        }
    };
    Ok(match intent {
        I::FamilyCandidates { query } => {
            server_only(())?;
            A::FamilyCandidates(candidates(context, &query).await?)
        }
        I::FamilyInvite { user_id } => {
            server_only(())?;
            send(context, "invite", None, json!({ "userId": user_id })).await?;
            A::FamilyInvite(())
        }
        I::FamilyCancelInvite { id } => {
            server_only(())?;
            send(context, "cancelInvite", None, json!({ "id": id })).await?;
            A::FamilyCancelInvite(())
        }
        I::FamilyReply { id, reply } => {
            server_only(())?;
            let route = match reply {
                FamilyInvitationReply::Accept => "acceptInvite",
                FamilyInvitationReply::Decline => "declineInvite",
                FamilyInvitationReply::Later => "snoozeInvite",
            };
            send(context, route, None, json!({ "id": id })).await?;
            A::FamilyReply(())
        }
        I::FamilyLeave { family_id } => {
            if on_device {
                direct(context, DirectFamilyIntent::DirectFamilyLeave).await?;
            } else {
                let family_id = family_id.ok_or(Refusal("family.not_found"))?;
                call_route(context, "leave", &[("familyId", &family_id)], &[], None).await?;
            }
            A::FamilyLeave(())
        }
        I::FamilyDissolve => {
            if on_device {
                direct(context, DirectFamilyIntent::DirectFamilyDissolve).await?;
            } else {
                // Le contrat exige ce mot, en toutes lettres.
                send(context, "dissolve", None, json!({ "confirm": "dissolve" })).await?;
            }
            A::FamilyDissolve(())
        }
        I::FamilyFound => {
            direct(context, DirectFamilyIntent::DirectFamilyFound).await?;
            A::FamilyFound(())
        }
        I::FamilyJoin { owner } => {
            direct(context, DirectFamilyIntent::DirectFamilyJoin { owner }).await?;
            A::FamilyJoin(())
        }
        I::FamilySetOwnPin { next, current } => {
            if on_device {
                own_pin_on_device(context, next, current).await?;
            } else {
                let mut body = json!({ "pin": next });
                if let Some(current) = current {
                    body["currentPin"] = Value::from(current);
                }
                send(context, "setOwnPin", None, body).await?;
            }
            A::FamilySetOwnPin(())
        }
        I::FamilySetGuestPin { user_id, next } => {
            if on_device {
                direct(context, DirectFamilyIntent::DirectFamilySetGuestPin { user_id, next }).await?;
            } else {
                send(context, "setGuestPin", Some(&user_id), json!({ "pin": next })).await?;
            }
            A::FamilySetGuestPin(())
        }
        I::FamilyUnlock { pin } => {
            server_only(())?;
            send(context, "tvManageUnlock", None, json!({ "pin": pin })).await?;
            A::FamilyUnlock(())
        }
        I::FamilyCreateGuest { name, color, lang } => {
            if on_device {
                let color = Some(color);
                direct(
                    context,
                    DirectFamilyIntent::DirectFamilyCreateGuest { name, lang, color },
                )
                .await?;
            } else {
                send(context, "createGuest", None, json!({ "name": name, "color": color })).await?;
            }
            A::FamilyCreateGuest(())
        }
        I::FamilyRemove { user_id, guest } => {
            match (on_device, guest) {
                (true, true) => direct(context, DirectFamilyIntent::DirectFamilyRemoveGuest { user_id }).await?,
                (true, false) => direct(context, DirectFamilyIntent::DirectFamilyRemoveMember { user_id }).await?,
                (false, guest) => {
                    let route = if guest { "deleteGuest" } else { "removeMember" };
                    send(context, route, Some(&user_id), Value::Null).await?;
                }
            }
            A::FamilyRemove(())
        }
        I::FamilySetRight { user_id, right, on } => {
            set_right(context, &user_id, right, on).await?;
            A::FamilySetRight(())
        }
        I::FamilyParentalOptions => {
            server_only(())?;
            A::FamilyParentalOptions(Box::new(parental_options(context).await?))
        }
        I::FamilySetParental {
            user_id,
            guest,
            controls,
        } => {
            server_only(())?;
            let route = if guest { "setGuestParental" } else { "setMemberParental" };
            let body = json!(controls.unwrap_or_else(guest_parental_none));
            send(context, route, Some(&user_id), body).await?;
            A::FamilySetParental(())
        }
        I::FamilyLibraries { user_id } => {
            server_only(())?;
            A::FamilyLibraries(Box::new(libraries_of(context, &user_id).await?))
        }
        I::FamilySetLibraries { user_id, allowed } => {
            server_only(())?;
            let body = json!({ "allowed": allowed });
            send(context, "setProfileLibraries", Some(&user_id), body).await?;
            A::FamilySetLibraries(())
        }
        I::FamilyToggleLibrary { user_id, library_id } => {
            server_only(())?;
            toggle_library(context, &user_id, &library_id).await?;
            A::FamilyToggleLibrary(())
        }
        I::FamilyGuestPhoto {
            user_id,
            image,
            content_type,
        } => {
            server_only(())?;
            if image.len() > FAMILY_GUEST_PHOTO_MAX_BASE64 {
                return Err(Refusal(REFUSAL_PHOTO_TOO_LARGE));
            }
            let body = json!({ "image": image, "type": content_type });
            let posted = send(context, "setGuestPhoto", Some(&user_id), body).await?;
            A::FamilyGuestPhoto(posted.get("imageTag").and_then(Value::as_str).map(str::to_owned))
        }
        I::FamilyRefusal => A::FamilyRefusal(last_refusal(context)),
        I::FamilyRefusalText {
            code,
            lang,
            tz_offset_minutes,
        } => A::FamilyRefusalText(refusal_text(context, &code, tz_offset_minutes, &lang)),
        I::FamilyPinOpen { has_pin, guest } => A::FamilyPinOpen(pin_setup::open(context, has_pin, guest)),
        I::FamilyPinPress { key } => A::FamilyPinPress(pin_setup::press(context, key).await),
        I::FamilyPinClose => {
            pin_setup::close(context);
            A::FamilyPinClose(())
        }
    })
}
