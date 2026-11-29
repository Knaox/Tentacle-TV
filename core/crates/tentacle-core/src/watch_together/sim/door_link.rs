//! Le banc de précision À TRAVERS LA PORTE : le moteur ne lit plus le lecteur
//! lui-même, il ne voit que les instantanés que le « client » lui pousse
//! (`drive::snapshot`), et ses ordres mettent le temps d'une traversée à
//! atteindre le lecteur. C'est ce que vivra une app branchée sur le cœur.
//!
//! Le client pousse un instantané à chaque évènement de son lecteur (avec
//! l'évènement), et un de loin en loin. Les deux sens gardent leur ordre.

use super::super::drive::snapshot::{PlayerCommand, PlayerSnapshot, SnapshotPlayer};
use super::super::engine::{PlayerPort, Precision};
use super::client::{Client, Ctx};
use super::player::{PlayerEvent, Rng};

/// Ce que coûte la porte : la durée d'une traversée (ms), et le rythme des instantanés de routine.
#[derive(Clone, Copy, Debug)]
pub struct DoorSpec {
    pub latency_min_ms: f64,
    pub latency_max_ms: f64,
    pub snapshot_every_ms: f64,
}

pub struct DoorLink {
    spec: DoorSpec,
    /// Son propre hasard : la gigue du réseau reste celle du banc sans porte.
    rng: Rng,
    model: SnapshotPlayer,
    /// Ordres en route vers le lecteur : (arrivée, heure du monde ; ordre).
    commands: Vec<(f64, PlayerCommand)>,
    /// Instantanés (et évènements) en route vers le cœur.
    inbound: Vec<(f64, PlayerSnapshot, Option<PlayerEvent>)>,
    next_snapshot_at: f64,
}

impl DoorLink {
    fn new(spec: DoorSpec, seed: u32, precision: Precision) -> Self {
        Self {
            spec,
            rng: Rng::new(seed),
            model: SnapshotPlayer::new(precision),
            commands: Vec::new(),
            inbound: Vec::new(),
            next_snapshot_at: 0.0,
        }
    }

    fn crossing(&mut self) -> f64 {
        self.spec.latency_min_ms + self.rng.next() * (self.spec.latency_max_ms - self.spec.latency_min_ms)
    }

    /// Le lecteur tel que le moteur le voit pendant ce pas.
    pub(super) fn port(&mut self, local_now: f64) -> &mut dyn PlayerPort {
        self.model.begin(local_now);
        &mut self.model
    }

    /// Les ordres du pas partent vers le lecteur, dans l'ordre.
    pub(super) fn send_commands(&mut self, world_now: f64) {
        for command in self.model.take_commands() {
            let last = self.commands.last().map_or(0.0, |(due, _)| *due);
            let due = (world_now + self.crossing()).max(last);
            self.commands.push((due, command));
        }
    }
}

impl Client {
    /// Ce client passe par la porte.
    pub fn through_door(mut self, spec: DoorSpec, seed: u32) -> Self {
        let own_seed = seed.wrapping_mul(2_654_435_761).wrapping_add(self.index_for_door());
        self.door = Some(DoorLink::new(spec, own_seed, self.spec.player.precision));
        self
    }

    fn snapshot_now(&mut self, world_now: f64) -> PlayerSnapshot {
        PlayerSnapshot {
            position_seconds: self.player.position_seconds(),
            paused: self.player.is_paused(),
            media_ready: self.player.is_media_ready(),
            seeking: self.player.is_seeking(),
            buffering: None,
            rate: None,
            at_ms: self.local(world_now),
        }
    }

    /// Au montage, le client dit d'abord ce qu'est son lecteur (avant le premier rendu).
    pub(super) fn door_mounted(&mut self, world_now: f64) {
        let snapshot = self.snapshot_now(world_now);
        if let Some(link) = self.door.as_mut() {
            link.model.apply(&snapshot);
            link.next_snapshot_at = world_now + link.spec.snapshot_every_ms;
        }
    }

    /// Les ordres arrivés : le lecteur les exécute.
    pub(super) fn door_deliver_commands(&mut self, world_now: f64) {
        let Some(link) = self.door.as_mut() else { return };
        let arrived = link.commands.iter().take_while(|(due, _)| *due <= world_now).count();
        let commands: Vec<PlayerCommand> = link.commands.drain(..arrived).map(|(_, command)| command).collect();
        for command in commands {
            match command {
                PlayerCommand::Play => self.player.play(),
                PlayerCommand::Pause => self.player.pause(),
                PlayerCommand::SeekTo { seconds } => self.player.seek_to(seconds),
                PlayerCommand::SetRate { rate } => self.player.set_rate(rate),
                PlayerCommand::CancelAutoNext | PlayerCommand::PrimeGesture => {}
            }
        }
    }

    fn door_push(&mut self, event: Option<PlayerEvent>, world_now: f64) {
        let snapshot = self.snapshot_now(world_now);
        if let Some(link) = self.door.as_mut() {
            let last = link.inbound.last().map_or(0.0, |(due, _, _)| *due);
            let due = (world_now + link.crossing()).max(last);
            link.inbound.push((due, snapshot, event));
        }
    }

    /// Un évènement du lecteur : rapporté au moteur — tout de suite, ou par la porte.
    pub(super) fn report(&mut self, event: PlayerEvent, ctx: &mut Ctx<'_>) {
        if self.door.is_some() {
            self.door_push(Some(event), ctx.world_now);
        } else {
            self.player_event(event, ctx);
        }
    }

    /// L'instantané de routine, puis ce qui est arrivé au cœur : l'instantané d'abord, l'évènement ensuite.
    pub(super) fn door_pump(&mut self, ctx: &mut Ctx<'_>) {
        let world_now = ctx.world_now;
        let Some(link) = self.door.as_mut() else { return };
        if world_now >= link.next_snapshot_at {
            link.next_snapshot_at = world_now + link.spec.snapshot_every_ms;
            self.door_push(None, world_now);
        }
        loop {
            let Some(link) = self.door.as_mut() else { return };
            if !link.inbound.first().is_some_and(|(due, _, _)| *due <= world_now) {
                return;
            }
            let (_, snapshot, event) = link.inbound.remove(0);
            link.model.apply(&snapshot);
            if let Some(event) = event {
                self.player_event(event, ctx);
            }
        }
    }
}
