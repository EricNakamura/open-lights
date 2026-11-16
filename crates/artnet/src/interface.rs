//! Interfaces de rede para o Art-Net: enumeração, seleção da linha do `.qxw` e
//! resolução do destino por universo.
//!
//! Semântica do fork (`plugins/artnet/src/artnetplugin.cpp`):
//!
//! - a lista de linhas é **todo endereço IPv4 de toda interface**, ordenada
//!   **lexicalmente pelo texto do IP** (`addressCompare`). O `<Output Line="N">`
//!   do `.qxw` é o **índice** nessa lista — o `Name` é só rótulo (a UI do fork
//!   mostra o IP da interface ali);
//! - o destino default de cada universo é o **broadcast da interface**
//!   (`QNetworkAddressEntry::broadcast()`), não `255.255.255.255`; loopback vira
//!   `127.0.0.1`;
//! - `outputIP` (parâmetro do plugin) manda **unicast** para o IP, com o estilo
//!   legado "x.y" completado com os octetos da interface; IP inválido mantém o
//!   destino atual (broadcast).
//!
//! O `<Output Line>` de um `.qxw` é frágil (índice de uma lista que muda com a
//! máquina); por isso o CLI aceita `--artnet-interface <ip>` como override
//! explícito e o log sempre diz interface/broadcast escolhidos.

use std::net::Ipv4Addr;

/// Um endereço IPv4 de uma interface (com o broadcast que o SO informa).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub ip: Ipv4Addr,
    pub netmask: Ipv4Addr,
    /// `broadcast` do SO quando houver (`ifconfig`/`getifaddrs`).
    pub broadcast: Option<Ipv4Addr>,
    pub loopback: bool,
}

impl Interface {
    /// Broadcast efetivo: loopback → `127.0.0.1`; senão o do SO ou `ip | !mask`.
    pub fn broadcast_addr(&self) -> Ipv4Addr {
        if self.loopback {
            return Ipv4Addr::LOCALHOST;
        }
        if let Some(broadcast) = self.broadcast {
            return broadcast;
        }
        Ipv4Addr::from(u32::from(self.ip) | !u32::from(self.netmask))
    }

    /// `true` para endereços que o auto-pick deve evitar (loopback, link-local,
    /// 0.0.0.0).
    pub fn is_auto_candidate(&self) -> bool {
        !self.loopback && !self.ip.is_link_local() && !self.ip.is_unspecified()
    }
}

/// Ordena como o fork (`addressCompare`: comparação lexical do texto do IP).
pub fn sort_like_fork(entries: &mut [Interface]) {
    entries.sort_by_key(|entry| entry.ip.to_string());
}

/// Interfaces IPv4 da máquina, já na ordem do fork (lexical pelo IP).
pub fn enumerate() -> Vec<Interface> {
    let mut entries: Vec<Interface> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| match entry.addr {
            if_addrs::IfAddr::V4(v4) => Some(Interface {
                name: entry.name,
                ip: v4.ip,
                netmask: v4.netmask,
                broadcast: v4.broadcast,
                loopback: v4.ip.is_loopback(),
            }),
            if_addrs::IfAddr::V6(_) => None,
        })
        .collect();
    sort_like_fork(&mut entries);
    entries
}

/// Interface escolhida + avisos para o log do operador.
#[derive(Debug, Clone, PartialEq)]
pub struct Selected {
    pub interface: Interface,
    /// Motivo/avisos ("Line 3 fora da faixa (2 linhas)", "IP 10.0.0.9 não achado…").
    pub warnings: Vec<String>,
}

/// Seleção da interface: `preferred` (CLI) → `line` (índice do `.qxw`, lista
/// ordenada) → auto (primeira não-loopback/link-local; senão a loopback).
pub fn select(
    entries: &[Interface],
    line: Option<usize>,
    preferred: Option<Ipv4Addr>,
) -> Option<Selected> {
    let mut sorted = entries.to_vec();
    sort_like_fork(&mut sorted);
    let mut warnings = Vec::new();

    // 1. Override explícito da linha de comando.
    if let Some(preferred) = preferred {
        if let Some(found) = sorted.iter().find(|entry| entry.ip == preferred) {
            return Some(Selected {
                interface: found.clone(),
                warnings,
            });
        }
        warnings.push(format!(
            "--artnet-interface {preferred}: IP não existe nesta máquina; seguindo a Line do projeto"
        ));
    }

    // 2. `Line` do `.qxw` (índice na lista ordenada — semântica do fork).
    if let Some(line) = line {
        if let Some(found) = sorted.get(line) {
            return Some(Selected {
                interface: found.clone(),
                warnings,
            });
        }
        warnings.push(format!(
            "Line {line} fora da faixa ({} linhas); escolhendo automaticamente",
            sorted.len()
        ));
    }

    // 3. Auto: primeira interface “de rede” (sem loopback/link-local); senão a
    //    loopback (o harness/gate depende dela).
    let auto = sorted
        .iter()
        .find(|entry| entry.is_auto_candidate())
        .or_else(|| sorted.iter().find(|entry| entry.loopback))
        .or_else(|| sorted.first())?;
    Some(Selected {
        interface: auto.clone(),
        warnings,
    })
}

/// Destino do ArtDmx de um universo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    Broadcast(Ipv4Addr),
    Unicast(Ipv4Addr),
}

/// Resolve `outputIP` do `.qxw` (None = broadcast da interface; estilo legado
/// "x.y"/"x.y.z" completado com os octetos da interface; inválido = broadcast
/// com aviso). Devolve o destino e o aviso (se houver).
pub fn destination(
    output_ip: Option<&str>,
    interface: &Interface,
) -> (Destination, Option<String>) {
    let broadcast = interface.broadcast_addr();
    let Some(raw) = output_ip.map(str::trim).filter(|raw| !raw.is_empty()) else {
        return (Destination::Broadcast(broadcast), None);
    };
    if let Ok(ip) = raw.parse::<Ipv4Addr>() {
        return (Destination::Unicast(ip), None);
    }
    // Estilo legado ("0.10" → x.y.z.10): completa os últimos octetos com os da
    // interface (`setOutputIPAddress`, `artnetcontroller.cpp:192-208`).
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() >= 2 && parts.len() < 4 && parts.iter().all(|part| part.parse::<u8>().is_ok()) {
        let mut octets = interface.ip.octets();
        for (position, part) in parts.iter().enumerate() {
            octets[4 - parts.len() + position] = part.parse().expect("u8 validado");
        }
        return (Destination::Unicast(Ipv4Addr::from(octets)), None);
    }
    (
        Destination::Broadcast(broadcast),
        Some(format!(
            "outputIP \"{raw}\" inválido; mantendo o broadcast {broadcast}"
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> Ipv4Addr {
        text.parse().unwrap()
    }

    fn entry(name: &str, ip: &str, mask: &str, broadcast: Option<&str>) -> Interface {
        Interface {
            name: name.into(),
            ip: ip.parse().unwrap(),
            netmask: mask.parse().unwrap(),
            broadcast: broadcast.map(|value| value.parse().unwrap()),
            loopback: ip.starts_with("127."),
        }
    }

    /// A rede do rig: interface 10.0.0.2/24 (gateway 10.0.0.1, broadcast
    /// 10.0.0.255) + a rede doméstica + loopback + uma VPN /32.
    fn venue() -> Vec<Interface> {
        vec![
            entry("lo0", "127.0.0.1", "255.0.0.0", None),
            entry(
                "en1",
                "192.168.1.49",
                "255.255.254.0",
                Some("192.168.1.255"),
            ),
            entry("en0", "10.0.0.2", "255.255.255.0", Some("10.0.0.255")),
            entry("utun5", "100.64.0.1", "255.255.255.255", None),
        ]
    }

    #[test]
    fn broadcast_from_so_or_netmask() {
        let rig = entry("en0", "10.0.0.2", "255.255.255.0", Some("10.0.0.255"));
        assert_eq!(rig.broadcast_addr(), ip("10.0.0.255"));

        // Sem broadcast do SO: calcula pelo netmask (/23 da casa).
        let home = entry("en0", "192.168.1.49", "255.255.254.0", None);
        assert_eq!(home.broadcast_addr(), ip("192.168.1.255"));

        // Loopback: destino é o próprio 127.0.0.1 (como o fork).
        let lo = entry("lo0", "127.0.0.1", "255.0.0.0", None);
        assert_eq!(lo.broadcast_addr(), ip("127.0.0.1"));

        // /32 (VPN): broadcast = o próprio IP.
        let vpn = entry("utun5", "100.64.0.1", "255.255.255.255", None);
        assert_eq!(vpn.broadcast_addr(), ip("100.64.0.1"));
    }

    #[test]
    fn sorts_like_the_fork_by_ip_text() {
        let mut entries = venue();
        sort_like_fork(&mut entries);
        let order: Vec<String> = entries.iter().map(|entry| entry.ip.to_string()).collect();
        // Lexical: "10.0.0.2" < "100.64.0.1" < "127.0.0.1" < "192.168.1.49".
        assert_eq!(
            order,
            vec!["10.0.0.2", "100.64.0.1", "127.0.0.1", "192.168.1.49"]
        );
    }

    #[test]
    fn selects_by_line_index_like_the_fork() {
        let mut entries = venue();
        sort_like_fork(&mut entries);
        // O `.qxw` do rig: <Output Line="0"> = o primeiro IP da lista ordenada.
        let selected = select(&entries, Some(0), None).unwrap();
        assert_eq!(selected.interface.ip, ip("10.0.0.2"));
        assert!(selected.warnings.is_empty());
        assert_eq!(
            select(&entries, Some(2), None).unwrap().interface.ip,
            ip("127.0.0.1")
        );
    }

    #[test]
    fn line_out_of_range_falls_back_with_warning() {
        let mut entries = venue();
        sort_like_fork(&mut entries);
        // `Line=7` (arquivo de outra máquina) → auto-pick na rede do rig e aviso.
        let selected = select(&entries, Some(7), None).unwrap();
        assert_eq!(selected.interface.ip, ip("10.0.0.2"));
        assert!(
            selected
                .warnings
                .iter()
                .any(|warning| warning.contains("Line 7"))
        );
    }

    #[test]
    fn preferred_ip_wins_over_line() {
        let mut entries = venue();
        sort_like_fork(&mut entries);
        let preferred: Ipv4Addr = ip("192.168.1.49");
        let selected = select(&entries, Some(0), Some(preferred)).unwrap();
        assert_eq!(selected.interface.ip, preferred);
        // IP que não existe na máquina → aviso e segue a `Line`.
        let missing: Ipv4Addr = ip("10.0.0.9");
        let selected = select(&entries, Some(0), Some(missing)).unwrap();
        assert_eq!(selected.interface.ip, ip("10.0.0.2"));
        assert!(
            selected
                .warnings
                .iter()
                .any(|warning| warning.contains("10.0.0.9"))
        );
    }

    #[test]
    fn auto_pick_skips_loopback_and_link_local() {
        let mut entries = vec![
            entry("lo0", "127.0.0.1", "255.0.0.0", None),
            entry("awdl0", "169.254.10.20", "255.255.0.0", None),
            entry("en0", "10.0.0.2", "255.255.255.0", None),
        ];
        sort_like_fork(&mut entries);
        let selected = select(&entries, None, None).unwrap();
        assert_eq!(selected.interface.ip, ip("10.0.0.2"));

        // Só loopback (máquina de teste/gate): cai nela (o harness depende disso).
        let only_loopback = vec![entry("lo0", "127.0.0.1", "255.0.0.0", None)];
        assert_eq!(
            select(&only_loopback, None, None).unwrap().interface.ip,
            ip("127.0.0.1")
        );
    }

    #[test]
    fn destination_defaults_to_interface_broadcast() {
        let rig = entry("en0", "10.0.0.2", "255.255.255.0", Some("10.0.0.255"));
        // Sem `outputIP`: broadcast do rig (NUNCA 255.255.255.255 nem o `Name`).
        let (target, warning) = destination(None, &rig);
        assert_eq!(target, Destination::Broadcast(ip("10.0.0.255")));
        assert!(warning.is_none());
    }

    #[test]
    fn destination_output_ip_unicast_and_legacy_style() {
        let rig = entry("en0", "10.0.0.2", "255.255.255.0", Some("10.0.0.255"));
        let (target, _) = destination(Some("10.0.0.99"), &rig);
        assert_eq!(target, Destination::Unicast(ip("10.0.0.99")));

        // Estilo legado do fork ("0.10" → 10.0.0.10 na interface 10.0.0.2).
        let (legacy, warning) = destination(Some("0.10"), &rig);
        assert_eq!(legacy, Destination::Unicast(ip("10.0.0.10")));
        assert!(warning.is_none());
        let (legacy3, _) = destination(Some("5.50.7"), &rig);
        assert_eq!(legacy3, Destination::Unicast(ip("10.5.50.7")));

        // Inválido: mantém o broadcast, com aviso (o fork mantém o destino atual).
        let (invalid, warning) = destination(Some("ArtNet"), &rig);
        assert_eq!(invalid, Destination::Broadcast(ip("10.0.0.255")));
        assert!(warning.is_some());

        // Loopback: broadcast vira 127.0.0.1.
        let lo = entry("lo0", "127.0.0.1", "255.0.0.0", None);
        let (loopback, _) = destination(None, &lo);
        assert_eq!(loopback, Destination::Broadcast(ip("127.0.0.1")));
    }

    /// Ponta a ponta no loopback: o controlador entrega no destino certo.
    #[test]
    fn loopback_end_to_end() {
        use crate::controller::{LineController, TransmitMode, UdpSink};
        use std::net::SocketAddr;

        struct StdSink(std::net::UdpSocket);
        impl UdpSink for StdSink {
            fn send_to(
                &mut self,
                datagram: &[u8],
                destination: SocketAddr,
            ) -> std::io::Result<usize> {
                self.0.send_to(datagram, destination)
            }
        }

        let listener = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        listener
            .set_read_timeout(Some(std::time::Duration::from_millis(500)))
            .unwrap();
        let port = listener.local_addr().unwrap().port();

        let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let lo = entry("lo0", "127.0.0.1", "255.0.0.0", None);
        let mut controller = LineController::new(
            StdSink(sender),
            lo.ip,
            SocketAddr::new(lo.broadcast_addr().into(), port),
            false,
        );
        controller.add_output(0, 0, TransmitMode::Full, None);
        controller.write_universe(0, &[255, 0, 0], true);

        let mut buffer = [0u8; 64];
        let (size, _) = listener.recv_from(&mut buffer).expect("ArtDmx no loopback");
        assert!(size > 18 && &buffer[..8] == b"Art-Net\0");
    }

    /// Broadcast dirigido de verdade (precisa de uma interface física ativa).
    #[test]
    fn directed_broadcast_end_to_end() {
        use crate::controller::{LineController, TransmitMode, UdpSink};
        use std::net::SocketAddr;

        struct StdSink(std::net::UdpSocket);
        impl UdpSink for StdSink {
            fn send_to(
                &mut self,
                datagram: &[u8],
                destination: SocketAddr,
            ) -> std::io::Result<usize> {
                self.0.send_to(datagram, destination)
            }
        }

        let Some(entry) = enumerate()
            .into_iter()
            .find(|entry| entry.is_auto_candidate() && entry.broadcast.is_some())
        else {
            eprintln!("skip: sem interface física (broadcast) nesta máquina");
            return;
        };

        let listener = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        listener
            .set_read_timeout(Some(std::time::Duration::from_millis(800)))
            .unwrap();
        let port = listener.local_addr().unwrap().port();

        let sender = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        sender.set_broadcast(true).unwrap();
        let mut controller = LineController::new(
            StdSink(sender),
            entry.ip,
            SocketAddr::new(entry.broadcast_addr().into(), port),
            false,
        );
        controller.add_output(0, 1, TransmitMode::Full, None);
        controller.write_universe(0, &[10, 20, 30], true);

        let mut buffer = [0u8; 64];
        match listener.recv_from(&mut buffer) {
            Ok((size, _)) => {
                assert!(size > 18 && &buffer[..8] == b"Art-Net\0");
                // Universo Art-Net no low byte (little endian, bytes 14-15).
                assert_eq!(buffer[14], 1);
            }
            Err(error) => panic!(
                "broadcast dirigido para {} não chegou ({error}) — máquina sem rota?",
                entry.broadcast_addr()
            ),
        }
    }
}
