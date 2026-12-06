//! Módulo Art-Net nativo (spec `research/05-artnet.md`): ArtDmx + ArtPoll/ArtPollReply,
//! modos de transmissão, autoconfig Easy ArtNet (casando por universo) e resolução de linha.
//! Fora do v1: ArtSync/sACN, RDM, entrada e a resposta a ArtPoll (chega com a UI de nós).

pub mod codec;
pub mod controller;
pub mod interface;

pub use codec::{PollReply, encode_artdmx, encode_artpoll, parse_artpollreply};
pub use controller::{
    ARTNET_PORT, AutoconfigResult, Datagram, LineController, SkipReason, TransmitMode, UdpSink,
    resolve_line,
};
pub use interface::{Destination, Interface, Selected, destination, select, sort_like_fork};
