//! Ce que la porte rend de la séance d'un appareil (`watchTogether.session*`).

use super::super::chat::runtime as chat;
use super::super::chat::view::chat_view;
use super::super::lobby;
use super::super::program;
use super::super::{WatchTogetherAnswer as A, WatchTogetherIntent as I};
use super::view::{SessionView, direct_view, server_view};
use super::{actions, runtime};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// La vue de la séance, quel que soit son canal ; en direct, l'accès est relu s'il ne l'a jamais été.
async fn view(context: &CoreContext) -> SessionView {
    match context.session.mode() {
        Some(SessionMode::Direct) => {
            let access = match lobby::known_access(context) {
                Some(access) => Some(access),
                None => lobby::access(context).await.ok(),
            };
            direct_view(context, access)
        }
        Some(SessionMode::Server) => server_view(context),
        None => SessionView::idle(None),
    }
}

/// Rend la réponse d'un geste de séance ; `Err(intention)` : elle n'est pas à la séance.
pub async fn handle(context: &CoreContext, intent: I) -> Result<Result<A, Refusal>, I> {
    Ok(match intent {
        I::SessionOpen => {
            if context.session.mode() == Some(SessionMode::Server)
                && !runtime::is_running(context)
                && let Err(refusal) = runtime::open(context).await
            {
                return Ok(Err(refusal));
            }
            // En direct : la veille des invitations démarre avec la séance.
            super::super::direct::invites::watch(context);
            Ok(A::SessionOpen(Box::new(view(context).await)))
        }
        I::SessionClose => {
            runtime::close(context);
            super::super::direct::invites::stop(context).await;
            Ok(A::SessionClose)
        }
        I::SessionView => Ok(A::SessionView(Box::new(view(context).await))),
        I::SessionCreate { item_id, group_name } => actions::create(context, item_id, &group_name)
            .await
            .map(|()| A::SessionCreate),
        I::SessionInvite { users } => actions::invite(context, users)
            .await
            .map(|count| A::SessionInvite(count as u32)),
        I::SessionRespond { invite_id, accept } => actions::respond(context, invite_id, accept)
            .await
            .map(|()| A::SessionRespond),
        I::SessionLeave => actions::leave(context).await.map(|()| A::SessionLeave),
        I::SessionKick { user_id } => actions::kick(context, &user_id).await.map(|()| A::SessionKick),
        I::SessionJoinHere => actions::join_here(context).await.map(|()| A::SessionJoinHere),
        I::SessionJoinPlayback => actions::join_playback(context).await.map(|()| A::SessionJoinPlayback),
        I::SessionProgram { item_id } => program::choose(context, item_id).await.map(|()| A::SessionProgram),
        I::SessionLaunch { item_id } => {
            program::prepare_launch(context, &item_id).await;
            Ok(A::SessionLaunch)
        }
        I::InboxClaim { invite_ids } => super::super::inbox_shown::claim_on_device(context, &invite_ids)
            .await
            .map(A::InboxClaim),
        I::InvitableUsers => actions::invitable_users(context).await.map(A::InvitableUsers),
        I::InviteCandidates { query } => actions::invite_candidates(context, &query)
            .await
            .map(A::InviteCandidates),
        I::ChatView => Ok(A::ChatView(Box::new(chat_view(context)))),
        I::ChatSend { text } => Ok(A::ChatSend(chat::send_text(context, &text))),
        I::ChatReaction { emoji } => Ok(A::ChatReaction(chat::send_reaction(context, &emoji))),
        I::ChatGif { gif } => Ok(A::ChatGif(chat::send_gif(context, &gif))),
        I::ChatSetOpen { open } => {
            chat::set_open(context, open);
            Ok(A::ChatSetOpen)
        }
        I::ChatTyping => {
            chat::notify_typing(context);
            Ok(A::ChatTyping)
        }
        I::ChatGifs { query, language } => Ok(A::ChatGifs(
            super::super::chat::gifs::search(context, &query, &language).await,
        )),
        other => return Err(other),
    })
}
