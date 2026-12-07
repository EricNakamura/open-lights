# 14 — Substituir fixture no SETUP (técnico e simples)

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: novo comando `fixture.replace { id, manufacturer, model, mode }` troca fabricante/modelo/modo mantendo **ID, nome, universo e endereço**. O host resolve o modo na definição, remapeia os `<FixtureVal>` das cenas e os pares dela nos `<ChannelsGroup>` por grupo/cor de canal (mesma heurística do `FixtureRemapper` do fork) e recria o runtime. Canais sem par no destino são descartados; `ChannelGroupsVal` referencia grupos, não canais, e fica como está.
- **Técnico**: cada linha tem **Substituir**, abrindo um modal com busca de fabricante/modelo/modo; aplica só àquela fixture.
- **Simples**: o card expandido tem **Substituir modelo…**; aplica a **todas as unidades** do card (mesmo ID/patch/nome de cada uma).
- **Arquivos**: `packages/engine/src/{edit,doc}.rs`, `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs`, `ui/src/{protocol.ts}`, `ui/src/setup/modals/ReplaceFixtureModal.tsx`, `ui/src/setup/tech/{TechView,TechTable}.tsx`, `ui/src/setup/patch/{PatchArea,FixtureCard}.tsx`, `ui/src/setup/SetupScreen.tsx`, testes.
- **Verificação**: `cargo test --workspace` → engine 176, protocol 31, cli 27+2, artnet 32, conformance 10, app 6; `npm --prefix ui test` → 109; `npx tsc -b` limpo; `npm run build` ok.
- **Gotchas**: o patch é mantido, então um modo com mais canais pode sobrepor o próximo aparelho — o conflito aparece na tabela/régua depois; grupos com heads de índice acima do novo modo não são ajustados (v1 troca só a definição); paletas com valores por fixture não são remapeadas. O remap é por grupo/cor/control byte, não uma cópia 1:1 quando os modelos diferem.
- **Próximo**: validar no app real trocar um Par por Dimmer (4 unidades no card) e uma fixture individual no Técnico, conferir cenas e salvar/reabrir.

## Escopo

Poder trocar o modelo de uma fixture patchada sem apagar/recriar (perder ID, nome, patch e valores de cena), tanto no SETUP técnico quanto no simples.
