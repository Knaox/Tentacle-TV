//! LA SÉANCE PAR LA PORTE, en JSON, comme une app : un Jellyfin de doublure, un lecteur joué à la main (ce qu'il
//! raconte), et tout ce que le moteur en dit. Ni écran, ni libmpv, ni temps réel.

mod chosen;
mod company;
mod company_rules;
mod device;
mod kept;
mod lost_jump;
mod native;
mod native_life;
mod native_sound;
mod native_tv;
mod phone;
mod reading;
mod screen;
mod trouble;

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, HttpRequest, HttpResponse, TransportError};

/// Ce que répond Jellyfin.
pub(super) struct Jellyfin {
    pub item: Value,
    pub info: Value,
    pub info_status: u16,
    pub segments: Value,
    /// Tout est coupé.
    pub silent: bool,
    /// Ce que le compte en sait (`UserItems/…/UserData`), et ce qu'on y a écrit.
    pub user_data: Value,
    pub written: Vec<Value>,
    /// Les sondes trouvent le film et son flux ; sinon ils manquent (404).
    pub serves: bool,
    /// Ce qui lui a été dit de la lecture : `Playing`, `Progress`, `Stopped`, et l'instant (secondes).
    pub reports: Vec<(String, f64)>,
    /// Les négociations : l'adresse demandée.
    pub negotiations: Vec<String>,
}

fn ticks(body: &[u8]) -> f64 {
    let body: Value = serde_json::from_slice(body).unwrap_or_default();
    body["PositionTicks"].as_f64().unwrap_or(-1.0) / 10_000_000.0
}

impl Jellyfin {
    fn answer(&mut self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        if self.silent {
            return Err(TransportError::Unreachable);
        }
        let path = path_and_query(&request.url);
        let path = path.strip_prefix("/api/jellyfin").unwrap_or(path);
        let line = path.split('?').next().unwrap_or_default();
        let ok = |value: &Value| Ok(json_response(200, &value.to_string()));
        if request.method == HttpMethod::Post && line.ends_with("/PlaybackInfo") {
            self.negotiations.push(path.to_owned());
            return Ok(json_response(self.info_status, &self.info.to_string()));
        }
        if let Some(kind) = line.strip_prefix("/Sessions/Playing") {
            let kind = if kind.is_empty() { "Playing" } else { &kind[1..] };
            let body = request.body.clone().unwrap_or_default();
            self.reports.push((kind.to_owned(), ticks(&body)));
            return Ok(json_response(204, ""));
        }
        if line == "/UserItems/film1/UserData" {
            if request.method == HttpMethod::Post {
                let body = request.body.as_deref().unwrap_or_default();
                self.written.push(serde_json::from_slice(body).unwrap_or_default());
            }
            return ok(&self.user_data);
        }
        match line {
            "/System/Info/Public" => ok(&json!({ "Id": "jellyfin-de-test", "Version": "10.11.0" })),
            "/Items/film1" => ok(&self.item),
            "/MediaSegments/film1" => ok(&self.segments),
            _ if self.serves && line.to_ascii_lowercase().starts_with("/videos/") => Ok(json_response(206, "")),
            _ => Ok(json_response(404, "")),
        }
    }
}

/// Un film : une piste française, une anglaise, un sous-titre texte et une image.
fn film(resume_seconds: f64) -> Value {
    json!({
        "Id": "film1", "Type": "Movie", "Name": "Mire", "RunTimeTicks": 60_000_000_000_i64,
        "UserData": { "PlaybackPositionTicks": resume_seconds * 1e7, "Played": false },
        "MediaSources": [source()],
    })
}

fn source() -> Value {
    json!({
        "Id": "src1", "Container": "mkv", "Bitrate": 12_000_000, "DefaultAudioStreamIndex": 1,
        "SupportsDirectPlay": true, "SupportsDirectStream": true,
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "hevc", "Width": 1920, "Height": 1080, "VideoRangeType": "SDR",
              "BitRate": 11_000_000 },
            { "Type": "Audio", "Index": 1, "Codec": "eac3", "Language": "fra", "Channels": 6, "IsDefault": true,
              "DisplayTitle": "Français - EAC3 - 5.1", "BitRate": 640_000 },
            { "Type": "Audio", "Index": 2, "Codec": "aac", "Language": "eng", "Channels": 2,
              "DisplayTitle": "Anglais - AAC - Stéréo", "BitRate": 192_000 },
            { "Type": "Subtitle", "Index": 3, "Codec": "subrip", "Language": "fra", "IsTextSubtitleStream": true,
              "DisplayTitle": "Français - SUBRIP" },
            { "Type": "Subtitle", "Index": 4, "Codec": "PGSSUB", "Language": "eng", "IsTextSubtitleStream": false,
              "DisplayTitle": "Anglais - PGSSUB" },
        ],
    })
}

/// La réponse d'une lecture du fichier tel quel.
fn as_a_file() -> Value {
    json!({ "PlaySessionId": "ps1", "MediaSources": [source()] })
}

/// La réponse d'une conversion : un HLS.
fn converted() -> Value {
    let mut source = source();
    source["SupportsDirectPlay"] = json!(false);
    source["TranscodingUrl"] =
        json!("/videos/film1/master.m3u8?VideoCodec=h264&AudioCodec=aac&TranscodeReasons=VideoCodecNotSupported");
    json!({ "PlaySessionId": "ps2", "MediaSources": [source] })
}

/// L'app : elle ouvre, elle raconte, elle écoute.
pub(super) struct App {
    pub host: TestHost,
    pub jellyfin: Rc<RefCell<Jellyfin>>,
    heard: Rc<RefCell<Vec<Value>>>,
    pub session: u64,
}

impl App {
    pub fn on(host: TestHost, item: Value, info: Value) -> Self {
        let jellyfin = Rc::new(RefCell::new(Jellyfin {
            item,
            info,
            info_status: 200,
            segments: json!({ "Items": [] }),
            silent: false,
            serves: false,
            user_data: json!({ "Played": false, "PlaybackPositionTicks": 0 }),
            written: Vec::new(),
            reports: Vec::new(),
            negotiations: Vec::new(),
        }));
        let served = jellyfin.clone();
        host.http
            .handle(move |request| Some(served.borrow_mut().answer(request)));
        let heard = Rc::new(RefCell::new(Vec::new()));
        let sink = heard.clone();
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).expect("un évènement est du JSON");
            if event["domain"] == "playback" && event["type"] == "session" {
                sink.borrow_mut().push(event);
            }
        });
        Self {
            host,
            jellyfin,
            heard,
            session: 0,
        }
    }

    pub fn direct(item: Value, info: Value) -> Self {
        Self::on(TestHost::with_direct_session(), item, info)
    }

    /// Une intention acceptée ; rend ses données.
    pub fn ask(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("playback");
        let reply = self.host.ask(intent);
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    }

    pub fn setup() -> Value {
        json!({
            "device": { "kind": "desktop" }, "app": "Essai 1.0", "locale": "fr", "checksStream": true,
            "words": { "default": "Par défaut", "forced": "Forcé", "external": "Externe", "fallback": "Piste {{index}}" },
        })
    }

    /// Ouvre le film et laisse l'ouverture aller au bout ; rend l'ordre d'ouvrir, s'il y en a un.
    pub fn open(&mut self, target: Value, setup: Value) -> Option<Value> {
        let opened = self.ask(json!({ "type": "openSession", "target": target, "setup": setup }));
        self.session = opened["session"].as_u64().expect("un numéro de séance");
        self.host.settle();
        self.last_load()
    }

    pub fn open_film(&mut self) -> Value {
        self.open(json!({ "itemId": "film1" }), Self::setup())
            .expect("un flux remis au lecteur")
    }

    pub fn report(&self, load: u64, mut report: Value) {
        report["load"] = json!(load);
        report["notices"] = report.get("notices").cloned().unwrap_or_else(|| json!([]));
        self.ask(json!({ "type": "sessionReport", "session": self.session, "report": report }));
        self.host.settle();
    }

    /// Le film joue, à cet instant.
    pub fn plays(&self, load: u64, seconds: f64) {
        self.report(load, json!({ "facts": playing(seconds) }));
    }

    /// La première image, ses pistes connues.
    pub fn starts(&self, load: u64, seconds: f64) {
        self.report(
            load,
            json!({ "facts": playing(seconds), "tracks": listed(), "notices": [{ "kind": "firstFrame" }] }),
        );
    }

    /// Le lecteur tombe.
    pub fn falls(&self, load: u64, seconds: f64, fault: Value) {
        let mut facts = playing(seconds);
        facts["phase"] = json!("failed");
        facts["fault"] = fault;
        self.report(load, json!({ "facts": facts }));
    }

    pub fn gesture(&self, gesture: Value) {
        self.ask(json!({ "type": "sessionGesture", "session": self.session, "gesture": gesture }));
        self.host.settle();
    }

    pub fn health(&self, state: &str) {
        self.ask(json!({ "type": "simulateSessionHealth", "session": self.session, "state": state }));
        self.host.settle();
    }

    /// Les nouvelles de cette sorte depuis le dernier relevé, dans l'ordre.
    pub fn told(&self, kind: &str) -> Vec<Value> {
        let news = self.heard.borrow();
        let ours = news.iter().filter(|event| event["session"] == self.session);
        ours.map(|event| event["news"].clone())
            .filter(|news| news["kind"] == kind)
            .collect()
    }

    pub fn orders(&self, kind: &str) -> Vec<Value> {
        let orders = self.told("order").into_iter().map(|news| news["order"].clone());
        orders.filter(|order| order["kind"] == kind).collect()
    }

    fn last_load(&self) -> Option<Value> {
        self.orders("load").pop().map(|order| order["load"].clone())
    }

    pub fn state(&self) -> Value {
        let states = self.told("state");
        states.last().map(|news| news["state"].clone()).unwrap_or_default()
    }

    pub fn close(&self) {
        self.ask(json!({ "type": "closeSession", "session": self.session }));
    }

    pub fn reports(&self) -> Vec<(String, f64)> {
        self.jellyfin.borrow().reports.clone()
    }

    pub fn negotiations(&self) -> Vec<String> {
        self.jellyfin.borrow().negotiations.clone()
    }
}

fn playing(seconds: f64) -> Value {
    json!({
        "phase": "ready", "started": true, "paused": false, "buffering": false, "seeking": false,
        "positionSeconds": seconds, "durationSeconds": 6000.0, "inputBps": 0,
    })
}

/// Ce que mpv liste du fichier : ses deux pistes, le texte et l'image.
fn listed() -> Value {
    json!({
        "audio": [
            { "id": "1", "language": "fra", "codec": "eac3" },
            { "id": "2", "language": "eng", "codec": "aac" },
        ],
        "subtitles": [
            { "id": "1", "language": "fra", "codec": "subrip" },
            { "id": "2", "language": "eng", "codec": "hdmv_pgs_subtitle" },
        ],
        "audioOn": "1", "subtitleOn": { "kind": "off" }, "width": 1920,
    })
}

fn is_at(url: &str, seconds: f64) -> bool {
    url.contains(&format!("StartTimeTicks={:.0}", seconds * 1e7)) && url.contains(TEST_USER_ID)
}
