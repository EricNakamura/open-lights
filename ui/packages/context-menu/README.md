# @openlights/context-menu

Menu de contexto React em fonte TS, sem dependências de runtime (só `react` como
peer). Zero CSS para importar: o visual vem de inline styles com CSS vars e
fallbacks, então funciona em qualquer projeto sem Tailwind.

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
| `className`, `style` | — | No menu; `style` vence o estilo base. |

`MenuItem`: `{ label, onSelect, danger?, disabled?, style? }` — `disabled` fica
fora do clique e do teclado; `danger` usa `--cm-danger`; `style` vence o base.

## Customização

Tema por CSS vars (defina onde quiser, ex. `:root`):

| Var | Padrão |
| --- | --- |
| `--cm-bg` | `#1b1e24` |
| `--cm-fg` | `#d8dbe2` |
| `--cm-border` | `#2a2e37` |
| `--cm-hover` | `rgba(255, 255, 255, 0.08)` |
| `--cm-danger` | `#ff6b6b` |
| `--cm-radius` | `8px` |
| `--cm-shadow` | `0 10px 30px rgba(0, 0, 0, 0.35)` |
| `--cm-min-width` | `180px` |
| `--cm-padding` | `4px` |
| `--cm-font-size` | `12px` |
| `--cm-item-padding` | `6px 8px` |
| `--cm-item-radius` | `4px` |

Para mudanças que var não cobre, use `className`/`style` (animação, por
exemplo); `item.style` para um item específico.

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
caminho (`npm i /caminho/...`). Bundlers modernos consomem o fonte TS; se o seu
não transpilar TS de `node_modules`, use o mesmo alias daqui. Para publicar no
npm, defina `name`/`license`/`version` e adicione um build `tsc` que emita
`dist/` (hoje `exports` aponta para `src/`).

## Testes

`npx vitest run` na raiz de `ui/` (cobre este pacote e o app).
