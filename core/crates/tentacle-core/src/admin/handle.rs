//! L'aiguillage des intentions de l'administration vers leurs règles et leurs lectures.

use super::*;
use crate::context::CoreContext;
use crate::door::Refusal;
use attention::advice::jellyfin_advice;
use attention::build_admin_attention;
use remote::remote_verdict;
use server_update::commands::build_update_commands;
use server_update::resolve_server_update;

pub async fn handle(context: &CoreContext, intent: AdminIntent) -> Result<AdminAnswer, Refusal> {
    Ok(match intent {
        AdminIntent::Call { method, path, body } => {
            AdminAnswer::Call(call::admin_call(context, method, &path, body.as_ref()).await?)
        }
        AdminIntent::Activity => AdminAnswer::Activity(Box::new(activity::admin_activity(context).await?)),
        AdminIntent::Sessions => AdminAnswer::Sessions(sessions::admin_sessions(context).await?),
        AdminIntent::FamilySettings => {
            AdminAnswer::FamilySettings(family_settings::read_family_settings(context).await?)
        }
        AdminIntent::FamilyAccessSet { feature, level } => {
            AdminAnswer::FamilyAccessSet(family_settings::set_family_access(context, feature, level).await?)
        }
        AdminIntent::FamilyMaxProfilesSet { value } => {
            AdminAnswer::FamilyMaxProfilesSet(family_settings::set_family_max_profiles(context, value).await?)
        }
        AdminIntent::FamilyLaunchSet { enabled, platforms } => {
            AdminAnswer::FamilyLaunchSet(family_settings::set_family_launch(context, enabled, &platforms).await?)
        }
        AdminIntent::Invites => AdminAnswer::Invites(invites::read_invites(context).await?),
        AdminIntent::UserSheet { user_id } => {
            AdminAnswer::UserSheet(Box::new(user_sheet::read_user_sheet(context, &user_id).await?))
        }
        AdminIntent::UserRightsWrite {
            user_id,
            patch,
            confirmed,
        } => AdminAnswer::UserRightsWrite(Box::new(
            user_sheet::write_user_rights(context, &user_id, &patch, confirmed).await?,
        )),
        AdminIntent::Impersonate { user_id } => {
            AdminAnswer::Impersonate(crate::session::impersonation::start(context, &user_id).await?)
        }
        AdminIntent::ImpersonationStop => {
            AdminAnswer::ImpersonationStop(crate::session::impersonation::stop(context).await?)
        }
        AdminIntent::Bandwidth => AdminAnswer::Bandwidth(bandwidth::read_bandwidth(context).await?),
        AdminIntent::BandwidthSave {
            external,
            internal,
            internal_ips,
        } => AdminAnswer::BandwidthSave(bandwidth::save_bandwidth(context, &external, &internal, &internal_ips).await?),
        AdminIntent::BandwidthIpCheck { entry } => {
            AdminAnswer::BandwidthIpCheck(bandwidth::is_valid_ip_or_cidr(&entry))
        }
        AdminIntent::DatabaseMigration => {
            AdminAnswer::DatabaseMigration(database::read_migration(context).await?.map(Box::new))
        }
        AdminIntent::Remigrate => {
            call::admin_call(context, call::CallMethod::Post, "/api/admin/database/remigrate", None).await?;
            AdminAnswer::Remigrate
        }
        AdminIntent::ResetServer { typed, expected } => {
            database::reset_server(context, &typed, &expected).await?;
            AdminAnswer::ResetServer
        }
        AdminIntent::ImpersonationState => {
            AdminAnswer::ImpersonationState(crate::session::impersonation::state(context).await?)
        }
        AdminIntent::CompatView {
            refresh,
            locale,
            tz_offset_minutes,
        } => AdminAnswer::CompatView(Box::new(
            compat_view::read_compat_view(context, refresh, &locale, tz_offset_minutes).await?,
        )),
        AdminIntent::ServicesPage { refresh } => {
            AdminAnswer::ServicesPage(Box::new(services_page::read_services_page(context, refresh).await?))
        }
        AdminIntent::InvitesPage {
            locale,
            tz_offset_minutes,
        } => {
            let view = invites::read_invites(context).await?;
            AdminAnswer::InvitesPage(Box::new(invites_page::invites_page(
                view,
                context.now_ms(),
                &locale,
                tz_offset_minutes,
            )))
        }
        AdminIntent::InviteDraft {
            draft,
            locale,
            tz_offset_minutes,
        } => AdminAnswer::InviteDraft(invites_page::resolve_draft(
            &draft,
            context.now_ms(),
            &locale,
            tz_offset_minutes,
        )),
        AdminIntent::InviteCreate {
            max_uses,
            expires_in_hours,
            locale,
            tz_offset_minutes,
        } => AdminAnswer::InviteCreate(
            invites::create_invite(context, max_uses, expires_in_hours, &locale, tz_offset_minutes).await?,
        ),
        AdminIntent::MetadataPage { locale } => {
            AdminAnswer::MetadataPage(Box::new(metadata::read_metadata_page(context, &locale).await?))
        }
        AdminIntent::MetadataAction { action } => {
            AdminAnswer::MetadataAction(metadata::metadata_action(context, &action).await?)
        }
        AdminIntent::TmdbKeyHint { key } => AdminAnswer::TmdbKeyHint(metadata::tmdb_key_hint(&key).map(str::to_owned)),
        AdminIntent::RegionPreview { region } => {
            AdminAnswer::RegionPreview(metadata::read_region_preview(context, &region).await?)
        }
        AdminIntent::SessionsPage { locale } => {
            AdminAnswer::SessionsPage(Box::new(sessions_page::read_sessions_page(context, &locale).await?))
        }
        AdminIntent::SessionAction { action } => {
            AdminAnswer::SessionAction(sessions_page::session_action(context, &action).await?)
        }
        AdminIntent::UsersRoster => AdminAnswer::UsersRoster(Box::new(users_list::read_users_roster(context).await?)),
        AdminIntent::UsersView { roster, query } => {
            AdminAnswer::UsersView(Box::new(users_list::users_view(context, &roster, &query).await))
        }
        AdminIntent::Sections => AdminAnswer::Sections(sections::read_admin_sections(context).await?),
        AdminIntent::Overview => AdminAnswer::Overview(Box::new(overview::admin_overview(context).await?)),
        AdminIntent::Attention { sources } => AdminAnswer::Attention(build_admin_attention(&sources)),
        AdminIntent::JellyfinAdvice { checks, locale } => {
            AdminAnswer::JellyfinAdvice(jellyfin_advice(&checks, &locale))
        }
        AdminIntent::ServerUpdate { input } => AdminAnswer::ServerUpdate(resolve_server_update(&input)),
        AdminIntent::UpdateCommands { install, latest } => {
            AdminAnswer::UpdateCommands(build_update_commands(&install, latest.as_deref()))
        }
        AdminIntent::RemotePlan { input } => AdminAnswer::RemotePlan(remote::plan::remote_plan(&input)),
        AdminIntent::RemoteVerdict { report, router_wan_ip } => {
            AdminAnswer::RemoteVerdict(remote_verdict(report.as_ref(), router_wan_ip.as_deref()))
        }
        AdminIntent::Live(intent) => AdminAnswer::Live(live::handle(context, intent).await),
        AdminIntent::Screen(intent) => AdminAnswer::Screen(Box::new(screen_door::handle(intent))),
    })
}
