# Oráculo de conformidade executável

Type: research
Status: claimed

## Question

Determinar se (e como) o fork C++ pode servir de **oráculo de conformidade** para o engine Rust: rodar headless e determinístico (offscreen, `--nogui`/`-w`, autoload de `.qxw`), capturar a saída DMX por tick e permitir o diff tick a tick contra o engine Rust.

Investigar: onde instrumentar a captura (plugin `loopback`/`dummy`, sinal `universeWritten`, hook novo); como capturar Art-Net sem patch (ex.: saída unicast para um listener UDP local em 127.0.0.1); quão determinístico o MasterTimer é sob captura (frequência fixa via QSettings, timestamps, cold start); custo do build local (presets CMake macOS, `build.sh fast`); rodar no macOS hoje e o que faltaria no Windows/CI.

Entregar: veredito de viabilidade + desenho mínimo do harness (mesmo `.qxw`, mesma base de tempo, diff DMX por tick) + prova de conceito, se o build local for viável. Documento em `.scratch/web-version/research/02-oraculo-de-conformidade.md`; ao resolver, `## Answer` aponta.
