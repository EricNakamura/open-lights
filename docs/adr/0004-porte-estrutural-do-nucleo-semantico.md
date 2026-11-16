# Porte estrutural do núcleo semântico (fidelidade acima de idiomatismo)

O núcleo do engine Rust espelha deliberadamente a decomposição e a semântica do engine C++ do QLC+ LEGACY — modelo de faders, prioridades HTP/LTP, ciclo de vida das funções, ordem intra-tick, pipeline pós-GM — mesmo quando não é o Rust mais idiomático, porque o gate do ADR-0002 compara DMX tick a tick e desvios estruturais escondem desvios semânticos. Fora do núcleo (app, parser, ferramentas, fronteiras de erro) vale Rust idiomático. Divergências deliberadas só na direção segura — onde o fork falha em silêncio — e sempre com aviso.

**Status**: accepted
