//! CE QUE CET APPAREIL A CHOISI pour « Qui regarde ? », selon sa plateforme : le bureau et le web
//! gardent un profil retenu OU la marque « proposer » (`picker_device_store`) ; le mobile, deux
//! mémoires, le dernier profil choisi et son choix (`mobile`). La règle au-dessus est la même.

use super::mobile::{
    MOBILE_PROFILE_LAUNCH_KEY, MOBILE_PROFILE_STAY_KEY, mobile_launch_asked, mobile_profile_launch,
    mobile_proposes_at_launch, mobile_stay_initial, read_mobile_launch_choice, read_mobile_stay,
    write_mobile_launch_choice, write_mobile_stay,
};
use super::picker::{PickerListing, PickerStay};
use super::picker_device::{PickerDeviceChoice, device_proposes, launch_asked_by_server, picker_stay_initial};
use super::picker_device_store::{read_choice, write_choice};
use super::picker_door::keys_of;
use super::picker_launch::{HeldProfile, PickerLaunch};
use super::picker_setting::{PickerLaunchSetting, launch_setting};
use super::profile_session::profile_marker_in;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HostError, Platform};

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

pub(super) async fn on_mobile(context: &CoreContext) -> bool {
    matches!(context.services.device().await, Ok(device) if device.platform == Platform::Mobile)
}

/// Le nom de cette plateforme dans le contrat de « Qui regarde ? ».
pub(super) async fn platform_of(context: &CoreContext) -> &'static str {
    match context.services.device().await.map(|device| device.platform) {
        Ok(Platform::Web) => "web",
        Ok(Platform::Mobile) => "mobile",
        _ => "desktop",
    }
}

/// Ce que la liste du serveur donne à l'ouverture de CET appareil.
pub(super) struct AtOpening {
    pub shows: bool,
    /// La case à l'arrivée ; rien : l'administration ne propose pas d'office.
    pub stay: Option<bool>,
    pub setting: PickerLaunchSetting,
}

async fn mobile_memory(context: &CoreContext, server: &str, account: &str) -> (PickerDeviceChoice, Option<PickerStay>) {
    let store = &context.services.store;
    let choice = store.get(MOBILE_PROFILE_LAUNCH_KEY).await.ok().flatten();
    let last = store.get(MOBILE_PROFILE_STAY_KEY).await.ok().flatten();
    (
        read_mobile_launch_choice(choice.as_deref(), server, account),
        read_mobile_stay(last.as_deref(), server, account),
    )
}

pub(super) async fn at_opening(
    context: &CoreContext,
    listing: &PickerListing,
    server: &str,
    account: &str,
) -> Result<AtOpening, Refusal> {
    let now = context.now_ms();
    if !on_mobile(context).await {
        let (choice, stay) = read_choice(context, server, account).await?;
        let asked = launch_asked_by_server(listing, None);
        return Ok(AtOpening {
            shows: listing.picker_required == Some(true) && asked && device_proposes(listing, choice),
            stay: asked.then(|| picker_stay_initial(listing, choice, stay.as_ref(), now)),
            setting: launch_setting(listing, choice, stay.as_ref(), now),
        });
    }
    let (choice, last) = mobile_memory(context, server, account).await;
    let asked = mobile_launch_asked(listing, context.capabilities.server_has("family.launchPlatforms"));
    let held = profile_marker_in(&keys_of(context).await?)
        .profile
        .map(|profile| HeldProfile { profile_id: profile.id });
    let launch = mobile_profile_launch(listing, held.as_ref(), choice, last.as_ref(), now, asked);
    Ok(AtOpening {
        shows: listing.picker_required == Some(true) && launch == PickerLaunch::Picker,
        stay: asked.then(|| mobile_stay_initial(listing, choice, last.as_ref(), now, asked)),
        setting: PickerLaunchSetting {
            // La `launchPolicy` est celle des ordinateurs : le mobile se règle toujours.
            allowed: true,
            asked,
            proposes: mobile_proposes_at_launch(choice),
            ..launch_setting(listing, choice, last.as_ref(), now)
        },
    })
}

async fn write_mobile(
    context: &CoreContext,
    server: &str,
    account: &str,
    choice: Option<PickerDeviceChoice>,
    last: Option<&PickerStay>,
) -> Result<(), Refusal> {
    let store = &context.services.store;
    if let Some(last) = last {
        let stored = store.get(MOBILE_PROFILE_STAY_KEY).await.map_err(host_refusal)?;
        let text = write_mobile_stay(stored.as_deref(), server, account, Some(last));
        store.set(MOBILE_PROFILE_STAY_KEY, &text).await.map_err(host_refusal)?;
    }
    if let Some(choice) = choice {
        let stored = store.get(MOBILE_PROFILE_LAUNCH_KEY).await.map_err(host_refusal)?;
        let text = write_mobile_launch_choice(stored.as_deref(), server, account, choice);
        store
            .set(MOBILE_PROFILE_LAUNCH_KEY, &text)
            .await
            .map_err(host_refusal)?;
    }
    Ok(())
}

fn choice_for(stay: bool) -> PickerDeviceChoice {
    if stay {
        PickerDeviceChoice::Stay
    } else {
        PickerDeviceChoice::Ask
    }
}

/// Un profil vient de s'ouvrir. `stay` : la case, cochée ou décochée ; absente, le choix de l'appareil
/// ne change pas — le mobile retient quand même CE profil comme le dernier choisi (coché hier, c'est
/// lui qui s'ouvrira demain).
pub(super) async fn remember_pick(
    context: &CoreContext,
    server: &str,
    account: &str,
    picked: &PickerStay,
    stay: Option<bool>,
) -> Result<(), Refusal> {
    if on_mobile(context).await {
        return write_mobile(context, server, account, stay.map(choice_for), Some(picked)).await;
    }
    match stay {
        Some(stay) => write_choice(context, server, account, stay.then_some(picked)).await,
        None => Ok(()),
    }
}

/// L'interrupteur des réglages : `stay` absent, l'appareil propose de nouveau ; présent, il le retient.
pub(super) async fn set_choice(
    context: &CoreContext,
    server: &str,
    account: &str,
    stay: Option<&PickerStay>,
) -> Result<PickerDeviceChoice, Refusal> {
    let choice = choice_for(stay.is_some());
    if on_mobile(context).await {
        write_mobile(context, server, account, Some(choice), stay).await?;
    } else {
        write_choice(context, server, account, stay).await?;
    }
    Ok(choice)
}
