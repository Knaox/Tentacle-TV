//! L'aiguillage du domaine : une intention, la réponse de son module.

use super::tickets::{self, NewTicket};
use super::{
    CommunityAnswer, CommunityIntent, notification_center, notifications, push_sync, share, share_gate, share_view,
    stats, stats_view, ticket_board,
};
use crate::context::CoreContext;
use crate::door::Refusal;

pub async fn handle(context: &CoreContext, intent: CommunityIntent) -> Result<CommunityAnswer, Refusal> {
    use CommunityAnswer as A;
    use CommunityIntent as I;
    Ok(match intent {
        I::NotificationsList { limit } => {
            A::NotificationsList(notifications::list(context, limit.unwrap_or(20)).await?)
        }
        I::NotificationsUnread => A::NotificationsUnread(notifications::unread_count(context).await?),
        I::NotificationsCenter {
            limit,
            unread_only,
            fine_periods,
            tz_offset_minutes,
            handheld,
        } => A::NotificationsCenter(Box::new(
            notification_center::center(
                context,
                limit.unwrap_or(20),
                unread_only,
                fine_periods,
                tz_offset_minutes,
                handheld.as_deref(),
            )
            .await?,
        )),
        I::NotificationsRead { id } => {
            notifications::mark_read(context, id.as_deref()).await?;
            A::NotificationsRead
        }
        I::PushSync { presented, returning } => {
            A::PushSync(push_sync::sync(context, presented.as_deref(), returning).await)
        }
        I::PushReceived { notification_id } => {
            push_sync::received(context, &notification_id).await;
            A::PushReceived
        }
        I::PushSeen { notification_id } => {
            push_sync::seen(context, &notification_id).await?;
            A::PushSeen
        }
        I::PushRegister { token, platform } => {
            push_sync::register(context, &token, &platform).await?;
            A::PushRegister
        }
        I::NotificationsDelete { ids } => {
            notifications::delete(context, ids.as_deref()).await?;
            A::NotificationsDelete
        }
        I::TicketsList {
            all,
            status,
            page,
            limit,
        } => A::TicketsList(Box::new(
            tickets::list(context, all, status.as_deref(), page.unwrap_or(1), limit.unwrap_or(20)).await?,
        )),
        I::TicketBoard { all, search } => {
            let page = tickets::list(context, all, None, 1, ticket_board::BOARD_LIMIT).await?;
            A::TicketBoard(Box::new(ticket_board::board_of(
                page,
                &search,
                all,
                context.now_ms() as f64,
            )))
        }
        I::TicketDetail { id } => A::TicketDetail(Box::new(ticket_board::TicketView::of(
            tickets::detail(context, &id).await?,
        ))),
        I::TicketCreate {
            subject,
            body,
            category,
            media_item_id,
            media_item_name,
        } => {
            let ticket = NewTicket {
                subject: &subject,
                body: &body,
                category: category.as_deref(),
                media_item_id: media_item_id.as_deref(),
                media_item_name: media_item_name.as_deref(),
            };
            A::TicketCreate(Box::new(tickets::create(context, ticket).await?))
        }
        I::TicketReply { id, body } => A::TicketReply(Box::new(tickets::reply(context, &id, &body).await?)),
        I::TicketClose { id, reason } => A::TicketClose(Box::new(tickets::close(context, &id, &reason).await?)),
        I::TicketStatus { id, status } => {
            tickets::set_status(context, &id, &status).await?;
            A::TicketStatus
        }
        I::TicketsDelete { ids } => {
            tickets::delete(context, &ids).await?;
            A::TicketsDelete
        }
        I::ShareAccess => A::ShareAccess(share_gate::public_sharing_allowed(context).await),
        I::ShareMine { likes } => A::ShareMine(share::mine(context, likes).await?),
        I::ShareCreate { likes } => A::ShareCreate(share::create(context, likes).await?),
        I::ShareRevoke { likes } => {
            share::revoke(context, likes).await?;
            A::ShareRevoke
        }
        I::ShareView { token, lang } => A::ShareView(Box::new(share_view::shared_view(context, &token, &lang).await?)),
        I::ShareItem { token, item_id } => A::ShareItem(share::item(context, &token, &item_id).await?),
        I::StatsShareMine => A::StatsShareMine(share::stats_mine(context).await?),
        I::StatsShareSave { period, time_zone } => {
            A::StatsShareSave(share::stats_save(context, &period, &time_zone).await?)
        }
        I::StatsShareRevoke => {
            share::stats_revoke(context).await?;
            A::StatsShareRevoke
        }
        I::Stats {
            period,
            lang,
            time_zone,
            refresh,
            tz_offset_minutes,
        } => {
            let stats = stats::mine(context, &period, &lang, &time_zone, refresh).await?;
            let insight = stats_view::insight_of(&stats, tz_offset_minutes);
            let locale = stats_view::format::StatsLocale::of(&lang);
            let mut page = stats_view::page::page_of(&stats, &insight.badges, locale);
            if let Ok(jellyfin) = context.jellyfin() {
                use crate::library::cards::image_url::{ImageBox, image_url_boxed};
                use stats_view::posters::{LOVED, POTENTIAL, posters_of};
                let image = |id: &str, height: u32, quality: u32| {
                    image_url_boxed(&jellyfin, id, "Primary", ImageBox::height(height), Some(quality), None)
                };
                page.taste_posters = posters_of(&stats["taste"]["loved"], LOVED, image);
                page.potential_posters = posters_of(&stats["taste"]["potential"]["titles"], POTENTIAL, image);
            }
            A::Stats {
                page: Box::new(page),
                insight: Box::new(insight),
                stats,
            }
        }
        I::StatsSheet {
            period,
            lang,
            time_zone,
            tz_offset_minutes,
        } => {
            let stats = stats::mine(context, &period, &lang, &time_zone, false).await?;
            let sheet = stats_view::sheet::sheet_of(context, &stats, &lang, tz_offset_minutes);
            A::StatsSheet(Box::new(sheet))
        }
        I::Screen(intent) => A::Screen(super::screen_door::handle(intent)),
    })
}
