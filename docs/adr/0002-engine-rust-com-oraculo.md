# Engine reescrito em Rust, com o fork C++ como oráculo de conformidade

O engine do Open Lights será reescrito em Rust (preferência de stack e de longo prazo do mantenedor), apesar de existir o engine C++/Qt do QLC+ LEGACY. Para não perder o requisito "o mais próximo possível", o fork C++ vira **oráculo de conformidade**: cada feature só conta como pronta quando um harness roda os mesmos `.qxw` nos dois engines e a saída DMX bate tick a tick. O faseamento é **estreito-e-fiel** (poucas features perfeitas antes de expandir) e o fork C++ continua sendo a ferramenta de produção do Eric durante a transição — o uso real alimenta o corpus do oráculo.

**Considered Options**: reaproveitar o engine C++ (menor esforço inicial, mas mantém C++/Qt e a camada de VC teria que ser extraída de `ui/` de qualquer forma — rejeitado pela preferência de longo prazo por Rust); C++ agora e Rust depois (strangler — rejeitado: adia o custo sem removê-lo). Dados são reusados, não reimplementados: fixtures `.qxf`, scripts `.lua` (LuaJIT via bindings), `.qxw`.

**Status**: accepted
