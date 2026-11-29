//! Sur la porte : LA COQUILLE DE LECTURE tenue par le cœur (`playback::overlay`).
//!
//! Le lecteur donne ses faits à chaque pas, ou un geste ; la réponse dit
//! l'habillage à montrer et les gestes que le lecteur joue lui-même. Jamais un
//! refus : une séance inconnue naît au premier pas. En séance Watch Together
//! tenue par le cœur, les faits de la salle s'y ajoutent ici (`playback_link`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::overlay::flash::{self, FlashInput, FlashState, FlashStep};
use crate::playback::overlay::{
    PlaybackOverlayFacts, PlaybackOverlayGesture, PlaybackOverlayView, overlay_close, overlay_frame,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackOverlayIntent {
    /// Un pas : les faits du lecteur, et le geste de l'utilisateur s'il y en a un.
    #[serde(rename = "overlayFrame")]
    OverlayFrame {
        /// La clé de la séance, donnée par le lecteur (une par lecteur monté).
        session: String,
        facts: Box<PlaybackOverlayFacts>,
        #[serde(default)]
        #[ts(optional = nullable)]
        gesture: Option<PlaybackOverlayGesture>,
    },
    /// Le lecteur est démonté : la séance est oubliée.
    #[serde(rename = "overlayClose")]
    OverlayClose { session: String },
    /// Le badge central (lecture / pause, son) : faut-il l'annoncer ? Pur — le lecteur garde
    /// l'état rendu et le redonne au pas suivant. `arm` : la prochaine bascule de pause sera
    /// avalée (un glissement de la barre qui met lui-même en pause), posé avant de décider.
    #[serde(rename = "flashDecide")]
    FlashDecide {
        #[serde(default)]
        #[ts(optional = nullable)]
        state: Option<FlashState>,
        input: FlashInput,
        #[serde(default)]
        arm: bool,
    },
    /// La pilule de saut : le total à montrer après un saut de `delta` secondes (`shown` : ce
    /// que la pilule montre déjà, 0 si elle n'est pas là).
    #[serde(rename = "skipFlash")]
    SkipFlash { shown: f64, delta: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackOverlayAnswer {
    #[serde(rename = "overlayFrame")]
    OverlayFrame(Box<PlaybackOverlayView>),
    #[serde(rename = "overlayClose")]
    OverlayClose(()),
    #[serde(rename = "flashDecide")]
    FlashDecide(FlashStep),
    #[serde(rename = "skipFlash")]
    SkipFlash(f64),
}

pub fn handle(context: &CoreContext, intent: PlaybackOverlayIntent) -> Result<PlaybackOverlayAnswer, Refusal> {
    Ok(match intent {
        PlaybackOverlayIntent::OverlayFrame {
            session,
            mut facts,
            gesture,
        } => {
            // La séance Watch Together : le cœur la tient (SyncPlay en direct, canal du serveur), il
            // remplit ce que le lecteur n'a pas dit — décompte commun, salle pas « tous prêts ». Un
            // client qui tient encore sa propre séance dit `groupSession` lui-même : rien ne change.
            let by_core = crate::watch_together::playback_link::fill_overlay_facts(context, &mut facts);
            let view = overlay_frame(context, &session, &facts, gesture);
            // Ce que ce pas dit à la salle (proposer un saut, un refus) part par le cœur.
            if by_core && let Some(item_id) = facts.item_id.as_deref() {
                crate::watch_together::playback_link::apply_overlay_effects(context, item_id, &view.effects);
            }
            PlaybackOverlayAnswer::OverlayFrame(Box::new(view))
        }
        PlaybackOverlayIntent::OverlayClose { session } => {
            overlay_close(context, &session);
            PlaybackOverlayAnswer::OverlayClose(())
        }
        PlaybackOverlayIntent::FlashDecide { state, input, arm } => {
            let state = state.unwrap_or_default();
            let state = if arm { flash::arm(state, input.now) } else { state };
            PlaybackOverlayAnswer::FlashDecide(flash::decide_flash(state, input))
        }
        PlaybackOverlayIntent::SkipFlash { shown, delta } => {
            PlaybackOverlayAnswer::SkipFlash(flash::skip_accumulate(shown, delta))
        }
    })
}
