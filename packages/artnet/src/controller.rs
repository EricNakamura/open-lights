//! Controlador por linha (interface): socket, modos de transmissão, sequência,
//! refresh/poll por contador de frames, lista de nós e autoconfig Easy ArtNet
//! (spec `research/05-artnet.md` §2–§4).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use crate::codec::{self, PollReply};

/// Porta Art-Net.
pub const ARTNET_PORT: u16 = 6454;
/// Refresh dos universos `Standard`: 100 frames = 2 s a 50 Hz (spec §2.3).
const REFRESH_FRAMES: u64 = 100;
/// ArtPoll: 150 frames = 3 s a 50 Hz (spec §2.3).
const POLL_FRAMES: u64 = 150;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransmitMode {
    /// Só envia quando o universo mudou + refresh a cada 2 s (default do fork).
    Standard,
    /// Todo frame de universo, payload de 512 bytes.
    Full,
    /// Todo frame de universo, payload do tamanho usado (par, ≥2).
    Partial,
}

impl TransmitMode {
    pub fn from_name(text: &str) -> Option<Self> {
        match text {
            "Standard" => Some(Self::Standard),
            "Full" => Some(Self::Full),
            "Partial" => Some(Self::Partial),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Full => "Full",
            Self::Partial => "Partial",
        }
    }
}

/// Sink de UDP (o teste injeta um gravador; produção usa `UdpSocket`).
pub trait UdpSink {
    fn send_to(&mut self, datagram: &[u8], destination: SocketAddr) -> std::io::Result<usize>;
}

impl UdpSink for std::net::UdpSocket {
    fn send_to(&mut self, datagram: &[u8], destination: SocketAddr) -> std::io::Result<usize> {
        std::net::UdpSocket::send_to(self, datagram, destination)
    }
}

#[derive(Debug, Clone)]
pub struct UniverseOutput {
    pub qxw_universe: u32,
    pub artnet_universe: u16,
    pub mode: TransmitMode,
    /// `outputIP` definido pelo usuário: o autoconfig **nunca** sobrescreve.
    pub user_output_ip: Option<Ipv4Addr>,
    destination: SocketAddr,
    sequence: u8,
    last_payload: Vec<u8>,
    /// ArtDmx efetivamente enviados (status real por universo — issue 18).
    frames: u64,
}

impl UniverseOutput {
    /// Destino efetivo do ArtDmx (unicast do `outputIP` ou broadcast da interface).
    pub fn destination(&self) -> SocketAddr {
        self.destination
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Datagram {
    Ignored,
    Known(Ipv4Addr),
    Discovered(PollReply),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    Disabled,
    NotEasyArtnet,
    SubnetMismatch,
    UserSet,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AutoconfigResult {
    /// Universos (Art-Net) que receberam o IP do nó; `fallback` = nenhum casou
    /// pelo universo anunciado e valeu o comportamento do fork (aplica em todos).
    Applied {
        universes: Vec<u16>,
        fallback: bool,
    },
    Skipped(SkipReason),
}

pub struct LineController<S: UdpSink> {
    sink: S,
    interface_ip: Ipv4Addr,
    broadcast: SocketAddr,
    autoconf: bool,
    outputs: Vec<UniverseOutput>,
    nodes: Vec<PollReply>,
    frames: u64,
}

impl<S: UdpSink> LineController<S> {
    pub fn new(sink: S, interface_ip: Ipv4Addr, broadcast: SocketAddr, autoconf: bool) -> Self {
        Self {
            sink,
            interface_ip,
            broadcast,
            autoconf,
            outputs: Vec::new(),
            nodes: Vec::new(),
            frames: 0,
        }
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }

    pub fn sink_mut(&mut self) -> &mut S {
        &mut self.sink
    }

    pub fn outputs(&self) -> &[UniverseOutput] {
        &self.outputs
    }

    pub fn nodes(&self) -> &[PollReply] {
        &self.nodes
    }

    /// Adiciona um universo de saída. A sequência inicial reproduz a quirk do
    /// fork: 1 para universos Art-Net 0–3; 0 (default) para os demais (spec §2.4).
    pub fn add_output(
        &mut self,
        qxw_universe: u32,
        artnet_universe: u16,
        mode: TransmitMode,
        user_output_ip: Option<Ipv4Addr>,
    ) {
        let destination = match user_output_ip {
            Some(ip) => SocketAddr::new(IpAddr::V4(ip), ARTNET_PORT),
            None => self.broadcast,
        };
        self.outputs.push(UniverseOutput {
            qxw_universe,
            artnet_universe,
            mode,
            user_output_ip,
            destination,
            sequence: if artnet_universe <= 3 { 1 } else { 0 },
            last_payload: Vec::new(),
            frames: 0,
        });
    }

    /// Envia o ArtPoll imediato (ao abrir a primeira saída — regra 8).
    pub fn open(&mut self) {
        self.send_poll();
    }

    fn send_poll(&mut self) {
        let _ = self.sink.send_to(&codec::encode_artpoll(), self.broadcast);
    }

    /// Um frame do engine: refresh dos `Standard` a cada 100 frames e ArtPoll a cada 150.
    pub fn tick(&mut self) {
        self.frames += 1;
        if self.frames % REFRESH_FRAMES == 0 {
            let refresh: Vec<usize> = self
                .outputs
                .iter()
                .enumerate()
                .filter(|(_, output)| {
                    output.mode == TransmitMode::Standard && !output.last_payload.is_empty()
                })
                .map(|(index, _)| index)
                .collect();
            for index in refresh {
                let payload = self.outputs[index].last_payload.clone();
                self.send_dmx(index, &payload);
            }
        }
        if self.frames % POLL_FRAMES == 0 {
            self.send_poll();
        }
    }

    /// Frame de universo (contrato do engine, spec §2.1): dados **pós-GM**,
    /// `data.len() = usedChannels`, `changed` = `hasChanged` do universo.
    pub fn write_universe(&mut self, qxw_universe: u32, data: &[u8], changed: bool) {
        let Some(index) = self
            .outputs
            .iter()
            .position(|output| output.qxw_universe == qxw_universe)
        else {
            return;
        };
        match self.outputs[index].mode {
            TransmitMode::Standard => {
                if !changed {
                    return;
                }
                let payload = padded_512(data);
                self.outputs[index].last_payload = payload.clone();
                self.send_dmx(index, &payload);
            }
            TransmitMode::Full => {
                let payload = padded_512(data);
                self.send_dmx(index, &payload);
            }
            TransmitMode::Partial => {
                let payload = padded_even(data);
                self.send_dmx(index, &payload);
            }
        }
    }

    fn send_dmx(&mut self, index: usize, payload: &[u8]) {
        let output = &mut self.outputs[index];
        let packet = codec::encode_artdmx(output.artnet_universe, output.sequence, payload);
        let destination = output.destination;
        // Falha de envio: logar e seguir — nunca bloquear nem repetir (spec §2.5).
        let _ = self.sink.send_to(&packet, destination);
        output.frames += 1;
        output.sequence = if output.sequence >= 255 {
            1
        } else {
            output.sequence + 1
        };
    }

    /// Contadores de ArtDmx por universo (status real — issue 18).
    pub fn output_frames(&self) -> Vec<(u32, u64)> {
        self.outputs
            .iter()
            .map(|output| (output.qxw_universe, output.frames))
            .collect()
    }

    /// Drena um datagrama recebido: PollReply novo vira nó descoberto (regra 2).
    pub fn handle_datagram(&mut self, data: &[u8]) -> Datagram {
        let Some(reply) = codec::parse_artpollreply(data) else {
            return Datagram::Ignored;
        };
        if self.nodes.iter().any(|node| node.ip == reply.ip) {
            return Datagram::Known(reply.ip);
        }
        self.nodes.push(reply.clone());
        Datagram::Discovered(reply)
    }

    /// Autoconfiguração (regras 3–6, com a decisão do Eric): casa pelo universo
    /// anunciado (`NetSwitch/SubSwitch/SwOut`) antes de cair no comportamento do
    /// fork (aplica em todos os universos da linha). Nunca sobrescreve IP do usuário.
    pub fn apply_autoconfig(&mut self, reply: &PollReply, prefix_len: u8) -> AutoconfigResult {
        if !self.autoconf {
            return AutoconfigResult::Skipped(SkipReason::Disabled);
        }
        if !reply.is_easy_artnet() {
            return AutoconfigResult::Skipped(SkipReason::NotEasyArtnet);
        }
        if !same_subnet(reply.ip, self.interface_ip, prefix_len) {
            return AutoconfigResult::Skipped(SkipReason::SubnetMismatch);
        }
        let candidates: Vec<usize> = self
            .outputs
            .iter()
            .enumerate()
            .filter(|(_, output)| output.user_output_ip.is_none())
            .map(|(index, _)| index)
            .collect();
        if candidates.is_empty() {
            return AutoconfigResult::Skipped(SkipReason::UserSet);
        }

        let matched: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&index| self.outputs[index].artnet_universe == reply.port_address)
            .collect();
        let (chosen, fallback) = if matched.is_empty() {
            (candidates, true)
        } else {
            (matched, false)
        };

        let destination = SocketAddr::new(IpAddr::V4(reply.ip), ARTNET_PORT);
        let universes = chosen
            .iter()
            .map(|&index| {
                self.outputs[index].destination = destination;
                self.outputs[index].artnet_universe
            })
            .collect();
        AutoconfigResult::Applied {
            universes,
            fallback,
        }
    }
}

/// Comparação de sub-rede (regra 4) — sem dependência: máscara por prefixo.
pub fn same_subnet(a: Ipv4Addr, b: Ipv4Addr, prefix_len: u8) -> bool {
    let prefix = prefix_len.min(32);
    let mask: u32 = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };
    (u32::from(a) & mask) == (u32::from(b) & mask)
}

/// Resolução da linha do `.qxw` (spec §4): UID vazio → `Name` (IP) → índice
/// `Line`; o segundo elemento é `true` quando caiu no índice (avisar).
/// A ordem das linhas é lexical pelo texto do IP, como o fork.
pub fn resolve_line(name: &str, line: usize, interfaces: &[Ipv4Addr]) -> Option<(Ipv4Addr, bool)> {
    let mut sorted = interfaces.to_vec();
    sorted.sort_by_key(|ip| ip.to_string());
    if let Some(ip) = sorted.iter().find(|ip| ip.to_string() == name) {
        return Some((*ip, false));
    }
    sorted.get(line).map(|ip| (*ip, true))
}

fn padded_512(data: &[u8]) -> Vec<u8> {
    let mut payload = vec![0u8; 512];
    let len = data.len().min(512);
    payload[..len].copy_from_slice(&data[..len]);
    payload
}

fn padded_even(data: &[u8]) -> Vec<u8> {
    let mut payload = data.to_vec();
    if payload.is_empty() {
        payload = vec![0, 0];
    } else if payload.len() % 2 == 1 {
        payload.push(0);
    }
    payload
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec;

    #[derive(Default)]
    struct RecordingSink {
        datagrams: Vec<(Vec<u8>, SocketAddr)>,
    }

    impl UdpSink for RecordingSink {
        fn send_to(&mut self, datagram: &[u8], destination: SocketAddr) -> std::io::Result<usize> {
            self.datagrams.push((datagram.to_vec(), destination));
            Ok(datagram.len())
        }
    }

    fn broadcast() -> SocketAddr {
        "127.0.0.1:6454".parse().unwrap()
    }

    fn dmx(sink: &RecordingSink) -> Vec<&(Vec<u8>, SocketAddr)> {
        sink.datagrams
            .iter()
            .filter(|(data, _)| &data[8..10] == &[0x00, 0x50])
            .collect()
    }

    fn polls(sink: &RecordingSink) -> Vec<&(Vec<u8>, SocketAddr)> {
        sink.datagrams
            .iter()
            .filter(|(data, _)| &data[8..10] == &[0x00, 0x20])
            .collect()
    }

    #[test]
    fn standard_sends_on_change_and_refreshes_every_100_frames() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            true,
        );
        controller.add_output(1, 1, TransmitMode::Standard, None);

        controller.write_universe(1, &[7u8; 10], false);
        assert!(dmx(controller.sink()).is_empty()); // sem mudança, sem pacote

        controller.write_universe(1, &[7u8; 10], true);
        let sent = dmx(controller.sink());
        assert_eq!(sent.len(), 1);
        let (packet, destination) = sent[0];
        assert_eq!(packet.len(), 18 + 512);
        assert_eq!(packet[12], 1); // sequence
        assert_eq!(packet[14], 1); // universe
        assert_eq!(packet[18], 7);
        assert_eq!(packet[517], 0); // padding até 512
        assert_eq!(*destination, broadcast());

        for _ in 0..99 {
            controller.tick();
        }
        assert_eq!(dmx(controller.sink()).len(), 1); // ainda sem refresh
        controller.tick(); // frame 100
        let sent = dmx(controller.sink());
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1].0[12], 2); // refresh incrementa a sequência

        controller.write_universe(1, &[9u8; 4], true);
        assert_eq!(dmx(controller.sink()).len(), 3);
        assert_eq!(sent_packet(controller.sink(), 2)[12], 3);
    }

    fn sent_packet(sink: &RecordingSink, index: usize) -> &Vec<u8> {
        &sink.datagrams[index].0
    }

    #[test]
    fn full_sends_every_frame_with_512_bytes() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            false,
        );
        controller.add_output(1, 1, TransmitMode::Full, None);

        controller.write_universe(1, &[1, 2, 3], false);
        controller.write_universe(1, &[1, 2, 3], false);
        let sent = dmx(controller.sink());
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0].0.len(), 18 + 512);
        assert_eq!(sent[0].0[12], 1);
        assert_eq!(sent[1].0[12], 2);
        assert_eq!(&sent[0].0[18..21], &[1, 2, 3]);
    }

    #[test]
    fn partial_sends_used_length_padded_to_even() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            false,
        );
        controller.add_output(1, 1, TransmitMode::Partial, None);

        controller.write_universe(1, &[5u8; 5], false);
        controller.write_universe(1, &[], false);
        let sent = dmx(controller.sink());
        assert_eq!(sent[0].0.len(), 18 + 6); // 5 + 1 de padding
        assert_eq!(&sent[0].0[16..18], &[0x00, 0x06]);
        assert_eq!(sent[1].0.len(), 18 + 2); // vazio ⇒ 2 zeros
    }

    #[test]
    fn sequence_quirk_universes_above_three_start_at_zero() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            false,
        );
        controller.add_output(4, 4, TransmitMode::Full, None);
        controller.write_universe(4, &[0u8; 2], false);
        controller.write_universe(4, &[0u8; 2], false);
        let sent = dmx(controller.sink());
        assert_eq!(sent[0].0[12], 0); // primeiro pacote do universo 4
        assert_eq!(sent[1].0[12], 1);
    }

    #[test]
    fn poll_immediate_and_every_150_frames() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            false,
        );
        controller.add_output(1, 1, TransmitMode::Full, None);
        assert!(polls(controller.sink()).is_empty());

        controller.open();
        assert_eq!(polls(controller.sink()).len(), 1);

        for _ in 0..149 {
            controller.tick();
        }
        assert_eq!(polls(controller.sink()).len(), 1);
        controller.tick(); // frame 150
        assert_eq!(polls(controller.sink()).len(), 2);
    }

    fn easy_reply(ip: [u8; 4], universe: u16) -> codec::PollReply {
        codec::PollReply {
            ip: Ipv4Addr::from(ip),
            oem: codec::EASYARTNET_OEM,
            short_name: "EasyArtNet".into(),
            net_switch: (universe >> 8) as u8,
            sub_switch: ((universe >> 4) & 0x0F) as u8,
            port_address: universe,
        }
    }

    #[test]
    fn autoconfig_matches_announced_universe_per_output() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "192.168.0.50".parse().unwrap(),
            broadcast(),
            true,
        );
        controller.add_output(1, 0, TransmitMode::Full, None);
        controller.add_output(2, 1, TransmitMode::Full, None);

        // Nó B anuncia o universo 1: só o output 1 recebe o IP dele.
        let result = controller.apply_autoconfig(&easy_reply([192, 168, 0, 102], 1), 24);
        assert_eq!(
            result,
            AutoconfigResult::Applied {
                universes: vec![1],
                fallback: false
            }
        );
        // Enviar no universo 2 (qxw) ⇒ destino = nó B.
        controller.write_universe(2, &[0u8; 2], false);
        let sent = dmx(controller.sink());
        assert_eq!(
            sent.last().unwrap().1.ip(),
            IpAddr::V4(Ipv4Addr::new(192, 168, 0, 102))
        );

        // Nó A anuncia o universo 0: o output 0 recebe o IP dele.
        let result = controller.apply_autoconfig(&easy_reply([192, 168, 0, 101], 0), 24);
        assert_eq!(
            result,
            AutoconfigResult::Applied {
                universes: vec![0],
                fallback: false
            }
        );
        controller.write_universe(1, &[0u8; 2], false);
        let sent = dmx(controller.sink());
        assert_eq!(
            sent.last().unwrap().1.ip(),
            IpAddr::V4(Ipv4Addr::new(192, 168, 0, 101))
        );
    }

    #[test]
    fn autoconfig_falls_back_to_all_when_no_universe_matches() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "192.168.0.50".parse().unwrap(),
            broadcast(),
            true,
        );
        controller.add_output(1, 0, TransmitMode::Full, None);
        let result = controller.apply_autoconfig(&easy_reply([192, 168, 0, 102], 7), 24);
        assert_eq!(
            result,
            AutoconfigResult::Applied {
                universes: vec![0],
                fallback: true
            }
        );
    }

    #[test]
    fn autoconfig_skips_user_set_subnet_foreign_and_disabled() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "192.168.0.50".parse().unwrap(),
            broadcast(),
            true,
        );
        controller.add_output(1, 0, TransmitMode::Full, Some("10.0.0.9".parse().unwrap()));
        assert_eq!(
            controller.apply_autoconfig(&easy_reply([192, 168, 0, 102], 0), 24),
            AutoconfigResult::Skipped(SkipReason::UserSet)
        );

        let mut foreign = easy_reply([10, 9, 0, 1], 0);
        foreign.oem = codec::EASYARTNET_OEM;
        assert_eq!(
            controller.apply_autoconfig(&foreign, 24),
            AutoconfigResult::Skipped(SkipReason::SubnetMismatch)
        );

        let mut plain = easy_reply([192, 168, 0, 102], 0);
        plain.oem = 0x1234;
        plain.short_name = "Node".into();
        assert_eq!(
            controller.apply_autoconfig(&plain, 24),
            AutoconfigResult::Skipped(SkipReason::NotEasyArtnet)
        );

        let mut disabled = LineController::new(
            RecordingSink::default(),
            "192.168.0.50".parse().unwrap(),
            broadcast(),
            false,
        );
        disabled.add_output(1, 0, TransmitMode::Full, None);
        assert_eq!(
            disabled.apply_autoconfig(&easy_reply([192, 168, 0, 102], 0), 24),
            AutoconfigResult::Skipped(SkipReason::Disabled)
        );
    }

    #[test]
    fn discovered_nodes_are_deduplicated_by_ip() {
        let mut controller = LineController::new(
            RecordingSink::default(),
            "127.0.0.1".parse().unwrap(),
            broadcast(),
            false,
        );
        let data = {
            let mut data = vec![0u8; 239];
            data[0..8].copy_from_slice(codec::ARTNET_ID);
            data[8..10].copy_from_slice(&codec::OP_POLL_REPLY.to_le_bytes());
            data[10..14].copy_from_slice(&[192, 168, 0, 101]);
            data
        };
        assert!(matches!(
            controller.handle_datagram(&data),
            Datagram::Discovered(_)
        ));
        assert!(matches!(
            controller.handle_datagram(&data),
            Datagram::Known(_)
        ));
        assert_eq!(controller.nodes().len(), 1);
        assert!(matches!(
            controller.handle_datagram(&[0u8; 4]),
            Datagram::Ignored
        ));
    }

    /// Smoke de socket real: o datagrama sai mesmo no fio (UDP em 127.0.0.1).
    #[test]
    fn real_udp_socket_smoke() {
        let listener = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        listener
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .unwrap();
        let destination = listener.local_addr().unwrap();
        let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();

        let mut controller =
            LineController::new(sender, "127.0.0.1".parse().unwrap(), destination, false);
        controller.add_output(1, 1, TransmitMode::Full, None);
        controller.write_universe(1, &[7u8; 5], true);

        let mut buffer = [0u8; 600];
        let (len, _) = listener.recv_from(&mut buffer).expect("datagrama no fio");
        assert_eq!(len, 18 + 512);
        assert_eq!(&buffer[0..8], b"Art-Net\0");
        assert_eq!(&buffer[8..10], &[0x00, 0x50]);
        assert_eq!(buffer[12], 1); // sequence
        assert_eq!(buffer[18], 7); // dado do canal 0
    }

    #[test]
    fn resolve_line_prefers_name_then_lexical_index() {
        let interfaces: Vec<Ipv4Addr> = ["192.168.0.101", "127.0.0.1", "11.0.0.1", "100.0.0.1"]
            .iter()
            .map(|ip| ip.parse().unwrap())
            .collect();

        // Casou pelo Name (IP), inclusive com a ordem lexical esquisita.
        assert_eq!(
            resolve_line("100.0.0.1", 9, &interfaces),
            Some(("100.0.0.1".parse().unwrap(), false))
        );
        // Name ausente → cai no índice do arquivo (com aviso, pelo chamador).
        assert_eq!(
            resolve_line("10.0.0.7", 0, &interfaces),
            Some(("100.0.0.1".parse().unwrap(), true))
        );
        assert_eq!(resolve_line("10.0.0.7", 99, &[]), None);
    }
}
