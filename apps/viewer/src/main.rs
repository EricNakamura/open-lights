//! `artnet-viewer` — visualizador Art-Net **separado do app**: escuta o fio em
//! `:6454` (como uma interface faria) e mostra os ArtDmx por universo. Não fala
//! com o engine do Open Lights por protocolo nenhum — é só o pacote UDP.
//!
//! Uso:
//!   artnet-viewer [--bind IP] [--port N] [--universe N[,N]] [--dump] [--reply]
//!                 [--values a-b] [--hz N] [--seconds N]
//!
//! `--dump` imprime uma linha por pacote (bom para script/grep); sem ele, desenha
//! a tela no terminal (curses caseiro). `--reply` responde ArtPoll com um
//! ArtPollReply — o visualizador se anuncia como nó.

mod view;

use std::collections::BTreeSet;
use std::io::{IsTerminal, Write};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use openlights_artnet::codec;
use view::{Kind, Viewer};

const DEFAULT_PORT: u16 = 6454;

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "uso: artnet-viewer [--bind IP] [--port N] [--universe N[,N]] [--dump] [--reply] [--values a-b] [--hz N] [--seconds N]"
        );
        return;
    }
    let bind = flag(&args, "--bind").unwrap_or_else(|| "0.0.0.0".to_string());
    let port: u16 = flag(&args, "--port")
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let universe_filter: Option<BTreeSet<u16>> = flag(&args, "--universe").map(|list| {
        list.split(',')
            .filter_map(|value| value.trim().parse::<u16>().ok())
            .collect()
    });
    let dump = args.iter().any(|arg| arg == "--dump") || !std::io::stdout().is_terminal();
    let reply = args.iter().any(|arg| arg == "--reply");
    let values: Option<(usize, usize)> = flag(&args, "--values").and_then(|range| {
        let (from, to) = range.split_once('-')?;
        Some((from.trim().parse().ok()?, to.trim().parse().ok()?))
    });
    let hz: u64 = flag(&args, "--hz")
        .and_then(|value| value.parse().ok())
        .unwrap_or(10)
        .clamp(1, 50);
    let seconds: Option<f64> = flag(&args, "--seconds").and_then(|value| value.parse().ok());

    // Coexistir com o app/QLC+ na mesma máquina: reuso de endereço/porta.
    let socket = match bind_socket(&bind, port) {
        Ok(socket) => socket,
        Err(error) => {
            eprintln!("artnet-viewer: não consegui escutar {bind}:{port} — {error}");
            eprintln!(
                "(outro programa pode estar com a porta; ele e este visualizador podem coexistir com SO_REUSEPORT)"
            );
            std::process::exit(1);
        }
    };
    eprintln!(
        "artnet-viewer: escutando {bind}:{port} ({} Hz{})",
        hz,
        if reply { ", respondendo ArtPoll" } else { "" }
    );

    let mut viewer = Viewer::default();
    let mut buffer = [0u8; 2048];
    let start = Instant::now();
    let mut frame_at = Instant::now();
    let mut reply_socket: Option<UdpSocket> = None;

    loop {
        match socket.recv_from(&mut buffer) {
            Ok((size, from)) => {
                let now_ms = start.elapsed().as_millis() as u64;
                let applied = viewer.apply(&buffer[..size], from, now_ms);
                if dump {
                    println!("{}", viewer.dump_line(&applied, from, values));
                }
                if reply && applied.kind == Kind::Poll {
                    let sender = reply_socket.get_or_insert_with(|| {
                        let socket = UdpSocket::bind("0.0.0.0:0").expect("socket de resposta");
                        socket.set_broadcast(true).ok();
                        socket
                    });
                    let local = socket.local_addr().ok();
                    let ip = local
                        .and_then(|address| match address.ip() {
                            std::net::IpAddr::V4(ip) if !ip.is_unspecified() => Some(ip),
                            _ => None,
                        })
                        .unwrap_or(Ipv4Addr::LOCALHOST);
                    let announced = universe_filter
                        .as_ref()
                        .and_then(|set| set.iter().next().copied())
                        .unwrap_or(0);
                    let packet = codec::encode_artpollreply(ip, announced, "Open Lights");
                    let destination = SocketAddr::new(from.ip(), from.port());
                    let _ = sender.send_to(&packet, destination);
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(error) => {
                eprintln!("artnet-viewer: erro no socket: {error}");
                break;
            }
        }

        if !dump && frame_at.elapsed() >= Duration::from_millis(1000 / hz) {
            viewer.tick(frame_at.elapsed().as_millis() as u64);
            frame_at = Instant::now();
            let screen = viewer.render(&universe_filter, true, 2);
            // Home + reescreve + limpa o resto (sem piscar tanto quanto um clear).
            print!("\x1b[H{screen}\x1b[J");
            let _ = std::io::stdout().flush();
        }

        if let Some(seconds) = seconds {
            if start.elapsed().as_secs_f64() >= seconds {
                break;
            }
        }
    }

    if dump {
        // Resumo final (útil em script).
        let totals: Vec<String> = viewer
            .universes
            .iter()
            .map(|(universe, state)| format!("uni {universe}: {} pacotes", state.dmx_packets))
            .collect();
        println!(
            "# totais: {} pacotes ({} DMX, {} poll, {} reply, {} outros) · {}",
            viewer.packets,
            viewer.dmx_packets,
            viewer.polls,
            viewer.poll_replies,
            viewer.others,
            totals.join(" · ")
        );
    }
}

/// `SO_REUSEADDR` + `SO_REUSEPORT` antes do bind: o visualizador convive com o
/// app e com o QLC+ na mesma máquina (todos escutando `:6454`).
fn bind_socket(bind: &str, port: u16) -> std::io::Result<UdpSocket> {
    let address: Ipv4Addr = bind.parse().unwrap_or(Ipv4Addr::UNSPECIFIED);
    use std::os::fd::FromRawFd;
    // SAFETY: fd cru do libc; vira `UdpSocket` imediatamente (ownership) e as
    // opções/bind vão antes de qualquer leitura.
    let socket = unsafe {
        let fd = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let socket = UdpSocket::from_raw_fd(fd);
        let enable: libc::c_int = 1;
        for option in [libc::SO_REUSEADDR, libc::SO_REUSEPORT] {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                option,
                &enable as *const _ as *const libc::c_void,
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            );
        }
        let mut raw: libc::sockaddr_in = std::mem::zeroed();
        raw.sin_family = libc::AF_INET as libc::sa_family_t;
        raw.sin_port = port.to_be();
        raw.sin_addr.s_addr = u32::from(address).to_be();
        #[cfg(target_os = "macos")]
        {
            raw.sin_len = std::mem::size_of::<libc::sockaddr_in>() as u8;
        }
        if libc::bind(
            fd,
            &raw as *const _ as *const libc::sockaddr,
            std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
        ) != 0
        {
            return Err(std::io::Error::last_os_error());
        }
        socket
    };
    socket.set_read_timeout(Some(Duration::from_millis(50)))?;
    socket.set_broadcast(true)?;
    Ok(socket)
}
