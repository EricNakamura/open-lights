# @openlights/context-menu

Menu de contexto React em fonte TS, **Tailwind-first** (`tailwindcss` entra como
peer opcional: em v4 não há import — o app escaneia as classes do pacote). Foco
no comportamento: posição clampada por medição, teclado acessível e cleanup sem
vazamentos.

- **Posição**: mede o menu e clampa na janela (não usa chute de tamanho).
- **Teclado**: abre com foco no primeiro item; ↑↓ com wrap, Home/End, Escape fecha
  e o foco volta para o gatilho.
- **Memória**: um único listener de `keydown` na janela, removido no unmount;
  nenhum timer; nenhum nó do DOM retido após fechar (ver *Memória*).

## Uso

```tsx
import { ContextMenu, useContextMenu } from "@openlights/context-menu";

function Lista() {
  const [menu, openMenu, closeMenu] = useContextMenu<Item>();

  return (
    <>
      {itens.map((item) => (
        <li key={item.id} onContextMenu={(event) => openMenu(event, item)}>
          {item.nome}
        </li>
      ))}
      {menu && (
        <ContextMenu
          x={menu.point.x}
          y={menu.point.y}
          items={[
            { label: "Copiar", onSelect: () => copiar(menu.payload) },
            { label: "Apagar", onSelect: () => apagar(menu.payload), danger: true },
          ]}
          onClose={closeMenu}
        />
      )}
    </>
  );
}
```

Sem payload: `useContextMenu()` e `openMenu(event)`. Sem hook: guarde `{x, y}`
como quiser e renderize `<ContextMenu>` condicionalmente.

### API

`useContextMenu<P>()` → `[state | null, open, close]` (formato de `useState`);

- `open(event, payload?)` — faz `preventDefault` e guarda o ponto do clique;
- `state`: `{ point: { x, y }, payload }`;
- `close()` — fecha.

`<ContextMenu>`:

| Prop | Tipo | Descrição |
| --- | --- | --- |
| `x`, `y` | `number` | Ponto de abertura (clientX/clientY). |
| `items` | `MenuItem[]` | Itens do menu. |
| `onClose` | `() => void` | Item escolhido, Escape, clique no backdrop. |
| `label` | `string?` | `aria-label` do menu. |
| `zIndex` | `number?` | Backdrop em `zIndex`, menu em `zIndex + 1` (padrão 1000). |
| `className` | `string?` | Classes extras do menu (entram depois das padrão). |
| `style` | `CSSProperties?` | Mesclado por último — vence inclusive posição e `zIndex`. |

`MenuItem`: `{ label, onSelect, danger?, disabled?, className?, style? }` —
`disabled` fica fora do clique e do teclado; `danger` usa `text-danger`;
`className`/`style` do item vencem o padrão.

## Estilo

O visual são classes Tailwind no fonte do pacote. Em Tailwind v4 o app precisa
**escanear** a pasta do pacote (auto-detecção pega se ele estiver dentro do
projeto; fora, use `@source` — caminho relativo ao seu CSS):

```css
@source "../../packages/context-menu/src";   /* cópia local / monorepo */
@source "../node_modules/@openlights/context-menu/src";  /* via npm */
```

Contrato de tokens (as classes usam estes 5 nomes; bloco pronto para o `@theme`):

```css
@theme {
  --color-surface: #1b1e24;     /* fundo do menu   → bg-surface   */
  --color-control: #22262e;     /* item ativo/hover → bg-control  */
  --color-line: #2a2e37;        /* borda           → border-line  */
  --color-ink-label: #c8ccd4;   /* texto           → text-ink-label */
  --color-danger: #ff4d4d;      /* item danger     → text-danger  */
}
```

Sem Tailwind o menu aparece sem estilo (o comportamento continua). Para trocas
pontuais use `className`/`style`; para re-tematizar, declare os tokens.

## Memória

O que a lib garante (e o que seria vazamento se não fosse):

- listener de `keydown` montado **uma vez** por menu, removido no unmount; os
  handlers externos (`onClose`, itens) são lidos de refs, sem re-inscrição;
- nenhum `setTimeout`/`setInterval`/observer/global; nada fora do React;
- o estado do menu (inclusive o `payload`) é liberado no `close()`;
- o ref do gatilho é usado só para devolver o foco — com guarda
  `isConnected` + só quando o foco caiu no `<body>` — e nada é retido depois.

## Consumo

Neste repo a lib é consumida por **alias** (fonte TS, sem build):

- `ui/vite.config.ts` → `resolve.alias`;
- `ui/tsconfig.json` → `paths`.

Em outro projeto: copie a pasta `ui/packages/context-menu/` ou instale por
caminho (`npm i /caminho/...`), use o mesmo alias se o bundler não transpilar TS
de `node_modules`, e adicione o `@source` acima. Para publicar no npm, defina
`name`/`license`/`version` e adicione um build `tsc` que emita `dist/` (hoje
`exports` aponta para `src/`).

## Testes

`npx vitest run` na raiz de `ui/` (cobre este pacote e o app).
