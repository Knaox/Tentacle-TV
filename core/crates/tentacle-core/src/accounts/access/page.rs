//! LA PAGE D'UN COMPTE BLOQUÉ, prête à dessiner : ses mots (clés de l'espace `accountAccess`), les heures permises et la
//! réouverture écrites dans la langue de l'app, les sorties qu'on y propose. L'état est celui que le moteur tient (`held`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::contract::AccountAccessState;
use super::door::ZoneSpec;
use super::held::{self, AccountAccessPage};
use super::view::{Reopening, account_access_view};
use crate::context::CoreContext;
use crate::text::calendar::days_from_civil;
use crate::text::when::{WhenStyle, format_when, is_french};

const FR_DAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const EN_DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// Minuit, la fin d'une journée : dit en mot (`accountAccess:midnight`).
const MIDNIGHT: f64 = 1_440.0;

/// Une sortie de la page, dans son ordre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AccountAccessAction {
    /// Une session de profil : retour au compte de l'appareil, puis « Qui regarde ? ».
    SwitchProfile,
    SignOut,
    ChangeServer,
    /// La session est morte : la fermer ramène à la connexion.
    Reconnect,
}

/// Une plage permise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountAccessHours {
    /// `accountAccess:days.…`.
    pub day_key: String,
    /// `None` : minuit.
    pub from: Option<String>,
    pub to: Option<String>,
}

/// Quand Tentacle rouvre : la phrase, et ce qu'elle nomme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountAccessReopening {
    /// `accountAccess:reopening.…`.
    pub key: String,
    pub time: String,
    pub day: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountAccessPageView {
    /// Dans l'espace `accountAccess`, comme toutes les clés de cette page.
    pub title_key: String,
    pub body_key: String,
    pub hours: Vec<AccountAccessHours>,
    pub reopening: Option<AccountAccessReopening>,
    pub actions: Vec<AccountAccessAction>,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub footer_key: Option<crate::wire::FixedStr>,
}

/// Une heure de la journée (minutes), écrite comme les autres heures de l'app.
fn clock(minutes: f64, lang: &str) -> Option<String> {
    (minutes < MIDNIGHT).then(|| format_when(minutes * 60_000.0, 0, lang, WhenStyle::Clock))
}

fn reopening_words(reopening: &Reopening, zone: &ZoneSpec, lang: &str) -> AccountAccessReopening {
    let (kind, at) = match *reopening {
        Reopening::Today { at } => ("today", Some(at)),
        Reopening::Tomorrow { at } => ("tomorrow", Some(at)),
        Reopening::Later { at } => ("later", Some(at)),
        Reopening::Never => ("never", None),
        Reopening::Unknown => ("unknown", None),
    };
    let words = |at: f64| {
        #[allow(clippy::cast_possible_truncation)]
        let offset = zone.offset_at(at) as i32;
        let local = crate::text::calendar::civil_time(at, offset);
        // Le 1970-01-01 était un jeudi (3), lundi à zéro.
        let day = (days_from_civil(local.year, local.month, local.day) + 3).rem_euclid(7) as usize;
        let names = if is_french(lang) { &FR_DAYS } else { &EN_DAYS };
        (format_when(at, offset, lang, WhenStyle::Clock), names[day].to_owned())
    };
    let (time, day) = at.map(words).unwrap_or_default();
    AccountAccessReopening {
        key: format!("reopening.{kind}"),
        time,
        day,
    }
}

/// PUR : la page d'un état, à cette heure, dans cette langue. `in_profile` : la session est celle d'un profil de la Famille.
pub fn compose(
    page: &AccountAccessPage,
    in_profile: bool,
    now: f64,
    zone: &ZoneSpec,
    lang: &str,
) -> Option<AccountAccessPageView> {
    let AccountAccessPage::Blocked(blocked) = page else {
        return Some(AccountAccessPageView {
            title_key: "reconnect.title".to_owned(),
            body_key: "reconnect.body".to_owned(),
            hours: Vec::new(),
            reopening: None,
            actions: vec![AccountAccessAction::Reconnect],
            footer_key: None,
        });
    };
    let view = account_access_view(blocked, now, &|ms| zone.offset_at(ms))?;
    let lifts_by_itself = matches!(blocked, AccountAccessState::OutsideSchedule { .. });
    Some(AccountAccessPageView {
        title_key: view.title_key,
        body_key: view.body_key,
        hours: view
            .lines
            .iter()
            .map(|line| AccountAccessHours {
                day_key: format!("days.{}", line.day),
                from: clock(line.start, lang),
                to: clock(line.end, lang),
            })
            .collect(),
        reopening: view
            .reopening
            .as_ref()
            .map(|reopening| reopening_words(reopening, zone, lang)),
        actions: if in_profile {
            vec![AccountAccessAction::SwitchProfile, AccountAccessAction::SignOut]
        } else {
            vec![AccountAccessAction::SignOut, AccountAccessAction::ChangeServer]
        },
        footer_key: Some(if lifts_by_itself { "footer" } else { "footerDisabled" }),
    })
}

/// `accounts/accessPage` — la page à mettre à la place de l'app ; `None` : l'app se montre.
pub async fn read(context: &CoreContext, zone: &ZoneSpec, lang: &str) -> Option<AccountAccessPageView> {
    let page = held::page(context)?;
    let in_profile = crate::session::in_profile(context).await;
    #[allow(clippy::cast_precision_loss)]
    compose(&page, in_profile, context.now_ms() as f64, zone, lang)
}
