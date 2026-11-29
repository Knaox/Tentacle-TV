//! Le MONDE du banc de précision : deux clients, un serveur (Tentacle ou
//! Jellyfin), un réseau à gigue, des horloges décalées — joués milliseconde
//! par milliseconde, et l'ÉCART entre les deux lecteurs (positions vraies)
//! mesuré toutes les 250 ms, comme le fait le banc TypeScript.

use super::super::messages::WtServerMessage;
use super::client::{Client, ClientSpec, Ctx, Observed};
use super::door_link::DoorSpec;
use super::net::{Delivery, Net};
use super::player::Rng;
use super::syncplay_server::SyncPlayServer;
use super::tentacle_server::TentacleServer;

pub const T0: f64 = 1_794_000_000_000.0;
pub const ITEM: &str = "item-a";
pub const START_S: f64 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    /// Le canal du serveur Tentacle (`wt:*`).
    Tentacle,
    /// SyncPlay de Jellyfin, en direct.
    SyncPlay,
}

#[derive(Clone, Copy, Debug)]
pub enum Gesture {
    Pause,
    Play,
    Seek(f64),
    Stall(f64),
    Glitch(f64),
}

#[derive(Clone)]
pub struct Scenario {
    pub seed: u32,
    pub duration_ms: u32,
    pub clients: [ClientSpec; 2],
    /// (instant en ms, client, geste).
    pub script: Vec<(u32, usize, Gesture)>,
}

/// L'écart mesuré entre les deux lecteurs (ms).
#[derive(Debug)]
pub struct Gap {
    /// Écart A − B toutes les 250 ms ; rien quand l'un des deux ne joue pas.
    pub samples: Vec<Option<f64>>,
    pub max_ms: f64,
    /// « Établi » : cinq secondes de lecture commune après la dernière perturbation.
    pub settled_max_ms: f64,
    pub settled_mean_ms: f64,
    pub settled_count: usize,
    /// Les reprises observées chez les deux clients : (instant en ms, client, quoi).
    pub trace: Vec<(f64, usize, Observed)>,
}

pub fn run(scenario: &Scenario, transport: Transport) -> Gap {
    run_with(scenario, transport, None)
}

/// Le même banc ; `door` : les deux clients passent par la porte (`door_link`).
pub fn run_with(scenario: &Scenario, transport: Transport, door: Option<DoorSpec>) -> Gap {
    let direct = transport == Transport::SyncPlay;
    let mut rng = Rng::new(scenario.seed);
    let mut net = Net::new(2);
    let users = [scenario.clients[0].user_id, scenario.clients[1].user_id];
    let seat = |index: usize| {
        let client = Client::new(index, scenario.clients[index].clone(), direct);
        match door {
            Some(door) => client.through_door(door, scenario.seed),
            None => client,
        }
    };
    let mut clients = [seat(0), seat(1)];
    let start_ticks = START_S * 10_000_000.0;
    let mut tentacle = TentacleServer::new(ITEM, &users, start_ticks, T0);
    let mut jellyfin = SyncPlayServer::new(2, start_ticks, T0);

    let mut samples = Vec::new();
    let mut quiet: Vec<f64> = Vec::new();
    let mut last_disturbance = 0_u32;
    for t in 1..=scenario.duration_ms {
        let now = T0 + f64::from(t);
        for client in &mut clients {
            client.player.now = now;
        }
        for client in &mut clients {
            client.tick(&mut Ctx {
                world_now: now,
                net: &mut net,
                rng: &mut rng,
            });
        }
        while let Some(delivery) = net.pop_due(now) {
            match delivery {
                Delivery::UpWt(from, message) => {
                    let Some(cause) = tentacle.apply(users[from], &message, now) else {
                        continue;
                    };
                    let state = tentacle.dto();
                    for (to, client) in clients.iter().enumerate().filter(|(_, client)| client.mounted) {
                        let message = WtServerMessage::State {
                            state: Box::new(state.clone()),
                            origin_user_id: Some(users[from].to_owned()),
                            cause: cause.to_owned(),
                        };
                        net.post(to, false, client.spec.net, now, &mut rng, Delivery::DownWt(to, message));
                    }
                }
                Delivery::UpPing(from, sent) => {
                    net.post(
                        from,
                        false,
                        clients[from].spec.net,
                        now,
                        &mut rng,
                        Delivery::DownPong(from, sent, now),
                    );
                }
                Delivery::UpCall(from, call) => {
                    for (to, message) in jellyfin.handle(from, &call, now) {
                        if clients[to].mounted {
                            net.post(
                                to,
                                false,
                                clients[to].spec.net,
                                now,
                                &mut rng,
                                Delivery::DownJf(to, message),
                            );
                        }
                    }
                }
                Delivery::UpUtc(from, sent) => {
                    let body = SyncPlayServer::utc_time(now);
                    net.post(
                        from,
                        false,
                        clients[from].spec.net,
                        now,
                        &mut rng,
                        Delivery::DownUtc(from, sent, body),
                    );
                }
                Delivery::DownWt(to, _)
                | Delivery::DownPong(to, ..)
                | Delivery::DownJf(to, _)
                | Delivery::DownUtc(to, ..) => {
                    clients[to].deliver(
                        delivery,
                        &mut Ctx {
                            world_now: now,
                            net: &mut net,
                            rng: &mut rng,
                        },
                    );
                }
            }
        }
        for client in &mut clients {
            if client.spec.mount_at_ms != t {
                continue;
            }
            let mut ctx = Ctx {
                world_now: now,
                net: &mut net,
                rng: &mut rng,
            };
            if direct {
                client.mount(None, &jellyfin.welcome(&users, ITEM), &mut ctx);
            } else {
                client.mount(Some(tentacle.dto()), &[], &mut ctx);
            }
        }
        for (_, who, gesture) in scenario.script.iter().filter(|(at, ..)| *at == t) {
            last_disturbance = t;
            clients[*who].gesture(
                gesture,
                &mut Ctx {
                    world_now: now,
                    net: &mut net,
                    rng: &mut rng,
                },
            );
        }
        if t % 250 != 0 {
            continue;
        }
        let room_playing = if direct {
            jellyfin.is_playing()
        } else {
            !tentacle.paused
        };
        let playing = room_playing && clients.iter().all(|client| client.player.moving && client.player.ready);
        if !playing {
            samples.push(None);
            last_disturbance = t;
            continue;
        }
        let gap_ms = (clients[0].player.true_position() - clients[1].player.true_position()) * 1000.0;
        samples.push(Some(gap_ms));
        if t - last_disturbance >= 5_000 {
            quiet.push(gap_ms.abs());
        }
    }
    let mut trace: Vec<(f64, usize, Observed)> = Vec::new();
    for (index, client) in clients.iter_mut().enumerate() {
        trace.extend(client.trace.drain(..).map(|(at, what)| (at, index, what)));
    }
    trace.sort_by(|a, b| a.0.total_cmp(&b.0));
    Gap {
        trace,
        max_ms: samples.iter().flatten().fold(0.0, |max, gap| max.max(gap.abs())),
        settled_max_ms: quiet.iter().copied().fold(0.0, f64::max),
        settled_mean_ms: quiet.iter().sum::<f64>() / quiet.len().max(1) as f64,
        settled_count: quiet.len(),
        samples,
    }
}
