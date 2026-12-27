<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Um gerenciador de arquivos rápido e multipainel para Windows.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/Baixar%20para%20Windows-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Baixar para Windows"></a> <a href="https://samek86.github.io/Tetra/help/pt-br/"><img src="https://img.shields.io/badge/Ajuda%20e%20guia%20de%20uso-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="Ajuda e guia de uso"></a></p>

> **O Tetra é um fork do [Arke](https://github.com/Koimsurai/Arke)** de [Koimsurai](https://github.com/Koimsurai) — repositório original: **https://github.com/Koimsurai/Arke**

Obrigado ao autor do Arke e aos colaboradores por criarem um gerenciador de arquivos tão rápido e cuidadoso, e por lançá-lo sob a AGPL-3.0. O Tetra existe porque o Arke existiu. Os avisos de copyright do Arke, a `LICENSE` e os avisos de terceiros são mantidos como estão.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.de.md">Deutsch</a> | <a href="README.es.md">Español</a> | <strong>Português (Brasil)</strong> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/pt-br/dark.jpg">
    <img src="docs/help/pt-br/hero.jpg" alt="Janela principal do Tetra, quatro painéis" width="860">
  </picture>
</p>

O Tetra mantém a velocidade e o capricho do Arke e o transforma em uma ferramenta multipainel poderosa: até quatro pastas em uma guia, favoritos organizados como favoritos do navegador, e os recursos de que o autor sentia falta em gerenciadores anteriores (Panegrid e Maguro) de volta.

Um único executável portátil, sem instalador. As configurações ficam em `%APPDATA%\Tetra`, então um Arke instalado não é afetado. As atualizações vêm das releases deste repositório, são verificadas no máximo uma vez por dia e só são instaladas com uma assinatura minisign válida da chave integrada do Tetra.

> **Dica: clique duas vezes em um espaço vazio da pasta para ir à pasta pai.** Não é preciso procurar o botão Subir — um clique duplo em qualquer área em branco da lista de arquivos (exibição Detalhes ou Ícones) sobe um nível. Ativado por padrão; pode ser desativado nas Configurações.

## Recursos

### 1. Até quatro painéis em uma guia

Divida a guia em 1, 2 lado a lado, 2 empilhados, 2×2 ou 3 painéis. Os botões **→** e **↓** à direita da busca duplicam o painel ativo para a direita ou para baixo, na sua cor de destaque para serem fáceis de encontrar. Cada painel mantém sua pasta, exibição e seleção.

<p align="center"><img src="docs/help/pt-br/hero.jpg" alt="Janela principal do Tetra, quatro painéis" width="760"></p>

<p align="center"><img src="docs/help/pt-br/panes.jpg" alt="Layout de três painéis" width="760"></p>

### 2. Favoritos como favoritos do navegador: uma lista, três lugares

Agrupe suas pastas do jeito que você realmente trabalha: Trabalho, Mídia, Design, o que servir. Organize, renomeie e aninhe grupos livremente. Há exatamente uma lista de favoritos: adicione de uma guia, de um painel, da janela Ctrl+D ou arrastando, e ela cai no mesmo lugar em todo lugar.

Coloque a barra de favoritos onde for melhor para você: no topo como fichas, ou como árvore à esquerda ou à direita. Troque em Configurações ou pelo menu da engrenagem. A árvore lateral mostra Acesso rápido, Este Computador, Rede e seus grupos; arraste a borda para redimensionar (clique duplo restaura) e recolha os grupos de que não precisa agora. Passar o ponteiro sobre um favorito mostra o caminho completo.

<p align="center"><img src="docs/help/pt-br/favorites-top.jpg" alt="Barra de favoritos no topo" width="760"></p>

<p align="center"><img src="docs/help/pt-br/favorites-left.jpg" alt="Árvore de favoritos à esquerda" width="760"></p>

<p align="center"><img src="docs/help/pt-br/favorites-right.jpg" alt="Árvore de favoritos à direita" width="760"></p>

Este Computador já vem com Área de Trabalho, Downloads, Documentos, Imagens, Música e Vídeos. Não usa alguns? Clique com o botão direito para ocultar; os locais ocultos ficam esmaecidos no gerenciamento de favoritos, onde um clique direito os traz de volta.

O início de nova guia mostra os mesmos favoritos como seções por grupo: primeiro os itens sem grupo, depois cada grupo sob seu nome, e grupos recolhidos só como título. Arquivos também funcionam como favoritos, não só pastas.

<p align="center"><img src="docs/help/pt-br/favorites-home.jpg" alt="Início de nova guia com grupos de favoritos" width="760"></p>

### 3. Adicione aos favoritos com Ctrl+D

Pressione **Ctrl+D** e uma janelinha pede um nome e um grupo, igual a favoritar uma página no Chrome. Enter confirma, Esc cancela. Já é favorito? A mesma janela o move para outro grupo ou o remove.

<p align="center"><img src="docs/help/pt-br/favorite-popup.jpg" alt="Janela para adicionar aos favoritos" width="760"></p>

### 4. Guias verticais, ou horizontais

As guias correm pela borda esquerda por padrão, onde os nomes das pastas continuam legíveis não importa quantas você abra. Uma guia na cor de destaque marca onde você está; as outras ficam discretas.

<p align="center"><img src="docs/help/pt-br/photos.jpg" alt="Guias verticais e parede de fotos" width="760"></p>

Prefere o layout clássico? Troque em Configurações para guias horizontais no topo: cores, bloqueio e divisões funcionam exatamente igual.

<p align="center"><img src="docs/help/pt-br/tabs-horizontal.jpg" alt="Guias horizontais no topo" width="760"></p>

### 5. Cores e bloqueio de guias

Clique com o botão direito em uma guia para dar a ela uma de oito cores, e as guias em que você vive se destacam num relance. O mesmo menu bloqueia uma guia: uma guia bloqueada é poupada por Ctrl+W, Fechar outras guias e Fechar todas as guias. Cores e bloqueios são salvos com a sessão.

<p align="center"><img src="docs/help/pt-br/tab-colors.jpg" alt="Guias coloridas e bloqueadas" width="760"></p>

### 6. Uma árvore de pastas que segue você

Pressione **Ctrl+Shift+E** (ou use o menu da engrenagem) para mostrar uma árvore de pastas ao lado das guias. Há só uma árvore, e ela segue o painel ativo: troque de painel e ela se reexpande para aquela pasta. Clique em uma pasta na árvore e o painel ativo vai para lá. Desligado por padrão.

<p align="center"><img src="docs/help/pt-br/tree.jpg" alt="Painel de árvore de pastas" width="760"></p>

### 7. Cesta de arquivos

Colete arquivos de qualquer lugar em uma cesta pequena sempre no topo, depois copie ou mova todos juntos para qualquer painel. Arraste arquivos para a janela da cesta, ou adicione a seleção atual pelo menu. A cesta fica acima das outras janelas enquanto você trabalha.

<p align="center"><img src="docs/help/pt-br/basket.jpg" alt="Cesta de arquivos" width="760"></p>

### 8. Comparação de pastas

Pressione **Ctrl+Shift+D** para comparar duas pastas lado a lado. Os arquivos recebem os selos Mais novo, Mais antigo ou Só aqui, e o rodapé conta o que difere para você selecionar e sincronizar de uma vez.

<p align="center"><img src="docs/help/pt-br/compare.jpg" alt="Comparação de pastas" width="760"></p>

### 9. Feito para velocidade, sobre o Arke

O Tetra é escrito em Rust sobre o Arke, um gerenciador GPUI rápido com seu próprio serviço de índice para busca instantânea e pré-visualizações Quick Look. A velocidade é do Arke; os quatro painéis, os grupos de favoritos, a árvore e a cesta são o que o Tetra adiciona.

### 10. Tema escuro e sua cor de destaque

Temas claro e escuro com o destaque verde-azulado do Tetra (`#0F766E` claro / `#2DD4BF` escuro), ou escolha sua própria cor de destaque e os botões de divisão, a seleção e os realces a acompanham.

<p align="center"><img src="docs/help/pt-br/dark.jpg" alt="Tema escuro" width="760"></p>

### 11. Configurado em segundos, em 11 idiomas

A primeira execução pergunta algumas coisas: de qual gerenciador você vem, aparência, abertura de pastas, importação do acesso rápido, e mostra o que o Tetra adiciona. Escolha seu idioma ali mesmo; toda a interface muda na hora.

<p align="center"><img src="docs/help/pt-br/onboarding.jpg" alt="Tela de boas-vindas" width="760"></p>

<sub>Capturas tiradas do próprio Tetra com uma biblioteca de demonstração.</sub>

## Baixar

Pegue a versão mais recente em [GitHub Releases](https://github.com/Samek86/Tetra/releases). O Tetra é um único executável, `Tetra.exe`: sem instalador. O exe ainda não é assinado com Authenticode, então o Windows SmartScreen pode avisar na primeira execução.

## Atalhos de teclado

| Tecla | Ação |
| --- | --- |
| Clique duplo em espaço vazio | Ir para a pasta pai |
| `Ctrl+D` | Adicionar aos favoritos (janela de nome + grupo) |
| `Ctrl+Shift+E` | Mostrar / ocultar a árvore de pastas |
| `Ctrl+Shift+D` | Comparar pastas |
| `Ctrl+T` | Nova guia |
| `Ctrl+W` | Fechar guia |
| `Ctrl+Shift+T` | Reabrir guia fechada |
| `Ctrl+Shift+A` | Buscar guias abertas e fechadas recentemente |
| `Ctrl+Shift+P` | Paleta de comandos |
| `Ctrl+L` | Editar caminho |
| `Ctrl+F` | Filtrar / buscar nesta pasta |
| `Ctrl+Shift+F` | Buscar nesta pasta e subpastas |
| `Ctrl+K` | Buscar neste computador |
| `Space` | Pré-visualização Quick Look |
| `F2` | Renomear |
| `Ctrl+Shift+N` | Nova pasta |
| `Ctrl+Shift+C` | Copiar caminho |
| `Ctrl+Shift+B` | Mostrar / ocultar a barra de favoritos |
| `Ctrl+Shift+O` | Gerenciar favoritos |
| `Alt+C / Alt+M` | Copiar / mover para o outro painel |
| `Ctrl+,` | Configurações |

A lista completa está em [docs/keyboard.md](docs/keyboard.md). Todos os atalhos podem ser alterados em Configurações.

## Compilar do código-fonte

O Tetra compila só para Windows. Você precisa do Windows 10 ou 11, das ferramentas de build MSVC e do rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

Em outro sistema operacional, o crate do app se recusa a compilar a menos que `ARKE_UNPORTED=1` esteja definido. Esse interruptor só verifica se o código compartilhado compila; não é uma versão funcional para Linux ou macOS.

## Licença

[AGPL-3.0](LICENSE), igual ao Arke. O Tetra é um fork pessoal mantido em [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra). Upstream: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
