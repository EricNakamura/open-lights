//! Modelo de tempo: o engine não conhece relógio — recebe [`Tick`] e devolve DMX.
//! (Desenho: `research/05-arquitetura-engine-rust.md` §3.)

use std::time::{Duration, Instant};

/// 50 Hz, como o fork (`s_frequency`).
pub const TICK_HZ: u32 = 50;
/// `1000 / frequency` em divisão inteira, como o fork (`s_tick`).
pub const PERIOD_MS: u32 = 1000 / TICK_HZ;

/// Um passo do engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    /// Contagem de ticks (1-based) — funções avançam por ela.
    pub index: u64,
    pub period_ms: u32,
    /// Tempo real decorrido desde o tick anterior — fades avançam por ele.
    pub frame_dt_ms: f64,
}

/// Fonte de ticks: o driver real dorme; o virtual não.
pub trait TickSource {
    fn next_tick(&mut self) -> Tick;
}

/// Driver real: deadline absoluto com re-base, espelhando a política unix do fork
/// (tick atrasado roda imediatamente e re-baseia — sem catch-up com rajada).
pub struct RealClock {
    period: Duration,
    period_ms: u32,
    finish: Instant,
    last: Instant,
    index: u64,
}

// shortcut: driver portátil (sem timeBeginPeriod/waitable timer no Windows);
// trocar quando o gate Windows existir (`SPEC.md` §Riscos).
impl RealClock {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            period: Duration::from_millis(PERIOD_MS as u64),
            period_ms: PERIOD_MS,
            finish: now,
            last: now,
            index: 0,
        }
    }
}

impl TickSource for RealClock {
    fn next_tick(&mut self) -> Tick {
        self.finish += self.period;
        let now = Instant::now();
        if now < self.finish {
            sleep_until(self.finish);
        }
        let now = Instant::now();
        let frame_dt_ms = now.duration_since(self.last).as_secs_f64() * 1000.0;
        self.last = now;
        if Instant::now() > self.finish {
            self.finish = Instant::now(); // atrasado: re-baseia, sem rajada
        }
        self.index += 1;
        Tick {
            index: self.index,
            period_ms: self.period_ms,
            frame_dt_ms,
        }
    }
}

/// Relógio virtual: `dt` fixo (testes) ou replay da linha do tempo do oráculo.
/// Esgota em pânico ao pedir mais ticks que o roteiro — melhor que travar.
pub struct VirtualClock {
    period_ms: u32,
    dts: Vec<f64>,
    next: usize,
}

impl VirtualClock {
    pub fn fixed(ticks: usize, period_ms: u32) -> Self {
        Self::replay(vec![f64::from(period_ms); ticks], period_ms)
    }

    pub fn replay(dts: Vec<f64>, period_ms: u32) -> Self {
        Self {
            period_ms,
            dts,
            next: 0,
        }
    }
}

impl TickSource for VirtualClock {
    fn next_tick(&mut self) -> Tick {
        let frame_dt_ms = self.dts[self.next]; // pânico se esgotar o roteiro
        self.next += 1;
        Tick {
            index: self.next as u64,
            period_ms: self.period_ms,
            frame_dt_ms,
        }
    }
}

/// `sleep_until` artesanal: `std::thread::sleep` só dorme a duração pedida;
/// re-dorme se acordar cedo, sem spin.
fn sleep_until(deadline: Instant) {
    loop {
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        std::thread::sleep(deadline - now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_fixed_yields_fixed_dt() {
        let mut clock = VirtualClock::fixed(3, PERIOD_MS);
        for i in 1..=3 {
            let t = clock.next_tick();
            assert_eq!(t.index, i);
            assert_eq!(t.period_ms, PERIOD_MS);
            assert_eq!(t.frame_dt_ms, f64::from(PERIOD_MS));
        }
    }

    #[test]
    fn virtual_replay_uses_given_dts() {
        let mut clock = VirtualClock::replay(vec![19.9, 25.0, 20.4], PERIOD_MS);
        assert_eq!(clock.next_tick().frame_dt_ms, 19.9);
        assert_eq!(clock.next_tick().frame_dt_ms, 25.0);
        assert_eq!(clock.next_tick().frame_dt_ms, 20.4);
    }

    #[test]
    #[should_panic]
    fn virtual_exhaustion_panics() {
        let mut clock = VirtualClock::fixed(1, PERIOD_MS);
        clock.next_tick();
        clock.next_tick();
    }

    #[test]
    fn real_clock_runs_at_roughly_50hz() {
        let mut clock = RealClock::new();
        let start = Instant::now();
        for _ in 0..25 {
            clock.next_tick();
        }
        let elapsed = start.elapsed();
        // 25 ticks ≈ 500 ms; janela generosa pra CI.
        assert!(
            elapsed >= Duration::from_millis(300),
            "rápido demais: {elapsed:?}"
        );
        assert!(
            elapsed <= Duration::from_millis(1500),
            "lento demais: {elapsed:?}"
        );
    }
}
