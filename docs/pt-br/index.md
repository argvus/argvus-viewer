---
title: ARGVUS Viewer
description: Mostra imagens e documentos PDF, uma pasta de cada vez, com zoom, rotação, miniaturas, busca, apresentação, impressão e teclado.
---

# ARGVUS Viewer

O ARGVUS Viewer abre imagens e documentos PDF. Ele mostra as outras imagens e documentos da mesma pasta, para você percorrê-los com o teclado ou com o mouse. Ele funciona somente no seu computador. Não tem acesso à rede e não envia telemetria.

O ARGVUS Viewer funciona sem a área de trabalho ARGVUS. Com o pacote `argvus`, ele usa o tema e o idioma do ARGVUS, e `argvus viewer` executa o mesmo comando com os mesmos argumentos.

```bash
argvus-viewer                     # página inicial com os botões de abrir
argvus-viewer foto.jpg            # uma imagem, com as outras imagens da pasta
argvus-viewer relatorio.pdf       # um documento PDF
argvus-viewer ~/Imagens           # uma pasta, a partir do primeiro arquivo
```

## Abrir arquivos

Informe um arquivo, uma pasta ou vários arquivos na linha de comando, solte-os sobre a janela, ou use a barra de ferramentas e **Ctrl+O** (arquivos) ou **Ctrl+Shift+O** (pasta).

- Um arquivo abre junto com os outros arquivos compatíveis da sua pasta, na ordem dos nomes. Subpastas e arquivos ocultos não aparecem na lista.
- Uma pasta abre no primeiro arquivo.
- Vários arquivos mostram somente esses arquivos, na ordem informada.
- Cada início abre a sua própria janela, e o título da janela é o nome do arquivo.
- A lista acompanha a pasta. Arquivos novos, removidos e renomeados aparecem sozinhos.
- Em uma pasta, os arquivos são reconhecidos pela extensão. Um arquivo que você informa também é reconhecido como PDF pelo conteúdo.

Formatos aceitos: PNG, JPEG, WebP, GIF (também animado), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC e HEIF (estes precisam de `libheif`), e PDF. Outras imagens que o GdkPixbuf consegue decodificar abrem quando você as informa diretamente.

## Mover entre arquivos e páginas

- **Direita** e **Esquerda** (ou **L** e **H**) movem uma imagem ou página maior que a janela. Quando ela cabe, mudam para a página seguinte ou anterior, ou para o arquivo seguinte ou anterior quando há uma página só.
- **Baixo** e **Cima** rolam uma imagem ou página maior.
- **N** e **P** vão para o arquivo seguinte e anterior. **Page Down** e **Page Up** vão para a página seguinte e anterior.
- **Espaço** rola o resto da página e depois vai para a página ou o arquivo seguinte. **Backspace** volta.
- **Home** e **End** vão para a primeira e para a última página ou arquivo.
- **G** (ou **Ctrl+G**) pede um número: uma página de PDF, ou um arquivo da pasta.

## Zoom e rotação

- **+** e **-** aumentam e diminuem o zoom, em etapas. **0** ajusta a imagem à janela, **W** ajusta a largura, e **1** mostra o tamanho real.
- Desenhos (SVG) e páginas PDF são desenhados de novo a cada zoom, e continuam nítidos.
- **R** gira para a direita, e **Shift+R** gira para a esquerda. **M** e **Shift+M** espelham na horizontal ou na vertical.
- As fotos são giradas conforme a orientação EXIF quando abrem.
- Rotação e espelhamento mudam apenas o que está na tela. O visualizador nunca altera um arquivo.

## Miniaturas e informações

- **T** mostra ou oculta a faixa de imagens pequenas. Ela mostra os arquivos da pasta, ou as páginas quando um PDF com várias páginas está aberto.
- **I** mostra o painel de informações: nome, pasta, tipo, título, autor, páginas ou dimensões, tamanho e data de modificação. Título e autor aparecem somente em documentos PDF.

## Apresentação e tela cheia

- **S** (ou **F5**) inicia uma apresentação em tela cheia. Cada arquivo ou página fica 5 segundos por padrão. **[** deixa a apresentação mais rápida e **]** mais lenta, de 1 a 60 segundos.
- Enquanto a apresentação roda, a tela não entra em suspensão. Um PDF protegido por senha é pulado.
- **F** (ou **F11**) alterna a tela cheia. Em tela cheia, a barra de ferramentas aparece enquanto o ponteiro se move.
- **A** pausa ou reproduz uma imagem animada.

## Documentos PDF

- Um PDF mostra uma página por vez. **Page Up** e **Page Down** mudam a página, e a roda do mouse rola a página.
- **Ctrl+F** (ou **/**) procura texto no documento. **Enter** vai para a ocorrência seguinte e **Shift+Enter** para a anterior. As ocorrências ficam destacadas.
- Um PDF protegido por senha pede a senha. A senha fica somente na memória enquanto o documento está aberto.
- **Ctrl+C** copia o texto da página.

## Copiar, imprimir e lixeira

- **Ctrl+C** copia a imagem, ou o texto da página de um PDF.
- **Ctrl+Shift+C** copia o caminho do arquivo.
- **Ctrl+P** abre a janela de impressão do sistema. As imagens são ajustadas à folha, giradas como estão na tela. Em um PDF, a janela começa na página que está na tela. A impressão precisa do CUPS.
- **E** abre o arquivo em outro aplicativo, que você escolhe.
- **Delete** move o arquivo para a lixeira da área de trabalho. O visualizador pergunta antes, e **Cancelar** fica selecionado.

## Teclado

A primeira tecla de cada linha aparece na página de atalhos. As outras teclas também funcionam. Ctrl+Q e Q fecham a janela.

| Tecla | Também | Ação |
|---|---|---|
| → | L | Próximo, ou mover para a direita |
| ← | H | Anterior, ou mover para a esquerda |
| ↓ | J | Mover para baixo |
| ↑ | K | Mover para cima |
| N | | Próximo arquivo |
| P | | Arquivo anterior |
| Page Down | | Próxima página |
| Page Up | | Página anterior |
| Space | | Continuar |
| Backspace | Shift+Space | Voltar |
| Home | | Primeira página ou arquivo |
| End | | Última página ou arquivo |
| G | Ctrl+G | Ir para página ou arquivo |
| Ctrl+F | / | Localizar no documento |
| + | =, Ctrl++, Ctrl+= | Aumentar zoom |
| - | Ctrl+- | Diminuir zoom |
| 0 | Ctrl+0 | Ajustar à janela |
| 1 | | Tamanho real |
| W | | Ajustar à largura |
| R | | Girar para a direita |
| Shift+R | | Girar para a esquerda |
| M | | Espelhar na horizontal |
| Shift+M | | Espelhar na vertical |
| F | F11 | Tela cheia |
| S | F5 | Apresentação de slides |
| [ | | Apresentação mais rápida |
| ] | | Apresentação mais lenta |
| A | | Pausar ou reproduzir a animação |
| T | | Miniaturas |
| I | | Informações |
| O | | Ordenar por nome ou mais recentes |
| Ctrl+O | | Abrir arquivos |
| Ctrl+Shift+O | | Abrir uma pasta |
| E | | Abrir com outro aplicativo |
| Ctrl+R | | Ler de novo |
| Ctrl+C | | Copiar imagem ou texto da página |
| Ctrl+Shift+C | | Copiar o caminho |
| Ctrl+P | | Imprimir |
| Delete | | Mover para a lixeira |
| ? | F1 | Atalhos |
| Q | Ctrl+Q | Fechar |

**Escape** sai do que estiver aberto por último: a página de atalhos, uma pergunta, a apresentação ou a tela cheia. Ele não fecha a janela.

## Mouse

| Ação | Efeito |
|---|---|
| Roda | Dá zoom em uma imagem. Rola um PDF. |
| Ctrl+roda | Dá zoom |
| Rolagem no touchpad | Move uma imagem ou página |
| Pinça (touchpad) | Dá zoom |
| Arrastar | Move uma imagem ou página |
| Clique duplo | Tela cheia |
| Botões laterais | Arquivo anterior e seguinte |
| Clicar em uma miniatura | Abre aquele arquivo ou página |
| Soltar arquivos ou uma pasta | Abre os itens |

## Configurações

A janela salva as preferências em `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (padrão `~/.config/argvus/viewer/config.toml`) quando você as altera.

| Configuração | Chave | Valores | Padrão | Alterada com |
|---|---|---|---|---|
| Miniaturas | `thumbnails` | `true`, `false` | `true` | T |
| Ordenação | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Tempo da apresentação | `slideshow_seconds` | 1 a 60 | `5` | [ e ] |

Um arquivo que não é válido é ignorado, e os padrões são usados.

## Linha de comando

```text
argvus-viewer [CAMINHO]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NÚMERO]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `CAMINHO` é um arquivo ou uma pasta. Endereços `file://` de um gerenciador de arquivos são aceitos.
- `-f` abre em tela cheia. `-s` inicia uma apresentação em tela cheia.
- `-p NÚMERO` abre um documento nessa página. As páginas são contadas a partir de 1.
- `--completions SHELL` imprime o script de complemento de `bash`, `elvish`, `fish`, `powershell` ou `zsh`.

## Aplicativo padrão

No desktop ARGVUS, o ARGVUS Viewer é o visualizador de imagens e de PDF padrão. Os aplicativos padrão salvos antes são mantidos. Para escolhê-lo, abra o ARGVUS Control Center, vá em **Preferências > Aplicativos padrão** e escolha **ARGVUS Viewer** em **Visualizador de imagens** e em **Visualizador de PDF**. Fora do ARGVUS, instalar o pacote não altera os aplicativos padrão.

## Solução de problemas

- **Arquivos AVIF, HEIC ou HEIF não abrem.** Instale `libheif`. Sem ele, a janela informa que o arquivo não pôde ser aberto e mostra o motivo dado pelo carregador.
- **A impressão não funciona.** Instale `cups`. As impressoras são adicionadas no ARGVUS Control Center, em **Hardware e conectividade > Impressoras**.
- **Uma imagem aparece girada ao contrário.** O visualizador segue a orientação guardada na foto. Use **R** ou **Shift+R** para girar na tela; o arquivo não é alterado.
