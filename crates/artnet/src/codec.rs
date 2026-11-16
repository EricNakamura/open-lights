//! Codec Art-Net: ArtDmx (envio), ArtPoll (envio) e ArtPollReply (parse),
//! byte a byte como o fork (spec §2.4/§3.1).

use std::net::Ipv4Addr;

pub const ARTNET_ID: &[u8; 8] = b"Art-Net\0";
pub const PROTOCOL_VERSION: u16 = 14;
pub const OP_POLL: u16 = 0x2000;
pub const OP_POLL_REPLY: u16 = 0x2100;
pub const OP_DMX: u16 = 0x5000;

/// OEM da Easy ArtNet Interface (`artnetpacketizer.h:70`).
pub const EASYARTNET_OEM: u16 = 0xFFFE;

/// ArtDmx (`artnetpacketizer.cpp:138-159`): `Length` big-endian e **par**
/// (1 byte zero de padding; payload vazio vira 2 bytes zeros — quirk do `Partial`).
pub fn encode_artdmx(universe: u16, sequence: u8, data: &[u8]) -> Vec<u8> {
    let owned: Vec<u8>;
    let payload: &[u8] = if data.is_empty() {
        &[0u8, 0u8]
    } else if data.len() % 2 == 1 {
        owned = {
            let mut padded = data.to_vec();
            padded.push(0);
            padded
        };
        &owned
    } else {
        data
    };

    let mut packet = Vec::with_capacity(18 + payload.len());
    packet.extend_from_slice(ARTNET_ID);
    packet.extend_from_slice(&OP_DMX.to_le_bytes()); // 0x00 0x50
    packet.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes()); // 0x00 0x0E
    packet.push(sequence);
    packet.push(0); // Physical
    packet.push((universe & 0xFF) as u8); // SubUni
    packet.push((universe >> 8) as u8); // Net
    packet.extend_from_slice(&(payload.len() as u16).to_be_bytes()); // Length (BE)
    packet.extend_from_slice(payload);
    packet
}

/// ArtPoll (`artnetpacketizer.cpp:56-64`): TalkToMe 0x02, Prioridade 0.
pub fn encode_artpoll() -> Vec<u8> {
    let mut packet = Vec::with_capacity(14);
    packet.extend_from_slice(ARTNET_ID);
    packet.extend_from_slice(&OP_POLL.to_le_bytes()); // 0x00 0x20
    packet.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
    packet.push(0x02); // TalkToMe
    packet.push(0x00); // Priority
    packet
}

#[derive(Debug, Clone, PartialEq)]
pub struct PollReply {
    pub ip: Ipv4Addr,
    pub oem: u16,
    pub short_name: String,
    pub net_switch: u8,
    pub sub_switch: u8,
    /// Universo anunciado: `(NetSwitch<<8) | (SubSwitch<<4) | SwOut[0]` (regra 9 do fork).
    pub port_address: u16,
}

impl PollReply {
    /// Identificação do nó da Easy ArtNet (regra 3): OEM `0xFFFE` **ou**
    /// shortName contendo `"EasyArtNet"`.
    pub fn is_easy_artnet(&self) -> bool {
        self.oem == EASYARTNET_OEM || self.short_name.contains("EasyArtNet")
    }
}

/// Parse tolerante do ArtPollReply (`artnetpacketizer.cpp:230-270`): ≥191 bytes;
/// campos em offsets fixos; shortName com `\0` → espaço.
pub fn parse_artpollreply(data: &[u8]) -> Option<PollReply> {
    if data.len() < 191 {
        return None;
    }
    if &data[0..8] != ARTNET_ID {
        return None;
    }
    if u16::from_le_bytes([data[8], data[9]]) != OP_POLL_REPLY {
        return None;
    }
    let ip = Ipv4Addr::new(data[10], data[11], data[12], data[13]);
    let net_switch = data[18];
    let sub_switch = data[19];
    let oem = u16::from_le_bytes([data[20], data[21]]);
    let short_name: String = data[26..44]
        .iter()
        .map(|&byte| if byte == 0 { ' ' } else { byte as char })
        .collect::<String>()
        .trim_end()
        .to_string();
    let port_address =
        ((net_switch as u16) << 8) | ((sub_switch as u16) << 4) | (data[190] as u16);
    Some(PollReply {
        ip,
        oem,
        short_name,
        net_switch,
        sub_switch,
        port_address,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artdmx_golden_header() {
        let packet = encode_artdmx(0, 1, &[0u8; 512]);
        assert_eq!(packet.len(), 18 + 512);
        assert_eq!(&packet[0..8], ARTNET_ID);
        assert_eq!(&packet[8..10], &[0x00, 0x50]); // OpDmx little-endian
        assert_eq!(&packet[10..12], &[0x00, 0x0E]); // ProtVer 14
        assert_eq!(packet[12], 1); // Sequence
        assert_eq!(packet[13], 0); // Physical
        assert_eq!(packet[14], 0); // SubUni
        assert_eq!(packet[15], 0); // Net
        assert_eq!(&packet[16..18], &[0x02, 0x00]); // Length BE = 512
        assert!(packet[18..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn artdmx_universe_split_and_odd_padding() {
        let packet = encode_artdmx(0x0102, 7, &[1, 2, 3]);
        assert_eq!(packet[12], 7);
        assert_eq!(packet[14], 0x02); // SubUni = byte baixo
        assert_eq!(packet[15], 0x01); // Net = byte alto
        assert_eq!(&packet[16..18], &[0x00, 0x04]); // 3 + 1 de padding, par
        assert_eq!(&packet[18..], &[1, 2, 3, 0]);
    }

    #[test]
    fn artdmx_empty_payload_is_two_zero_bytes() {
        let packet = encode_artdmx(0, 1, &[]);
        assert_eq!(&packet[16..18], &[0x00, 0x02]);
        assert_eq!(&packet[18..], &[0, 0]);
    }

    #[test]
    fn artpoll_golden() {
        let packet = encode_artpoll();
        assert_eq!(packet.len(), 14);
        assert_eq!(&packet[8..10], &[0x00, 0x20]);
        assert_eq!(&packet[10..12], &[0x00, 0x0E]);
        assert_eq!(packet[12], 0x02); // TalkToMe
        assert_eq!(packet[13], 0x00);
    }

    fn reply_fixture(net: u8, sub: u8, swout: u8, oem: u16, short_name: &str) -> Vec<u8> {
        let mut data = vec![0u8; 239];
        data[0..8].copy_from_slice(ARTNET_ID);
        data[8..10].copy_from_slice(&OP_POLL_REPLY.to_le_bytes());
        data[10..14].copy_from_slice(&[192, 168, 0, 101]);
        data[18] = net;
        data[19] = sub;
        data[20..22].copy_from_slice(&oem.to_le_bytes());
        let name = short_name.as_bytes();
        let len = name.len().min(18);
        data[26..26 + len].copy_from_slice(&name[..len]);
        data[172] = 1; // NumPorts
        data[174] = 0x80; // PortTypes[0]
        data[190] = swout;
        data
    }

    #[test]
    fn parses_pollreply_and_announced_universe() {
        let data = reply_fixture(0, 0, 1, EASYARTNET_OEM, "EasyArtNet");
        let reply = parse_artpollreply(&data).unwrap();
        assert_eq!(reply.ip, Ipv4Addr::new(192, 168, 0, 101));
        assert_eq!(reply.port_address, 1);
        assert!(reply.is_easy_artnet());
    }

    #[test]
    fn pollreply_universe_splits_net_sub_swout() {
        let data = reply_fixture(1, 2, 3, 0x1234, "Node");
        let reply = parse_artpollreply(&data).unwrap();
        assert_eq!(reply.port_address, (1 << 8) | (2 << 4) | 3);
        assert!(!reply.is_easy_artnet());
    }

    #[test]
    fn pollreply_shortname_nulls_become_spaces() {
        let data = reply_fixture(0, 0, 0, 0x1234, "Easy");
        let reply = parse_artpollreply(&data).unwrap();
        assert_eq!(reply.short_name, "Easy");
        // Nome por shortName (sem o OEM) também identifica.
        let data = reply_fixture(0, 0, 0, 0x1234, "Meu EasyArtNet 2");
        assert!(parse_artpollreply(&data).unwrap().is_easy_artnet());
    }

    #[test]
    fn pollreply_rejects_short_or_foreign() {
        assert!(parse_artpollreply(&[0u8; 100]).is_none());
        let mut data = reply_fixture(0, 0, 0, 0, "X");
        data[8] = 0x00;
        data[9] = 0x50; // é um ArtDmx, não PollReply
        assert!(parse_artpollreply(&data).is_none());
    }
}
