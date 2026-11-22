import { Item, Menu, Separator, Submenu, type ItemParams } from "react-contexify";
import type { EngineClient } from "../protocol";
import type { VCContextMenuPayload } from "./contextMenusTypes";
import "react-contexify/dist/ReactContexify.css";

// Alinhamento/Tamanho só fazem sentido com mais de um widget selecionado (QLC).
const alignItems = [
  "À esquerda",
  "Centro horizontal",
  "À direita",
  "Ao topo",
  "Centro vertical",
  "Embaixo",
  "Distribuir horizontalmente",
  "Distribuir verticalmente",
];

const sizeItems = [
  "Mesma largura do último selecionado",
  "Mesma altura do último selecionado",
  "Mesmo tamanho do último selecionado",
];

const addItems = [
  "Novo Botão",
  "Nova Matriz de Botões",
  "Novo Slider",
  "Nova Matriz de Sliders",
  "Novo Knob",
  "Novo Speed Dial",
  "Novo XY Pad",
  "Nova Cue List",
  "Nova Animação",
  "Novo Audio Triggers",
  "Novo Frame",
  "Novo Solo Frame",
  "Nova Etiqueta",
  "Novo Relógio",
];

/// Menu de contexto da VC no modo edição: a ordem do Edit menu do QLC
/// (`virtualconsole.cpp::initMenuBar`) + os submenus custom (Add/Icon).
/// Só o que o engine já aceita está habilitado; o resto fica desabilitado.
export default function VCContextMenu({ client }: { client: EngineClient }) {
  const rename = ({ props }: ItemParams<VCContextMenuPayload>) => {
    const widget = props?.widget;
    if (!widget) return;
    const caption = prompt("legenda:", widget.caption);
    if (caption !== null) client.send({ cmd: "vc.set_caption", id: widget.id, caption });
  };

  return (
    <Menu id="VC_MENU" theme="dark">
      <Item disabled>Desfazer</Item>
      <Item disabled>Refazer</Item>
      <Separator />
      <Item disabled>Recortar</Item>
      <Item disabled>Copiar</Item>
      <Item disabled>Colar</Item>
      <Item disabled>Apagar</Item>
      <Separator />
      <Item disabled>Propriedades do widget</Item>
      <Item onClick={rename} disabled={({ props }) => !props?.widget}>
        Renomear widget
      </Item>
      <Separator />
      <Submenu label="Fundo" disabled>
        <Item disabled>Cor de fundo</Item>
        <Item disabled>Imagem de fundo</Item>
        <Item disabled>Padrão</Item>
      </Submenu>
      <Submenu label="Primeiro plano" disabled>
        <Item disabled>Cor da fonte</Item>
        <Item disabled>Padrão</Item>
      </Submenu>
      <Submenu label="Fonte" disabled>
        <Item disabled>Fonte</Item>
        <Item disabled>Padrão</Item>
      </Submenu>
      <Submenu label="Moldura" disabled>
        <Item disabled>Fundida</Item>
        <Item disabled>Elevada</Item>
        <Item disabled>Nenhuma</Item>
      </Submenu>
      <Submenu label="Ordem de sobreposição" disabled>
        <Item disabled>Trazer para a frente</Item>
        <Item disabled>Enviar para trás</Item>
      </Submenu>
      <Submenu label="Alinhar" disabled>
        {alignItems.map((label) => (
          <Item key={label} disabled>
            {label}
          </Item>
        ))}
      </Submenu>
      <Submenu label="Tamanho" disabled>
        {sizeItems.map((label) => (
          <Item key={label} disabled>
            {label}
          </Item>
        ))}
      </Submenu>
      <Item disabled>Alinhar todas as posições à grade</Item>
      <Item disabled>Modo foco</Item>
      <Submenu label="Exibir" disabled>
        <Item disabled>Aproximar</Item>
        <Item disabled>Afastar</Item>
        <Item disabled>Zoom 100%</Item>
        <Item disabled>Ajustar à vista</Item>
      </Submenu>
      <Separator />
      <Submenu
        label="Adicionar"
        disabled
        hidden={({ props }) => props?.widget != null && props.widget.allow_children !== true}
      >
        {addItems.map((label) => (
          <Item key={label} disabled>
            {label}
          </Item>
        ))}
      </Submenu>
      <Submenu label="Ícone" disabled hidden={({ props }) => props?.widget?.kind !== "button"}>
        <Item disabled>Escolher ícone</Item>
        <Item disabled>Limpar ícone</Item>
      </Submenu>
    </Menu>
  );
}