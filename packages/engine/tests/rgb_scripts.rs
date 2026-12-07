//! Contratos dos scripts RGB embutidos (`resources/rgbscripts/`).
//!
//! Cada script precisa carregar pelo nome declarado, devolver um ciclo > 0 e
//! produzir `height × width` pixels válidos nas três geometrias que o console
//! usa na prática: matriz quadrada, uma linha e uma coluna.

use std::path::PathBuf;

use openlights_engine::lua_script::LuaScript;
use openlights_engine::rgbmatrix::ScriptCache;

fn scripts_dir() -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../resources/rgbscripts"
    ))
}

fn script_paths() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(scripts_dir())
        .expect("resources/rgbscripts existe")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("lua"))
        .collect();
    paths.sort();
    paths
}

const SHAPES: [(usize, usize); 4] = [(8, 8), (8, 1), (1, 8), (5, 3)];
const PHASES: [f64; 4] = [0.0, 0.13, 0.5, 0.87];
const WHITE: i64 = 0x00FF_FFFF;

#[test]
fn every_bundled_script_loads_and_renders_every_shape() {
    let paths = script_paths();
    assert!(
        paths.len() >= 13,
        "esperava o catálogo embutido, achei {} scripts",
        paths.len()
    );

    let mut names = Vec::new();
    for path in &paths {
        let mut script = LuaScript::load(path)
            .unwrap_or_else(|| panic!("script não carregou: {}", path.display()));
        assert_eq!(script.api_version(), 2, "{}: apiVersion", path.display());
        assert!(!script.name().trim().is_empty(), "{}: nome vazio", path.display());
        names.push(script.name().to_string());

        for (width, height) in SHAPES {
            let steps = script.rgb_map_step_count(width as i64, height as i64);
            assert!(
                steps > 0,
                "{} em {}×{}: rgbMapStepCount = {steps}",
                path.display(),
                width,
                height
            );

            let mut lit_any = false;
            for phase in PHASES {
                script.set_step_float(phase);
                let mut map = Vec::new();
                assert!(
                    script.rgb_map(width, height, WHITE, &mut map),
                    "{} em {}×{} (fase {phase}): rgbMap falhou",
                    path.display(),
                    width,
                    height
                );
                assert_eq!(map.len(), height, "{}: altura do mapa", path.display());
                for row in &map {
                    assert_eq!(row.len(), width, "{}: largura da linha", path.display());
                    lit_any |= row.iter().any(|&pixel| pixel != 0);
                    assert!(
                        row.iter().all(|&pixel| pixel <= 0x00FF_FFFF),
                        "{}: pixel fora de 24 bits",
                        path.display()
                    );
                }
            }
            assert!(
                lit_any,
                "{} não acendeu nada em {}×{}",
                path.display(),
                width,
                height
            );
        }
    }

    names.sort();
    names.dedup();
    assert_eq!(names.len(), paths.len(), "nomes declarados repetidos");
}

#[test]
fn fill_effects_end_full_and_random_walks_visit_every_lane() {
    let dir = scripts_dir();
    let load = |name: &str| {
        LuaScript::load(&dir.join(format!("{name}.lua")))
            .unwrap_or_else(|| panic!("script {name}"))
    };
    let render = |script: &mut LuaScript, phase: f64, width: usize, height: usize| {
        script.set_step_float(phase);
        let mut map = Vec::new();
        assert!(script.rgb_map(width, height, WHITE, &mut map));
        map
    };

    // No fim do ciclo, tudo aceso.
    for name in ["fill", "randomfillrow", "randomfillcolumn"] {
        let mut script = load(name);
        let map = render(&mut script, 0.999, 8, 8);
        assert!(
            map.iter().all(|row| row.iter().all(|&pixel| pixel == WHITE as u32)),
            "{name} não preencheu a matriz no fim do ciclo"
        );
    }

    // Um ciclo de Random Row/Column acende cada linha/coluna exatamente uma vez.
    for (name, vertical) in [("randomrow", false), ("randomcolumn", true)] {
        let mut script = load(name);
        let mut seen = vec![0; 8];
        for frame in 0..8 {
            let phase = (frame as f64 + 0.5) / 8.0;
            let map = render(&mut script, phase, 8, 8);
            for index in 0..8 {
                let lit = if vertical {
                    map.iter().all(|row| row[index] == WHITE as u32)
                } else {
                    map[index].iter().all(|&pixel| pixel == WHITE as u32)
                };
                if lit {
                    seen[index] += 1;
                }
            }
        }
        assert!(seen.iter().all(|&count| count == 1), "{name}: {seen:?}");
    }
}

#[test]
fn script_cache_indexes_the_bundled_catalog_by_declared_name() {
    let cache = ScriptCache::load_dirs(&[scripts_dir()]);
    for name in [
        "Fill",
        "Stripes",
        "One By One",
        "Even/Odd",
        "Opposite",
        "Random Row",
        "Random Column",
        "Random Fill Row",
        "Random Fill Column",
        "Waves",
        "Gradient",
        "Fill From Center",
        "Squares From Center",
    ] {
        assert!(cache.get(name).is_some(), "script ausente no cache: {name}");
    }
}
