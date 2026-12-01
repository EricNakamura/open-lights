//! Matricks do gerador de cue lists: ordenação das fixtures (groups/interleave,
//! wings) e a janela de intensidade que percorre a seleção a cada passo.
//! Não é a ferramenta de seleção ao vivo do grandMA3; é um gerador determinístico
//! usado pelo wizard e pelo engine (o preview e a geração usam a mesma função).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatricksDirection {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Matricks {
    /// Fixtures acesas por passo (janela). 0 = uma fixture.
    pub blocks: u32,
    /// Fixtures por asa; as asas alternam a direção (0/1 = sem asas).
    pub wings: u32,
    /// Fixtures por grupo antes do interleave (0/1 = sem grupos).
    pub groups: u32,
    pub interleave: bool,
    /// Suavização das bordas da janela, em graus (0 = corte seco).
    pub phase: u32,
    pub direction: MatricksDirection,
    pub steps: u32,
}

/// Ordem efetiva das fixtures (índices na seleção original).
pub fn order(count: usize, matricks: &Matricks) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..count).collect();
    let group_size = matricks.groups as usize;
    if group_size > 1 {
        let chunks: Vec<&[usize]> = indices.chunks(group_size).collect();
        if matricks.interleave {
            let longest = chunks.iter().map(|chunk| chunk.len()).max().unwrap_or(0);
            let mut interleaved = Vec::with_capacity(count);
            for position in 0..longest {
                for chunk in &chunks {
                    if let Some(index) = chunk.get(position) {
                        interleaved.push(*index);
                    }
                }
            }
            indices = interleaved;
        }
    }
    let wing = matricks.wings as usize;
    if wing > 1 {
        let mut winged = Vec::with_capacity(count);
        for (index, chunk) in indices.chunks(wing).enumerate() {
            if index % 2 == 0 {
                winged.extend_from_slice(chunk);
            } else {
                winged.extend(chunk.iter().rev());
            }
        }
        indices = winged;
    }
    if matricks.direction == MatricksDirection::Backward {
        indices.reverse();
    }
    indices
}

/// Intensidade (0–255) de cada fixture em cada passo, na ordem original da
/// seleção. A janela anda uma volta por `steps`; `blocks` define o tamanho e
/// `phase` a suavidade da borda.
pub fn pattern(count: usize, matricks: &Matricks) -> Vec<Vec<u8>> {
    if count == 0 {
        return Vec::new();
    }
    let steps = matricks.steps.max(1) as usize;
    let order = order(count, matricks);
    if matricks.phase == 0 {
        // Corte seco: blocos discretos na ordem efetiva (sem sobreposição).
        let block_size = matricks.blocks.max(1) as usize;
        let block_count = count.div_ceil(block_size);
        let mut out = Vec::with_capacity(steps);
        for step in 0..steps {
            let active = step % block_count;
            let mut levels = vec![0u8; count];
            for (position, &fixture) in order.iter().enumerate() {
                if position / block_size == active {
                    levels[fixture] = 255;
                }
            }
            out.push(levels);
        }
        return out;
    }

    let width = (matricks.blocks.max(1) as usize).min(count) as f64 / count as f64;
    let softness = (matricks.phase.min(360) as f64 / 360.0) * (width / 2.0);
    let mut out = Vec::with_capacity(steps);
    for step in 0..steps {
        let center = step as f64 / steps as f64;
        let mut levels = vec![0u8; count];
        for (position, &fixture) in order.iter().enumerate() {
            let position = position as f64 / count as f64;
            let distance = (center - position).abs();
            let half = width / 2.0;
            let level = if distance <= (half - softness).max(0.0) {
                255.0
            } else if distance >= half || softness <= f64::EPSILON {
                0.0
            } else {
                let t = (distance - (half - softness)) / softness;
                (0.5 + 0.5 * (std::f64::consts::PI * t).cos()) * 255.0
            };
            levels[fixture] = level.round().clamp(0.0, 255.0) as u8;
        }
        out.push(levels);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(blocks: u32, steps: u32) -> Matricks {
        Matricks {
            blocks,
            wings: 0,
            groups: 0,
            interleave: false,
            phase: 0,
            direction: MatricksDirection::Forward,
            steps,
        }
    }

    #[test]
    fn blocks_chase_one_fixture_per_step() {
        let levels = pattern(4, &params(1, 4));
        assert_eq!(levels[0], vec![255, 0, 0, 0]);
        assert_eq!(levels[1], vec![0, 255, 0, 0]);
        assert_eq!(levels[2], vec![0, 0, 255, 0]);
        assert_eq!(levels[3], vec![0, 0, 0, 255]);
    }

    #[test]
    fn blocks_window_lights_a_block() {
        let levels = pattern(6, &params(2, 3));
        assert_eq!(levels[0], vec![255, 255, 0, 0, 0, 0]);
        assert_eq!(levels[1], vec![0, 0, 255, 255, 0, 0]);
        assert_eq!(levels[2], vec![0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn groups_interleave_and_wings_reorder() {
        let mut matricks = params(1, 1);
        matricks.groups = 2;
        matricks.interleave = true;
        // [0,1,2,3,4,5] grupos de 2 -> [0,2,4,1,3,5]
        assert_eq!(order(6, &matricks), vec![0, 2, 4, 1, 3, 5]);
        matricks.interleave = false;
        assert_eq!(order(6, &matricks), vec![0, 1, 2, 3, 4, 5]);

        // Asas de 3: [0,1,2,5,4,3] (segunda asa espelhada).
        matricks.groups = 0;
        matricks.wings = 3;
        assert_eq!(order(6, &matricks), vec![0, 1, 2, 5, 4, 3]);
    }

    #[test]
    fn phase_softens_edges_without_cutting_off() {
        let mut matricks = params(2, 4);
        matricks.phase = 360;
        let levels = pattern(6, &matricks);
        assert!(levels.iter().flatten().any(|level| *level > 0 && *level < 255));
        // O centro da janela continua em 255.
        assert_eq!(levels[0][0], 255);
    }
}
