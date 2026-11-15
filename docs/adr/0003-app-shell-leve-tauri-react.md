# App local com shell leve (linha Tauri) e UI React

O Open Lights é um app local por máquina (ADR-0001) com UI web. Escolhemos um shell leve no estilo **Tauri** (webview do sistema, binário pequeno) em vez de Electron — o piso de hardware é PC ~2015 com 4–8 GB (Windows 10) e macOS, e Electron (~300–500 MB de RAM por janela) estoura esse piso. A UI é **React + Vite** (familiaridade do mantenedor; ecossistema para os widgets densos da VC). Plataformas da v1: Windows + macOS. Entradas v1: mouse/teclado. Saída v1: só Art-Net (≤2 universos).

**Considered Options**: Electron (pesado demais para o piso — rejeitado); UI nativa Qt (contradiz a versão web — rejeitado).

**Consequences**: o WebView2 pode faltar em Windows 10 antigo — o empacotamento precisa verificar/instalar o runtime; validar no ticket de empacotamento quando ele existir.

**Status**: accepted
