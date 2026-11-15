# Runtime Lua do engine Rust — API dos scripts, binding e fidelidade

Ticket: `.scratch/web-version/issues/05-arquitetura-engine-rust.md` (insumo)
Fonte de verdade: fork `/Users/ericbafa/www/qlcplus-LEGACY` rev `93dbe6f7c` (28 commits sobre o upstream `f442b9882`), lido em modo somente-leitura, + spike compilado fora dos dois repositórios.
Escopo: **runtime Lua dos scripts RGB** (`engine/src/rgblua.*`, `rgbalgorithm.*`, `rgbscriptscache.cpp`, a fase contínua de `rgbmatrix.cpp`, `resources/rgbscripts/*.lua`, `docs/RGB-SCRIPTS-LUA.md`) — não é a spec do RGBMatrix inteiro.

---

## Gist

1. **O contrato do script é pequeno e cabe numa tabela** (§1): globais `apiVersion > 0` e `name`, funções `rgbMapStepCount(w,h)` e `rgbMap(w,h,rgb,step)`, propriedades injetadas como globais, opcionalmente `rgbMapSetColors`/`rgbMapGetColors` (apiVersion ≥ 3). **`step` é um `double` em `[0,1)`** — o índice inteiro que o `RGBMatrix` passa é **descartado** por `RGBLua`.
2. **A fase é a especificação inteira do movimento**: `phase += (20.0 / duration_ms) * speedMultiplier` a cada tick, reciclada em `[0,1)` com `while` (não com `fmod`); `preRun` (start/flash) reinicia a fase em `0` (ou `(steps-1)/steps` se `Backward`); nada mais a ressincroniza (§2).
3. **VM = LuaJIT sem sandbox**: `luaL_newstate()` + `luaL_openlibs()` → `io`, `os`, `debug`, `package`, `ffi`, `bit`, `jit` todos alcançáveis; sem limite de instruções, sem hook, sem `postRun`. Um script pode travar o tick ou `os.exit()` do app (§1.5).
4. **Binding recomendado: `mlua` 0.12 + features `luajit` + `vendored`** (LuaJIT 2.1 compilado no build, MIT, estático — sem instalação para o usuário). Spike compilado e validado: **200 frames idênticos** ao LuaJIT do sistema em `sine.lua` e `test_script.lua`, com multiplicadores `1.0`, `0.37` e `2.5` (§5).
5. **Achado que muda o empacotamento macOS**: app assinado com *hardened runtime* + `com.apple.security.cs.allow-jit` e LuaJIT padrão = **SIGKILL** no primeiro trace JIT. Só funciona compilando LuaJIT com `-DLUAJIT_ENABLE_OSX_HRT` (build custom via `LUA_LIB`/`LUA_LINK=static`, provado) **ou** rodando com `jit.off()` — que dá exatamente os mesmos números (§5.3).
6. **O harness não pega tudo**: uma divergência de 1 ULP na fase **não muda nenhum frame** do `sine.lua` (0/200) mas muda 43/200 frames do `test_script.lua`. Os 3 RGBMatrix do `Legacy.qxw` usam `Onda Sine Continua` → é preciso incluir um script sensível a limites no corpus do harness (§3, §6).

---

## 1. O contrato exato dos scripts

### 1.1 Ciclo de vida (do `.qxw` ao tick)

| Passo | Onde | O que acontece |
|---|---|---|
| 1. Índice do cache | `rgbscriptscache.cpp:49-88` | Varre `QLC+.app/Contents/Resources/RGBScripts` e depois `~/Library/Application Support/QLC+/RGBScripts` (usuário ganha). Só `.lua`. A **chave é o `name` declarado**, extraído por leitura de linha de texto: `line.split("=")`, `tokens[0].simplified() == "name"`, remove `"` e `;` (`:72-78`). Precisa estar em uma linha própria. |
| 2. Lookup | `rgbscriptscache.cpp:38-47` | `<Algorithm Type="RGBLua">NOME</Algorithm>` → `script(NOME)` → **uma instância nova por chamada** (uma VM por RGBMatrix). Nome ausente → `RGBLua` vazio (`apiVersion()==0`) → o algoritmo é descartado em `rgbalgorithm.cpp:131-138` e a tag some no próximo save. |
| 3. Leitura do arquivo | `rgblua.cpp:81-97` (`load`) | `QTextStream::readAll()` guarda o texto na RAM (só para `clone()`); a execução é **`luaL_dofile(caminho)`** (`:128`) → o LuaJIT lê os **bytes crus** do arquivo, não a string do Qt. |
| 4. Validação | `rgblua.cpp:135-152` | Exige a global `rgbMap` como função; se faltar → `qWarning` + `evaluate()` retorna `false`. `name` → `"Unnamed Lua"` se ausente, `author` → `"Unknown"`, `apiVersion` → `0` se não numérico. Retorno é `m_apiVersion > 0`. |
| 5. Referências | `rgblua.cpp:154-187` | `rgbMap`, `rgbMapStepCount` (exigida na prática pelo resto do motor) e, opcionais, `rgbMapSetColors`/`rgbMapGetColors` guardadas em `luaL_ref(LUA_REGISTRYINDEX)`. |
| 6. Propriedades | `rgblua.cpp:420-519` (`loadProperties`) | Lê a tabela `properties` e injeta cada `default` como **global** via `setProperty`. |
| 7. Load/save XML | `rgbmatrix.cpp:571-577` / `:648-657` | `<Property Name Value/>` chama `setProperty(name, value)`; ordem no arquivo: `Algorithm` → … → `Property`. `RGBLua::loadXML` sempre devolve `false` (nada é lido da tag). |
| 8. Início | `rgbmatrix.cpp:689-736` (`preRun`) | Reaplica **todos** os `m_properties` na VM, reinicia a fase, `m_timeTotal = 0`. |
| 9. Tick | `rgbmatrix.cpp:738-802` (`write`) | Calcula a fase, `setStepFloat`, chama `rgbMap`, publica no DMX. |

Estado da VM **persiste** entre ticks e entre mudanças de propriedade (é o que permite `rgbMapSetColors` guardar cores numa global e `rgbMap` usá-las depois). Recriar a VM é evento raro: nova instância pelo cache (`setAlgorithm`) ou `clone()`.

### 1.2 A chamada por tick

Ordem exata dentro de `RGBMatrix::write()` (`rgbmatrix.cpp:762-801`), tudo sob `m_algorithmMutex`:

```
1. phase += (20.0 / duration()) * speedMultiplier      // MasterTimer::tick() == 20 (mastertimer.cpp:45)
   while (phase >= 1.0) phase -= 1.0
   while (phase < 0.0)  phase += 1.0
2. m_runAlgorithm->setStepFloat(phase)                  // RGBLua só guarda em m_stepFloat (rgblua.cpp:223-226)
3. m_runAlgorithm->rgbMap(group->size(), stepColor().rgb(), stepIndex, map)   // stepIndex NÃO vai para o Lua
4. updateMapChannels(map, group, universes)             // só depois da chamada Lua
```

`RGBLua::rgbMap` (`rgblua.cpp:228-275`) empilha **4 argumentos**: `width` (int), `height` (int), `rgb` (int, `QColor::rgb()` do passo — 24 bits úteis), `step` (number = `m_stepFloat`). Chama com `lua_pcall(L, 4, 1, 0)` — **sem message handler, sem traceback**.

Leitura do retorno (mesmo trecho):

- `ylen = lua_objlen(retorno)`; `map.resize(ylen)`.
- Para `y` de 0 a `min(ylen, height)-1`: `lua_rawgeti(y+1)`; se for tabela → `xlen = lua_objlen(linha)`, `map[y].resize(xlen)`, e para `x` de 0 a `min(xlen, width)-1`: `map[y][x] = uint(lua_tointeger(célula))`.
- **`lua_rawgeti`/`lua_objlen` são acessos crus**: metamethods (`__index`, `__len`, `__call`) **não** são honrados. `lua_tointeger` em valor não numérico devolve `0` (strings conversíveis valem o número; `""` → 0) — ou seja, `map[y][x] = "x"` pinta **preto**, não é ignorado.
- A `RGBMap` recebida é o `m_stepHandler->m_map` **reutilizado**: `resize` trunca o que sobra, mas uma linha que não é tabela (buraco/nil) **mantém o conteúdo do frame anterior**, e `updateMapChannels` pula heads fora do `count()` (`rgbmatrix.cpp:1020-1021`) → o valor DMX antigo permanece. Nada disso é contrato intencional; é comportamento a replicar.
- `postRun` do algoritmo é no-op no fork (`RGBAlgorithm::postRun` vazio; `RGBLua` não sobrescreve).

### 1.3 Propriedades

Descritor (`rgblua.cpp:443-513`) — campos lidos: `name` (obrigatório para a entrada valer), `display`, `type`, e conforme o tipo `min`/`max` (range) ou `values` (lista separada por vírgula), `default`. Mapeamento de tipo: `"range"`/`"list"`/`"float"` e **qualquer outra coisa → `String`** (`:464-467`). `m_readMethod`/`m_writeMethod` existem no struct mas o motor Lua não usa.

Injeção (`RGBLua::setProperty`, `:394-418`): o valor é tentado como `QString::toDouble(&ok)`; se converte, vai como **number**; senão como **string** (`lua_pushstring`, bytes UTF-8). Sempre `lua_setglobal(propName)`. O nome é usado **verbatim** como chave global (um `name = "a.b"` não é acessível por identificador). `setProperty` **sempre retorna true** no fork — a limpeza de propriedades órfãs em `RGBMatrix::setAlgorithm`/`setProperty` é código morto.

Momentos de injeção: (a) `loadProperties` ao carregar (defaults); (b) cada `<Property>` do `.qxw` no load; (c) `setAlgorithm` reaplica `m_properties`; (d) `preRun` reaplica `m_properties`; (e) `setProperty` a qualquer momento, e depois disso o fork chama `rgbMapGetColors()` e copia as cores para `m_rgbColors` (`rgbmatrix.cpp:452-461`). Consequência: **`rgbMapStepCount` é chamada em tempo de load** (via `m_stepsCount = algorithmStepsCount()`, que usa o tamanho do FixtureGroup) — script com efeito colateral no load tem esse efeito.

Detalhe de fidelidade: `QString::toDouble` aceita `"0x10"` (hexa), `inf`/`nan`, espaços; `f64::from_str` do Rust **não** aceita `0x`. A conversão tem de ser replicada (e é o tipo de coisa que só aparece com uma propriedade `"0x..."`).

### 1.4 apiVersion, funções opcionais e cores

- `apiVersion > 0` é obrigatório (`rgblua.cpp:191`); os scripts de referência usam `2`.
- `rgbMapSetColors(colors)`: só é chamada se `apiVersion >= 3` (`:277-310`); recebe uma tabela com `acceptColors()` (= **2** para scripts, `:199`) inteiros.
- `rgbMapGetColors()`: chamada sem checagem de versão se existir (`:312-354`); devolve tabela, itens não numéricos são **ignorados** (diferente da leitura do mapa, que vira 0).
- `RGBMatrix::setMapColors` só chama `rgbMapSetColors` se `apiVersion >= 3` (`rgbmatrix.cpp:409-438`).
- Os scripts do corpus (`sine.lua`, `test_script.lua`) são `apiVersion = 2`: nunca usam as funções de cor.

### 1.5 Erros e o que **não** é protegido

| Situação | Comportamento do fork |
|---|---|
| Erro de sintaxe / exceção no load | `luaL_dofile` ≠ `LUA_OK` → `qWarning "Erro ao compilar Lua:"` + `pop`, `evaluate()` → `false`, `apiVersion` fica 0 → matriz sem algoritmo (tag desaparece ao salvar). |
| `rgbMap` ausente | `qWarning "<arquivo> não possui a função global rgbMap()"` → idem acima. |
| Erro dentro de `rgbMap` | `lua_pcall` ≠ OK → `qWarning "Lua rgbMap Error:"` + `return` → o mapa **fica com o frame anterior** (LEDs congelam) e o tick continua. |
| Erro dentro de `rgbMapStepCount` | `qWarning` + retorna `-1` → `m_stepsCount = -1` (o editor e a interpolação de cor se defendem com `stepsCount <= 0`). |
| Script sem `rgbMapStepCount` | `evaluate()` aceita (só exige `rgbMap`); `rgbMapStepCount()` devolve `-1` porque a ref é `LUA_NOREF` (`:205`). |
| Loop infinito no script | **Trava o `MasterTimer` (50 Hz) e a UI**: não há limite de instruções, `debug.sethook` nem watchdog. O harness precisa de timeout e o app precisaria de watchdogs por fora. |
| `os.exit()`, `io.open`, `os.execute`, `ffi` | Permitidos: `luaL_openlibs` abre tudo (`rgblua.cpp:110`). Verificado no VM do LuaJIT 2.1: `io/os/debug/package/string/math/table` presentes, `jit` e `bit` globais, `ffi` via `require("ffi")`. **Não há sandbox.** |
| `math.random` sem seed | Sequência **determinística e igual em processos diferentes** (LuaJIT usa PRNG próprio, não `srand`), validado: primeiro valor `0.79420629243124` em dois builds distintos. Scripts com `math.randomseed(os.time())` ficam não determinísticos por escolha do script. |
| `math.*` | Completo (`floor`, `sin`, `pi`, `fmod`, …). Sem `math.type` (isso é 5.3+); `_VERSION == "Lua 5.1"`. |

### 1.6 O que NÃO faz parte do contrato

Scripts `.js` (motor `QScriptEngine`, type `Script`) **não carregam mais** (`rgbalgorithm.cpp:131-135` aceita só `RGBLua`, `Image`, `Text`, `Audio`, `Plain`); acessores `algo.setX()/getX()` não existem; `step` como índice inteiro não existe; o `stepIndex` inteiro passado pelo C++ é descartado; `m_readMethod`/`m_writeMethod` não são usados. O preview do editor (`previewMap`/`currentMap`, `rgbmatrix.cpp:331-359`) é contrato da UI, não do engine (v1 roda, editor só na v1.1).

---

## 2. A fase contínua — especificação numérica

```cpp
// rgbmatrix.cpp:762-801 (write()), por tick, apenas se !isPaused()
double tickMs = double(MasterTimer::tick());            // 20
uint curDuration = (tempoType() == Beats) ? beatsToTime(duration(), timer->beatTimeDuration())
                                          : duration();
double deltaPhase = (curDuration > 0) ? (tickMs / double(curDuration)) * m_speedMultiplier : 0.0;
m_continuousPhase += deltaPhase;
while (m_continuousPhase >= 1.0) m_continuousPhase -= 1.0;
while (m_continuousPhase < 0.0)  m_continuousPhase += 1.0;
m_runAlgorithm->setStepFloat(m_continuousPhase);
```

- `duration()` é a duração **de um passo** (atributo `Speed` da função, ajustado por SpeedDial/atributos); logo `deltaPhase` faz a fase completar 1 volta a cada `duration` ms. `SpeedMultiplier` (fork, `<SpeedMultiplier>` no XML) multiplica o avanço — `2.0` = o dobro da velocidade.
- **O reset de fase em `roundCheck` está comentado** (`rgbmatrix.cpp:913-917`): a fase **não** ressincroniza com os passos. O comentário no código diz que isso evita erro acumulado — na prática é a razão do efeito ser contínuo em vez de "pular" a cada passo.
- O que **reinicia** a fase: `preRun` (`:709-711`) — `phase = stepIndex/stepsCount` = `0` (Forward) ou `(steps-1)/steps` (Backward). `preRun` roda no primeiro tick depois de `start()`/`flash()` (`mastertimer.cpp:294-308`), então **flash reinicia a fase em 0**.
- O que **não** mexe na fase: `roundCheck` (só avança o `stepIndex` e reinicia `m_roundTime`), `tap()` (só chama `roundCheck`), pausa (`isPaused()` congela o bloco inteiro).
- `setProperty` com número de passos diferente **reescala o índice de passo**, não a fase: `newStepIndex = round(phase * stepsCount)` com clamp (`:463-486`).
- `rgb` entregue ao script vem do `RGBMatrixStep` (upstream): interpolação inteira entre cor inicial e final conforme o `stepIndex` — `startColor + (delta * stepIndex / (stepsCount - 1))`, com divisão **inteira** e truncamento para baixo (`:1384-1386`; `QColor::setRed` ainda faz clamp 0-255). Ou seja: mesmo com a fase contínua, a **cor** só muda em fronteiras de passo (`roundCheck`) e é quantizada.
- A fase é aritmética de `double` pura: nenhuma dependência do relógio de parede, só da contagem de ticks — o que torna o harness tick-a-tick viável. Exceção: `tap()` usa `m_roundTime.elapsed()` (relógio de parede) para filtrar taps.

---

## 3. Riscos de fidelidade

| # | Risco | Por quê | O harness pega? |
|---|---|---|---|
| 1 | **Aritmética da fase** (ordem, precisão, `while` vs `%`) | `f64` IEEE-754 em Rust e C++ costuma dar bit-a-bit igual; `fmod` de negativo **não** é equivalente ao `while`; `mul_add`/reassociação/`-ffast-math` quebram a paridade. | Só se o script for sensível a limites: medido — 1 ULP de diferença na fase → **0/200 frames** em `sine.lua`, **43/200** em `test_script.lua` (mult 2.5). Os 3 RGBMatrix do corpus usam `sine.lua` ⇒ **não** pega. Incluir script sensível (ou comparar a fase) no corpus. |
| 2 | **VM diferente** (PUC Lua 5.1 em vez de LuaJIT) | `math.random` (PRNG próprio do LuaJIT × `rand()` do C), aritmética de `%`/`math.floor` em casos de borda, `string.format`, `#`, `table.sort` estável. | Parcialmente — só scripts que usam essas funções. Scripts do corpus usam `math.floor`, `math.sin`, `math.pi` (iguais). |
| 3 | **Versão do LuaJIT** (oráculo = LuaJIT do sistema, Rust = LuaJIT vendored) | Medido: homebrew `2.1.1794214635` e `luajit-src 210.7.5+63c8f1a` (`2.1.ROLLING`) deram os **mesmos** 200 frames e o mesmo `math.random`. Ainda assim, um bump do homebrew pode mudar o PRNG ou semânticas. | Sim, se o corpus tiver script com `math.random`/bordas. Registrar `jit.version` da VM nos logs do harness. |
| 4 | **Leitura crua do mapa** (`lua_objlen`/`lua_rawgeti`, sem metamethods; `lua_tointeger` com coerção de string, 0 no resto) | Um port "natural" (iterar com `pairs`, honrar metamethods, tratar não-número como "pular") diverge em scripts mal-comportados. | Só com script mal-comportado: adicionar casos de teste (retornar string, buraco no mapa, linha nil). |
| 5 | **Lua 5.2-compat** ligada no build do LuaJIT | Muda `__len` em tabelas, `math.log(x,b)`, `goto` etc. Verificado: os dois builds usados (homebrew e vendored padrão) têm 52compat **desligada** (`#t` com `__len` = 0, sem `table.pack`). | Sim, se o oráculo for compilado com `-DLUAJIT_ENABLE_LUA52COMPAT`. Documentar como pré-requisito do oráculo. |
| 6 | **Erros**: o fork loga e **mantém o frame anterior**; o Rust precisa fazer o mesmo (não zerar, não pular o tick) | `rgblua.cpp:242-246` vs. um `?` que propague o erro para fora do tick | Só com script que erra: caso de teste explícito. |
| 7 | **Tempo dentro do script** (relógio, `os.time`, I/O) | Scripts que leem o relógio nunca batem tick a tick | Não pega; excluir do corpus de diff. |
| 8 | **Ordem de chamadas**: `setMapColors` (v3) só antes de `rgbMap`; `rgbMapStepCount` chamada em load e em cada `setProperty` | Ordem diferente muda estados internos do script | Sim, se o script guardar estado entre chamadas. |
| 9 | **Cores / `rgb`**: divisão inteira com truncamento + clamp do `QColor`, cor só muda por passo | Portar com float arredondando "certo" diverge em 1 unidade de DMX | Sim (o harness compara valores exatos). |
| 10 | **Scripts patológicos** (loop infinito, `os.exit`, `ffi`) | Trava/encerra o app. Decisão de desenho do engine Rust: sandbox quebra paridade | Não pega; decisão explícita + watchdog fora da VM. |
| 11 | **Decodificação do `name` no cache** | O índice lê a linha `name` com `QTextStream` (no Qt 6 é sempre UTF-8; em build Qt 5 o codec é o do locale) enquanto a VM lê bytes crus com `luaL_dofile`. Nome com acento pode não casar com a chave do `.qxw` em build Qt 5/Windows. Corpus atual tem nomes ASCII ⇒ sem impacto hoje. | Não (o harness compara DMX, o sintoma é "matriz sem algoritmo"). |

---

## 4. Opções de binding em Rust

### 4.1 `mlua` (recomendado)

`mlua` 0.12.2 (MIT, MSRV 1.88) é hoje o único binding Lua maduro: nasceu do `rlua`, que está **arquivado desde 12/set/2025** e é um wrapper fino do `mlua`. Features relevantes: `luajit`, `luajit52` (compat 5.2 — **não** usar), `lua51`, `lua54`…, `vendored` (compila Lua/LuaJIT do fonte), `send` (`mlua::Lua: Send + Sync`), `async`, `serde`, `module`.

- **`vendored`** = `luajit-src` (crate do mesmo time) compila o LuaJIT 2.1 `210.7.5+63c8f1a` com a Makefile oficial e o linka **estaticamente** (`libluajit.a`; no MSVC, `lua51.lib`). Nada de LuaJIT instalado na máquina do usuário.
- **Sem `vendored`** = `pkg-config luajit` (ou `LUA_LIB`/`LUA_LIB_NAME`/`LUA_LINK` para apontar uma biblioteca própria).
- **Armadilha de paridade**: `Lua::new()` abre `StdLib::ALL_SAFE`, que **não** inclui `debug` nem `ffi` (`mlua-0.12.2/src/stdlib.rs:100`); o fork abre tudo com `luaL_openlibs`. Portanto o engine deve usar **`Lua::unsafe_new()`** (`StdLib::ALL`) — ou `unsafe_new_with(StdLib::ALL, …)`. O spike usou `Lua::new()`; irrelevante para os scripts do corpus (não usam `debug`/`ffi`), mas é o tipo de divergência silenciosa a evitar desde o começo.
- API: `Lua::new()`/`unsafe_new()` (≈ `luaL_newstate` + `luaL_openlibs`), `Table::raw_get`/`raw_len`, `Function::call` (usa `lua_pcall` internamente), `Lua::create_registry_value` para as refs, `lua.globals().set(name, value)` para as propriedades. `call`/métodos de objeto vêm do trait `ObjectLike` (precisa estar em `use`). O que não existir na API de alto nível cabe em `unsafe { mlua::ffi::... }` (o `ffi` do LuaJIT é reexportado), então **dá para portar `rgblua.cpp` linha a linha**.
- Thread-safety: `Lua` é `!Sync` por padrão; o fork roda a VM sob `m_algorithmMutex` (engine thread + UI thread do editor). No Rust: uma VM por instância de RGBMatrix, usada só na thread do engine (ou feature `send` + mutex).

### 4.2 `mlua` com LuaJIT compilado à parte (necessário no macOS assinado)

`luajit-src` **não aceita flags extras** (`src/lib.rs:230-243` monta `XCFLAGS` sozinho: só `-fPIC` e, opcionalmente, `-DLUAJIT_ENABLE_LUA52COMPAT`). Para o build com suporte a hardened runtime (§5.3) é preciso compilar o LuaJIT fora do cargo e apontar o mlua para ele:

```sh
make -C luajit2 -j4 XCFLAGS="-fPIC -DLUAJIT_ENABLE_OSX_HRT -Wno-return-mismatch" MACOSX_DEPLOYMENT_TARGET=11.0
LUA_LIB=<...>/luajit2/src LUA_LIB_NAME=luajit LUA_LINK=static cargo build --release   # feature "luajit", sem "vendored"
```

(Receita exata usada no spike e validada; alternativa: `[patch.crates-io]` num fork do `luajit-src`.)

### 4.3 Alternativas avaliadas

| Opção | Veredito |
|---|---|
| `mlua` + LuaJIT **do sistema** | Paridade perfeita com o oráculo, mas exige LuaJIT instalado ⇒ contraria "sem complicação de instalação". |
| `mlua` + `luajit` + `lua51`/`lua54` | Mesma linguagem em teoria, semânticas diferentes (PRNG, `%`, `tostring`) ⇒ rejeitado. |
| `mlua` + Luau | Outro dialeto: biblioteca padrão própria (sem `io`/`os` de verdade, sem `bit`, sem `ffi`) e semântica diferente ⇒ rejeitado. |
| VM em Rust puro (`piccolo`, similares) | Os próprios objetivos do `piccolo` **excluem** compatibilidade fiel (API C incompatível, `io/os/package/string/table` "missing or very sparsely implemented", ordem de iteração e operador `#` explicitamente diferentes, sem `debug`) ⇒ incompatível com paridade tick a tick. |
| FFI cru (`bindgen` + compilar LuaJIT) | Dá controle total (inclusive do `XCFLAGS`) mas reimplementa o que o `mlua` já faz, sem ganho de fidelidade (o VM é o mesmo). Guardar como plano B. |

Custos medidos do caminho recomendado (M-series, macOS): build limpo `12,3 s` (LuaJIT + mlua + `luajit-src` compilando ~40 arquivos C), `libluajit.a` = `872 KB`, binário release de exemplo = `1,35 MB`. Sem dependência dinâmica de LuaJIT (`otool -L` mostra só `libSystem`/`libiconv`).

### 4.4 Windows / MSVC

- `luajit-src` tem caminho dedicado: `target.contains("msvc") → build_msvc()`, que roda `src/msvcbuild.bat static` e acha o `cl.exe` via `cc::windows_registry::find_tool` (`luajit-src/src/lib.rs:102-104,250-290`). Requer VS Build Tools com Windows SDK — **o mesmo requisito para linkar qualquer binário Rust com `-msvc`**, ou seja, nenhuma instalação extra para o usuário final; o build produz biblioteca estática (nada de `lua51.dll` no instalador).
- A documentação do LuaJIT confirma MSVC x86/x64/**ARM64** (`luajit.org/install.html`, "Building with MSVC"); para x64→ARM64, `vcvarsall.bat x64_arm64`. Aviso oficial: "You may link LuaJIT statically on Windows only if you don't intend to load Lua/C modules at runtime" — é o nosso caso (scripts não fazem `require` de módulos C; `package.loadlib` fica inútil mas existir não custa).
- Não testei build Windows nesta máquina (só inspeção do código dos crates). É o item a validar no CI do ticket de build.

---

## 5. Spike executado (fora dos dois repositórios)

Diretório: `/private/var/folders/fk/ny64q2693vj3lm4ptd1lpjgc0000gn/T/opencode/lua-spike` (temporário; receita reproduzível abaixo). Nada foi escrito nos repositórios.

### 5.1 O que foi feito

Crate Rust com `mlua = { version = "0.12", features = ["luajit", "vendored"] }` que replica o caminho do `rgblua.cpp`: carrega o script, lê `name`/`apiVersion`, injeta os `default` das propriedades como globais, chama `rgbMapStepCount(5,5)`, acumula a fase na fórmula exata do fork (tick 20 ms, `duration` 500 ms, multiplicador configurável) e soma os pixels de cada frame. O mesmo script foi rodado no `luajit` do sistema com a mesma acumulação de fase.

Resultado — **saída idêntica (todos os 200 frames) em todas as combinações**:

```
sine.lua        mult=1.0  -> IDENTICO        test_script.lua mult=1.0  -> IDENTICO
sine.lua        mult=0.37 -> IDENTICO        test_script.lua mult=0.37 -> IDENTICO
sine.lua        mult=2.5  -> IDENTICO        test_script.lua mult=2.5  -> IDENTICO
```

Também iguais: `name`/`apiVersion` lidos da VM, `rgbMapStepCount(5,5)=16`, primeiro `math.random()` e `jit.status`. Fase de exemplo: tick 0 → `4.00000000000000008e-2`, tick 49 → `4.44089209850062616e-16` (o mesmo em Rust e no LuaJIT do sistema).

### 5.2 Sensibilidade a 1 ULP (experimento extra)

Rodando as mesmas 200 fases com `+1 ULP` por tick (`f64::from_bits(bits+1)`):
`sine.lua` → 0/200 frames diferentes; `test_script.lua` → 3/200 (mult 1.0), 0/200 (0.37), 43/200 (2.5). Lição para o harness: escolher scripts sensíveis a borda se o objetivo for validar a aritmética da fase.

### 5.3 Hardened runtime no macOS (achado que muda empacotamento)

Quatro combinações (três builds de LuaJIT), mesmo teste (`jitcheck.lua` = loop quente que força compilação de trace), assinadas com `codesign --options runtime`:

| Build do LuaJIT | Entitlements | Resultado |
|---|---|---|
| padrão (aqui: homebrew, e também o `vendored` padrão do mlua) | `com.apple.security.cs.allow-jit` | **SIGKILL (exit 137)** no primeiro trace JIT — o processo morre |
| padrão | nenhum | roda com `jit.status=false` (interpretador), mesmos números |
| `-DLUAJIT_ENABLE_OSX_HRT` | `com.apple.security.cs.allow-jit` | **JIT ligado**, `traces=1`, mesmos números |
| `-DLUAJIT_ENABLE_OSX_HRT` | nenhum | roda no interpretador, mesmos números |

Complemento: o binário Rust **estático** com o LuaJIT HRT assinado (hardened + `allow-jit`) produziu os **mesmos 200 frames** que o Luajit do sistema num run com multiplicador 0.37. Ou seja: a receita fecha ponta a ponta.

Contexto e custo:
- O app do fork instalado hoje é **ad-hoc signed** (`codesign -dv` → `flags=0x2(adhoc)`, sem Team ID) ⇒ sem hardened runtime ⇒ o JIT funciona e este risco não aparece hoje. Ele aparece quando o Open Lights for assinado/notarizado (ADR-0003, Tauri).
- `LUAJIT_ENABLE_OSX_HRT` é opt-in **de propósito** no upstream (LuaJIT issue #1334, "put it behind a build-time define", fix de 10/mar/2025) e exige `MACOSX_DEPLOYMENT_TARGET >= 11.0`.
- O fonte do LuaJIT 2.1 atual tem `return 0;` dentro de `mcode_setprot` (função `void`) no caminho do HRT ⇒ o **Apple clang atual recusa compilar** (erro `-Wreturn-mismatch`); `-Wno-return-mismatch` resolve. É o tipo de detalhe a fixar no `build.rs` para não voltar a morder.
- Alternativa sem patch nenhum: rodar com **JIT desligado** (`jit.off()`/`luaJIT_setmode`) — mesmos resultados numéricos (medido), menos velocidade. Bom plano B para o empacotamento; ruim como padrão se o piso de hardware não aguentar matriz grande.

### 5.4 O que o spike **não** cobriu

Build Windows/MSVC; assinatura real do bundle Tauri (`allow-jit` no entitlements do app, não do binário de teste); 50 Hz sustentados com matriz grande no piso de hardware, com e sem JIT; múltiplas VMs simultâneas; comportamento de `os.exit`/loop infinito; a UI do editor (`previewMap`).

---

## 6. Recomendação (insumo para o ticket 05)

**Adotar `mlua` 0.12 + features `["luajit","vendored"]`, com versão fixada no `Cargo.lock` e o port de `rgblua.cpp` feito 1:1** — mesma sequência de chamadas, mesmos acessos crus ao mapa, mesmos fallbacks de erro, uma VM por RGBMatrix (criada com **`Lua::unsafe_new()`**, não `Lua::new()`, para igualar `luaL_openlibs`), ciclo de vida da VM igual ao do fork (estado persiste entre ticks; reset só em nova instância/clone). O motor não deve "melhorar" nada: qualquer sandbox, validação extra ou normalização numérica é uma divergência declarada.

Decisões que o ticket tem de registrar (não são resolvíveis só por leitura de código):

1. **Sandbox de scripts**: sem sandbox = paridade com o oráculo + confiança total nos `.lua` do usuário (que hoje já podem fazer `os.execute`/`ffi`). Com sandbox = divergência garantida em scripts que usam `io/os/ffi`. Recomendação: **sem sandbox na v1** (fidelidade primeiro), com watchdog *fora* da VM (tempo máximo de `rgbMap`) e uma nota de que script é código confiável — igual ao QLC+.
2. **macOS assinado**: `jit.off()` (simples, mesmo resultado numérico, mais lento) **ou** build HRT + entitlement `com.apple.security.cs.allow-jit` (JIT completo). Recomendação: começar com HRT + entitlement, com `jit.off()` como plano B documentado e um teste de fumaça no bundle assinado.
3. **Watchdog de script**: o fork não tem; travar o engine é aceitável? Se não for, definir o limite e o comportamento (parar a matriz, manter último frame, logar) — e assumir que isso é divergência.
4. **Versões pinadas**: LuaJIT vendored (`luajit-src`) fixado; no harness, logar `jit.version` dos dois lados e exigir o mesmo *major* (2.1) no oráculo; garantir que o oráculo **não** tem 52compat.

Critérios de aceite verificáveis para o runtime Lua (harness, ~ticket 02):

- `sine.lua` e `test_script.lua` com propriedades dos defaults e com os valores do `Legacy.qxw`, multiplicadores `{1.0, 0.37, 2.5}`, ≥ 500 ticks: DMX idêntico por frame.
- **Pelo menos um script sensível a borda** no corpus de diff (o `test_script.lua` serve) — senão a aritmética da fase não é testada de fato (§5.2).
- Casos de erro: script sem `rgbMap`, script com erro em `rgbMap`, script sem `rgbMapStepCount`, script que devolve string/linha nil/valores negativos — esperar o mesmo comportamento do fork (frame anterior, `-1`, 0).
- Um `.qxw` com 3 RGBMatrix carregando pelo nome declarado, com propriedade de usuário sobrescrevendo a de sistema.

---

## 7. O que precisa do Eric

1. **Como você compila o fork no Windows hoje** (Qt 5 ou 6? LuaJIT vem de pacote instalado à parte, de qual fonte/versão?) — define o *oráculo* e, portanto, contra o que o engine Rust tem de bater. Se o oráculo do Windows usar LuaJIT diferente do macOS, o harness precisa saber disso.
2. **Os scripts `.lua` são confiáveis?** (só os seus / de terceiros?) — decide a decisão 1 (sandbox ou não) e o watchdog.
3. **O JIT do LuaJIT é obrigatório para o piso de hardware?** Se o interpretador do LuaJIT já segura as matrizes reais a 50 Hz, o empacotamento macOS fica trivial (`jit.off()`, sem entitlement e sem patch de build).

---

## Fontes

Fork (somente leitura, rev `93dbe6f7c` sobre `f442b9882`):

- `engine/src/rgblua.cpp:81-97` (load), `:103-121` (VM/`luaL_openlibs`), `:123-192` (`evaluate`), `:203-221` (`rgbMapStepCount`), `:223-226` (`setStepFloat`), `:228-275` (`rgbMap` + leitura crua do mapa), `:277-354` (cores v3), `:356-375` (XML), `:377-519` (propriedades); `rgblua.h:17-21` (includes LuaJIT), `:63` (`setStepFloat`), `:72-80` (estado).
- `engine/src/rgbalgorithm.{h,cpp}`: `:102-151` (loader, só `RGBLua`), `h:106-108` (`acceptColors`/`setStepFloat`), `h:38` (`RGBMap`).
- `engine/src/rgbscriptscache.cpp:33-95` (mapa por `name`, `.lua`, usuário depois de sistema).
- `engine/src/rgbmatrix.cpp:331-359` (`previewMap`/`currentMap`), `:409-438` (`setMapColors`), `:444-506` (`setProperty`/`property`), `:512-663` (load/save, `SpeedMultiplier`, `Property`), `:689-736` (`preRun`), `:738-802` (`write` = fase + `rgbMap`), `:904-924` (`roundCheck`, resync comentado), `:946-977` (flash/unFlash), `:1003-1130` (`updateMapChannels`), `:979-1001` (`updateFaderValues`), `:1326-1445` (`RGBMatrixStep`); `rgbmatrix.h:298-349` (estado: `m_continuousPhase`, `m_speedMultiplier`, `ControlMode`).
- `engine/src/mastertimer.cpp:44-45` (`s_frequency=50`, `s_tick=20`).
- `engine/test/rgbmatrix/rgbmatrix_test.cpp:145-214` (testes de `previewMap` e fase).
- `resources/rgbscripts/sine.lua`, `resources/rgbscripts/test_script.lua`, `resources/rgbscripts/CMakeLists.txt` (só `.lua` ativos).
- `docs/RGB-SCRIPTS-LUA.md` (fonte canônica do contrato, escrita pelo próprio fork) e `.agents/skills/rgb-scripts/references/lua-api.md`.
- `engine/src/CMakeLists.txt:76-105,150-151` (LuaJIT via `pkg_check_modules(LUAJIT REQUIRED luajit)`); `build/CMakeCache.txt` (LuaJIT homebrew `2.1.1794214635`, Qt 6.11.1).
- Diffs: `git diff f442b9882..93dbe6f7c -- engine/src/rgbmatrix.{h,cpp} engine/src/rgbalgorithm.{h,cpp} engine/src/rgbscriptscache.{h,cpp}` (fase contínua, `setStepFloat`, `SpeedMultiplier`, `previewMap(step, phase)`, `flash`), `git show f442b9882:engine/src/rgbalgorithm.h` (upstream não tem `setStepFloat`).

Docs oficiais e crates:

- `https://luajit.org/install.html` (MSVC x86/x64/ARM64, `MACOSX_DEPLOYMENT_TARGET`, "build LuaJIT separately… link statically", `luaL_newstate`/`luaL_openlibs`/lib `jit`).
- LuaJIT issue #1334 "Support JIT on Apple Hardened Runtime" — https://github.com/LuaJIT/LuaJIT/issues/1334 (fix de 10/mar/2025; `LUAJIT_ENABLE_OSX_HRT` opt-in; confirmação do comportamento com/sem).
- `src/lj_mcode.c` do LuaJIT 2.1 (caminho `LUAJIT_ENABLE_OSX_HRT` + `MAP_JIT`/`pthread_jit_write_protect_np`, `return 0;` em `mcode_setprot`) — local: `luajit-src-210.7.5+63c8f1a/luajit2/src/lj_mcode.c:113-163`; upstream: `raw.githubusercontent.com/LuaJIT/LuaJIT/v2.1/src/lj_mcode.c`.
- Apple: "Hardened Runtime", `com.apple.security.cs.allow-jit` ("may create writable and executable memory using the MAP_JIT flag"; sem o entitlement apps podem "fall back to an interpreter").
- `mlua` README + `Cargo.toml` (features `luajit`/`luajit52`/`lua51`/`vendored`, MSRV, MIT, `LUA_LIB`/`LUA_LIB_NAME`/`LUA_LINK`; sandbox só no Luau) — https://github.com/mlua-rs/mlua, `mlua-0.12.2`, `mlua-sys-0.13.0` (`build/find_normal.rs:13-30`, `build/find_vendored.rs:12-23`).
- `luajit-src-210.7.5+63c8f1a` (`src/lib.rs:86-105` escolha do build, `:230-243` `XCFLAGS` fixo, `:250-290` `build_msvc`/`msvcbuild.bat static`, `:376-377` `lua51.lib` no MSVC); licença MIT no `luajit2/COPYRIGHT`.
- `rlua` arquivado/deprecado em favor do `mlua` — https://github.com/mlua-rs/rlua.
- `piccolo` (VM Lua em Rust puro): objetivos e não-objetivos explícitos sobre incompatibilidade com PUC-Rio — https://github.com/kyren/piccolo.
- Lua 5.1 manual, `lua_tointeger`/`lua_objlen` — https://www.lua.org/manual/5.1/manual.html#lua_tointeger.
- Qt 5 `QTextStream` (`codecForLocale` por padrão) — https://doc.qt.io/qt-5/qtextstream.html (o oracle local usa Qt 6.11.1, onde o stream é sempre UTF-8).

Spike (temporário, reproduzível):

- `/private/var/folders/fk/ny64q2693vj3lm4ptd1lpjgc0000gn/T/opencode/lua-spike/` — `Cargo.toml` (`mlua 0.12`, `luajit`, `vendored`), `src/main.rs` (porta do caminho do `rgblua.cpp`), `src/bin/ulp.rs` (sensibilidade a 1 ULP), `compare.lua` (mesma fase no `luajit` do sistema), `jitcheck.lua`, `hrt-build/` (LuaJIT com `LUAJIT_ENABLE_OSX_HRT`), `ent-jit.plist`.

---

## Apêndice — receita reproduzível do spike

```toml
# Cargo.toml
[dependencies]
mlua = { version = "0.12", features = ["luajit", "vendored"] }   # 4.2: sem "vendored" + LUA_LIB/LUA_LINK=static para o build HRT
```

```rust
// Núcleo do spike (o caminho que o engine Rust tem de replicar)
let lua = Lua::new();                                  // no engine: Lua::unsafe_new() == luaL_openlibs
lua.load(&std::fs::read_to_string(&script_path)?).exec()?;      // luaL_dofile
let name: String = lua.globals().get("name")?;                  // evaluate()
let api: i64 = lua.globals().get::<Value>("apiVersion")?;
// loadProperties(): injeta cada `default` como global
for i in 1..=props.raw_len() {
    let p: Table = props.raw_get(i)?;
    let pname: String = p.get("name")?;
    if let Ok(Value::Number(n)) = p.get::<Value>("default") { lua.globals().set(pname, n)?; }
}
let rgb_map: Function = lua.globals().get("rgbMap")?;
// por tick (write)
phase += (20.0 / duration as f64) * multiplier;
while phase >= 1.0 { phase -= 1.0; }
while phase < 0.0 { phase += 1.0; }
let map: Table = rgb_map.call((width, height, rgb, phase))?;   // lua_pcall(L, 4, 1, 0)
```

Comparação com o LuaJIT do sistema (mesma acumulação de fase em `compare.lua`):

```sh
cargo build --release
./target/release/lua-spike resources/rgbscripts/sine.lua 500 0.37 200 | grep '^sum' > a.txt
luajit compare.lua resources/rgbscripts/sine.lua 500 0.37 200 | grep '^sum' > b.txt
diff a.txt b.txt && echo IDENTICO
```
