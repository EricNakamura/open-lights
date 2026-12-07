//! Servidor WebSocket local (spec 06 §1): loopback, token de sessão, **1 sessão
//! de controle + observadores** em leitura, eventos broadcast. O engine puxa os
//! comandos na borda do tick e publica os eventos via `broadcast`.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tungstenite::{Message, WebSocket, accept};

use crate::schema::{Command, Event};

pub const PROTOCOL_VERSION: u32 = 1;
pub const DEFAULT_PORT: u16 = 9765;
/// Taxa default do stream do Monitor (spec 06 §3).
pub const DEFAULT_CHANNELS_HZ: u32 = 25;

/// Assinatura do Monitor por conexão: `(id, universos, hz)`.
type Subscriptions = Arc<Mutex<Vec<(u64, Vec<u32>, u32)>>>;

pub struct ProtocolServer {
    port: u16,
    commands: Receiver<Command>,
    subscribers: Arc<Mutex<Vec<Sender<String>>>>,
    subscriptions: Subscriptions,
}

impl ProtocolServer {
    /// Sobe o servidor em `127.0.0.1:port` (`0` = porta efêmera, para testes).
    pub fn start(port: u16, token: String) -> std::io::Result<ProtocolServer> {
        let listener = TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))?;
        let port = listener.local_addr()?.port();
        let (command_tx, commands) = mpsc::channel();
        let subscribers: Arc<Mutex<Vec<Sender<String>>>> = Arc::new(Mutex::new(Vec::new()));
        let subscriptions: Subscriptions = Arc::new(Mutex::new(Vec::new()));
        let control_taken = Arc::new(AtomicBool::new(false));
        let next_connection = Arc::new(std::sync::atomic::AtomicU64::new(1));
        let subscribers_accept = Arc::clone(&subscribers);
        let subscriptions_accept = Arc::clone(&subscriptions);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let command_tx = command_tx.clone();
                let token = token.clone();
                let subscribers = Arc::clone(&subscribers_accept);
                let subscriptions = Arc::clone(&subscriptions_accept);
                let control_taken = Arc::clone(&control_taken);
                let connection_id = next_connection.fetch_add(1, Ordering::SeqCst);
                std::thread::spawn(move || {
                    let _ = handle_connection(
                        stream,
                        &token,
                        command_tx,
                        subscribers,
                        subscriptions,
                        control_taken,
                        connection_id,
                    );
                });
            }
        });
        Ok(ProtocolServer {
            port,
            commands,
            subscribers,
            subscriptions,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Universos que alguma conexão pediu no stream do Monitor (vazio = ninguém).
    pub fn subscription(&self) -> Vec<u32> {
        let Ok(subscriptions) = self.subscriptions.lock() else {
            return Vec::new();
        };
        let mut universes: Vec<u32> = Vec::new();
        for (_, subscribed, _) in subscriptions.iter() {
            for universe in subscribed {
                if !universes.contains(universe) {
                    universes.push(*universe);
                }
            }
        }
        universes.sort_unstable();
        universes
    }

    /// Taxa do stream: a menor pedida pelas conexões assinadas (default 25 Hz).
    pub fn channels_hz(&self) -> u32 {
        let Ok(subscriptions) = self.subscriptions.lock() else {
            return DEFAULT_CHANNELS_HZ;
        };
        subscriptions
            .iter()
            .filter(|(_, subscribed, _)| !subscribed.is_empty())
            .map(|(_, _, hz)| *hz)
            .min()
            .unwrap_or(DEFAULT_CHANNELS_HZ)
            .clamp(1, 50)
    }

    /// Próximo comando da sessão de controle, sem bloquear.
    pub fn try_next_command(&self) -> Option<Command> {
        self.commands.try_recv().ok()
    }

    /// Próximo comando com timeout (útil no loop do engine/CI).
    pub fn next_command_timeout(&self, timeout: Duration) -> Option<Command> {
        self.commands.recv_timeout(timeout).ok()
    }

    /// Publica eventos para todas as conexões autenticadas (observadores incluídos).
    pub fn broadcast(&self, events: &[Event]) {
        let Ok(mut subscribers) = self.subscribers.lock() else {
            return;
        };
        subscribers.retain(|sender| {
            events.iter().all(|event| {
                serde_json::to_string(event)
                    .ok()
                    .map(|text| sender.send(text).is_ok())
                    .unwrap_or(true)
            })
        });
    }
}

fn send_error(ws: &mut WebSocket<TcpStream>, reason: &str) {
    let text = serde_json::json!({ "event": "error", "reason": reason }).to_string();
    let _ = ws.send(Message::Text(text.into()));
}

/// `subscribe {channels: [u…], channels_hz?}` — comando de **transporte** (não vai
/// ao engine): o servidor guarda a assinatura da conexão e o loop lê a união.
fn parse_subscribe(value: &serde_json::Value) -> (Vec<u32>, u32) {
    let universes = value["channels"]
        .as_array()
        .map(|channels| {
            channels
                .iter()
                .filter_map(|universe| universe.as_u64().map(|value| value as u32))
                .collect()
        })
        .unwrap_or_default();
    let hz = value["channels_hz"]
        .as_u64()
        .map(|hz| (hz as u32).clamp(1, 50))
        .unwrap_or(DEFAULT_CHANNELS_HZ);
    (universes, hz)
}

fn handle_connection(
    stream: TcpStream,
    token: &str,
    command_tx: Sender<Command>,
    subscribers: Arc<Mutex<Vec<Sender<String>>>>,
    subscriptions: Subscriptions,
    control_taken: Arc<AtomicBool>,
    connection_id: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut ws = accept(stream)?;

    // Primeira mensagem: `hello {token, protocol}`.
    let hello = loop {
        match ws.read()? {
            Message::Text(text) => break text,
            Message::Ping(payload) => ws.send(Message::Pong(payload))?,
            Message::Close(_) => return Ok(()),
            _ => {}
        }
    };
    let value: serde_json::Value = serde_json::from_str(hello.as_str()).unwrap_or_default();
    if value["cmd"] != "hello" {
        send_error(&mut ws, "hello esperado");
        return Ok(());
    }
    if value["token"].as_str() != Some(token) {
        send_error(&mut ws, "token inválido");
        return Ok(());
    }
    if value["protocol"].as_u64() != Some(u64::from(PROTOCOL_VERSION)) {
        send_error(&mut ws, "versão de protocolo incompatível");
        return Ok(());
    }

    let is_control = !control_taken.swap(true, Ordering::SeqCst);
    let role = if is_control { "control" } else { "observer" };
    let welcome = serde_json::to_string(&Event::Welcome {
        protocol: PROTOCOL_VERSION,
        role: role.to_string(),
    })?;
    ws.send(Message::Text(welcome.into()))?;
    eprintln!("cliente conectado ({role})");

    let (event_tx, event_rx) = mpsc::channel::<String>();
    if let Ok(mut subscribers) = subscribers.lock() {
        subscribers.push(event_tx);
    }

    ws.get_ref()
        .set_read_timeout(Some(Duration::from_millis(20)))?;
    // O loop roda num closure para a assinatura do Monitor ser sempre limpa na saída.
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        loop {
            for text in event_rx.try_iter() {
                if ws.send(Message::Text(text.into())).is_err() {
                    return Ok(());
                }
            }
            match ws.read() {
                Ok(Message::Text(text)) => {
                    let value: serde_json::Value = match serde_json::from_str(text.as_str()) {
                        Ok(value) => value,
                        Err(_) => {
                            send_error(&mut ws, "json inválido");
                            continue;
                        }
                    };
                    if value["cmd"] == "hello" {
                        send_error(&mut ws, "já autenticado");
                        continue;
                    }
                    if value["cmd"] == "subscribe" {
                        let (universes, hz) = parse_subscribe(&value);
                        if let Ok(mut subscriptions) = subscriptions.lock() {
                            subscriptions.retain(|(id, _, _)| *id != connection_id);
                            if !universes.is_empty() {
                                subscriptions.push((connection_id, universes, hz));
                            }
                        }
                        continue;
                    }
                    let command: Command = match serde_json::from_value(value) {
                        Ok(command) => command,
                        Err(error) => {
                            send_error(&mut ws, &format!("comando desconhecido: {error}"));
                            continue;
                        }
                    };
                    if is_control || command.is_read_only() {
                        let _ = command_tx.send(command);
                    } else {
                        send_error(&mut ws, "observer_read_only");
                    }
                }
                Ok(Message::Ping(payload)) => {
                    let _ = ws.send(Message::Pong(payload));
                }
                Ok(Message::Close(_)) => return Ok(()),
                Ok(_) => {}
                Err(tungstenite::Error::Io(error))
                    if error.kind() == ErrorKind::WouldBlock
                        || error.kind() == ErrorKind::TimedOut => {}
                Err(_) => return Ok(()),
            }
        }
    })();
    if let Ok(mut subscriptions) = subscriptions.lock() {
        subscriptions.retain(|(id, _, _)| *id != connection_id);
    }
    if is_control {
        // Libera o papel de controle: um refresh do app (ou do dev) precisa
        // voltar como controle, não ficar observador para sempre.
        control_taken.store(false, Ordering::SeqCst);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use tungstenite::connect;

    type Client = WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>;

    fn client(port: u16) -> Client {
        let (ws, _) = connect(format!("ws://127.0.0.1:{port}")).unwrap();
        if let tungstenite::stream::MaybeTlsStream::Plain(stream) = ws.get_ref() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        }
        ws
    }

    fn read_text(ws: &mut Client) -> Option<String> {
        loop {
            match ws.read() {
                Ok(Message::Text(text)) => return Some(text.to_string()),
                Ok(Message::Ping(payload)) => {
                    let _ = ws.send(Message::Pong(payload));
                }
                Ok(Message::Close(_)) => return None,
                Ok(_) => continue,
                Err(_) => return None,
            }
        }
    }

    fn wait_for(ws: &mut Client, needle: &str) -> Option<String> {
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while std::time::Instant::now() < deadline {
            if let Some(text) = read_text(ws) {
                if text.contains(needle) {
                    return Some(text);
                }
            }
        }
        None
    }

    fn hello(ws: &mut Client, token: &str, protocol: u32) {
        ws.send(Message::Text(
            format!("{{\"cmd\":\"hello\",\"token\":\"{token}\",\"protocol\":{protocol}}}").into(),
        ))
        .unwrap();
    }

    #[test]
    fn auth_roles_and_control_channel() {
        let server = ProtocolServer::start(0, "tok".into()).unwrap();
        let port = server.port();

        // Token errado → erro e conexão encerrada.
        let mut wrong = client(port);
        hello(&mut wrong, "nope", 1);
        assert!(wait_for(&mut wrong, "token inválido").is_some());

        // Primeira autenticada = controle; segunda = observadora.
        let mut control = client(port);
        hello(&mut control, "tok", 1);
        assert!(wait_for(&mut control, "\"role\":\"control\"").is_some());

        let mut observer = client(port);
        hello(&mut observer, "tok", 1);
        assert!(wait_for(&mut observer, "\"role\":\"observer\"").is_some());

        // Comando do controle chega no canal do engine.
        control
            .send(Message::Text("{\"cmd\":\"widget.press\",\"id\":20}".into()))
            .unwrap();
        assert_eq!(
            server.next_command_timeout(Duration::from_secs(2)),
            Some(Command::WidgetPress { id: 20 })
        );

        // Observadora não opera: erro e nada no canal.
        observer
            .send(Message::Text(
                "{\"cmd\":\"grandmaster.set\",\"value\":10}".into(),
            ))
            .unwrap();
        assert!(wait_for(&mut observer, "observer_read_only").is_some());
        assert_eq!(
            server.next_command_timeout(Duration::from_millis(100)),
            None
        );

        // Mas consultas (leitura) passam — é o caso do Monitor numa segunda tela.
        observer
            .send(Message::Text("{\"cmd\":\"query.state\"}".into()))
            .unwrap();
        assert_eq!(
            server.next_command_timeout(Duration::from_secs(2)),
            Some(Command::QueryState)
        );

        // Broadcast chega nas duas conexões.
        server.broadcast(&[Event::Ack {
            command: "widget.press".into(),
            tick: 5,
        }]);
        assert!(wait_for(&mut control, "\"tick\":5").is_some());
        assert!(wait_for(&mut observer, "\"tick\":5").is_some());
    }

    #[test]
    fn control_role_is_released_on_disconnect() {
        let server = ProtocolServer::start(0, "tok".into()).unwrap();
        let port = server.port();
        let mut first = client(port);
        hello(&mut first, "tok", 1);
        assert!(wait_for(&mut first, "\"role\":\"control\"").is_some());

        // Fecha o controle (refresh do app): o próximo autenticado herda o papel.
        let _ = first.close(None);
        drop(first);
        std::thread::sleep(Duration::from_millis(200));

        let mut second = client(port);
        hello(&mut second, "tok", 1);
        assert!(wait_for(&mut second, "\"role\":\"control\"").is_some());
    }

    #[test]
    fn subscribe_is_transport_level_and_cleared_on_disconnect() {
        let server = ProtocolServer::start(0, "tok".into()).unwrap();
        let port = server.port();
        let mut control = client(port);
        hello(&mut control, "tok", 1);
        assert!(wait_for(&mut control, "\"role\":\"control\"").is_some());

        control
            .send(Message::Text(
                "{\"cmd\":\"subscribe\",\"channels\":[0],\"channels_hz\":10}".into(),
            ))
            .unwrap();
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(server.subscription(), vec![0]);
        assert_eq!(server.channels_hz(), 10);
        // Não vira comando de engine (é transporte).
        assert_eq!(server.next_command_timeout(Duration::from_millis(50)), None);

        // Ao desconectar, a assinatura some.
        drop(control);
        std::thread::sleep(Duration::from_millis(200));
        assert!(server.subscription().is_empty());
        assert_eq!(server.channels_hz(), DEFAULT_CHANNELS_HZ);
    }

    #[test]
    fn rejects_bad_version_and_unknown_commands() {
        let server = ProtocolServer::start(0, "tok".into()).unwrap();
        let port = server.port();

        let mut stale = client(port);
        hello(&mut stale, "tok", 99);
        assert!(wait_for(&mut stale, "versão de protocolo").is_some());

        let mut control = client(port);
        hello(&mut control, "tok", 1);
        assert!(wait_for(&mut control, "\"role\":\"control\"").is_some());
        control
            .send(Message::Text("{\"cmd\":\"bogus\"}".into()))
            .unwrap();
        assert!(wait_for(&mut control, "comando desconhecido").is_some());
        // A conexão segue viva: um comando válido funciona.
        control
            .send(Message::Text("{\"cmd\":\"engine.stop_all\"}".into()))
            .unwrap();
        assert_eq!(
            server.next_command_timeout(Duration::from_secs(2)),
            Some(Command::EngineStopAll)
        );
    }
}
