//! Imprime as interfaces IPv4 na ordem do fork (diagnóstico do operador).
fn main() {
    for entry in openlights_artnet::interface::enumerate() {
        println!(
            "{:<8} {:>15} / {:<15} bcast {:>15} loop {:<5} auto {}",
            entry.name,
            entry.ip,
            entry.netmask,
            entry.broadcast_addr(),
            entry.loopback,
            entry.is_auto_candidate()
        );
    }
}
