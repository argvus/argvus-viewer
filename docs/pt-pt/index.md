---
title: ARGVUS Viewer
description: Mostra imagens e documentos PDF, uma pasta de cada vez, com zoom, rotação, miniaturas, pesquisa, diapositivos, impressão e teclado.
---

# ARGVUS Viewer

O ARGVUS Viewer abre imagens e documentos PDF. Mostra as outras imagens e documentos da mesma pasta, para os percorrer com o teclado ou com o rato. Funciona apenas no seu computador. Não tem acesso à rede e não envia telemetria.

O ARGVUS Viewer funciona sem o ambiente de trabalho ARGVUS. Com o pacote `argvus`, usa o tema e o idioma do ARGVUS, e `argvus viewer` executa o mesmo comando com os mesmos argumentos.

```bash
argvus-viewer                     # página inicial com os botões de abrir
argvus-viewer foto.jpg            # uma imagem, com as outras imagens da pasta
argvus-viewer relatorio.pdf       # um documento PDF
argvus-viewer ~/Imagens           # uma pasta, a partir do primeiro ficheiro
```

## Abrir ficheiros

Indique um ficheiro, uma pasta ou vários ficheiros na linha de comandos, largue-os sobre a janela, ou use a barra de ferramentas e **Ctrl+O** (ficheiros) ou **Ctrl+Shift+O** (pasta).

- Um ficheiro abre junto com os outros ficheiros suportados da sua pasta, pela ordem dos nomes. Subpastas e ficheiros ocultos não aparecem na lista.
- Uma pasta abre no primeiro ficheiro.
- Vários ficheiros mostram apenas esses ficheiros, pela ordem indicada.
- Cada arranque abre a sua própria janela, e o título da janela é o nome do ficheiro.
- A lista acompanha a pasta. Ficheiros novos, removidos e mudados de nome aparecem por si.
- Numa pasta, os ficheiros são reconhecidos pela extensão. Um ficheiro que indica também é reconhecido como PDF pelo conteúdo.

Formatos suportados: PNG, JPEG, WebP, GIF (também animado), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC e HEIF (estes precisam de `libheif`), e PDF. Outras imagens que o GdkPixbuf consegue descodificar abrem quando as indica diretamente.

## Mover entre ficheiros e páginas

- **Direita** e **Esquerda** (ou **L** e **H**) movem uma imagem ou página maior do que a janela. Quando cabe, mudam para a página seguinte ou anterior, ou para o ficheiro seguinte ou anterior quando há uma só página.
- **Baixo** e **Cima** deslocam uma imagem ou página maior.
- **N** e **P** vão para o ficheiro seguinte e anterior. **Page Down** e **Page Up** vão para a página seguinte e anterior.
- **Espaço** desloca o resto da página e depois passa à página ou ao ficheiro seguinte. **Backspace** volta atrás.
- **Home** e **End** vão para a primeira e para a última página ou ficheiro.
- **G** (ou **Ctrl+G**) pede um número: uma página de PDF, ou um ficheiro da pasta.

## Zoom e rotação

- **+** e **-** aumentam e reduzem o zoom, por passos. **0** ajusta a imagem à janela, **W** ajusta a largura, e **1** mostra o tamanho real.
- Desenhos (SVG) e páginas PDF são desenhados de novo a cada zoom, e mantêm-se nítidos.
- **R** roda para a direita, e **Shift+R** roda para a esquerda. **M** e **Shift+M** espelham na horizontal ou na vertical.
- As fotografias são rodadas conforme a orientação EXIF quando abrem.
- A rotação e o espelhamento alteram apenas o que está no ecrã. O visualizador nunca altera um ficheiro.

## Miniaturas e informações

- **T** mostra ou oculta a faixa de imagens pequenas. Mostra os ficheiros da pasta, ou as páginas quando está aberto um PDF com várias páginas.
- **I** mostra o painel de informações: nome, pasta, tipo, título, autor, páginas ou dimensões, tamanho e data de modificação. Título e autor aparecem apenas em documentos PDF.

## Diapositivos e ecrã inteiro

- **S** (ou **F5**) inicia uma apresentação de diapositivos em ecrã inteiro. Cada ficheiro ou página fica 5 segundos por predefinição. **[** torna a apresentação mais rápida e **]** mais lenta, de 1 a 60 segundos.
- Enquanto a apresentação decorre, o ecrã não entra em suspensão. Um PDF protegido por palavra-passe é ignorado.
- **F** (ou **F11**) alterna o ecrã inteiro. Em ecrã inteiro, a barra de ferramentas aparece enquanto o ponteiro se move.
- **A** pausa ou reproduz uma imagem animada.

## Documentos PDF

- Um PDF mostra uma página de cada vez. **Page Up** e **Page Down** mudam de página, e a roda do rato desloca a página.
- **Ctrl+F** (ou **/**) pesquisa texto no documento. **Enter** vai para a ocorrência seguinte e **Shift+Enter** para a anterior. As ocorrências ficam realçadas.
- Um PDF protegido por palavra-passe pede a palavra-passe. A palavra-passe fica apenas em memória enquanto o documento está aberto.
- **Ctrl+C** copia o texto da página.

## Copiar, imprimir e lixo

- **Ctrl+C** copia a imagem, ou o texto da página de um PDF.
- **Ctrl+Shift+C** copia o caminho do ficheiro.
- **Ctrl+P** abre a janela de impressão do sistema. As imagens são ajustadas à folha, rodadas como estão no ecrã. Num PDF, a janela começa na página que está no ecrã. A impressão precisa de CUPS.
- **E** abre o ficheiro noutra aplicação, que escolhe.
- **Delete** move o ficheiro para o lixo do ambiente de trabalho. O visualizador pergunta primeiro, e **Cancelar** fica selecionado.

## Teclado

A primeira tecla de cada linha aparece na página de atalhos. As outras teclas também funcionam. Ctrl+Q e Q fecham a janela.

| Tecla | Também | Ação |
|---|---|---|
| → | L | Seguinte, ou mover para a direita |
| ← | H | Anterior, ou mover para a esquerda |
| ↓ | J | Mover para baixo |
| ↑ | K | Mover para cima |
| N | | Ficheiro seguinte |
| P | | Ficheiro anterior |
| Page Down | | Página seguinte |
| Page Up | | Página anterior |
| Space | | Continuar |
| Backspace | Shift+Space | Voltar atrás |
| Home | | Primeira página ou ficheiro |
| End | | Última página ou ficheiro |
| G | Ctrl+G | Ir para página ou ficheiro |
| Ctrl+F | / | Localizar no documento |
| + | =, Ctrl++, Ctrl+= | Ampliar |
| - | Ctrl+- | Reduzir |
| 0 | Ctrl+0 | Ajustar à janela |
| 1 | | Tamanho real |
| W | | Ajustar à largura |
| R | | Rodar para a direita |
| Shift+R | | Rodar para a esquerda |
| M | | Espelhar na horizontal |
| Shift+M | | Espelhar na vertical |
| F | F11 | Ecrã inteiro |
| S | F5 | Apresentação de diapositivos |
| [ | | Apresentação mais rápida |
| ] | | Apresentação mais lenta |
| A | | Pausar ou reproduzir a animação |
| T | | Miniaturas |
| I | | Informações |
| O | | Ordenar por nome ou mais recentes |
| Ctrl+O | | Abrir ficheiros |
| Ctrl+Shift+O | | Abrir uma pasta |
| E | | Abrir com outra aplicação |
| Ctrl+R | | Ler novamente |
| Ctrl+C | | Copiar imagem ou texto da página |
| Ctrl+Shift+C | | Copiar o caminho |
| Ctrl+P | | Imprimir |
| Delete | | Mover para o lixo |
| ? | F1 | Atalhos |
| Q | Ctrl+Q | Fechar |

**Escape** sai do que estiver aberto por último: a página de atalhos, uma pergunta, a apresentação ou o ecrã inteiro. Não fecha a janela.

## Rato

| Ação | Efeito |
|---|---|
| Roda | Amplia uma imagem. Desloca um PDF. |
| Ctrl+roda | Amplia |
| Deslocamento no touchpad | Move uma imagem ou página |
| Pinça (touchpad) | Amplia |
| Arrastar | Move uma imagem ou página |
| Duplo clique | Ecrã inteiro |
| Botões laterais | Ficheiro anterior e seguinte |
| Clicar numa miniatura | Abre esse ficheiro ou página |
| Largar ficheiros ou uma pasta | Abre os itens |

## Definições

A janela guarda as preferências em `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (predefinição `~/.config/argvus/viewer/config.toml`) quando as altera.

| Definição | Chave | Valores | Predefinição | Alterada com |
|---|---|---|---|---|
| Miniaturas | `thumbnails` | `true`, `false` | `true` | T |
| Ordenação | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Tempo da apresentação | `slideshow_seconds` | 1 a 60 | `5` | [ e ] |

Um ficheiro que não é válido é ignorado, e são usadas as predefinições.

## Linha de comandos

```text
argvus-viewer [CAMINHO]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NÚMERO]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `CAMINHO` é um ficheiro ou uma pasta. Endereços `file://` de um gestor de ficheiros são aceites.
- `-f` abre em ecrã inteiro. `-s` inicia uma apresentação de diapositivos em ecrã inteiro.
- `-p NÚMERO` abre um documento nessa página. As páginas são contadas a partir de 1.
- `--completions SHELL` imprime o script de complemento de `bash`, `elvish`, `fish`, `powershell` ou `zsh`.

## Aplicação predefinida

No ambiente ARGVUS, o ARGVUS Viewer é o visualizador de imagens e de PDF predefinido. As aplicações predefinidas guardadas antes são mantidas. Para o selecionar, abra o ARGVUS Control Center, vá a **Preferências > Aplicações Predefinidas** e escolha **ARGVUS Viewer** em **Visualizador de Imagens** e em **Visualizador de PDF**. Fora do ARGVUS, instalar o pacote não altera as aplicações predefinidas.

## Resolução de problemas

- **Ficheiros AVIF, HEIC ou HEIF não abrem.** Instale `libheif`. Sem ele, a janela indica que o ficheiro não pôde ser aberto e mostra o motivo dado pelo carregador.
- **A impressão não funciona.** Instale `cups`. As impressoras são adicionadas no ARGVUS Control Center, em **Hardware e Conectividade > Impressoras**.
- **Uma imagem aparece virada ao contrário.** O visualizador segue a orientação guardada na fotografia. Use **R** ou **Shift+R** para rodar no ecrã; o ficheiro não é alterado.
