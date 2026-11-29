//! Un CLIENT du banc de précision : le moteur de synchronisation, son
//! estimateur d'horloge, un lecteur simulé — et, selon le transport, le canal
//! Tentacle tel quel ou l'adaptateur SyncPlay. Le moteur est LE MÊME dans les
//! deux cas : seul change ce qui l'entoure.

use serde_json::Value;

use super::super::clock_sync::ClockSync;
use super::super::engine::{EngineOutput, EngineProps, Env, PlayerPort, Step, SyncEngine};
use super::super::messages::WtServerMessage;
use super::super::model::WtRoomState;
use super::super::room_state::is_stale_room_state;
use super::super::syncplay::{GroupUpdate, SendCommand, SyncPlayAdapter, parse_utc_time_response};
use super::door_link::DoorLink;
use super::net::{Delivery, Net, NetSpec};
use super::player::{PlayerSpec, Rng, SimPlayer};
use super::world::{ITEM, START_S, T0};

#[derive(Clone, Debug)]
pub struct ClientSpec {
    pub user_id: &'static str,
    /// Horloge murale de l'appareil − horloge du serveur (ms), et sa dérive (ppm).
    pub clock_offset_ms: f64,
    pub clock_skew_ppm: f64,
    pub mount_at_ms: u32,
    pub net: NetSpec,
    pub player: PlayerSpec,
}

/// Ce que le banc observe d'une reprise, côté lecteur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Observed {
    /// Une reprise est reçue : de combien elle précède son heure, où est le
    /// lecteur par rapport à la position convenue, et s'il est en pause.
    ResumeReceived { lead_ms: f64, off_ms: f64, paused: bool },
    /// Le lecteur se met VRAIMENT à avancer : son retard sur l'heure convenue
    /// et son écart à la position convenue.
    Started { late_ms: f64, off_ms: f64 },
}

/// Ce dont un client a besoin pour agir : l'heure du monde et le réseau.
pub struct Ctx<'a> {
    pub world_now: f64,
    pub net: &'a mut Net,
    pub rng: &'a mut Rng,
}

pub struct Client {
    index: usize,
    pub spec: ClientSpec,
    engine: SyncEngine,
    clock: ClockSync,
    pub player: SimPlayer,
    room: Option<WtRoomState>,
    /// Présent en direct sur Jellyfin ; absent sur le canal Tentacle.
    adapter: Option<SyncPlayAdapter>,
    pub mounted: bool,
    /// Cadence d'échantillonnage d'horloge demandée par le moteur, prochaine échéance (heure du monde).
    cadence: Option<f64>,
    next_sample_at: Option<f64>,
    /// Ce que le banc observe des reprises : (heure du monde depuis le départ, quoi).
    pub trace: Vec<(f64, Observed)>,
    /// La dernière reprise reçue : son heure (horloge du monde) et sa position (s).
    resume_at: Option<(f64, f64)>,
    was_moving: bool,
    /// Le lecteur vu à travers la porte ; absent : le moteur lit le lecteur lui-même.
    pub(super) door: Option<DoorLink>,
}

impl Client {
    pub fn new(index: usize, spec: ClientSpec, direct: bool) -> Self {
        let device = format!("dev{index}");
        Self {
            index,
            engine: SyncEngine::new(device.clone()),
            clock: ClockSync::default(),
            player: SimPlayer::new(spec.player.clone(), T0),
            room: None,
            adapter: direct.then(|| SyncPlayAdapter::new(spec.user_id, spec.user_id, device)),
            mounted: false,
            cadence: None,
            next_sample_at: None,
            trace: Vec::new(),
            resume_at: None,
            was_moving: false,
            door: None,
            spec,
        }
    }

    /// L'heure murale de CET appareil : décalée, et qui dérive.
    pub(super) fn index_for_door(&self) -> u32 {
        self.index as u32
    }

    /// L'heure murale de CET appareil : décalée, et qui dérive.
    pub(super) fn local(&self, world_now: f64) -> f64 {
        (world_now + self.spec.clock_offset_ms + self.spec.clock_skew_ppm * 1e-6 * (world_now - T0)).round()
    }

    fn env(&self, world_now: f64) -> Env {
        let now = self.local(world_now);
        Env {
            now,
            perf_now: world_now - T0,
            socket_open: true,
            clock_offset_ms: self.clock.offset_ms(now),
            clock_rtt_ms: self.clock.rtt_ms(now),
        }
    }

    /// Un pas du moteur, puis l'acheminement de ce qu'il a sorti.
    pub(super) fn step<R>(&mut self, ctx: &mut Ctx<'_>, run: impl FnOnce(&mut SyncEngine, &mut Step<'_>) -> R) -> R {
        let env = self.env(ctx.world_now);
        let mut out = Vec::new();
        let port: &mut dyn PlayerPort = match self.door.as_mut() {
            Some(link) => link.port(env.now),
            None => &mut self.player,
        };
        let result = run(
            &mut self.engine,
            &mut Step {
                env,
                player: Some(port),
                out: &mut out,
            },
        );
        if let Some(link) = self.door.as_mut() {
            link.send_commands(ctx.world_now);
        }
        for output in out {
            match output {
                EngineOutput::Send(message) => match self.adapter.as_mut() {
                    None => self.post(ctx, Delivery::UpWt(self.index, message)),
                    Some(adapter) => {
                        for call in adapter.translate(&message, env.server_now()) {
                            self.post(ctx, Delivery::UpCall(self.index, call));
                        }
                    }
                },
                EngineOutput::SampleClock => self.sample_clock(ctx),
                EngineOutput::SetClockSampling(cadence) => {
                    self.cadence = cadence;
                    self.next_sample_at = cadence.map(|cadence| ctx.world_now + cadence);
                }
            }
        }
        result
    }

    fn post(&self, ctx: &mut Ctx<'_>, delivery: Delivery) {
        ctx.net
            .post(self.index, true, self.spec.net, ctx.world_now, ctx.rng, delivery);
    }

    /// Un échantillon d'horloge : `ping` du canal Tentacle, `GetUtcTime` de Jellyfin.
    fn sample_clock(&self, ctx: &mut Ctx<'_>) {
        let sent = self.local(ctx.world_now);
        let sample = if self.adapter.is_some() {
            Delivery::UpUtc(self.index, sent)
        } else {
            Delivery::UpPing(self.index, sent)
        };
        self.post(ctx, sample);
    }

    fn render(&mut self, ctx: &mut Ctx<'_>) {
        let props = EngineProps {
            room: self.room.clone(),
            is_in_group: true,
            self_id: Some(self.spec.user_id.to_owned()),
            item_id: Some(ITEM.to_owned()),
            claim_start_seconds: None,
        };
        self.step(ctx, |engine, step| engine.render(props, step));
    }

    /// Le lecteur s'ouvre dans la salle. `welcome` : ce que Jellyfin dit à une
    /// session qui entre (en direct) ; `room` : l'état de la salle (canal Tentacle).
    pub fn mount(&mut self, room: Option<WtRoomState>, welcome: &[Value], ctx: &mut Ctx<'_>) {
        self.mounted = true;
        self.player.now = ctx.world_now;
        self.player.load(START_S);
        self.door_mounted(ctx.world_now);
        self.sample_clock(ctx);
        self.room = room;
        if let Some(adapter) = self.adapter.as_mut() {
            let server_now = ctx.world_now;
            for message in welcome {
                if let Some(update) = GroupUpdate::parse(&message["Data"]) {
                    adapter.on_group_update(&update, server_now);
                }
            }
            self.room = adapter.room();
        }
        self.render(ctx);
    }

    /// Ce qui arrive à échéance pour ce client : minuteries du moteur,
    /// évènements du lecteur, cadence d'horloge.
    pub fn tick(&mut self, ctx: &mut Ctx<'_>) {
        if !self.mounted {
            return;
        }
        self.door_deliver_commands(ctx.world_now);
        while self
            .engine
            .next_due()
            .is_some_and(|due| due <= self.local(ctx.world_now))
        {
            self.step(ctx, |engine, step| engine.advance_one(step));
        }
        for event in self.player.due_events() {
            self.report(event, ctx);
        }
        self.door_pump(ctx);
        // Diagnostic : le lecteur se met VRAIMENT à avancer — à quelle distance de l'heure et de la position convenues.
        if self.player.moving && !self.was_moving {
            let position = self.player.true_position();
            if let Some((when, target)) = self.resume_at.take() {
                let observed = Observed::Started {
                    late_ms: ctx.world_now - when,
                    off_ms: (position - target) * 1000.0,
                };
                self.trace.push((ctx.world_now - T0, observed));
            }
        }
        self.was_moving = self.player.moving;
        if let Some(at) = self.next_sample_at.filter(|at| *at <= ctx.world_now) {
            self.sample_clock(ctx);
            self.next_sample_at = self.cadence.map(|cadence| at + cadence);
        }
    }

    /// Un message du serveur arrive sur le canal de ce client.
    pub fn deliver(&mut self, delivery: Delivery, ctx: &mut Ctx<'_>) {
        let env = self.env(ctx.world_now);
        match delivery {
            Delivery::DownPong(_, sent, server_time) => self.clock.record(sent, server_time, env.now),
            Delivery::DownUtc(_, sent, body) => {
                if let Some((received, transmitted)) = parse_utc_time_response(&body) {
                    self.clock.record_exchange(sent, received, transmitted, env.now);
                }
            }
            Delivery::DownWt(_, message) => self.room_message(message, ctx),
            Delivery::DownJf(_, message) => {
                let Some(adapter) = self.adapter.as_mut() else { return };
                let data = &message["Data"];
                let change = match message["MessageType"].as_str() {
                    Some("SyncPlayCommand") => {
                        SendCommand::parse(data).and_then(|command| adapter.on_command(&command, env.server_now()))
                    }
                    Some("SyncPlayGroupUpdate") => {
                        GroupUpdate::parse(data).and_then(|update| adapter.on_group_update(&update, env.server_now()))
                    }
                    _ => None,
                };
                if let Some(change) = change {
                    // SyncPlay ne nomme pas l'auteur : c'est l'adaptateur qui reconnaît mes demandes.
                    let origin_user_id = change.own.then(|| self.spec.user_id.to_owned());
                    let state = Box::new(change.state);
                    self.room_message(
                        WtServerMessage::State {
                            state,
                            origin_user_id,
                            cause: change.cause.to_owned(),
                        },
                        ctx,
                    );
                }
            }
            _ => {}
        }
    }

    /// Un état de salle : l'écho des intents d'abord, puis la séance, puis le moteur.
    fn room_message(&mut self, message: WtServerMessage, ctx: &mut Ctx<'_>) {
        if let WtServerMessage::State { state, cause, .. } = &message
            && !state.paused
            && (cause == "schedule" || cause == "play")
        {
            // L'heure de reprise est celle du serveur, qui est l'heure du monde.
            let target = state.position_ticks / 10_000_000.0;
            let observed = Observed::ResumeReceived {
                lead_ms: state.state_at_server_time - ctx.world_now,
                off_ms: (self.player.true_position() - target) * 1000.0,
                paused: self.player.paused,
            };
            self.trace.push((ctx.world_now - T0, observed));
            self.resume_at = Some((state.state_at_server_time, target));
        }
        self.step(ctx, |engine, step| engine.on_socket_message(&message, step));
        if let WtServerMessage::State { state, .. } = message
            && !is_stale_room_state(self.room.as_ref(), &state)
        {
            self.room = Some(*state);
            self.render(ctx);
        }
    }
}
