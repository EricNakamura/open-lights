//! Estado e desenho do visualizador: puro (sem socket), para testar.
//!
//! Ele é um **ouvinte** do fio: só olha os datagramas que chegam em `:6454`
//! (como uma interface Art-Net faria), não fala com o engine do Open Lights.

use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, SocketAddr};

use openlights_artnet::codec::{self, OP_DMX, OP_POLL, OP_POLL_REPLY};

pub const UNIVERSE_SIZE: usize = 512;

#[derive(Debug, Clone)]
pub struct UniverseState {
    pub values: [u8; UNIVERSE_SIZE],
    pub dmx_packets: u64,
    pub sequence: u8,
    /// ms desde a chegada do último ArtDmx (o "agora" vem de fora).
    pub age_ms: u64,
}

impl Default for UniverseState {
    fn default() -> Self {
        Self {
            values: [0; UNIVERSE_SIZE],
            dmx_packets: 0,
            sequence: 0,
            age_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dmx,
    Poll,
    PollReply,
    Other,
}

#[derive(Debug, Default, Clone)]
pub struct Viewer {
    pub universes: BTreeMap<u16, UniverseState>,
    pub sources: BTreeMap<Ipv4Addr, u64>,
    pub packets: u64,
    pub dmx_packets: u64,
    pub polls: u64,
    pub poll_replies: u64,
    pub others: u64,
    pub first_ms: Option<u64>,
    pub last_ms: Option<u64>,
    /// Pedidos de ArtPoll recebidos (para responder com `--reply`).
    pub poll_requests: u64,
}

pub struct Applied {
    pub kind: Kind,
    /// Universo/sequência quando é ArtDmx (para o `--dump`).
    pub universe: u16,
    pub sequence: u8,
}

impl Viewer {
    /// Aplica um datagrama cru; `now_ms` = relógio do chamador.
    pub fn apply(&mut self, data: &[u8], from: SocketAddr, now_ms: u64) -> Applied {
        self.packets += 1;
        if self.first_ms.is_none() {
            self.first_ms = Some(now_ms);
        }
        self.last_ms = Some(now_ms);
        *self
            .sources
            .entry(match from.ip() {
                std::net::IpAddr::V4(ip) => ip,
                std::net::IpAddr::V6(_) => Ipv4Addr::UNSPECIFIED,
            })
            .or_insert(0) += 1;

        match codec::opcode(data) {
            Some(OP_DMX) => {
                self.dmx_packets += 1;
                let Some(dmx) = codec::parse_artdmx(data) else {
                    self.others += 1;
                    return Applied {
                        kind: Kind::Other,
                        universe: 0,
                        sequence: 0,
                    };
                };
                let entry = self.universes.entry(dmx.universe).or_default();
                entry.dmx_packets += 1;
                entry.sequence = dmx.sequence;
                entry.age_ms = 0;
                for (index, value) in dmx.data.iter().enumerate() {
                    if index < UNIVERSE_SIZE {
                        entry.values[index] = *value;
                    }
                }
                Applied {
                    kind: Kind::Dmx,
                    universe: dmx.universe,
                    sequence: dmx.sequence,
                }
            }
            Some(OP_POLL) => {
                self.polls += 1;
                self.poll_requests += 1;
                Applied {
                    kind: Kind::Poll,
                    universe: 0,
                    sequence: 0,
                }
            }
            Some(OP_POLL_REPLY) => {
                self.poll_replies += 1;
                Applied {
                    kind: Kind::PollReply,
                    universe: 0,
                    sequence: 0,
                }
            }
            _ => {
                self.others += 1;
                Applied {
                    kind: Kind::Other,
                    universe: 0,
                    sequence: 0,
                }
            }
        }
    }

    /// Envelhece os universos (chamado a cada frame, mesmo sem pacote).
    pub fn tick(&mut self, delta_ms: u64) {
        for universe in self.universes.values_mut() {
            universe.age_ms = universe.age_ms.saturating_add(delta_ms);
        }
    }

    pub fn rate_hz(&self) -> f64 {
        match (self.first_ms, self.last_ms) {
            (Some(first), Some(last)) if last > first => {
                self.packets as f64 * 1000.0 / (last - first) as f64
            }
            _ => 0.0,
        }
    }

    pub fn active_channels(&self, universe: u16) -> Vec<(usize, u8)> {
        self.universes
            .get(&universe)
            .map(|state| {
                state
                    .values
                    .iter()
                    .enumerate()
                    .filter(|(_, value)| **value > 0)
                    .map(|(index, value)| (index, *value))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Linha do `--dump` (uma por pacote).
    pub fn dump_line(
        &self,
        applied: &Applied,
        from: SocketAddr,
        values: Option<(usize, usize)>,
    ) -> String {
        let elapsed = self.last_ms.unwrap_or(0) - self.first_ms.unwrap_or(0);
        match applied.kind {
            Kind::Dmx => {
                let (universe, sequence) = (applied.universe, applied.sequence);
                let state = self.universes.get(&universe);
                let active = state
                    .map(|state| state.values.iter().filter(|v| **v > 0).count())
                    .unwrap_or(0);
                let mut line = format!(
                    "t={:>8.3}s {from} ArtDmx uni={universe} seq={sequence} ativos={active}",
                    elapsed as f64 / 1000.0
                );
                if let Some((from_channel, to_channel)) = values {
                    if let Some(state) = state {
                        let slice = &state.values[from_channel.min(UNIVERSE_SIZE - 1)
                            ..=to_channel.min(UNIVERSE_SIZE - 1)];
                        let rendered: Vec<String> =
                            slice.iter().map(|value| value.to_string()).collect();
                        line.push_str(&format!(
                            " ch[{from_channel}..{to_channel}]={}",
                            rendered.join(",")
                        ));
                    }
                }
                line
            }
            Kind::Poll => format!("t={:>8.3}s {from} ArtPoll", elapsed as f64 / 1000.0),
            Kind::PollReply => format!("t={:>8.3}s {from} ArtPollReply", elapsed as f64 / 1000.0),
            Kind::Other => format!("t={:>8.3}s {from} outro datagrama", elapsed as f64 / 1000.0),
        }
    }

    /// Tela inteira (ANSI). `universe_filter` restringe o que aparece.
    pub fn render(
        &self,
        filter: &Option<BTreeSet<u16>>,
        color: bool,
        max_universes: usize,
    ) -> String {
        let mut out = String::new();
        let rate = self.rate_hz();
        out.push_str(&format!(
            "Art-Net · {:>6} pacotes ({:.1}/s) · DMX {} · poll {} · reply {} · outros {} · fontes {}\n",
            self.packets, rate, self.dmx_packets, self.polls, self.poll_replies, self.others, self.sources.len()
        ));
        let sources: Vec<String> = self
            .sources
            .iter()
            .map(|(ip, count)| format!("{ip} ({count})"))
            .collect();
        if !sources.is_empty() {
            out.push_str(&format!("fontes: {}\n", sources.join(", ")));
        }
        let shown: Vec<u16> = self
            .universes
            .keys()
            .copied()
            .filter(|universe| {
                filter
                    .as_ref()
                    .map(|set| set.contains(universe))
                    .unwrap_or(true)
            })
            .take(max_universes)
            .collect();
        if shown.is_empty() {
            out.push_str("(nenhum ArtDmx ainda — o app/console está transmitindo nesta rede?)\n");
            return out;
        }
        for universe in shown {
            let state = &self.universes[&universe];
            out.push_str(&format!(
                "\nuniverso {universe} (SubUni {}/Net {}) · seq {} · {} ms · {} pacotes\n",
                universe & 0xFF,
                universe >> 8,
                state.sequence,
                state.age_ms,
                state.dmx_packets
            ));
            for row in 0..16 {
                out.push_str(&format!("{:>5} ", row * 32));
                for column in 0..32 {
                    let value = state.values[row * 32 + column];
                    if color {
                        out.push_str(&format!(
                            "\x1b[48;5;{}m  \x1b[0m",
                            232 + (value as u16 / 11).min(23)
                        ));
                    } else {
                        out.push(match value {
                            0 => '·',
                            1..=63 => '░',
                            64..=127 => '▒',
                            128..=191 => '▓',
                            _ => '█',
                        });
                        out.push(' ');
                    }
                }
                out.push('\n');
            }
            let active = self.active_channels(universe);
            let listed: Vec<String> = active
                .iter()
                .take(24)
                .map(|(channel, value)| format!("{channel}={value}"))
                .collect();
            out.push_str(&format!(
                "ativos ({}): {}{}\n",
                active.len(),
                listed.join(" "),
                if active.len() > 24 { " …" } else { "" }
            ));
        }
        if self.universes.len() > max_universes {
            out.push_str(&format!(
                "\n(+{} universos — use --universe para escolher)\n",
                self.universes.len() - max_universes
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from() -> SocketAddr {
        "10.0.0.2:6454".parse().unwrap()
    }

    #[test]
    fn applies_artdmx_and_keeps_values() {
        let mut viewer = Viewer::default();
        let packet = codec::encode_artdmx(0, 7, &[255, 128, 1]);
        let applied = viewer.apply(&packet, from(), 1_000);
        assert_eq!(applied.kind, Kind::Dmx);
        let state = &viewer.universes[&0];
        assert_eq!(state.values[0], 255);
        assert_eq!(state.values[1], 128);
        assert_eq!(state.values[2], 1);
        assert_eq!(state.values[3], 0);
        assert_eq!(state.sequence, 7);
        assert_eq!(viewer.active_channels(0).len(), 3);
        assert_eq!(viewer.sources[&Ipv4Addr::new(10, 0, 0, 2)], 1);
    }

    #[test]
    fn classifies_poll_replies_and_garbage() {
        let mut viewer = Viewer::default();
        assert_eq!(
            viewer.apply(&codec::encode_artpoll(), from(), 0).kind,
            Kind::Poll
        );
        assert_eq!(
            viewer
                .apply(
                    &codec::encode_artpollreply(Ipv4Addr::LOCALHOST, 0, "x"),
                    from(),
                    0
                )
                .kind,
            Kind::PollReply
        );
        assert_eq!(
            viewer.apply(b"lixo lixo lixo lixo", from(), 0).kind,
            Kind::Other
        );
        assert_eq!(viewer.polls, 1);
        assert_eq!(viewer.poll_replies, 1);
        assert_eq!(viewer.others, 1);
        assert_eq!(viewer.poll_requests, 1);
    }

    #[test]
    fn dump_line_summarizes_and_can_show_values() {
        let mut viewer = Viewer::default();
        let packet = codec::encode_artdmx(1, 3, &[10, 0, 20, 30]);
        let applied = viewer.apply(&packet, from(), 500);
        viewer.apply(&codec::encode_artdmx(1, 4, &[11, 0, 21, 31]), from(), 1_000);
        let line = viewer.dump_line(&applied, from(), None);
        assert!(line.contains("ArtDmx uni=1 seq=3"), "{line}");
        assert!(line.contains("ativos=3"), "{line}");
        let detailed = viewer.dump_line(&applied, from(), Some((0, 3)));
        assert!(detailed.contains("ch[0..3]=11,0,21,31"), "{detailed}");
    }

    #[test]
    fn render_shows_header_grid_and_active_channels() {
        let mut viewer = Viewer::default();
        viewer.apply(&codec::encode_artdmx(0, 1, &[255, 0, 64]), from(), 0);
        viewer.apply(&codec::encode_artdmx(0, 2, &[255, 0, 64]), from(), 1_000);
        let screen = viewer.render(&None, false, 2);
        assert!(screen.contains("2 pacotes"), "{screen}");
        assert!(
            screen.contains("universo 0 (SubUni 0/Net 0) · seq 2"),
            "{screen}"
        );
        assert!(screen.contains("ativos (2): 0=255 2=64"), "{screen}");
        assert!(screen.contains('█'), "o canal 255 vira bloco cheio");
    }

    #[test]
    fn render_filters_universes() {
        let mut viewer = Viewer::default();
        viewer.apply(&codec::encode_artdmx(0, 1, &[1]), from(), 0);
        viewer.apply(&codec::encode_artdmx(5, 1, &[1]), from(), 0);
        let filter = Some(BTreeSet::from([5u16]));
        let screen = viewer.render(&filter, false, 4);
        assert!(screen.contains("universo 5"), "{screen}");
        assert!(!screen.contains("universo 0"), "{screen}");
    }

    #[test]
    fn tick_ages_universes() {
        let mut viewer = Viewer::default();
        viewer.apply(&codec::encode_artdmx(0, 1, &[1]), from(), 0);
        viewer.tick(150);
        assert_eq!(viewer.universes[&0].age_ms, 150);
        viewer.apply(&codec::encode_artdmx(0, 2, &[1]), from(), 150);
        assert_eq!(viewer.universes[&0].age_ms, 0, "pacote novo zera a idade");
    }
}
