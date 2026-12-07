//! Runtime Lua dos scripts RGB (`rgblua.cpp`; spec `research/05-luajit.md` §1).
//!
//! Porte estrutural: mesma sequência (`load` → `evaluate` → propriedades como
//! globais → `setStepFloat` → `rgbMap` com leitura **crua** do mapa → erro
//! mantém o frame anterior). **Divergência deliberada** (decisão do ticket 05):
//! sandbox de bibliotecas — sem `io`/`os`/`package`/`debug`/`ffi` (o fork abre
//! tudo com `luaL_openlibs`). O watchdog de tempo é o hook de instruções do
//! mlua: carga e chamadas (`rgbMap`/`rgbMapStepCount`) têm um orçamento; um
//! script que estoure é abortado como erro (o chamador mantém o frame).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mlua::{Function, HookTriggers, Lua, LuaOptions, StdLib, Table, Value, VmState};

/// Orçamento de uma chamada Lua (carga, `rgbMap`, `rgbMapStepCount`). É uma
/// rede de segurança contra laços infinitos — não é o orçamento de frame.
const LUA_TIME_BUDGET: Duration = Duration::from_millis(50);

/// Prazo compartilhado com o hook; `None` = sem orçamento armado.
#[derive(Default)]
struct Watchdog {
    deadline: Mutex<Option<Instant>>,
}

impl Watchdog {
    fn arm(&self) {
        if let Ok(mut deadline) = self.deadline.lock() {
            *deadline = Some(Instant::now() + LUA_TIME_BUDGET);
        }
    }

    fn disarm(&self) {
        if let Ok(mut deadline) = self.deadline.lock() {
            *deadline = None;
        }
    }

    fn expired(&self) -> bool {
        self.deadline
            .lock()
            .map(|deadline| deadline.is_some_and(|deadline| Instant::now() > deadline))
            .unwrap_or(false)
    }
}

pub struct LuaScript {
    lua: Lua,
    name: String,
    author: String,
    api_version: i32,
    rgb_map: Option<Function>,
    step_count: Option<Function>,
    step_float: f64,
    watchdog: Arc<Watchdog>,
}

/// Descritor de uma propriedade declarada pelo script (`properties`).
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyDescriptor {
    pub name: String,
    /// `range`, `list`, `float` ou `string` (ausente → `string`).
    pub kind: String,
    /// Valores aceitos quando `kind == "list"`.
    pub values: Vec<String>,
    pub default: String,
}

impl LuaScript {
    /// Carrega de um `.lua` (bytes crus, como o `luaL_dofile` do fork).
    /// `None` = descartado (sem `rgbMap`, `apiVersion <= 0` ou erro de carga).
    pub fn load(path: &std::path::Path) -> Option<Self> {
        let source = std::fs::read(path).ok()?;
        Self::from_source(&source)
    }

    pub fn from_source(source: &[u8]) -> Option<Self> {
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH,
            LuaOptions::default(),
        )
        .ok()?;
        // Watchdog: a cada 10k instruções o hook checa o prazo armado.
        let watchdog = Arc::new(Watchdog::default());
        let hook_watchdog = Arc::clone(&watchdog);
        lua.set_hook(
            HookTriggers::new().every_nth_instruction(10_000),
            move |_, _| {
                if hook_watchdog.expired() {
                    Err(mlua::Error::runtime(
                        "watchdog: script Lua excedeu o orçamento de tempo",
                    ))
                } else {
                    Ok(VmState::Continue)
                }
            },
        )
        .ok()?;
        watchdog.arm();
        let loaded = lua.load(source).exec();
        watchdog.disarm();
        loaded.ok()?;

        let api_version = match lua.globals().get::<Value>("apiVersion") {
            Ok(Value::Integer(value)) => value as i32,
            Ok(Value::Number(value)) => value as i32,
            _ => 0,
        };
        if api_version <= 0 {
            return None; // o fork descarta o algoritmo (`rgbalgorithm.cpp:131-138`)
        }
        let rgb_map: Function = lua.globals().get("rgbMap").ok()?;
        let step_count: Option<Function> = lua.globals().get("rgbMapStepCount").ok();

        let name_value: Value = lua.globals().get("name").unwrap_or(Value::Nil);
        let author_value: Value = lua.globals().get("author").unwrap_or(Value::Nil);

        let mut script = Self {
            lua,
            name: value_to_string(&name_value).unwrap_or_else(|| "Unnamed Lua".into()),
            author: value_to_string(&author_value).unwrap_or_else(|| "Unknown".into()),
            api_version,
            rgb_map: Some(rgb_map),
            step_count,
            step_float: 0.0,
            watchdog,
        };
        script.load_properties();
        Some(script)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn api_version(&self) -> i32 {
        self.api_version
    }

    /// Injeta cada `default` da tabela `properties` como global (número quando
    /// converte por `QString::toDouble`; senão string — spec §1.3).
    fn load_properties(&mut self) {
        let Ok(props) = self.lua.globals().get::<Table>("properties") else {
            return;
        };
        let len = props.raw_len();
        for index in 1..=len {
            let Ok(entry) = props.raw_get::<Table>(index) else {
                continue;
            };
            let Ok(name) = entry.get::<String>("name") else {
                continue;
            };
            let default: Value = entry.get("default").unwrap_or(Value::Nil);
            self.set_global_property(&name, default);
        }
    }

    /// Propriedades declaradas (`name` + `default`) para o `.qxw` — a galeria e
    /// o editor só mostram os controles de um script se houver `<Property>`.
    pub fn declared_properties(&self) -> Vec<(String, String)> {
        self.property_descriptors()
            .into_iter()
            .map(|descriptor| (descriptor.name, descriptor.default))
            .collect()
    }

    /// Descritores completos (tipo e valores) para a UI escolher dropdown/número.
    pub fn property_descriptors(&self) -> Vec<PropertyDescriptor> {
        let Ok(props) = self.lua.globals().get::<Table>("properties") else {
            return Vec::new();
        };
        let mut declared = Vec::new();
        for index in 1..=props.raw_len() {
            let Ok(entry) = props.raw_get::<Table>(index) else {
                continue;
            };
            let Ok(name) = entry.get::<String>("name") else {
                continue;
            };
            let kind = entry
                .get::<String>("type")
                .unwrap_or_else(|_| "string".into());
            let values = entry
                .get::<String>("values")
                .map(|raw| {
                    raw.split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let default: Value = entry.get("default").unwrap_or(Value::Nil);
            let default = value_to_string(&default).unwrap_or_default();
            declared.push(PropertyDescriptor {
                name,
                kind,
                values,
                default,
            });
        }
        declared
    }

    fn set_global_property(&self, name: &str, value: Value) {
        let to_set = match &value {
            Value::String(string) => match parse_qt_double(&string.to_string_lossy()) {
                Some(number) => Value::Number(number),
                None => value.clone(),
            },
            Value::Nil => return,
            _ => value.clone(),
        };
        let _ = self.lua.globals().set(name, to_set);
    }

    /// `setProperty` do `.qxw`/tempo real: tenta número, senão string (§1.3).
    pub fn set_property(&self, name: &str, value: &str) {
        match parse_qt_double(value) {
            Some(number) => {
                let _ = self.lua.globals().set(name, number);
            }
            None => {
                let _ = self.lua.globals().set(name, value);
            }
        }
    }

    pub fn set_step_float(&mut self, phase: f64) {
        self.step_float = phase;
    }

    pub fn step_float(&self) -> f64 {
        self.step_float
    }

    /// `rgbMapStepCount` — erro ou ausência devolve `-1` (§1.5).
    pub fn rgb_map_step_count(&self, width: i64, height: i64) -> i32 {
        let Some(function) = &self.step_count else {
            return -1;
        };
        self.watchdog.arm();
        let result = function.call::<i64>((width, height));
        self.watchdog.disarm();
        match result {
            Ok(value) => value as i32,
            Err(_) => -1,
        }
    }

    /// Chama `rgbMap(w, h, rgb, step)` e escreve em `map` **reutilizando o
    /// buffer**: linha que não é tabela mantém o frame anterior (quirk do fork,
    /// `rgblua.cpp:228-275`). Erro do script → `false` (o chamador mantém tudo).
    pub fn rgb_map(&self, width: usize, height: usize, rgb: i64, map: &mut Vec<Vec<u32>>) -> bool {
        let Some(function) = &self.rgb_map else {
            return false;
        };
        self.watchdog.arm();
        let result =
            match function.call::<Table>((width as i64, height as i64, rgb, self.step_float)) {
                Ok(table) => table,
                Err(_) => {
                    self.watchdog.disarm();
                    return false;
                }
            };
        self.watchdog.disarm();
        let y_len = result.raw_len();
        map.resize(y_len, Vec::new());
        for y in 0..y_len.min(height) {
            let Ok(row) = result.raw_get::<Table>(y + 1) else {
                continue; // não-tabela: mantém a linha anterior
            };
            let x_len = row.raw_len();
            map[y].resize(x_len, 0);
            for x in 0..x_len.min(width) {
                let value: Value = row.raw_get(x + 1).unwrap_or(Value::Nil);
                map[y][x] = lua_to_integer(&value).unwrap_or(0) as u32;
            }
        }
        true
    }
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(string) => Some(string.to_string_lossy().to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Integer(integer) => Some(integer.to_string()),
        _ => None,
    }
}

/// `lua_tointeger` (5.1): inteiro; float truncado; string convertível vale o
/// número; o resto → `None` (que o chamador trata como 0).
fn lua_to_integer(value: &Value) -> Option<i64> {
    match value {
        Value::Integer(integer) => Some(*integer),
        Value::Number(number) => Some(*number as i64),
        Value::String(string) => parse_qt_double(&string.to_string_lossy()).map(|n| n as i64),
        _ => None,
    }
}

/// `QString::toDouble` (spec §1.3): decimal, hexadecimal `0x…`, `inf`/`nan`.
fn parse_qt_double(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if let Ok(value) = trimmed.parse::<f64>() {
        return Some(value);
    }
    let (negative, rest) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let hex = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))?;
    let value = i64::from_str_radix(hex, 16).ok()? as f64;
    Some(if negative { -value } else { value })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SINE: &[u8] = include_bytes!("../testdata/sine.lua");
    const TEST_SCRIPT: &[u8] = include_bytes!("../testdata/test_script.lua");

    #[test]
    fn loads_real_scripts_with_metadata_and_steps() {
        let sine = LuaScript::from_source(SINE).unwrap();
        assert_eq!(sine.name(), "Onda Sine Continua");
        assert_eq!(sine.api_version(), 2);
        assert_eq!(sine.rgb_map_step_count(5, 5), 16); // resolution default

        let sweep = LuaScript::from_source(TEST_SCRIPT).unwrap();
        assert_eq!(sweep.name(), "Varredura Lua");
        assert_eq!(sweep.api_version(), 2);
    }

    #[test]
    fn sine_map_shape_determinism_and_movement() {
        let mut script = LuaScript::from_source(SINE).unwrap();
        let mut first = Vec::new();
        assert!(script.rgb_map(4, 4, 0xff0000, &mut first));
        assert_eq!(first.len(), 4);
        assert!(first.iter().all(|row| row.len() == 4));
        assert!(first.iter().flatten().all(|&value| value <= 0xFF_FFFF));

        // mesma fase ⇒ mesmo mapa
        let mut second = Vec::new();
        script.rgb_map(4, 4, 0xff0000, &mut second);
        assert_eq!(first, second);

        // fase nova ⇒ mapa diferente (a onda anda)
        script.set_step_float(0.25);
        let mut third = Vec::new();
        script.rgb_map(4, 4, 0xff0000, &mut third);
        assert_ne!(first, third);
    }

    #[test]
    fn discarded_scripts_and_error_paths() {
        // sem rgbMap → descartado
        assert!(LuaScript::from_source(b"apiVersion = 2\n").is_none());
        // apiVersion ausente/zero → descartado
        assert!(LuaScript::from_source(b"function rgbMap() return {} end\n").is_none());
        // sintaxe inválida → descartado
        assert!(LuaScript::from_source(b"apiVersion = 2\nfunction rgbMap( end\n").is_none());

        // erro dentro do rgbMap → false e o mapa fica intacto (frame anterior)
        let boom = b"apiVersion = 2\nfunction rgbMap() error('boom') end\n";
        let script = LuaScript::from_source(boom).unwrap();
        let mut map = vec![vec![7u32]];
        assert!(!script.rgb_map(1, 1, 0, &mut map));
        assert_eq!(map, vec![vec![7u32]]);
        // sem rgbMapStepCount → -1
        assert_eq!(script.rgb_map_step_count(1, 1), -1);
    }

    #[test]
    fn non_table_rows_keep_previous_frame_and_shrink_truncates() {
        let source = b"apiVersion = 2\nframe = 0\nfunction rgbMap()\n frame = frame + 1\n if frame == 1 then return {{1, 2}, {3, 4}} else return {false} end\nend\n";
        let script = LuaScript::from_source(source).unwrap();
        let mut map = Vec::new();
        assert!(script.rgb_map(2, 2, 0, &mut map));
        assert_eq!(map, vec![vec![1, 2], vec![3, 4]]);

        // segunda chamada: 1 linha não-tabela ⇒ a linha 0 fica; a linha 1 é cortada
        assert!(script.rgb_map(2, 2, 0, &mut map));
        assert_eq!(map, vec![vec![1, 2]]);
    }

    #[test]
    fn cells_follow_lua_tointeger_coercion() {
        let source = b"apiVersion = 2\nfunction rgbMap() return {{\"10\", \"x\", 7, -1}} end\n";
        let script = LuaScript::from_source(source).unwrap();
        let mut map = Vec::new();
        assert!(script.rgb_map(4, 1, 0, &mut map));
        assert_eq!(map[0][0], 10); // string numérica vale
        assert_eq!(map[0][1], 0); // não-numérico vira 0
        assert_eq!(map[0][2], 7);
        assert_eq!(map[0][3], u32::MAX); // -1 como uint (wrap do C++)
    }

    #[test]
    fn sandbox_blocks_io_os_package_debug() {
        let source = b"apiVersion = 2\nok = (io == nil and os == nil and package == nil and debug == nil)\nfunction rgbMap() return {} end\n";
        let script = LuaScript::from_source(source).unwrap();
        let ok: bool = script.lua.globals().get("ok").unwrap();
        assert!(ok, "sandbox deixou bibliotecas perigosas abertas");
    }

    #[test]
    fn watchdog_aborts_infinite_loops() {
        // Laço infinito na carga: o script é descartado, sem travar o processo.
        let loading = b"apiVersion = 2\nwhile true do end\nfunction rgbMap() return {} end\n";
        assert!(LuaScript::from_source(loading).is_none());

        // Laço infinito dentro do rgbMap: erro → false (frame anterior).
        let running =
            b"apiVersion = 2\nfunction rgbMap() while true do end end\n";
        let script = LuaScript::from_source(running).unwrap();
        let mut map = vec![vec![7u32]];
        assert!(!script.rgb_map(1, 1, 0, &mut map));
        assert_eq!(map, vec![vec![7u32]]);
    }

    #[test]
    fn declared_properties_expose_name_and_default() {
        let sine = LuaScript::from_source(SINE).unwrap();
        assert_eq!(
            sine.declared_properties(),
            vec![
                ("orientation".into(), "Horizontal".into()),
                ("resolution".into(), "16".into()),
            ]
        );
        let descriptors = sine.property_descriptors();
        assert_eq!(descriptors.len(), 2);
        assert_eq!(descriptors[0].kind, "list");
        assert_eq!(descriptors[0].values, vec!["Horizontal", "Vertical"]);
        assert_eq!(descriptors[1].kind, "range");
        assert!(descriptors[1].values.is_empty());

        let sweep = LuaScript::from_source(TEST_SCRIPT).unwrap();
        assert_eq!(
            sweep.declared_properties(),
            vec![
                ("orientation".into(), "Horizontal".into()),
                ("tail".into(), "4".into()),
            ]
        );
    }

    #[test]
    fn property_override_with_hex_and_number() {
        let script = LuaScript::from_source(SINE).unwrap();
        script.set_property("resolution", "0x20");
        assert_eq!(script.rgb_map_step_count(5, 5), 32);
        script.set_property("resolution", "8");
        assert_eq!(script.rgb_map_step_count(5, 5), 8);
    }
}
