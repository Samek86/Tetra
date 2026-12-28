# Histórico de alterações

Gerado por `cargo xtask version` a partir dos arquivos em `.changeset/`. A versão em inglês é [CHANGELOG.md](CHANGELOG.md).

## 0.4.10 (2026-12-28)

### Correções

- Compactar agora pergunta primeiro: o nome do arquivo, o formato (ZIP, 7z ou TAR.GZ, com TAR, TAR.ZST, TAR.BZ2 e TAR.XZ nas configurações avançadas), o nível de compactação e, onde o formato permite, uma senha (ZIP e 7z; o 7z também pode criptografar os nomes dos arquivos), a divisão em volumes (ZIP e 7z) e um teste de integridade que relê o arquivo pronto antes de publicá-lo. TAR.XZ, TAR.BZ2 e TAR.ZST agora são criados e lidos no próprio Tetra em vez de pela libarchive do Windows, arquivos TAR.LZ4 e TAR.BR e conjuntos divididos de todos os formatos abrem como pastas, e nomes como .cbz, .cbt, .cb7, .cbr, .epub, .jar e .apk são reconhecidos como os arquivos que são; um EPUB continua mostrando a capa na prévia. O progresso mostra a porcentagem, o tempo restante e a velocidade, e pode ser pausado.
- Muitas correções pequenas: pastas FTP listam o conteúdo em vez de si mesmas, cópias de e para servidores e telefones mantêm a data de modificação, e soltar arquivos de um gerenciador de arquivos não congela mais todas as janelas enquanto são extraídos (arquivos que um programa só deixa mover também são aceitos). Na vista de colunas, itens da coluna superior têm seu próprio menu de contexto, caixa de renomear e comandos de teclado, e uma unidade ali tem seu menu da barra lateral. Início e outras páginas fixadas voltam como página, uma guia em Downloads ou outra pasta sua mostra o ícone dessa pasta, e uma guia deixa uma pasta cujo pai foi excluído em outro lugar. O Windows Terminal inicia pelo alias de execução, um servidor de impressão é entregue ao Explorador, pastas de telefone e servidor abrem em nova janela, e desinstalar sem o arquivo do programa devolve todos os verbos de pasta. A barra lateral recolhida mostra um lugar sem letra de unidade como seu ícone, a pasta atual é rolada para a vista também em Rede, Tab após um nome de pasta inteiro na barra de caminho entra nela, pastas mistas ficam em um grupo ao agrupar por tamanho, Shift+Backspace apaga em caixas de texto, arrastar para fora da caixa de renomear mantém o lugar no nome, e atalhos são religados quando o layout do teclado muda. Imagens pequenas aparecem no tamanho próprio no painel de visualização, números de linha da planilha ficam ao lado das linhas no fim, interruptores, teclas e o relatório de problema são lidos sob o mouse, uma linha de menu fixada mantém sua tecla de acesso, e o menu principal não diz nada onde não tem outros itens.
- Uma unidade seguida pelo indexador de busca pode ser ejetada de novo. Arquivos RAR com senha não são mais gravados como conteúdo ilegível nem anunciados como danificados: o Tetra diz que não consegue desbloqueá-los ou lê-los e oferece outro programa. Uma composição de IME fica no campo onde começou, então não apaga um nome sendo renomeado. Nomes FTP são lidos na página de código do sistema, e arquivos de servidores que recusam caminhos voltam a abrir. Tentar de novo como administrador só refaz o que foi recusado, um recorte que falhou em parte continua recortado para o resto, e colar de um cabo de ligação funciona. Além disso: Propriedades também abre com o Alt direito (AltGr), submenus fixados mantêm a seta, lugares da barra lateral e dicas das configurações seguem a troca de idioma, nenhuma dica cobre onde algo acabou de ser solto, a configuração de roda «uma tela» rola uma tela, guias Início/Configurações arrastadas mostram seu ícone, a coluna de local original da Lixeira fica ao ser alargada, imagens de fundo usam menos memória, espaço de largura total pré-visualiza, Tab pode ser um atalho, caracteres de código Alt não apitam, dicas chegam aos leitores de tela, renomear sobre fotos mostra o nome inteiro, favoritos sempre podem ser removidos do menu, a configuração Win+E tem o nome do que faz, e novos atalhos seguem as configurações de nome do Explorador.
- Uma rodada de correções: o índice de busca não se reconstrói sem parar enquanto os arquivos mudam, a prateleira mantém tudo o que é colocado nela (não importa quantos), e enviar para um servidor FTP que faz pausas não envia mais partes do arquivo duas vezes. A Lixeira pode ser ordenada por um botão Ordenar na sua barra de comandos, arrastar uma caixa de seleção funciona a partir do espaço em branco de uma linha, e seu menu de contexto desenha Recortar corretamente. O ícone da bandeja volta depois que o Explorer reinicia, uma unidade desconectada durante a conexão não deixa mais uma linha travada, e o botão de operações agora também aparece em Início, Configurações e nas outras páginas. Os tamanhos nos detalhes são tão grandes quanto o resto do texto, renomear logo depois de Selecionar tudo funciona, e a exibição de cada pasta é lembrada sem limite. Fotos HEIC, JPEG XL e raw de câmera aparecem nos ícones de pasta, os ícones próprios dos programas nas unidades de rede, um PDF que o Tetra não consegue ler mostra a miniatura feita por outro programa, e o ajudante de miniaturas inicia de um segundo jeito se o primeiro falhar. Senhas de zip também são tentadas nas páginas de código do sistema, arquivos excluídos da sincronização na nuvem não ganham mais um tique verde, e nenhum processo ajudante pode manter um arquivo aberto bloqueado.
- As imagens agora abrem no visualizador próprio do Tetra: "Abrir no Tetra" na prévia e no Quick Look abre uma janela dedicada com rotação, inversão, apresentação, faixa de miniaturas, animação GIF/WebP, zoom centrado no cursor e pré-carregamento rápido dos vizinhos. A nova página Configurações › Abrir arquivos escolhe, por tipo (PDF, Markdown, imagens incluindo RAW de câmera), se um clique duplo abre o visualizador do Tetra, o aplicativo padrão do Windows ou um programa que você nomear; o padrão mantém o comportamento atual e não muda os programas padrão do Windows.
- Correções da aceleração do visualizador de imagens após revisão adversarial: ampliar a janela não bloqueia mais a decodificação completa ao aproximar, fotos guardadas numa janela menor são melhoradas ao aparecer numa maior, aproximar durante a prévia EXIF mantém a mesma ampliação quando a foto chega, miniaturas e a decodificação completa voltam a ser exatas em vez de menores que o pedido, um cabeçalho de prévia EXIF adulterado não pode forçar uma alocação enorme e trabalho enfileirado obsoleto nunca lê um espaço reservado da nuvem sem pedir
- O visualizador de imagens ficou bem mais rápido: a prévia embutida do JPEG aparece enquanto a imagem decodifica, as fotos são decodificadas perto do tamanho da janela em vez de inteiras, muito mais vizinhos ficam decodificados (conforme a memória, os mais distantes descartados primeiro) e passar rápido não deixa decodificações de imagens puladas nem decodifica o mesmo arquivo duas vezes
- Verificação de bloqueio: o menu de contexto de um arquivo ou pasta pode listar os programas que o mantêm aberto (nome, EXE, PID, usuário, caminho bloqueado). Você pode atualizar, pesquisar de novo como administrador, encerrar uma tarefa (a linha do Tetra só fecha a visualização; processos do sistema permanecem desativados) ou, em Avançado, fechar à força só os identificadores. Encerrar e excluir pergunta primeiro e depois move os itens para a Lixeira. Se excluir ou renomear falhar porque algo o está usando, esses programas aparecem, com Cancelar e Verificar bloqueio; quando os detentores saem, a exclusão ou a renomeação original é tentada de novo.
- O Markdown agora usa a largura total por padrão, como no PoitoMark2: a configuração "Mostrar o corpo em largura total" (ligada por padrão), a tecla F7 e o botão da barra do visualizador de Markdown alternam entre largura total e o cartão centralizado de 840px. O Quick Look segue a mesma configuração.
- Markdown agora é lido exatamente como no modo de visualização do PoitoMark2, claro e escuro: os mesmos títulos com chevrons de recolhimento, listas e caixas de seleção, citações e avisos, blocos de código com etiqueta de linguagem e botão de copiar, tabelas e coluna de página. A prévia e o Quick Look mostram do mesmo jeito, e "Abrir no Tetra" abre o visualizador Markdown do Tetra com zoom, busca, seleção de texto e recarregamento automático quando o arquivo muda.
- Ctrl+roda no visualizador de Markdown agora amplia na direção certa: para cima aumenta, para baixo diminui, como em todo o Tetra.
- O canal de atualização Nightly acabou: nas Configurações restam apenas Stable e RC. Uma escolha Nightly salva passa para RC, então essas instalações continuam recebendo atualizações.
- As barras de rolagem ficaram mais fáceis de pegar: o controle é mais largo em todo o app e fica um pouco para dentro da borda, então arrastá-lo não vira mais redimensionar a janela ou o cartão do Quick Look. As janelas dos visualizadores de Markdown e PDF agora também mostram barras de rolagem. O ponteiro sobre uma barra é uma seta, não o I de texto.
- Corrigido: arquivos neste disco mostravam uma marca de nuvem nos resultados da busca em subpastas, o que também bloqueava a visualização. A marca de somente online do índice agora é conferida no próprio arquivo, como na busca em "Este Computador".
- Sair logo após abrir, fechar ou mover uma aba não perde mais essa alteração: as abas abertas ao sair são salvas como estão então e a sessão é gravada antes de o processo terminar, sem competir com um limite de encerramento de 200 ms
- Ao arrastar uma aba até a borda de um painel, agora é tingida exatamente a metade do painel onde o novo abrirá, em vez de um retângulo deslocado para a direita e para baixo
- O Tetra agora inicia por padrão nas guias da última sessão: as configurações existentes são redefinidas uma vez para "Últimas guias" (Configurações › Inicialização › Novas janelas abrem em) ao atualizar, e as predefinições da página de boas-vindas não alteram mais isso. Escolher outro início depois nas Configurações é mantido
- Nitidez do texto (Configurações › Aparência): escolha como cada letra é desenhada — Padrão, Nítida (glifos ajustados a pixels inteiros no espaçamento usual) ou Como o Explorador de Arquivos (seu ajuste e espaçamento) — e o peso do texto comum: Normal (400), Um pouco mais negrito (450) ou Médio (500). Uma frase de pré-visualização mostra a mudança na hora, incluindo os menus, sem reiniciar. Os padrões mantêm a aparência atual.
- O peso padrão do texto agora é 450 (Configurações › Aparência › Nitidez do texto): as opções são Um pouco mais fino (400), Padrão (450) e Um pouco mais negrito (500), e as configurações existentes passam uma vez para o padrão. Escolher 400 de novo depois é mantido.
- Reforço dos visualizadores de Markdown, imagem e PDF após revisão adversarial: Markdown profundamente aninhado não trava mais o analisador, o visualizador de Markdown lê com limite rígido de tamanho e mostra corretamente arquivos UTF-16 e de codificação antiga. A recarga automática não acumula trabalhos nem vaza texturas; imagens da pasta são limitadas e não podem sair dela por links. O visualizador de imagens recusa SVGs que referenciam arquivos externos, não baixa marcadores de nuvem nem mostra vizinhos ocultos ao pré-carregar, limpa uma imagem que falhou em vez de mostrar a anterior com o nome novo, limita o cache de miniaturas e ajusta panorâmicas por inteiro. O visualizador de PDF desenha uma página por vez (o zoom mais recente vence), limita texto extraído e resultados de busca, lê com limite rígido, extrai texto só ao buscar e distingue carregando, falha e sem resultados.
- Arquivos XAML agora têm prévia como texto, junto com os outros arquivos de código e projeto em formato XML (axml, csproj, props, targets, config, storyboard, xib, plist e semelhantes). Um arquivo com extensão que o Tetra não conhece também tem prévia se o conteúdo for texto puro.

## 0.4.9 (2026-12-25)

### Correções

- Compactar, extrair, ou copiar ou mover de um arquivo para um lugar onde só administradores podem escrever (`C:\`, Program Files) agora pede permissão antes de começar, em vez de falhar.
- Muitas correções e pequenas melhorias: uma atualização que precisa de direitos de administrador avisa e oferece atualizar como administrador; programas e atalhos podem ser arrastados para os favoritos; um comando pode ter várias teclas de atalho; um valor de configuração quebrado não redefine mais todas as configurações; scripts (.py, .vbs, .js...) podem ser soltos em uma pasta para rodar ali; ao extrair na própria pasta, pergunta sobre nomes já ocupados (Manter os dois, Substituir, Ignorar) em vez de ignorá-los em silêncio, e uma senha digitada depois de mudar de pasta continua extraindo onde foi pedida; resultados de busca podem ser renomeados no lugar; o Visualizador de Fotos do Windows percorre as fotos na ordem da visualização; enquanto um menu está aberto, o teclado age no menu, não na lista atrás; fixar um de dois comandos com o mesmo nome não desfixa o outro; o botão «+» diz o que faz; uma guia reaberta mantém seu histórico de Voltar e Avançar; «Nova pasta» permanece na barra de ferramentas enquanto itens estão selecionados; na Visualização rápida, Selecionar tudo pega o texto mostrado; leitores de tela leem datas como a configuração de data as mostra; o ícone de um programa ou atalho preenche seu bloco na visualização Fotos; a Lixeira diz quantos itens não puderam ser lidos; uma unidade de rede que o Windows lembra, mas não conectou, aparece como não conectada e conecta ao abrir; e um endereço sem servidor não recebe sugestões.
- As pastas mostram o próprio ícone em todo lugar, a busca de uma guia volta com a guia e a lista pode mostrar colunas de duração e taxa de bits para música e vídeo. O Quick Look passa ao próximo arquivo com as setas, o toque arrasta arquivos para outros programas e seleciona deslizando, e "Colar atalho" entra no menu da pasta. Servidores SFTP que só assinam com o antigo SHA-1 são recusados até você permiti-los, uma pasta em uma unidade que o Tetra não vê fica no Explorador e a Lixeira avisa em sua própria linha quando alguns itens não puderam ser lidos.
- Uma rodada de correções do Arke 0.15.0: vigiar uma pasta de rede não arrisca mais tela azul, um repositório cujos registros apontam para um servidor não é mais seguido até lá, configurações importadas mostram os programas que executariam antes de qualquer um ser aplicado, arquivos virtuais colados não são mais cortados em silêncio, e um arquivo de configurações, prateleira, exibições de pasta, histórico de pesquisa, sessão ou etiquetas que não pode ser lido é copiado para o lado em vez de sobrescrito — entradas de uma versão posterior são mantidas como estavam. Etiquetas alteradas logo antes de sair são salvas, Shift+Delete numa caixa de texto não chega mais à lista de arquivos, um ponto e vírgula num caminho não encerra mais um comando do Windows Terminal, Win+E volta a abrir o Explorador depois de desativar o manipulador de pastas, segurar Enter não repete mais a abertura, selecionar tudo numa prévia longa copia tudo de verdade, um zip parcial restante não para mais a próxima compressão, a árvore da barra lateral mostra suas primeiras pastas por nome, nomes de guias fixadas sobrevivem a um arrastar cancelado, colunas de lista deixam espaço para marcas de estado, e Ctrl+T tem o nome do que o botão «+» faz.
- Ao converter, agora é possível ajustar os detalhes de imagens para PDF e de páginas de PDF para imagens: várias imagens podem se tornar um único PDF (tamanho da página, orientação, ajuste, margem e qualidade), e as páginas de um PDF podem se tornar arquivos PNG, JPEG, WebP ou TIFF em até 600 dpi, com intervalo de páginas e uma pasta opcional com o nome do documento.

## 0.4.8 (2026-12-24)

### Correções

- No visualizador de PDF do Tetra, a roda do mouse agora vira as páginas (uma página ampliada primeiro rola e, ao chegar ao fim, vira a página). Ctrl+roda amplia ao redor do ponteiro, e o gesto de pinça do touchpad também amplia.
- Nomes longos nos blocos quebram letra por letra e preenchem as duas linhas. O que ainda for cortado aparece por inteiro quando o ponteiro descansa sobre ele.

## 0.4.7 (2026-12-24)

### Correções

- A pesquisa em todo o PC acompanha as mudanças sem reconstruir o índice: cada unidade tem o seu, e as alterações entram na hora. Em Configurações › Pesquisa dá para trazer de volta uma exclusão padrão ou excluir várias pastas movimentadas de uma vez.
- Os PDFs agora podem ser abertos formalmente, não apenas pré-visualizados: o painel de visualização e o Quick Look mostram os botões «Abrir no Tetra» e «Abrir no aplicativo padrão». O visualizador de PDF do Tetra vira páginas, amplia, seleciona e copia texto e localiza texto com Ctrl+F; o outro botão entrega o arquivo ao aplicativo associado a PDFs.
- Vídeos também são convertidos pelo menu de contexto: MP4, MOV, MKV e WebM para MP4, um GIF animado ou um WebP animado, ao lado do original. Shift+clique define qualidade e escala.

## 0.4.6 (2026-12-23)

### Correções

- A busca agora corresponde a uma sílaba coreana ainda em composição, as miniaturas de rede são criadas para arquivos de qualquer tamanho (incluindo documentos grandes do Office), os tamanhos de pasta contam pastas com mais de 260 caracteres e escolher de novo a coluna ordenada inverte a ordem. A busca em subpastas, os tamanhos, as miniaturas e a sessão também usam menos memória e escrevem menos no disco
- As pastas continuam abrindo no Tetra se o exe for movido ou renomeado durante a execução, e uma cópia não instalada devolve as pastas ao Explorador ao sair; renomear para um nome já usado pergunta o que fazer, caminhos longos são movidos e desfeitos corretamente, e o registro não guarda mais caminhos nem nomes de arquivos
- Muitas correções do Arke 0.14.2: as janelas reabrem onde estavam, janelas ocultas voltam a responder, popups abrem no monitor certo, Enter numa lista de configurações não trava mais, miniaturas pela rede esperam as cópias e usam uma só cópia dos decodificadores de imagem, a GPU é liberada enquanto o usuário está ausente, o clique duplo na barra de título segue a regra do sistema, uma pasta abre numa só aba, a Lixeira segue suas pastas e uma linha de status pode ser lida em voz alta
- Os arquivos recentes da Página Inicial agora têm pequenas abas: Usados recentemente, Modificados recentemente e Salvamento automático, que lista os arquivos de autorrecuperação e não salvos do Office (Excel, PowerPoint, Word) para encontrá-los facilmente
- Clique com o botão direito em uma imagem e escolha Converter para salvar um JPEG, PNG, WebP, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, QOI ou PDF ao lado do original. Shift+clique define a qualidade e a escala

## 0.4.5 (2026-12-22)

### Correções

- Quando o Tetra encontra um erro inesperado e precisa fechar, agora mostra uma caixa de diálogo com o motivo e onde os detalhes foram registrados, em vez de desaparecer em silêncio; a mensagem pode ser copiada para um relatório do problema

## 0.4.4 (2026-12-22)

### Correções

- O selo do Git/SVN para um item modificado agora é um círculo âmbar com um lápis em vez de um ponto de exclamação vermelho, que parecia um erro; o vermelho e o ponto de exclamação ficam apenas para itens ausentes e em conflito

## 0.4.3 (2026-12-22)

### Correções

- Arquivos locais com o atributo offline não aparecem mais como somente online na busca em todo o PC (e a pré-visualização volta a funcionar): esse bit sozinho não cria um espaço reservado na nuvem, ele só conta com um ponto de reanálise ao lado, e os resultados conferem a marca no arquivo como ele está agora

## 0.4.2 (2026-12-21)

### Correções

- As visualizações de PDF são desenhadas no aplicativo. O texto de um PDF pode ser selecionado e copiado, e Ctrl+F o localiza enquanto um PDF está na tela.
- Os selos do Git e do SVN não ficam mais desatualizados: uma alteração feita enquanto os estados eram lidos (ou um conflito resolvido em outro cliente) podia deixar o selo antigo, como × em um item que agora está apenas modificado ou adicionado

## 0.4.1 (2026-12-21)

### Correções

- Definir arquivos do OneDrive como “Sempre manter neste dispositivo” (ou liberar espaço) agora atualiza a marca de nuvem na lista sem pressionar F5
- Abrir vários arquivos de pastas diferentes de uma vez, como resultados de pesquisa, agora os entrega juntos ao programa, para que um reprodutor os receba como uma única lista em vez de um após o outro (#1979)
- Itens de “Enviar para”, como “Dispositivo Bluetooth”, “Destinatário de email” e atalhos próprios de aplicativos, agora fazem seu trabalho em vez de não fazer nada (#1877)
- Excluir, mover ou copiar dezenas de milhares de arquivos não congela mais o Tetra por segundos ao terminar (8 s para 20.000 arquivos), e a operação em si termina mais cedo
- Um servidor WebDAV atrás de um proxy reverso não lista mais sua própria pasta como um item dentro dela, um servidor que recusa uma solicitação não diz mais “existe um item com o mesmo nome” e o log não mostra mais o nome de usuário no endereço de um local (#1991)
- Arquivos excluídos agora aparecem de imediato em uma guia aberta da Lixeira, mesmo enquanto ela ainda está carregando (#1881)
- A barra de progresso de uma exclusão permanente agora continua até o fim em vez de parar no meio de uma pasta grande
- Servidores FTP que não precisam de login e saúdam a conexão com “230 Ready!” agora se conectam em vez de falhar com um erro do servidor (#2071)
- Copiar um arquivo novo para um servidor FTP que responde de forma estranha sobre nomes inexistentes não falha mais com “um item com esse nome apareceu entretanto” (#2074)
- Pastas em um servidor WebDAV que responde a um endereço de pasta sem a barra final com um redirecionamento podem ser abertas, movidas e excluídas novamente (#2094)
- Uma imagem de disco ejetada de um programa de unidade virtual não deixa mais sua letra de unidade na barra lateral e na tela inicial (#2111)
- Quando Win+E abre o Explorador de Arquivos porque um programa executado como administrador, como um jogo, está na frente, o relatório de problemas agora diz isso (#1915)
- Arquivos colados de outro computador por uma ferramenta de compartilhamento de teclado e mouse agora dizem à ferramenta que foram colados, como faz o Explorador de Arquivos, e Cancelar para uma colagem que ainda espera a ferramenta (#1705)
- Área de Trabalho, Downloads e as outras pastas de usuário que você moveu para outra unidade mantêm seus nomes e ícones na lista, na barra de caminho e nos títulos das guias (#1820)
- Nomes de itens de arquivo compactado com quebras de linha ou outros caracteres de controle são mostrados em uma linha na pré-visualização, em vez de quebrar o layout
- As janelas da cesta de arquivos e de monitoramento de pastas agora abrem centralizadas no monitor onde o Tetra está
- Arquivos copiados no Tetra não fazem mais outros programas esperarem na área de transferência depois que as janelas do Tetra são fechadas, o que podia impedir copiar arquivos de uma sessão de Área de Trabalho Remota
- Arrastar um retângulo de seleção com Ctrl agora inverte a seleção dos itens alcançados, como no Explorer, em vez de apenas adicioná-los
- Uma unidade de rede mapeada que não está conectada volta a ser listada seja qual for o programa que a fornece (como uma unidade SSHFS), como no Explorador de Arquivos, e abri-la a reconecta
- Ejetar uma unidade de disco agora diz que o disco foi ejetado em vez de "pode ser removido com segurança"
- Mostrar um backup de configurações exportado agora abre a pasta em uma nova guia (ou traz a guia existente para a frente) e mantém as Configurações abertas
- Abrir novamente um atalho de pasta de fora do Tetra agora traz para a frente a guia que já mostra o destino, em vez de abrir uma nova guia a cada vez
- A árvore de pastas agora também segue a pasta aberta em uma unidade mapeada exibida em Rede, depois que a unidade é carregada
- Com o clique simples ativado, apontar para um de vários arquivos selecionados não reduz mais a seleção a ele, então você pode arrastar todos juntos
- Pressione F1 ou escolha Ajuda no menu de engrenagem para abrir a nova ajuda em HTML, com índice e capturas
- A janela de candidatos do método de entrada aparece ao lado do texto digitado em cada caixa de texto, incluindo a de renomear na lista de arquivos, e o método de entrada permanece ligado em uma caixa de texto enquanto ela tem o teclado
- A pesquisa em todo o computador continua funcionando com um serviço de pesquisa instalado mais antigo: o Tetra e o serviço agora combinam uma versão do protocolo em vez de desconectar quando diferem
- A pesquisa em todo o computador não fica mais em "atualizando" quando uma unidade demora demais para responder enquanto suas alterações começam a ser monitoradas
- Copiar arquivos cujo caminho tem mais de 260 caracteres não falha mais com “caminho muito longo” em unidades onde o Tetra não usa sua cópia rápida
- "Abrir em nova guia" em um menu agora abre a guia atrás da atual, como Ctrl+clique, em vez de mudar para ela
- Nas Propriedades de uma pasta, Tab agora alcança a barra de "para onde vai o espaço" e cada uma das maiores pastas, e um leitor de tela as lê
- Excluir na Visualização Rápida agora sempre avança para o próximo item (ou o anterior no fim), em vez de fechar
- Pinçar no touchpad agora amplia as imagens da Visualização Rápida suavemente, em vez de em etapas
- Em uma janela estreita, as colunas da Lixeira não espremem mais a coluna Nome; a coluna de local original fica oculta até haver espaço para as duas
- Os cantos superiores da janela são mais fáceis de pegar ao redimensioná-la
- As pesquisas salvas (`.search-ms`), como as da pasta Saved Searches do Phone Link, agora abrem do mesmo jeito que no Explorador de Arquivos, em vez de falhar ao listar no Tetra
- Pressionar duas vezes rapidamente o botão lateral de voltar ou avançar do mouse agora avança um passo por pressão, em vez de três passos para duas pressões
- O tamanho em disco de uma pasta agora corresponde às Propriedades do Windows para arquivos compactados pelo Windows (Compact OS) e para arquivos compactados contados a partir da tabela de arquivos da unidade
- O tamanho em disco de uma pasta nas Propriedades agora conta arquivos compactados como armazenados mesmo com a pesquisa em todo o computador ativada: a primeira resposta aparece na hora e o tamanho é corrigido um instante depois, se for diferente
- O canal de atualização estável não oferece mais versões preliminares, mesmo quando a versão não tem sufixo de versão preliminar
- Uma atualização que falha no meio, por exemplo quando um programa de segurança leva a nova versão, não deixa mais o arquivo do programa do Tetra faltando, o que fazia o Explorador responder a cada pasta com “Classe não registrada”
- Win+E, pastas de outros aplicativos e iniciar o Tetra novamente não alternam mais para uma janela do Tetra em outra área de trabalho virtual: usam uma janela na área atual ou abrem uma nova lá
- A pesquisa neste computador não indexa mais sozinha unidades WebDAV (como uma biblioteca do SharePoint), então elas param de desconectar; você ainda pode adicionar uma à pesquisa manualmente
- Fechar uma janela libera seus gráficos, gestos do touchpad e suporte a leitor de tela enquanto a janela ainda existe, na ordem que o Windows espera, o que provavelmente era o que às vezes deixava o Tetra sem resposta depois de fechar sua última janela; se acontecer de novo, o registro diz em qual etapa
- O zoom com Ctrl+roda e com pinça agora passa pela exibição Lista entre Detalhes e os tamanhos de ícone, em vez de pular direto para ícones pequenos

## 0.4.0 (2026-12-20)

### Novos recursos

- Arquivos compactados (zip, 7z, rar, tar e semelhantes) abrem como pastas: um clique duplo entra neles, a menos que outro programa seja o padrão do tipo, e "Abrir como pasta" no menu sempre entra (#515)
- `tetra.exe pack.zip` e um tipo que abre com o Tetra entram no arquivo compactado e, com "Abrir pastas no Tetra" ligado, um arquivo que outro programa abre como pasta também (#1063)
- Dentro de um zip, a exibição de detalhes também mostra o tamanho compactado e a proporção de cada arquivo, e em qualquer arquivo compactado um cadeado marca o que precisa da senha (#515)
- Dentro de um arquivo compactado, Propriedades mostra o tamanho compactado, o método e a soma de verificação, e "Extrair" na barra de ferramentas e no menu extrai tudo ao lado do arquivo (#515)
- Um zip pode ser alterado como uma pasta: colar nele, soltar arquivos dentro ou direto no ícone, mover itens para fora, renomear, excluir e criar novas pastas, com Ctrl+Z para desfazer. O zip antigo só é substituído quando o novo está completo (#515) (#1490)
- Adicione um servidor FTP como local de rede: navegue, copie arquivos, crie pastas, renomeie e exclua, com nomes em UTF-8 ou GBK; o Tetra pergunta antes de enviar a senha e os arquivos sem criptografia (#1169)
- Arquivos extraídos de um arquivo compactado baixado mantêm a marca de download, como no Explorador de Arquivos, então o Windows continua perguntando antes de executar um programa dele
- Arquivos e pastas agora podem ser copiados e movidos para celulares, leitores de e-books e outros dispositivos conectados por USB, colando ou soltando, como no Explorador de Arquivos (#737, #913)
- Em um celular ou outro dispositivo, arquivos e pastas podem ser excluídos (para sempre, após perguntar), renomeados e movidos entre suas pastas, e novas pastas podem ser criadas, na medida em que o dispositivo permite (#737, #607)
- Um dispositivo no qual não é possível escrever, como um iPhone, uma câmera ou um cartão de memória bloqueado, não aceita mais uma soltura só para falhar depois: os menus não oferecem o que ele não pode fazer, e soltar sobre ele avisa na hora (#737)
- Uma cópia para um dispositivo sem espaço livre suficiente é recusada antes de começar, um arquivo movido só sai do lugar quando sua cópia está completa, e um arquivo cortado no meio (cancelado, cabo retirado, tela bloqueada) é removido do dispositivo, ou nomeado quando isso não é possível (#737)

### Correções

- Um arquivo compactado aberto como pasta tem o mesmo ícone na guia, nos favoritos, no Início e na barra de caminho que na lista de arquivos
- Um arquivo dentro de um arquivo compactado que duas coisas pedem ao mesmo tempo é retirado uma vez, não duas
- Uma cópia entre as pastas de um celular aparece na hora, e uma movimentação que um celular recusa avisa isso em vez de parecer concluída
- Excluir uma pasta ou arquivo criado com o Tetra em um celular não deixa mais o celular sem responder por minutos
- Um endereço FTP digitado na barra de endereços com a senha, como `ftp://user:password@host`, entra com ela, como o Explorador de Arquivos; a senha vale só para esta sessão e nunca aparece no caminho, nas guias ou no histórico (#1169)
- Soltar arquivos sobre uma pasta ou zip na barra de favoritos os coloca dentro dele; só soltar nas bordas adiciona uma pasta aos favoritos ao lado

## 0.3.0 (2026-12-19)

### Novos recursos

- Uma pasta dentro de uma pasta agrupada não é mais agrupada por isso: o agrupamento agora pertence à pasta onde foi definido, enquanto a exibição e a classificação continuam sendo herdadas (#478)

### Correções

- Pesquisar texto que começa com dígitos, como `1080p`, também encontra nomes com uma letra maiúscula depois, como `1080P` (#1364)
- Um vídeo gravado na vertical agora mostra na prévia o tamanho que você vê (1080 × 1920), não o tamanho horizontal em que está salvo
- Os botões de minimizar, maximizar e fechar do Windows não aparecem mais sobre os do Tetra quando uma ferramenta estende a moldura para dentro da janela
- Com "Expandir até a pasta aberta" ligado, a árvore em Este Computador abre até a pasta atual mesmo quando ela é um favorito, e o favorito continua sendo a linha marcada (#1486)
- Pastas grandes abrem mais rápido: os arquivos são lidos em blocos maiores e listados enquanto a janela ainda está sendo criada, então uma pasta aberta de outro programa, ou ao iniciar o Tetra com ela, mostra os arquivos mais cedo
- Os primeiros menus de contexto após uma atualização, uma reinicialização ou fechar o Tetra não demoram mais para mostrar os itens de outros programas: o que foi aprendido é mantido (#726)
- As janelas da última sessão que voltam atrás de outra são preenchidas pelo conteúdo, sem faixa vazia à direita e embaixo (#1756)
- Depois de uma atualização ou reinício, as janelas da última sessão voltam na ordem da barra de tarefas e empilhadas como estavam, a última usada na frente (#1730)
- A Página inicial, aberta em um lado de uma guia dividida, ocupa só esse lado, e a pasta do outro lado continua visível (#1031)
- Fechar uma divisão criada arrastando uma guia sobre outra devolve as duas guias, cada uma com sua fixação e seu nome; uma divisão criada com o botão continua mantendo só o lado em uso (#1300)
- As guias mostram o ícone personalizado de uma pasta, como os favoritos da barra lateral (#1176)
- Uma pasta fixada no Acesso rápido por "Mais opções" aparece na hora na barra lateral, sem reativar a janela (#1735)
- Uma unidade que o Windows não consegue ler, como um pen drive danificado ou não formatado, é listada com as outras unidades, e ao abri-la o motivo é mostrado, com Tentar de novo e Formatar (#1516)
- Uma atualização não traz mais de volta um atalho da área de trabalho ou do menu Iniciar que você excluiu ou moveu (#1712)
- Na caixa de renomear sob um ícone, que quebra nomes longos em várias linhas, Shift+Cima e Shift+Baixo selecionam linha a linha, e Home e End vão ao início e ao fim da linha (#1593)
- Arquivos arrastados da lista remota de um programa FTP ou SFTP são baixados para a pasta onde você os solta, em vez de o programa dizer que não sabe onde foram soltos (#699, #1373, #1615)
- Quando as guias laterais rolam, o espaço vazio abaixo delas não tira mais lugar da última guia (#1631)
- O relatório de problema também oculta os nomes de um segundo caminho na mesma linha de log (#1646)
- Corrigido um telefone que podia continuar ausente em Este Computador depois de ser desconectado e conectado de novo (#1713)
- Um arquivo compactado agora é aberto conforme o que seu conteúdo diz, então um tar compactado chamado `.tar` ou um zip com a extensão errada não falha mais como danificado
- Quando duas cópias rodam ao mesmo tempo e a posterior termina primeiro, seu cartão de progresso não fica mais no canto com "concluído" e Cancelar; ele volta para a cópia ainda em andamento
- Um anexo de e-mail ou outro arquivo arrastado de uma página da web no navegador é salvo como esse arquivo, e não como um link, e aparece como uma cópia que você pode cancelar enquanto o navegador baixa
- Um comando fixado de outro programa que não se aplica a este item fica no seu lugar no menu de contexto, em cinza, em vez de sumir e mover as linhas abaixo (#1431)
- Na fileira de ícones do menu de contexto, os rótulos sob os ícones mantêm distância das bordas e terminam em "…" em vez de tocá-las em idiomas com palavras longas
- Ao compactar arquivos com o mesmo nome e extensões diferentes, como `trip.docx` e `trip.pdf`, o zip leva o nome deles em vez do da pasta
- Copiar um arquivo de 256 MB ou mais para uma unidade redirecionada pela Área de Trabalho Remota funciona, em vez de falhar com "O parâmetro está incorreto" (#1804)
- Abrir \\tsclient em uma sessão da Área de Trabalho Remota lista as unidades redirecionadas do seu próprio computador, em vez de falhar com "O endereço de rede é inválido" (#1804)
- Uma unidade desmontada por outro programa, como armazenamento em nuvem montado como disco ou uma imagem de disco ejetada, sai da Página inicial, da barra lateral e das guias abertas, em vez de ficar até o Tetra reiniciar (#1782)
- Segurar a barra de espaço não abre e fecha a Visualização rápida repetidamente: só o pressionar em si faz isso (#1801)
- Em uma exibição dividida, Ctrl+roda e pinçar sobre a parte da Visualização rápida que fica sobre o outro lado agora ampliam a prévia, não a lista de arquivos do outro lado atrás dela (#1802)
- As dicas e indicações que nomeiam uma tecla (Voltar, Avançar, Acima, Atualizar, busca, caixa de caminho, botões de exibição, aviso de itens ocultos da barra de status e mais) mostram a tecla que você deu ao comando e a omitem se você a apagou (#1778)
- Num Windows sem seu componente PDF, a prévia de PDF diz isso em vez de afirmar que o arquivo pode estar protegido ou danificado, e as miniaturas de PDF param de pedi-lo (#1729)
- Uma pasta do Windows que sua conta não pode abrir não diz mais que o Explorador de Arquivos também não pode abri-la (#1718)
- Arquivos soltos sobre um atalho para uma pasta agora são movidos ou copiados para dentro dessa pasta, como no Explorador de Arquivos, em vez de apenas abri-la (#1786)
- A letra da unidade em "Adicionar um local de rede" é escolhida num menu suspenso em vez de duas fileiras de botões
- A seta de atalho parece igual em cada item: na miniatura de uma imagem e em links simbólicos ela agora também é a seta azul do Windows, como nos atalhos ao lado
- Uma guia numa unidade ou compartilhamento de rede mostra o ícone da unidade em vez de uma pasta, e também os locais recentes da barra de caminho e os menus Voltar e Avançar
- O painel de prévia mostra ao lado do nome de um atalho o ícone dele mesmo, não um globo
- No Windows 10, escolher um aplicativo para abrir um arquivo oferece "Sempre usar este aplicativo" (#1004), e "Alterar…" em Propriedades lista os aplicativos em vez de apontar para Configurações (#1019)
- Com "Abrir pastas no Tetra" ligado, "Abrir em nova janela" do Explorador de Arquivos abre na hora uma nova janela do Tetra, sem uma janela do Explorador antes (#1528)
- Numa janela estreita, os nomes e descrições em Configurações continuam legíveis em vez de quebrar a cada letra; a lista ou o botão ao lado fica mais curto (#1825)
- Agrupadas por nome, as pastas agora vão com os arquivos para os grupos das suas letras; ligue "Pastas como grupo próprio" para mantê-las separadas. Essa opção fica cinza onde não faz diferença (#1814)
- Uma pasta aberta pelo menu Iniciar vem para a frente; o Iniciar não fica mais aberto sobre o Tetra (#1824)
- Um link simbólico para um arquivo mostra o ícone ou a miniatura do destino, com a seta de atalho, em vez de uma página em branco (#1854)
- No Windows 11, "Alterar…" em Propriedades volta a listar os aplicativos em vez de só apontar para Configurações (#1865)
- A dica e o destaque de um botão não ficam mais para trás quando o ponteiro salta direto para fora da janela
- Um telefone aparece com o próprio nome na guia e na barra de caminho, e um que não responde diz o que fazer
- Quando uma pasta aberta da Página inicial não pode ser aberta, a Página inicial fica, em vez de dar lugar a outra pasta
- Arquivos copiados de um telefone ou de um servidor voltam a colar, em vez de falhar com "Interface não suportada"
- Uma pasta do telefone com centenas de itens abre muitas vezes mais rápido
- Colar milhares de arquivos recortados no Tetra não falha mais com "a área de transferência está em uso por outro programa", e outros programas não esperam mais pela área de transferência depois de uma cópia ou recorte assim
- Mudar uma pasta para Fotos ou Ícones usa o tamanho padrão em Configurações › Navegação, a menos que a pasta tenha um tamanho próprio (#1737)
- Em uma guia dividida, a Página inicial na barra lateral abre no lado em que você está, mesmo que o outro lado já mostre a Página inicial (#1031)
- Excluir ou mover uma pasta grande ficou mais rápido: o tamanho dela não é mais calculado de novo e de novo enquanto ela esvazia
- No Windows 10, extrair ou listar um tar compactado ou um RAR podia deixar arquivos de fora sem avisar quando o PC estava ocupado
- Y volta a confirmar uma exclusão permanente, um novo tamanho de ícone padrão chega às pastas de imagens, "Novo documento de texto" mostra sua tecla e os textos que nomeiam uma tecla mostram a que você deu ao comando. Um atalho que mostra a miniatura do seu destino volta a ter a seta de atalho.
- O Tetra não trava mais quando um programa que lê a tela pergunta sobre uma janela que acabou de fechar, por exemplo após extrair arquivos
- Enquanto uma caixa de diálogo está aberta sobre um painel (nomes já em uso, uma confirmação), as teclas do painel como Ctrl+L, F5 ou Ctrl+V não chegam mais ao painel atrás dela
- Quando alguns dos itens que você exclui não cabem na Lixeira, o Tetra agora pergunta antes de mover qualquer coisa, então Cancelar deixa todos onde estão
- Quando um arquivo não pode ser lido em um zip, a mensagem agora o nomeia em vez de apenas contar os ignorados

## 0.2.8 (2026-12-18)

### Correções

- Adicionar um favorito com Ctrl+D não adiciona mais Área de Trabalho, Downloads, Documentos, Imagens, Música e Vídeos à barra de favoritos

## 0.2.7 (2026-12-17)

### Correções

- Ctrl+D agora adiciona a seleção (ou a pasta exibida) aos favoritos, como no Chrome, em vez de excluir; Delete continua movendo para a Lixeira

## 0.2.6 (2026-12-17)

### Correções

- No menu da engrenagem, Tema, Cor de destaque, Posição das guias e Posição da barra de favoritos agora abrem como submenus ao pausar o ponteiro, em vez de substituir o menu no clique
- Com a barra de favoritos à direita, o selo de atualização não empurra mais a caixa de pesquisa das Configurações para além do fim da linha de título, onde sua extremidade era cortada

## 0.2.5 (2026-12-17)

### Correções

- Os botões de divisão (abrir um painel à direita / abaixo) saíram da barra de ferramentas e agora ficam fixos à direita da caixa de pesquisa; não aparecem mais no editor da barra
- Os selos do Git e do SVN agora aparecem em cada item: nomes com caracteres não ASCII (como o japonês) e itens do SVN não versionados ficavam sem o seu, e repositórios grandes perdiam os selos de sem alterações

## 0.2.4 (2026-12-17)

### Correções

- A busca de guias (Ctrl+Shift+A) agora lista todas as guias abertas e fechadas recentemente; a lista rola em vez de parar em dez

## 0.2.3 (2026-12-17)

### Correções

- O programa antigo deixado ao lado do Tetra após uma atualização (`tetra.exe.old`) agora é excluído assim que nada estiver sendo executado a partir dele, em vez de ficar até a próxima reinicialização
- O botão «Agrupar por» da barra de ferramentas saiu; o agrupamento é definido nas opções de ordenação, pelo mesmo critério da ordenação
- As guias na parte superior agora são dimensionadas pelo nome e pelos botões, entre uma largura mínima e uma máxima

## 0.2.2 (2026-12-17)

### Novos recursos

- Ctrl+Shift+A pesquisa guias abertas e fechadas recentemente: digite para filtrar, Enter alterna para uma aberta ou reabre uma fechada. Colocar na cesta de arquivos não tem mais atalho padrão. Um botão de pesquisa de guias fica antes das guias nos dois layouts
- O estado das cópias de trabalho do Git e do SVN agora aparece como selo após o nome, como no OneDrive: marca verde sem alterações, marca vermelha modificado, mais azul adicionado e interrogação cinza não rastreado. Uma pasta mostra o pior estado dentro dela. A leitura é feita pelo próprio comando git/svn, em segundo plano e só em pastas locais

### Correções

- A fonte da interface voltou a ser a Pretendard JP incluída no aplicativo: uma fonte salva com esse nome não é mais substituída pela fonte do sistema em um computador sem o arquivo da fonte, e as Configurações mostram o padrão como "Padrão (Pretendard JP)"
- A linha integrada da barra agora é Nova pasta, Novo arquivo, Copiar, Colar, Recortar, Renomear, Excluir, Copiar caminho, Abrir terminal, Ordenar, Exibir, Árvore de pastas, Visualizar e os botões de dividir. A paleta do editor também oferece Abrir a cesta de arquivos, Monitorar pasta e Agrupar; Novo arquivo de texto sai da barra. Uma guia vertical bloqueada mantém o mesmo tamanho, e adicionar ou remover do Acesso rápido é relido após o Windows aplicar
- A marca da Tetra no canto superior esquerdo ficou um pouco menor e agora tem o nome Tetra ao lado, e a coluna vertical de guias não tem mais um botão que a reduz a ícones. Um recolhimento salvo é ignorado, então a coluna continua aberta com os nomes

## 0.2.1 (2026-12-16)

### Correções

- As correções do Arke v0.13.1 e v0.13.2 foram incorporadas: muitas correções de perda de dados, travamentos e menus, várias pastas abrem em guias ou janelas pelo menu, e leitores de tela leem as linhas de forma mais completa. Com a barra de favoritos à direita, o selo de atualização fica à esquerda da caixa de busca, sem empurrar os botões da janela
- A página inicial agora também mostra as seções Acesso rápido e Este computador, como a barra de favoritos
- Uma guia bloqueada agora apenas permanece aberta: ela não mantém mais sua pasta, então subir para a pasta pai, voltar e avançar e qualquer outra navegação acontecem no lugar, em vez de abrir uma nova guia
- As pastas fixadas no Acesso rápido do Explorador de Arquivos não são mais copiadas para os seus favoritos, onde apareciam duas vezes ao lado da seção Acesso rápido; as cópias já existentes são removidas, e os grupos e favoritos que você mesmo adicionou permanecem

## 0.2.0 (2026-12-15)

### Novos recursos

- O Tetra agora inclui o Arke 0.13.0: tipos de arquivo comuns têm ícones próprios, uma exibição em lista (Ctrl+Shift+5) coloca centenas de arquivos em poucas telas, cada pasta lembra sua exibição, ordenação, agrupamento e colunas, cópias em rede são muito mais rápidas e qualquer cópia pode ser pausada, uma unidade BitLocker bloqueada oferece Desbloquear, uma pasta sem permissão oferece “Obter acesso permanentemente…”, redirecionamentos WebDAV para outro servidor perguntam antes e nunca enviam suas credenciais, e a interface também está em tailandês. Os recursos próprios do Tetra (quatro painéis, posições da barra de favoritos, linha de título em largura total, editor da barra de ferramentas, cesta de arquivos, renomeação em lote e etiquetas) permanecem inalterados.
- A barra de favoritos tem um grupo Rede para unidades mapeadas, compartilhamentos e locais remotos salvos. O Este PC lista a pasta do usuário, o armazenamento em nuvem, as unidades locais, o WSL, os telefones e a Lixeira. O menu de um grupo pode ficar com o dobro da altura.
- Ctrl+Alt+G, enquanto uma caixa de diálogo Abrir ou Salvar de outro aplicativo está em primeiro plano, lista as pastas abertas no Tetra. Escolha uma e essa caixa de diálogo a abrirá. A tecla só é registrada nesse momento, portanto permanece livre em todos os outros lugares. Desative-a em Configurações › Geral ou altere a tecla em Atalhos de teclado.
- Um programa, atalho ou arquivo de ícone na barra de favoritos e em Gerenciar favoritos mostra o próprio ícone do Windows.
- Passar o mouse sobre uma pasta ou arquivo favorito agora mostra seu caminho absoluto em uma dica de ferramenta abaixo dele, e clicar com o botão direito em uma linha do gerenciador de favoritos abre o mesmo menu que seu botão ….
- A barra de favoritos diferencia grupos, pastas e arquivos: os grupos mostram um ícone de pilha de cartões com a seta da lista suspensa, as pastas mostram o mesmo ícone amarelo de pasta da lista de arquivos, e os arquivos mostram o mesmo ícone da lista de arquivos; a lista suspensa do grupo usa os mesmos ícones.
- Novo grupo e Renomear na barra de favoritos agora abrem Gerenciar favoritos com o nome pronto para digitar, em vez de usar o campo de entrada defeituoso da própria barra. O que era chamado de "Bookmarks" agora se chama "Favoritos" em todo o aplicativo, acompanhando o Explorador de Arquivos; a barra de favoritos mantém sua posição e seus grupos salvos.
- Um botão de estrela no início da barra de favoritos abre Gerenciar favoritos.
- Os favoritos agora são uma única lista: adicionar uma pasta a partir de uma guia, do painel de pastas, das Propriedades ou do popup de favoritos a coloca no mesmo lugar, e seus favoritos existentes da Página inicial são mesclados sem duplicatas. A Página inicial mostra os favoritos em seções — primeiro os sem grupo, depois cada grupo sob seu nome — e um grupo fechado na barra de favoritos também fica fechado na Página inicial.
- Uma coluna de árvore de pastas pode ser exibida ao lado dos painéis (Ctrl+Shift+E ou Configurações › Barra lateral e Início). Como o painel de navegação do Explorador de Arquivos, ela acompanha a pasta do painel ativo, expande as pastas até ela e abre uma pasta no painel ativo ao ser clicada. Arraste sua borda para redimensioná-la ou clique duas vezes na borda para restaurar a largura padrão.
- Ctrl+Alt+N cria um novo arquivo de texto na pasta que você está visualizando e começa a renomeá-lo, com o nome selecionado e a extensão mantida como está. O mesmo comando está no menu Novo da pasta e em Atalhos de teclado, onde as teclas podem ser alteradas.
- Reiniciar abre a última sessão: guias, layout dos painéis, guia e painel selecionados, cor e bloqueio da guia e a exibição de cada painel. Uma pasta que não existe mais abre a pasta existente mais próxima acima dela ou Início. Um arquivo de configurações antigo que ainda indica home, o padrão anterior, é alterado para a última sessão uma única vez. Uma janela é o padrão: Ctrl+N, Abrir em nova janela e pastas de outros aplicativos são abertos como guias, e várias janelas salvas retornam como uma só. Permita várias janelas em Configurações para ter uma janela para cada.
- Na primeira execução, cinco marcas padrão são criadas (Importante, Trabalho, Pessoal, Concluído, Arquivo), inclusive em um perfil existente sem marcas; excluí-las não as traz de volta. A caixa de pesquisa encontra arquivos marcados com `tag:name`, e clicar com o botão direito no símbolo do Tetra na linha de título não mostra mais um menu vazio.
- Uma marca pode ser excluída pelo menu de marcas, o que a remove de todos os arquivos. A caixa de pesquisa aceita `tag:name`, e a coluna Marcas pode ser classificada.
- No painel de pesquisa, as marcas podem ser escolhidas como fichas para encontrar arquivos com todas elas (o mesmo que digitar `tag:name`). Em Configurações › Geral › Dados das configurações, as marcas podem ser redefinidas para as cinco padrão: um arquivo mantém uma marca padrão que já tenha e todas as outras são excluídas.
- O editor da barra agora mostra a fileira como a barra de título — ícones em uma linha — sobre uma grade dos botões que podem entrar. Arraste um ícone para a barra para adicioná-lo, ao longo da barra para movê-lo (um marcador mostra o espaço onde ele vai cair) e para fora da barra para removê-lo; não há botões × nem +. As alterações valem ao clicar em Concluir, e Esc as descarta. "Usar o conjunto padrão" pergunta antes.
- Novidades, o instalador e a descrição do serviço de pesquisa agora estão disponíveis em todos os dez idiomas da interface: as notas de versão são traduzidas para japonês e coreano (os outros idiomas mantêm itens em inglês sob seus próprios títulos até que sejam traduzidos), a Instalação oferece japonês, coreano, alemão, espanhol, francês, português do Brasil e russo, e a descrição do serviço Tetra Index é gravada no idioma que o Tetra estava usando quando o serviço foi instalado

### Correções

- O cabeçalho das guias verticais mostra o logotipo do Tetra em vez do texto Guias, e seus botões de espaços de trabalho e de guias na parte superior foram movidos para os menus e para a faixa superior. Um novo botão de alternância no cabeçalho recolhe a coluna de guias verticais para uma faixa estreita de ícones de guias (com a guia ativa, as guias fixadas e as dicas de ferramenta) e a expande novamente; a escolha é lembrada. A coluna de guias também mantém a largura para a qual você a arrastou.
- O título da janela agora termina em "- Tetra". O botão Novo arquivo da barra de título usa um ícone de arquivo vazio em vez de um sinal de adição. A coluna Tipo começa oculta e as extensões de nome de arquivo começam visíveis; os arquivos de configuração existentes recebem esses novos padrões uma vez e, depois disso, mantêm suas escolhas. A guia vertical selecionada não tem mais uma barra colorida à esquerda, e a barra de favoritos não tem borda inferior.
- As visualizações de PDF não correm mais o risco de travar o Tetra ao fechar
- Passar o mouse sobre a barra de endereços mostra o caminho completo abaixo dela. O número de painéis de uma guia dividida aparece como um discreto selo cinza, e uma guia colorida fica mais escura e com texto branco quando selecionada. As novas marcas permitem escolher uma cor em uma fileira de amostras e mostram o selo que será criado. As datas usam yyyy/MM/dd HH:mm por padrão. Space abre o Quick Look, e Personalizar barra de ferramentas fica no menu da barra de título.
- As novidades agora podem ser lidas nos dez idiomas: os changelogs em alemão, espanhol, francês, português brasileiro e russo estão totalmente traduzidos, em vez de recorrerem ao inglês, e toda alteração futura precisa ser traduzida para os outros nove idiomas antes de uma versão. A data de captura de uma foto na visualização e em Propriedades segue a ordem de data do idioma da interface, e as porcentagens (zoom, escala da interface, opacidade do plano de fundo) usam o espaço francês antes de %.
- O Tetra agora inclui o Arke 0.12.3: as senhas salvas são restritas por local (esquema, usuário, host e porta), e as senhas existentes vinculadas apenas ao host são adotadas; os redirecionamentos de WebDAV não vazam mais credenciais; a extração de arquivos compactados para antes de encher a unidade; as atualizações verificam novamente a assinatura antes de instalar; um Tetra executado como administrador ao lado de uma área de trabalho normal mostra um escudo na linha de título; e o instalador reinicia o Tetra por meio do shell da área de trabalho. Os recursos próprios do Tetra (quatro painéis, barra de favoritos, editor da barra de ferramentas, cesta de arquivos, renomeação em lote) permanecem inalterados.
- Correções ao renomear em lote: o interruptor "Adicionar números" volta a funcionar com o padrão `{name}`. Nomes que já têm o número certo ficam como estão, em vez de serem renumerados. `{name}.{ext}` não adiciona mais um ponto no final de pastas nem de arquivos sem extensão, e um arquivo sem alterações não é mais marcado como duplicado quando outro tenta ficar com o nome dele.
- A janela de renomear em lote foi redesenhada em torno de cartões por etapas (padrão de nome com tokens clicáveis e predefinições, localizar e substituir, numeração, opções) e uma tabela de prévia que destaca o que mudou e mostra o status de cada linha com um selo; "Aplicar as linhas sem problema" só aparece quando há um problema.
- Em Gerenciar favoritos, clicar em um espaço vazio agora fecha o menu de contexto da linha, como nos outros menus. Os menus de excedente e de cor da guia da barra de título fecham da mesma forma.
- A barra de favoritos agora pode ser colocada, além de na parte superior, como uma coluna de árvore vertical à esquerda (ao lado das guias verticais) ou à direita (na borda da janela). Escolha a posição em Configurações › Barra lateral e início; a coluna pode ser redimensionada e os grupos expandidos ou recolhidos são lembrados.
- A barra de título agora ocupa toda a largura da janela, acima das colunas laterais: com a árvore de favoritos à esquerda, o logotipo do Tetra fica sobre ela; à direita, ficam sobre ela a engrenagem de Configurações e os botões da janela. As guias verticais começam logo abaixo da barra de título, alinhadas ao topo do conteúdo ao lado.
- A coluna de árvore de favoritos à direita não mostra mais uma linha na borda voltada aos painéis. A borda tem a cor de fundo da própria coluna em repouso e só acende sob o ponteiro ou ao arrastar para redimensionar. À esquerda, a linha fina clara permanece.
- A coluna da árvore de favoritos não pode mais ficar mais estreita que 148px, a largura exata da engrenagem de Configurações e dos botões de janela sobre uma árvore à direita.
- A coluna de árvore de favoritos à esquerda ou à direita agora é mais estreita por padrão (180 px em vez de 220). Uma largura ajustada por você é mantida.
- No tema claro, o fundo do painel de pastas agora é um branco mais brilhante com o material Mica, quase tão brilhante quanto com o material Sólido, em vez do tom mais acinzentado que aparecia através dele.
- Alt+Z não executa mais programas da área de transferência: um programa, script ou atalho copiado abre a própria pasta com o arquivo selecionado, em vez de executá-lo. A API de integração agora executa apenas uma lista de permissões de comandos de navegação e exibição; terminais (incluindo o terminal de administrador), abertura da seleção, comandos da área de transferência, renomeação e fechamento de guias ou painéis são recusados.
- No tema escuro, uma guia colorida não selecionada agora mostra sua cor com mais clareza, e a guia atual sem cor fica mais fácil de identificar, com um contorno mais claro e um fundo um pouco mais claro.
- Compilações de depuração podem abrir o editor da barra de ferramentas na inicialização com `ARKE_DEBUG_OPEN=toolbar-editor`, para capturas e verificações manuais sem usar a GUI. Compilações de lançamento ignoram a variável.
- A Lixeira no menu Este PC da barra de favoritos agora oferece "Esvaziar Lixeira" no menu de contexto, pedindo confirmação como a página da Lixeira.
- O recurso de organização do Excel não substitui mais uma pasta de trabalho que mudou no disco enquanto era organizada, nunca substitui um backup existente (em vez disso, cria backups numerados) e não recria uma pasta excluída. O salto para a caixa de diálogo agora verifica se a caixa de diálogo de arquivo ainda está em primeiro plano e com a caixa de nome do arquivo em foco antes de digitar o caminho e antes de pressionar Enter, para que um caminho não seja digitado em outro programa.
- As confirmações de exclusão permanente agora começam em Cancelar, então um Enter ou Espaço acidental depois de Shift+Delete não exclui nada; para excluir é preciso ir até o botão ou pressionar Y. A alternância com Espaço do programa de visualização externo agora é compartilhada por todos os painéis e guias em vez de dessincronizar, em uma pasta de trabalho a planilha escolhida por último é a exibida mesmo que uma anterior termine de carregar depois, e a visualização de uma pasta com muitos itens não reúne nem ordena todos eles.
- Ctrl+Alt+D agora abre um pequeno pop-up de favorito, como a estrela de favoritos do Chrome: nomeie o favorito, escolha o grupo em que ele ficará (ou o nível superior) ou crie um novo grupo na hora. Quando a pasta ou o arquivo já é um favorito, o pop-up mostra seu grupo e permite movê-lo ou removê-lo. Ctrl+D ainda exclui, e Ctrl+Shift+D ainda compara pastas.
- A caixa de pesquisa da linha de título fica em repouso com metade da largura anterior e ainda se expande até o mesmo tamanho. Adicionar aos favoritos coloca o arquivo ou a pasta na barra de favoritos. O menu dessa barra mostra apenas os comandos que podem ser executados, e a criação do primeiro grupo não copia mais o Acesso rápido para um grupo de favoritos anteriores.
- O "Introdução" da primeira execução não traz mais os itens fixados do Acesso rápido do Windows para os favoritos por padrão: eles permanecem listados, mas desmarcados, e o grupo Acesso rápido integrado da barra de favoritos os mostra. Os favoritos antigos são copiados para a barra de favoritos como um único grupo "Favoritos anteriores", em vez de links soltos.
- Um perfil novo começa com abas verticais e a barra de favoritos no topo, qualquer que seja o predefinido escolhido na página de boas-vindas. Essa página agora pergunta diretamente, na primeira tela, se o Tetra deve abrir as pastas em vez do Explorador de Arquivos; nada é registrado até escolher ali.
- Este PC e Rede na barra de favoritos não podem ser editados. Eles listam o computador, e uma nova unidade, pasta na nuvem, telefone ou compartilhamento aparece automaticamente.
- A árvore de pastas agora mostra pastas em um servidor de arquivos: unidades de rede, compartilhamentos abertos recentemente e locais remotos salvos são raízes na coluna da árvore, e a árvore abre até a pasta atual como em um disco local. A árvore da barra lateral também acompanha pastas de rede em Rede.
- O editor da barra de ferramentas agora oferece o botão "Mostrar árvore de pastas": adicionado à barra de título, ele mostra ou oculta a coluna da árvore, o mesmo interruptor de Ctrl+Shift+E, aceso enquanto a árvore está visível.
- O menu da engrenagem de configurações agora tem uma opção de alternância "Mostrar árvore de pastas", ao lado das outras opções de mostrar/ocultar, com o atalho Ctrl+Shift+E exibido na linha.
- O Tetra verifica se há uma versão mais recente no GitHub e se substitui quando o SHA-256 publicado confere. As compilações de pré-lançamento acompanham o próximo pré-lançamento.
- Os detalhes de erros do recurso de organização do Excel, das verificações de atualização e da remoção do Tetra agora seguem o idioma de exibição, em vez de serem sempre mostrados em inglês
- Datas, números e células de planilhas agora seguem o idioma da interface: as datas completas usam sua ordem (15.03.2024 em alemão), as contagens e os tamanhos de arquivo usam seus separadores (1.234.567 e 1,5 KB), e as visualizações de pastas de trabalho escrevem porcentagens, datas e TRUE/FALSE da mesma forma que o Excel desse idioma. A pesquisa em Configurações também encontra linhas por sinônimos em todos os idiomas, e `dm:heute` / `dm:aujourd'hui` funcionam como palavras-chave de data.
- As mensagens de erro de conexões remotas (SFTP/WebDAV/telefone) e de arquivos compactados agora estão totalmente traduzidas: o motivo nelas não permanece mais em inglês, e algumas mensagens que ainda diziam Arke agora dizem Tetra.
- O índice de pesquisa do PC inteiro fica armazenado junto das configurações, em `%APPDATA%\Tetra`. Um índice deixado na pasta local é movido para lá na próxima inicialização.
- Confiabilidade do índice de pesquisa: quando muitas alterações chegam de uma só vez ou uma pasta não pode ser listada por completo, o Tetra agora mantém registrada a necessidade de reconstrução após reinicializações, em vez de deixar o ponto de verificação avançar além das alterações ausentes, e uma listagem parcial de pasta não marca mais como excluídos os arquivos que não foram vistos.
- O instalador não executa mais o Tetra já presente no PC com direitos de administrador: ele pede que ele seja encerrado como o usuário que iniciou o Setup, e uma instalação para todos os usuários fora de Program Files é desinstalada sem executar o exe existente, de modo que um exe substituído não pode obter direitos de administrador a partir do Setup ou do desinstalador.
- "Continuar em execução após fechar as janelas" agora vem desativado por padrão em perfis novos; o Tetra abre rápido o bastante sem ficar em segundo plano. As configurações existentes não mudam e o interruptor continua em Configurações e na página de primeira execução.
- O seletor de idiomas (na página de boas-vindas e em Configurações) agora lista inglês, japonês, coreano e chinês primeiro, depois do idioma do sistema.
- O editor de layout não organiza mais Início, favoritos, Este PC ou Rede. Eles permanecem na barra de favoritos. Com as guias na parte superior, abrir o editor não traz de volta a antiga coluna esquerda.
- O botão de lápis "Editar layout" na linha de navegação de cada painel fica oculto por padrão; o editor de layout ainda pode ser aberto pelo menu da barra do painel ("Editar layout…"). Os arquivos de configurações existentes ocultam o lápis uma vez e depois mantêm sua escolha. Com as guias na parte superior, a antiga barra lateral esquerda (Início, favoritos, Este PC, Rede) não é mais exibida, para que os painéis de arquivos usem toda a largura; as guias verticais permanecem inalteradas.
- Arrastar o símbolo do Tetra na linha de título, no cabeçalho da guia ou na barra lateral move a janela.
- "Abrir pastas no Tetra" não registra mais o Tetra em todo o computador a partir de uma instalação por usuário e nunca solicita aprovação do administrador para isso: esse registro faria todas as contas apontarem para um exe que um usuário pode substituir. Os programas executados como administrador continuam abrindo o Explorador de Arquivos em uma instalação por usuário (Configurações informa isso, e uma instalação para todos os usuários altera esse comportamento); o registro para todos os usuários agora também especifica quem pode iniciar e chamar a classe COM do Tetra, em vez de deixar isso para os padrões do computador
- "Abrir pastas no Tetra" agora se registra como o Maguro: o Tetra adiciona seu próprio verbo às pastas e unidades da sua conta e o torna o padrão, em vez de sobrescrever os verbos de pasta do shell e delegar a uma classe COM. Um registro antigo é migrado automaticamente, restaurando primeiro o que havia antes. O Tetra também não inicia mais um processo de verificação, e pastas virtuais como o Painel de Controle e Este Computador continuam no Explorador de Arquivos. O Win+E continua funcionando como antes, e o registro para programas executados como administrador continua sendo feito apenas pelo botão "Corrigir".
- Uma nova guia (Ctrl+T ou o botão +) agora abre a página inicial, com favoritos, unidades e arquivos recentes para escolher, em vez da caixa "Ir para a pasta". A caixa e uma guia na pasta atual continuam disponíveis em Configurações › Guias e barra lateral.
- Fechar um painel ficou mais fácil: agora há um × fixo na extremidade direita da barra de endereços de cada painel de pasta. Com vários painéis, ele fecha esse painel; quando é o único painel da guia, fecha a guia (uma guia bloqueada permanece, como com Ctrl+W). “Fechar painel” saiu do editor da barra de ferramentas, já que o botão não precisa mais ser posicionado.
- Área de Trabalho, Downloads, Documentos, Imagens, Música e Vídeos deste PC nos favoritos agora podem ser ocultados com Ocultar no menu de contexto. Uma pasta oculta continua em Gerenciar favoritos, esmaecida, onde Mostrar novamente no menu de contexto a traz de volta.
- Este PC nos favoritos agora lista por padrão Área de Trabalho, Downloads, Documentos, Imagens, Música e Vídeos ao lado da sua pasta de usuário, com seus próprios ícones.
- "Abrir pastas no Tetra" agora se registra apenas para a sua conta. Ativar ou desativar a opção nunca pede aprovação de administrador nem grava para todo o computador; o registro para programas executados como administrador só acontece pelo botão "Corrigir" nas configurações. Quando o registro já existe, o Tetra não reescreve mais sua classe COM nem inicia um processo de verificação a cada inicialização, então a proteção de endpoint, como o Microsoft Defender, vê muito menos atividade de registro e de processos.
- O pipe do Tetra em segundo plano agora só aceita o mesmo usuário do Windows, e o Tetra verifica se o pipe realmente pertence ao Tetra antes de enviar a ele uma pasta ou solicitação de API. Se o backup salvo do manipulador de pastas anterior estiver danificado, o Tetra agora para e mostra um erro, em vez de tratá-lo silenciosamente como se não houvesse backup e perder o registro do manipulador anterior.
- Reforço a partir de uma revisão da plataforma: um volume NTFS adulterado ou corrompido não pode mais esgotar a memória do serviço de índice, e uma conexão que falha não o trava mais. O registro ou a restauração do manipulador de pastas é serializado entre os processos do Tetra, e apenas os nomes de arquivo das versões do Tetra contam como registro do Tetra. Uma pasta cuja abertura o Tetra não responde a tempo volta para o Explorador de Arquivos em vez de se perder. A instalação ou remoção do serviço em segundo plano é recusada enquanto houver uma DLL ao lado do Tetra, que não inclui nenhuma.
- Um arquivo Markdown ou do Office especialmente criado não pode mais travar ou causar falha na visualização: citações e listas com aninhamento profundo são niveladas após um limite de profundidade, e as tabelas do documento mantêm um número limitado de colunas e de aninhamentos. Colar uma área de transferência enorme em um campo de texto agora para em um limite de comprimento, em vez de congelar a janela, e os controles deslizantes de tamanho do ícone e de opacidade do plano de fundo informam seu valor numérico aos leitores de tela, que também podem ajustá-los diretamente.
- Reforço de remoto e pré-visualização: uma listagem WebDAV que chega gota a gota agora expira em vez de segurar sua thread; renomear um arquivo por SFTP não pode mais substituir um arquivo criado nesse meio-tempo (onde o servidor oferece suporte); um telefone que para de responder não acumula mais solicitações obsoletas atrás dele; e documentos do Office e livros EPUB com um diretório interno exagerado são recusados antes de serem lidos.
- Digitar um endereço em um painel de uma guia dividida move esse painel, mesmo quando a guia está bloqueada. O espaço vazio sob as guias fecha todas as guias desbloqueadas e não oferece mais a opção de expandir a árvore de pastas. Qualquer guia pode receber um nome que permanece quando a pasta muda.
- As setas de divisão da barra de título (duplicar guia à direita e abaixo) agora usam sua cor de destaque, suavizada em repouso e intensa sob o ponteiro, para que os controles do painel se destaquem do restante da barra de ferramentas. Alterar a cor principal nas configurações também as atualiza.
- No tema escuro, as setas dos botões de divisão agora são quase pretas sobre a cor principal clara, em vez de brancas. O tema claro mantém as setas brancas.
- Os botões de divisão (adicionar um painel à direita ou abaixo) agora são preenchidos com a cor principal e têm uma seta branca, destacando-se na barra de título. Eles escurecem um pouco ao passar o mouse e permanecem cinza no limite de painéis.
- O fundo preenchido dos botões de divisão agora é recuado, para não parecerem maiores que os outros botões da barra de ferramentas. A área de clique e o espaçamento continuam os mesmos.
- Em uma guia colorida selecionada, o selo de contagem de painéis, o botão de bloqueio e o botão de fechamento agora usam o mesmo primeiro plano branco do nome da guia, para permanecerem visíveis sobre o fundo escuro.
- Selecionar várias etiquetas na pesquisa agora mostra arquivos com qualquer uma delas, em vez de apenas arquivos com todas elas. O mesmo vale para vários termos `tag:` digitados na caixa de pesquisa.
- A marca agora é Tetra em tudo: as imagens de destaque do Arke saíram das Novidades, a interface em tailandês diz Tetra, e o ID do aplicativo Linux, a entrada de desktop, a ação do polkit, o serviço de índice, os pacotes e o `install.sh` são do Tetra (nenhum repositório de pacotes é prometido, pois o Tetra não tem um). O relatório de problema não oferece mais o endereço de suporte do Arke, e a documentação e o instalador levam o nome Tetra. A atribuição ao Arke permanece.
- O download da versão agora é simplesmente `Tetra.exe` (com `Tetra.exe.sha256` e `Tetra.exe.minisig`), e as notas de versão assinadas são `notes.md` — sem versão ou arquitetura nos nomes dos arquivos. A versão está na tag da versão e na assinatura que o atualizador verifica.
- O Tetra tem um novo logotipo: uma dobra de tetraedro em verde-azulado substitui a grade de quatro painéis na janela, na barra de tarefas e no instalador.
- Arrastar o logotipo do Tetra na barra de título volta a mover a janela, em qualquer posição dos favoritos. Com a barra de favoritos no topo ou à direita, toda a área do logotipo não podia ser arrastada, e à esquerda a própria imagem do logotipo não podia.
- Corrigida uma falha no editor da barra de ferramentas: arrastar um botão para o espaço vazio após o último cartão agora o move para o fim, em vez de fechar o aplicativo.
- No editor da barra de ferramentas, passar o mouse sobre um botão da faixa ou um cartão da paleta agora mostra seu nome completo em uma dica de ferramenta abaixo.
- “Abrir no terminal (administrador)” agora mostra o escudo UAC azul e dourado inteiro em todos os lugares onde seu ícone aparece: no editor da barra de ferramentas, na barra de título e nos menus. Antes, só o quarto azul do escudo era desenhado, o que parecia um raio.
- O ícone de escudo do terminal de administrador agora é desenhado em uma só cor como os outros ícones de comando, em vez de se destacar em azul e dourado.
- Fechar uma guia durante uma cópia, movimentação ou exclusão não perde mais o Desfazer: a operação concluída é registrada mesmo que seu painel não exista mais, e um trabalho cujo resultado nunca chega é mostrado como desconhecido, em vez de concluído. Cancelar ou falhar um Desfazer ou Refazer pela metade mantém os itens restantes passíveis de desfazer, em vez de descartá-los.
- Todos os botões da barra de ferramentas podem ser movidos ou removidos. A cor de destaque do Tetra é verde-azulada, e a interface usa a fonte Pretendard JP incluída. A engrenagem de configurações abre primeiro um menu curto; Configurações… abre a página. Os espaços de trabalho salvos foram removidos. Os grupos aninhados no gerenciador de favoritos mantêm uma única coluna. Alt+Z é registrado novamente depois que outro programa libera a tecla.
- Uma versão publicada sem uma assinatura de atualização não é mais oferecida como atualização, em vez de ser baixada e depois recusada.
- As verificações automáticas de atualizações agora ocorrem no máximo uma vez por dia — na inicialização ou enquanto o Tetra permanece em execução, o que ocorrer primeiro depois de decorrido um dia — em vez de aproximadamente uma vez por hora. A verificação manual funciona como antes, a qualquer momento.
- As atualizações agora são verificadas com a própria chave de assinatura do Tetra: uma atualização baixada só é instalada com uma assinatura minisign válida da chave incorporada ao Tetra, verificada novamente antes da instalação, independentemente do tempo de espera. Downloads diretos devem vir do GitHub, e o download de uma atualização é interrompido ao atingir o tamanho informado pelo GitHub (512 MiB no máximo). O README e as notas de alterações do sistema agora descrevem com precisão a verificação horária de atualizações; ela pode ser desativada nas Configurações.
- Na pergunta sobre abrir pastas da página de boas-vindas, "Abrir pastas no Tetra" agora tem um selo de "Recomendado", para a opção sugerida ser fácil de ver. Nada é registrado até escolhê-la; manter o Explorador de Arquivos continua sendo a opção marcada.

## 0.1.4 (2026-12-14)

### Novos recursos

- As tags podem ser escolhidas como chips no painel de pesquisa para encontrar arquivos que tenham todas elas (o mesmo que digitar `tag:nome`). Em Configurações › Geral › Dados de configuração, as tags podem ser redefinidas para as cinco padrão; uma tag padrão que um arquivo já tenha é mantida e todas as outras são excluídas.
- Fechar um painel ficou mais fácil: um × fica fixo na extremidade direita da barra de endereços de cada painel de pasta. Com vários painéis, ele fecha esse painel; sendo o único da guia, fecha a guia. "Fechar painel" saiu do editor da barra de ferramentas.
- A Lixeira no menu Este Computador da barra de favoritos agora oferece "Esvaziar a Lixeira" no menu de contexto, pedindo confirmação antes.

### Correções

- Cinco tags iniciais (Importante, Trabalho, Pessoal, Concluído, Arquivo) são criadas na primeira vez, inclusive em um perfil existente sem tags; excluídas, não voltam. A caixa de pesquisa encontra arquivos com tags usando `tag:nome`, e clicar com o botão direito na marca do Tetra na linha do título não mostra mais um menu vazio.
- Arrastar um botão da barra de ferramentas para a extremidade vazia não causa mais falha.

## 0.1.3 (2026-12-14)

### Correções

- "Abrir pastas no Tetra" agora se registra como o Maguro: o Tetra adiciona seu próprio verbo às pastas e unidades da sua conta e o torna o padrão, em vez de sobrescrever os verbos de pasta do shell e delegar a uma classe COM. Um registro antigo é migrado automaticamente, restaurando primeiro o que havia antes. O Tetra também não inicia mais um processo de verificação, e pastas virtuais como o Painel de Controle e Este Computador continuam no Explorador de Arquivos. O Win+E continua funcionando como antes, e o registro para programas executados como administrador continua sendo feito apenas pelo botão "Corrigir".
- "Abrir pastas no Tetra" agora se registra apenas para a sua conta. Ativar ou desativar a opção nunca pede aprovação de administrador nem grava para todo o computador; o registro para programas executados como administrador só acontece pelo botão "Corrigir" nas configurações. Quando o registro já existe, o Tetra não reescreve mais sua classe COM nem inicia um processo de verificação a cada inicialização, então a proteção de endpoint, como o Microsoft Defender, vê muito menos atividade de registro e de processos.
- A árvore de pastas agora mostra pastas em um servidor de arquivos: unidades de rede, compartilhamentos abertos recentemente e locais remotos salvos são raízes na coluna da árvore, e a árvore abre até a pasta atual como em um disco local. A árvore da barra lateral também acompanha pastas de rede em Rede.

## 0.1.2 (2026-12-14)

### Correções

- O que há de novo agora está em todos os dez idiomas: os logs de alterações em alemão, espanhol, francês, português do Brasil e russo estão totalmente traduzidos, em vez de recorrerem ao inglês, e toda alteração futura deve ser traduzida para os outros nove idiomas antes de um lançamento
- A data em que a foto foi tirada, na visualização e em Propriedades, segue a ordem de data do idioma da interface, em vez de sempre exibir o ano primeiro
- As porcentagens — zoom, escala da interface, opacidade do plano de fundo — usam o espaço francês antes de %

## 0.1.1 (2026-12-13)

### Correções

- O download da versão agora se chama simplesmente `Tetra.exe` (e `notes.md` para as notas), sem versão nem arquitetura no nome. A atualização automática procura esses nomes fixos a partir desta versão.
- Os detalhes de erro estão traduzidos nos dez idiomas: limpeza do Excel, extração de arquivos, erros remotos (SFTP/WebDAV) e mensagens de atualização/remoção não misturam mais inglês em outros idiomas.
- What's new, o instalador e a descrição do serviço de índice agora falam os dez idiomas em vez de recorrer ao inglês ou ao chinês.
- Datas, números e palavras-chave de pesquisa seguem o idioma da interface.

## 0.1.0 (2026-12-13)

Primeira versão estável do Tetra. O Tetra é um explorador de arquivos do Windows desenvolvido como um fork do [Koimsurai/Arke](https://github.com/Koimsurai/Arke) — agradecemos ao autor e aos colaboradores do Arke pela base rápida e sólida que sustenta o projeto. A numeração de versões recomeça em 0.1.0 para o próprio Tetra; as compilações beta anteriores seguiam a numeração do Arke (0.13.0-beta.x).

### Novos recursos

- Até quatro painéis lado a lado (1, 2 horizontais, 2 verticais, 2x2, 3), cada um com suas próprias guias
- Grupos de favoritos, organizados livremente, além de um pop-up de favoritos no estilo dos marcadores do navegador, com Ctrl+Alt+D
- Guias verticais, cores de guias e bloqueio de guia no menu de atalho da guia
- Coluna de árvore de pastas (Ctrl+Shift+E) que acompanha o painel ativo
- Cesta de arquivos: reúna arquivos de qualquer lugar e arraste e solte na janela dela
- Comparação de pastas (Ctrl+Shift+D) com selos Mais recente / Somente aqui
- Boas-vindas na primeira execução com escolha de idioma; os seletores de idioma listam inglês, japonês, coreano e chinês primeiro
- Atualizações automáticas assinadas: o Tetra só instala atualizações com uma assinatura minisign válida da chave de atualização do próprio Tetra, com verificação no máximo uma vez por dia

**Updating from a beta**

As compilações beta (0.13.0-beta.13 e anteriores) confiam em uma chave de assinatura diferente, portanto não podem ser atualizadas automaticamente para a 0.1.0. Baixe o exe na página de lançamentos e substitua manualmente o `tetra.exe` atual uma única vez. A partir da 0.1.0, a atualização automática volta a funcionar.

## 0.12.3 (2026-12-10)

### Correções

- Programas abertos a partir do Arke após a autoatualização ou a instalação não fecham mais sozinhos (o Firefox fechava segundos depois): o Arke iniciado pelo instalador agora volta a ser executado como pelo Menu Iniciar (#414)
- Com "A última pasta" como local de início, as guias fixadas voltam a aparecer após fechar e reabrir o Arke (#1107)
- A colagem de arquivos copiados fora de uma máquina virtual aguarda enquanto eles ainda estiverem chegando, mesmo quando a máquina virtual os grava primeiro com outro nome (#678)
- A configuração de formato de data agora mostra a hora como exemplo, formatada do jeito que o PC formata datas, em vez de uma data fixa
- A marca do Arke no canto superior esquerdo e o espaço ao redor dela também arrastam a janela, para que uma janela empurrada quase toda para fora da borda direita possa ser puxada de volta (#1116)
- F2 logo após clicar em um favorito na barra lateral renomeia o favorito, como no Explorador de Arquivos, quando nada está selecionado na lista (#1045)
- Ao executar com outra conta, o tema "Sistema" do Arke acompanha a área de trabalho em que é exibido, as Configurações informam que o modo em segundo plano não se aplica nesse caso, e a configuração de início em russo é lida corretamente e encontrada por mais palavras em todos os idiomas (#1118)
- A lista de fontes nas Configurações tem uma barra de rolagem, como as outras listas longas (#1136)
- Ctrl+Up, Ctrl+Down, Ctrl+Home e Ctrl+End (e Ctrl+Left e Ctrl+Right em modos de exibição de ícones) movem o cursor sem alterar a seleção, para que itens que não estejam próximos uns dos outros possam ser escolhidos pelo teclado com Ctrl+Space (#1160)
- Depois que Win+E abre o Arke, soltar a tecla Windows não abre mais um inicializador configurado para abrir somente com a tecla Windows, como o Raycast (#1143)
- A exclusão para a Lixeira em uma unidade cuja Lixeira contém muitíssimos itens não fica mais em "Preparando" enquanto o Arke conta os itens da lixeira: a exclusão é feita pelo Windows até o fim da contagem, Cancelar funciona durante esse período, e uma contagem interrompida pelo fechamento do Arke continua de onde parou na próxima vez (#1163)
- Excluir permanentemente uma pasta grande, como `node_modules`, não deixa mais a unidade tão ocupada a ponto de outros programas travarem: o Arke exclui com menos threads simultâneas quando mais threads só formariam fila na unidade, usa todas elas quando a unidade dá conta e deixa o trabalho em disco de outros programas passar na frente (#1032)
- O Arke não impede mais a movimentação, a renomeação ou a exclusão de uma pasta com o erro "em uso" porque uma guia ou uma pasta expandida ainda mostra uma pasta dentro dela (#1131)
- O primeiro clique com o botão direito após a inicialização do Arke não mostra mais os comandos de um programa duas vezes em "Mais opções", uma vez como linhas e novamente em seu próprio submenu, como acontecia com os do Bandizip (#941)
- Um arquivo dentro de uma versão anterior de um compartilhamento (uma pasta `@GMT-` de Versões Anteriores) abre em seu programa em vez de ser tratado como uma pasta (#1125)
- Extrair um arquivo RAR pelo tar do próprio Windows não falha mais quando o tar apenas avisa sobre entradas que repassou intactas e, quando o Arke não consegue ler o fluxo, a mensagem informa onde ocorreu a falha em vez de listar os avisos do tar
- A Página inicial mostra os avisos das ações concluídas nela, como o de uma unidade que não pôde ser ejetada pelo cartão, antes ocultos atrás dela
- Quando uma unidade não pode ser ejetada porque um programa a está usando, o aviso oferece Repetir e "Ejetar com o Windows", que permite ao Windows perguntar se deve forçar a ejeção, como a opção Ejetar do Explorador de Arquivos
- Arquivos arrastados de outro programa, como de uma pasta zip no Explorador de Arquivos, não são mais ignorados quando soltos logo após digitar no Arke (por exemplo, ao nomear uma nova pasta)
- Abrir um compartilhamento de rede não informa mais que não é possível conectar quando o compartilhamento abre normalmente, como em um PC cujo firewall ou proxy recusa a própria verificação rápida do servidor feita pelo Arke (#1161)
- Ao editar o layout, a Prateleira não parece mais poder ser arrastada sozinha: ela se move com os Favoritos, e arrastá-la não fazia nada (#1027)
- Renomear vários itens de uma vez os nomeia como o Explorador de Arquivos: sem números quando não há dois com a mesma extensão e, caso contrário, com números contados dentro de cada extensão (#1173)
- Uma atualização baixada tem a assinatura verificada novamente logo antes de ser instalada, mesmo quando ficou aguardando uma reinicialização
- O serviço de indexação em segundo plano deixa de fora das alterações em tempo real as mesmas pastas da listagem inicial e envia somente o seu próprio perfil quando não consegue determinar onde os perfis estão
- Locais WebDAV seguem os redirecionamentos de um servidor por conta própria, somente dentro do mesmo servidor, e nunca de https para http
- Senhas lembradas para locais SFTP e WebDAV são salvas para o esquema, o nome de usuário, o servidor e a porta do local, não apenas para o servidor. Uma senha salva anteriormente é mantida para o único local salvo no servidor; caso contrário, ela é solicitada mais uma vez
- Itens que um servidor SFTP ou WebDAV ou um telefone lista com um nome que não é válido (vazio, `..` ou com `/` ou `\`) são omitidos, e a exclusão de uma pasta em um servidor nunca vai além da própria pasta
- A extração para com "disco cheio" antes de deixar a unidade sem espaço, e um item que ocupa mais espaço do que o arquivo informa faz a extração parar nesse ponto
- Arrastar a caixa de pesquisa na barra de título move a janela na Página inicial, na Lixeira e nas Configurações também, como faz em uma pasta
- Maximizar ou redimensionar a janela na Página inicial, na Lixeira ou nas Configurações mantém a caixa de pesquisa da barra de título centralizada, em vez de mantê-la onde estava antes
- O que o Arke acabou de criar, copiar ou mover para a pasta exibida aparece nela mesmo quando o Windows não relata a alteração, em vez de aparecer somente após F5 (#1130)
- No modo de exibição Ícones com agrupamento, uma caixa de seleção desenhada na parte inferior de uma pasta longa seleciona os itens sob ela, e não os que estão uma linha ou mais acima (#1182)
- Ao percorrer imagens no Quick Look com as teclas de seta, a imagem atual permanece visível até que a próxima esteja pronta, sem cintilação branca ou preta entre elas (#1184)
- Bibliotecas usadas pela autenticação SFTP atualizadas com as correções mais recentes
- Com "Expandir pastas na lista" ativado, as pastas dentro de uma pasta expandida mostram seu tamanho no modo de exibição Detalhes, em vez de um espaço em branco (#1193)

## 0.12.2 (2026-12-09)

### Correções

- O exe ficou cerca de 3 MB menor
- Um comando do menu do Windows ainda é executado quando a extensão de menu de outro programa sofre uma falha enquanto o menu está aberto, em vez de informar que o menu do Windows foi fechado (#949)
- Ao copiar ou mover um arquivo com mais de 4 GB para uma unidade FAT32, o Arke informa que o FAT32 não comporta o arquivo, em vez de mostrar um código de erro (#1015)
- Com "Abrir pastas no Arke" ativado, `control fonts` abre a página de fontes em vez de Documentos (#1003), e os locais que o Arke deixa a cargo do Explorador de Arquivos, como as pastas de um telefone, não voltam mais para o Arke (#913)
- Leitores de tela: pressionar Extrair sem uma senha retorna ao campo de senha, e um erro ao remover o Arke é lido em voz alta
- "Mais opções" em um arquivo também tem os comandos de aplicativo que o Windows deixa de fora do menu clássico, embora sejam para todos os arquivos, como a verificação do Bitdefender, que só as pastas tinham (#809), ou os do Kaspersky e do QQ (#1047)
- Win+E deve abrir o Arke em mais PCs nos quais o Windows o envia diretamente ao Explorador de Arquivos: o Arke agora também considera o pressionamento da tecla do Windows que ele próprio detectou. Se o Explorador de Arquivos ainda abrir, o log informa se a tecla E chegou ao Arke (#34)
- Fechar a última janela ou sair durante uma cópia ou movimentação não interrompe mais a operação nem deixa um arquivo incompleto: o Arke a conclui e então sai (#1078)
- Com o Idioma definido como Sistema, o Arke segue o idioma de exibição do Windows em vez do formato regional. Se esses dois forem diferentes no seu PC, o idioma do Arke mudará; escolha um idioma em Configurações para manter o anterior (#1076)
- Uma pasta que você não tem permissão para abrir informa isso em vez de mostrar um número de erro (#1069)
- É possível autenticar-se em locais SFTP com um arquivo de chave RSA (formato OpenSSH ou PEM não criptografado, com 2048 bits ou mais) (#1030)
- O Arke executado como administrador com a senha de outra conta continua em execução como essa conta, em vez de ser iniciado novamente como a conta conectada (#1036)
- Os ícones de pasta personalizados e outros ícones não têm mais uma borda branca (#1093)
- As unidades ocultas pela política do Windows (NoDrives) também ficam ocultas no Arke, como no Explorador de Arquivos (#1088)
- As seções da barra lateral colocadas abaixo das guias ficam logo abaixo delas, em vez de na parte inferior da janela (#1091)
- Abrir no Terminal abre o Windows Terminal mesmo com o alias do wt.exe desativado e prefere o PowerShell 7 ao Windows PowerShell quando não há Windows Terminal (#1094)
- A exclusão permanente de uma pasta com muitas subpastas, como `node_modules`, é várias vezes mais rápida em um SSD: 60,000 arquivos em 6,000 pastas levaram 3 s em vez de 21 em um PC de teste (#1032)
- O Arke consulta clientes de sincronização, como o Nutstore, com muito menos frequência sobre os arquivos em uma pasta na nuvem, o que podia mantê-los ocupados e atrasar a abertura de arquivos por outros programas nesse local (#1059)
- "Esvaziar Lixeira" e "Restaurar tudo" na barra lateral pedem confirmação ali mesmo, em vez de abrir a Lixeira primeiro (#1057)
- "Sempre manter neste dispositivo" e "Liberar espaço" funcionam em arquivos com caminhos muito longos (#1010) e são repetidos por alguns instantes quando o programa de sincronização nega a solicitação (#1035)
- Uma cópia que o Windows ainda está finalizando mostra "Finalizando…" em vez de "100% concluído" (#1058)
- O menu do botão direito omite o submenu de um programa quando tudo nele já está no menu ao lado, como o do Bandizip (#941)
- Renomear um bloco na barra lateral não move mais o ícone, e clicar em qualquer outro lugar mantém o novo nome (#1045)
- Os favoritos não ficam mais esmaecidos ao rolar sobre a barra lateral (#1055)
- Pastas do telefone com muitos arquivos abrem muito mais rápido, e fotos e vídeos no telefone mostram miniaturas (#1009)
- Imagens e PDFs dos quais o Arke não consegue criar uma miniatura mostram a criada pelo Windows ou por um programa de miniaturas instalado (#751)
- Os arquivos arrastados de uma conversa do WeChat não chegam mais como somente leitura (#482)
- A seta nos atalhos é tão pequena quanto no Explorador de Arquivos em ícones médios e maiores (#851)
- Excluir uma pasta da pesquisa não a interrompe mais: o índice continua respondendo enquanto é atualizado, e a lista de pastas em atividade em Configurações permanece onde está
- A mensagem de progresso de uma cópia ou movimentação mostra primeiro o tempo restante, para que ele nunca seja cortado, e clicar nela abre a lista de operações de arquivo
- As configurações de Aparência estão mais claras: o nome da cor de ênfase fica ao lado do título, em vez de ao lado de Personalizado (#957), e a tonalidade do plano de fundo que combina com a área de arquivos informa isso (#960)
- Imagens e ícones ampliados além do tamanho original não têm mais uma linha tênue na borda
- Configurações › Pesquisa encontra pastas para excluir pelo nome: digite parte dele e escolha a pasta ou cole um caminho
- Os locais de rede que apontam para um servidor inteiro aparecem na barra lateral e abrem exibindo seus compartilhamentos (#938)
- A colagem de arquivos copiados fora de uma máquina virtual aguarda a chegada deles, em vez de falhar (#678)
- Um escudo na barra de título mostra quando o Arke é executado como administrador e explica por que, nesse caso, as pastas se abrem em janelas próprias (#955)
- Fechar o Arke não deixa mais um erro "Invalid window handle" no log (#934)
- Em chinês simplificado, o nome de um novo arquivo de texto não tem mais um espaço (#921)
- O menu do botão direito de um arquivo não tem mais o "Adicionar aos favoritos" do Windows, que adiciona o arquivo à Página inicial do Explorador de Arquivos, e não aos favoritos do Arke (#666)

## 0.12.1 (2026-12-08)

### Correções

- O menu do botão direito não mostra mais o mesmo item duas vezes: os comandos Novo e Abrir no Terminal do Windows saem de Mais opções, pois o menu do Arke tem os seus próprios, e um programa que adiciona a mesma linha de duas maneiras passa a exibi-la uma só vez. Novo agora também tem os tipos adicionados por aplicativos da Store, como a imagem de bitmap do Paint, e Novo › Atalho abre o assistente do Windows em vez de deixar um atalho vazio (#702) (#853) (#941)
- Fechar uma janela libera sua memória. Cada janela fechada pelo botão Fechar ou por Alt+F4 retinha cerca de 30 MB de memória e 90 MB de memória de vídeo enquanto o Arke estivesse em execução na área de notificação (#986) (#658)
- A visualização de um arquivo de texto com linhas muito longas, como um arquivo JSON em uma única linha, ficou fluida (#951)
- Correções menores: arquivos soltos sobre uma pasta nos resultados da pesquisa vão para essa pasta; uma cópia colada junto do original fica selecionada; Esc cancela o arrasto com Ctrl pressionado; Shift+Left e Shift+Right estendem a seleção nas exibições de ícones (#990); ao renomear com as extensões ocultas, os espaços digitados no final são removidos (#998); a janela pode ser movida enquanto uma pergunta estiver aberta (#996); os botões da barra lateral não se sobrepõem mais às guias na parte superior (#985); Configurações mostra Win+E como desativado enquanto o Arke não estiver abrindo pastas; uma inicialização lenta não abre mais uma segunda janela (#933)
- A exclusão para a Lixeira primeiro verifica se a sua pasta nela realmente pertence a você, não sendo um link nem uma pasta de outro usuário; caso contrário, deixa a exclusão para o Windows. Isso é importante em um PC usado por várias pessoas
- A cópia e a movimentação de e para servidores SFTP e WebDAV ficaram mais seguras: arquivos cujos nomes são os mesmos no Windows (A.txt e a.txt) chegam com nomes exclusivos, um arquivo que está sendo substituído permanece até que o novo esteja completo, e uma pasta movida só é excluída depois que tudo o que há nela tiver sido copiado
- `arke --restore-explorer` também funciona a partir de uma cópia portátil, para o caso de o Arke que abria pastas ter sido excluído
- O Arke abre uma janela mais rapidamente enquanto é executado em segundo plano: volta à velocidade total assim que uma janela é solicitada (#933)
- Cancelar uma cópia ou movimentação a interrompe imediatamente, mesmo no meio de um arquivo grande (#1005)
- Um local de rede que contém um atalho para si mesmo é aberto, em vez de ficar alternando entre duas pastas (#1007)
- O log usa a hora do PC em vez de UTC e explica por que o Win+E abriu o Explorador de Arquivos (#34)
- Os arquivos cuja leitura pela cópia rápida do Arke é bloqueada pelo software de segurança são copiados pelo Windows, antes que o Arke solicite permissão de administrador (#993)
- A configuração Cópia rápida explica o que faz (#961)
- Os leitores de tela anunciam cada opção na caixa de diálogo de nomes já em uso e informam que Continuar inicia a cópia ou a movimentação
- Arquivos compactados divididos agora podem ser abertos: conjuntos .7z.001 e .zip.001, e .zip com partes .z01

## 0.12.0 (2026-12-07)

### Destaques

- **Editor de layout**: No novo editor de layout, você arrasta os botões da barra do painel e as seções da barra lateral diretamente na janela. Tudo o que você ocultar pode ser restaurado. (#521, #614, #646, #648) <!-- media: layout-editor -->
- **Exibição de fotos**: A nova exibição de Fotos (Ctrl+Shift+9) organiza as imagens em colunas próximas, mantendo suas proporções, sem cortar nenhuma. (#289) (#962) <!-- media: photo-wall -->
- **Novos idiomas**: O Arke agora também está disponível em russo, francês e coreano, seguindo o idioma de exibição do Windows ou a sua escolha em Configurações. (#877) (#906) (#631) <!-- media: languages -->
- **Novas Configurações**: As Configurações agora têm onze páginas mais organizadas, que indicam o que você alterou, com um ↺ para reverter cada alteração. <!-- media: settings -->

### Novos recursos

- A API de integração tem um novo comando `search`: scripts e lançadores podem pesquisar o computador inteiro com a sintaxe de pesquisa do Arke e receber de volta os caminhos correspondentes, na ordem em que a pesquisa do Este PC os lista (#432).
- O menu do botão direito de uma guia tem "Fechar guias à direita" (com as guias na barra lateral, "Fechar guias abaixo") e "Fechar guias duplicadas", que fecha guias que mostram a mesma pasta de uma guia anterior, mantendo a primeira de cada grupo (e a guia em que você está); guias fixadas permanecem abertas com os dois comandos. Ao fechar várias guias seguidas com o mouse na faixa de guias, as larguras das outras guias são mantidas até o ponteiro sair da faixa, para que o botão Fechar da próxima guia fique logo abaixo dele. Uma guia fixada pode receber um nome próprio no menu do botão direito (Renomear): ele aparece no lugar do nome da pasta, é mantido enquanto a guia estiver fixada, e um nome vazio restaura o nome da pasta. Passar o ponteiro sobre uma guia fixada mostra seu nome completo, e um leitor de tela a identifica como fixada. (#457) (#440) (#488) (#873)
- A exibição padrão para novas guias em Configurações agora oferece ícones extragrandes, grandes, médios e pequenos, além de Detalhes e Colunas (#477)
- Uma coluna Dimensões para a exibição Detalhes, desativada por padrão: clique com o botão direito no cabeçalho (ou use Configurações) para mostrar a largura e a altura de cada imagem, como "4000 × 3000". A classificação pode ser feita pela contagem de pixels, e as dimensões são lidas em segundo plano a partir dos cabeçalhos das imagens, somente para as linhas visíveis (#151)
- Uma nova opção em Configurações › Menu de contexto coloca os itens que o Windows e outros programas adicionam no próprio menu principal, abaixo de uma linha, em vez de dentro de "Mais opções": as linhas do próprio Arke aparecem imediatamente, linhas vazias reservam o lugar das outras enquanto são lidas, para que o menu não salte, e, na primeira vez, uma faixa na parte superior informa que eles podem ser fixados. "Mais opções" agora também tem os comandos que os aplicativos adicionam apenas ao novo menu de contexto do Windows 11, como o "Verificar" de um antivírus, e não repete mais o "Abrir no Terminal" do Windows, que o menu do próprio Arke já tem; os comandos de menu de contexto que você bloqueou para o Explorador de Arquivos (em Shell Extensions\Blocked, como fazem as ferramentas de menu de contexto) também ficam de fora. Como no Explorador de Arquivos, ele lista os comandos do Windows que só aparecem com Shift, como "Abrir janela de comando aqui", somente quando o menu é aberto com Shift pressionado (um clique com o botão direito ou Shift+Menu); Shift+F10 abre o menu habitual. (#809) (#702) (#731)
- O programa de visualização do Space tem uma nova configuração "Mensagem ao alterar a seleção": enquanto sua visualização estiver aberta, passar para outro arquivo envia essa mensagem ao pipe do programa (com o novo arquivo como `{file}`), para que a visualização acompanhe a seleção.
- Nas exibições de ícones (ícones médios e maiores), uma pasta que contém imagens agora mostra as duas primeiras dentro do próprio ícone, como faz o Explorador de Arquivos. Somente discos locais são lidos, e nada muda com "Mostrar miniaturas" desativado. (#324) (#705)
- Mais arquivos mostram miniaturas: livros EPUB mostram a capa, imagens muito grandes (como um PNG de 70 MB) mostram uma miniatura em vez de um ícone simples, e arquivos de tipos para os quais o Windows tem um provedor de miniaturas, como documentos do Word e do Excel habilitados para macro, desenhos do Visio e fontes, mostram sua miniatura nas exibições de ícones, como no Explorador de Arquivos; um arquivo para o qual o Windows não gera nenhuma mantém seu ícone. (#748) (#824) (#777)
- Com o serviço em segundo plano instalado, a pesquisa no Este PC encontra arquivos e pastas no OneDrive e no Dropbox, incluindo os somente online, sem baixar nada. A pesquisa global não lista mais uma pasta novamente a cada alteração nela: uma pasta enorme à qual um programa continua adicionando arquivos (centenas de milhares de arquivos) é examinada cerca de uma vez por minuto, em vez de a cada poucos segundos, o que acaba com a atividade constante do disco e com a oscilação do uso de memória, e novos arquivos nela ainda são encontrados imediatamente. Configurações › Pesquisa agora mostra um status do índice: quantos itens cada unidade contém, quando ela foi alterada pela última vez e quais pastas mais mudaram na última hora, cada uma com um botão para excluí-la da pesquisa. (#827) (#884)
- O Arke agora também está disponível em russo, francês e coreano, seguindo o idioma de exibição do Windows ou a sua escolha em Configurações. (#877) (#906) (#631)
- No editor de layout, a lista de arquivos fica esmaecida, cada região que você pode organizar recebe uma área com contorno e rótulo, cada botão de navegação pode alternar entre a fileira superior da barra lateral e a barra do painel e, com as guias na parte superior, duas imagens permitem escolher se a faixa de guias vai para a barra de título. Os itens ocultos permanecem esmaecidos onde estavam e voltam com um clique, e uma lixeira vermelha oculta o que é solto nela e informa o que não pode receber. Concluído mantém as alterações, Esc ou Cancelar restaura tudo, e Redefinir tudo restaura o layout inteiro. Abra-o com a caneta ao lado de Atualizar, "Editar layout…" no menu de um botão da barra do painel ou "Editar layout" na paleta de comandos; ele também funciona com o teclado.
- No novo editor de layout, você arrasta os botões da barra do painel e as seções da barra lateral diretamente na janela. Tudo o que você ocultar pode ser restaurado. (#521, #614, #646, #648)
- No editor de layout, a barra do painel mostra todos os botões em seus lugares e pode ser visualizada como fica sem nada selecionado, com arquivos selecionados ou em exibição dividida; os dois painéis de uma guia dividida aparecem; os itens arrastados mantêm a própria aparência enquanto os demais saem do caminho; e apontar para um item mostra seu nome logo abaixo dele. Sem o editor, clique com o botão direito em um botão da barra do painel para Mover para a esquerda, Mover para a direita e Ocultar, ou no título de uma seção da barra lateral (inclusive o das guias) para Mover para cima e Mover para baixo, ou pressione Shift+Alt com Left ou Right, ou Up ou Down, sobre ele; as seções movidas para baixo das guias recebem uma lista própria abaixo delas. Voltar, Avançar e Atualizar podem ser movidos da fileira superior da barra lateral para o início da barra de cada painel, onde os botões de cada painel navegam pelo próprio histórico: clique com o botão direito em Voltar ou Avançar e escolha "Mover para a barra do painel" ("Mover para a barra lateral" os traz de volta), e Atualizar pode ser ocultado no menu do botão direito. As teclas e os comandos de menu de um botão oculto continuam funcionando; os botões ocultos voltam por "Mostrar itens ocultos" no menu do botão direito da barra do painel, e as seções ocultas, pelo mesmo item nos menus do botão direito da barra lateral, que substitui as caixas de seleção em Configurações › Barra lateral e Página inicial; e "Redefinir barra do painel" e "Redefinir seções da barra lateral" os restauram como estavam, com Desfazer. Configurações › Aparência tem Editar layout, Redefinir layout (com Desfazer) e os itens ocultos das barras de ferramentas e da barra lateral, cada um com um botão Mostrar, e "Editar layout…" também está no menu do botão direito do espaço vazio da barra lateral, da área vazia da faixa de guias e de toda a barra do painel; Redefinir tudo em Configurações mantém sua disposição. Com as guias na parte superior e todas as seções da barra lateral ocultas, a barra lateral desaparece: Configurações passa para a linha do título, e os botões de navegação, para a barra do painel, inclusive o da Página inicial. (#614, #646) (#521, #648) (#707)
- Digitar na lista de arquivos com um método de entrada em chinês, japonês ou coreano agora salta para um item correspondente, como no Explorador de Arquivos: a composição aparece em uma pequena caixa sob o item selecionado, e o texto confirmado seleciona o primeiro item cujo nome começa com ele.
- Shift+Alt com as teclas de seta move um favorito na Página inicial ou na barra lateral, ou um comando fixado em Configurações › Menu de contexto, para onde a tecla de seta sozinha iria: uma posição ou uma linha acima ou abaixo entre os cartões da Página inicial. Shift+Alt+Home ou End o move para a primeira ou última posição. O foco do teclado permanece nele, e os leitores de tela informam sua nova posição. Em Configurações › Menu de contexto, os comandos fixados do Windows e os programas de "Abrir com" também podem ser alcançados com Tab e removidos com Delete, como faz o botão Remover; o foco do teclado passa para a linha seguinte. (#836)
- O menu do botão direito de uma pasta e a paleta de comandos agora têm "Abrir no painel dividido", que abre a pasta do outro lado da guia e divide a guia primeiro quando ela ainda não está dividida; o comando não tem tecla de atalho até que você atribua uma em Configurações
- O "Abrir com" do menu do botão direito de um arquivo é um submenu, como no Explorador de Arquivos: os aplicativos que o Windows oferece para o tipo de arquivo, os aplicativos que você adicionou em Configurações e, por fim, "Escolher outro aplicativo"; ele mantém sua tecla de acesso, e o "Abrir com" do próprio Windows não se repete mais em "Mostrar mais opções". O "Novo" de uma pasta lista o mesmo que o do Explorador de Arquivos: Pasta, Atalho (assistente de atalho do Windows) e todos os tipos de arquivo que seus programas adicionam, como documentos do Word ou pastas de trabalho do Excel, e o novo arquivo já começa em modo de renomeação, como sempre ocorreu com o documento de texto. As letras do menu correspondem às do Explorador de Arquivos: Abrir com H, Copiar caminho A, Adicionar aos favoritos Q, Abrir ou Mostrar no Explorador de Arquivos do Windows X em todos os lugares e, em "Novo", Pasta F e Atalho S; Adicionar à estante passou para L. Como no Explorador de Arquivos, a fileira de botões Recortar, Copiar, Renomear e Excluir fica na parte superior quando o menu se abre para baixo e na parte inferior quando precisa se abrir para cima, ficando sempre junto ao ponteiro. Os alfinetes ao lado dos comandos fixados na parte superior do menu aparecem somente na linha sob o ponteiro ou o foco do teclado, em vez de formarem uma coluna de alfinetes no menu. (#821) (#735) (#702) (#671) (#822)
- Colar com uma imagem ou texto na área de transferência (e nenhum arquivo) agora cria um novo arquivo na pasta: um .png para uma imagem, um .txt em UTF-8 para texto, nomeado com base na data e na hora (#675)
- A barra de endereços agora termina em um botão ⌄ (também Alt+Down ou F4 ao digitar um caminho) que lista as últimas 20 pastas visitadas ou digitadas, da mais recente para a mais antiga, sem repetições, com uma linha para limpar a lista
- Na visualização Fotos, a barra superior mostra o mês em que você está e abre uma lista de meses para navegar até eles, os anos aparecem ao longo da barra de rolagem durante a rolagem, Ctrl+wheel ajusta o tamanho das imagens, renomear, excluir ou adicionar imagens só move a coluna em que estão, e a visualização e o tamanho das imagens são lembrados por pasta (#289)
- A nova visualização Fotos (Ctrl+Shift+9) organiza as imagens em colunas próximas, mantendo suas proporções e sem cortes. (#289) (#962)
- O texto no painel de visualização e no Quick Look pode ser selecionado com o mouse (arrastar, clicar duas vezes em uma palavra, Shift+clique) e copiado com Ctrl+C ou um clique com o botão direito: arquivos de texto e de código, Markdown e o texto de documentos do Word e slides. A visualização de Markdown e o Quick Look também renderizam as imagens referenciadas por um arquivo por meio de um caminho dentro da própria pasta (`![](img/a.png)`, `<img src="a.png">`); imagens da Web, caminhos que saem da pasta e imagens ausentes ou grandes demais continuam mostrando sua descrição. O painel de visualização mostra o tamanho de uma pasta selecionada, com tudo dentro dela, calculado em segundo plano ("Calculando…" enquanto isso), mesmo quando "Calcular tamanhos de pastas" está desativado, e os detalhes abaixo dele podem ser recolhidos com o botão ao lado de "Informações", para que a visualização preencha o painel; o Arke lembra a escolha. (#273) (#554) (#180)
- O cartão Geral da janela Propriedades agora lista as dimensões de uma imagem e para onde aponta um link simbólico ou uma junção, e as duas colunas de cartões são equilibradas para que a mais curta não deixe um espaço vazio. Em Propriedades, "Alterar..." ao lado de "Abre com" agora permite escolher o aplicativo padrão para esse tipo de arquivo, como no Explorador de Arquivos, em vez de abrir o arquivo. (#830)
- O Quick Look agora reproduz arquivos de áudio como faz com vídeos, com uma barra para reprodução e pausa, a posição e a duração, e sua janela pode ser redimensionada arrastando as bordas: o Arke lembra o tamanho, e um clique duplo em uma borda restaura o dimensionamento automático daquele lado. Left e Right agora sempre navegam para o arquivo anterior e o próximo em cada visualização, como no Windows Photos (Up e Down ainda movem por linha na visualização de ícones), e a dica na parte inferior informa isso; passar para outro arquivo com as teclas de seta faz os leitores de tela anunciarem seus detalhes (tipo, tamanho), como quando o Quick Look é aberto, não apenas o nome. A lista de itens que o Quick Look mostra para uma pasta pode ser clicada: isso fecha o Quick Look, entra na pasta e seleciona o item, como faz a lista do painel de visualização. O Quick Look também é um comando em Configurações > Atalhos do teclado, com Space e Shift+Space como teclas padrão; remova-as lá para impedir que Space abra o Quick Look. (#546) (#795) (#508)
- Arquivos raw de câmera (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 e outros) mostram a visualização incorporada como miniatura, no painel de visualização e no Quick Look, com a câmera e a exposição, sem nenhum codec raw instalado (#333)
- A Lixeira funciona mais como uma pasta: seus itens mostram miniaturas e ícones de arquivo como os arquivos em outros locais, podem ser selecionados arrastando um retângulo de seleção a partir de um espaço vazio e podem ser arrastados para uma pasta (em uma guia, na barra lateral ou na área de trabalho) ou recortados e colados nela para restaurá-los ali, como no Explorador de Arquivos. Ela responde às mesmas teclas que uma pasta: Home, End, Page Up e Page Down navegam pelos itens, Shift+Delete exclui permanentemente (com a mesma confirmação), o menu do item tem teclas de acesso (D para Excluir permanentemente, também com Shift) e, na confirmação, Left e Right movem entre os botões e Y ou N respondem. A linha da Lixeira na barra lateral tem "Esvaziar Lixeira" e "Restaurar tudo" no menu de clique com o botão direito; ambos pedem confirmação antes, como os botões da página. Esvaziá-la logo após excluir arquivos aguarda um momento pelos arquivos que o sistema ainda está retendo, em vez de informar "acesso negado", informa quantos itens foram excluídos e quantos não puderam ser e avisa para tentar novamente em instantes quando um ainda estiver em uso. (#372) (#812) (#739) (#795) (#844) (#679) (#899)
- O menu de clique com o botão direito de um resultado de pesquisa tem "Abrir local do arquivo" (esta guia, com o item selecionado) e "Abrir local do arquivo em nova guia"; com resultados de várias pastas selecionados, a opção de nova guia abre cada pasta em sua própria guia, até 8 (#487) (#695)
- Configurações › Aparência tem três blocos de tema (Claro, Escuro, Sistema), com "Estilo escuro" abaixo deles para escolher qual tema escuro Escuro e Sistema usam, uma fileira de amostras redondas de cor de ênfase, com "Personalizada" abrindo a faixa de matiz e o código da cor, e um único cartão "Plano de fundo da janela" para o material e a tonalidade. As configurações alteradas também podem ser revertidas pelo menu de clique com o botão direito, uma página inteira com "Redefinir esta página", ou tudo com "Redefinir tudo para os padrões" em Geral, que pede confirmação antes e pode ser desfeito; favoritos, o menu de contexto, atalhos, exclusões de pesquisa e o modo como o Arke funciona com o Windows (abertura de pastas, Win+E, menu Iniciar, inicialização ao entrar, execução em segundo plano) são mantidos.
- Configurações agora tem onze páginas mais organizadas, que marcam o que você alterou, com um ↺ para reverter cada alteração.
- Agora há um comando "Mostrar ou ocultar extensões de nomes de arquivos": encontre-o na paleta de comandos ou atribua um atalho a ele em Configurações > Atalhos do teclado (ele não tem nenhum por padrão). (#880)
- Clicar na contagem de itens na barra de status agora mostra o tamanho da pasta: primeiro o dos arquivos nela, depois o total com as subpastas, assim que calculado em segundo plano. Clique novamente para ocultá-lo. (#775)
- Com as guias na parte superior, a faixa de guias pode ficar na barra de título: as guias, "+" e o botão Espaços de trabalho compartilham a linha com os botões da janela, a pesquisa passa para a caixa de caminho (sua lupa ou Ctrl+F a transforma na caixa de pesquisa), uma lista "Todas as guias" aparece quando as guias não cabem mais, e o botão que move as guias de volta para a barra lateral fica na linha do título. Voltar, avançar e atualizar também podem ficar no início da barra de título. Ali, as guias mantêm sua largura normal em vez de encolher ao lado de um grande espaço vazio, e Configurações, Início e a Lixeira exibem sua caixa de pesquisa onde fica a caixa de caminho de uma guia de pasta; caso contrário, a caixa de pesquisa das páginas fica onde fica a de uma guia de pasta, com a mesma largura, para que alternar entre guias a mantenha no lugar.
- Pressionar Up na raiz de uma unidade (C:\) agora abre o Início com o foco do teclado nessa unidade, para que um leitor de tela anuncie onde você chegou, e o botão Up não fica mais desativado ali. Novo comando "Ir para o Início" na paleta de comandos, ao qual você pode atribuir um atalho em Configurações › Atalhos do teclado. (#878)
- O guia de configuração agora é uma página de boas-vindas, a primeira guia na primeiríssima inicialização do Arke, com o que a maioria das pessoas quer já selecionado: um único Começar aplica tudo (os hábitos do Explorador de Arquivos, a aparência, suas pastas de Acesso rápido como favoritas; nada muda no Windows, a menos que você escolha) e a guia se transforma em Início, enquanto Personalizar mostra todas as escolhas na mesma página, agora com a posição das guias. Configurações › Sobre e atualizações › Página de boas-vindas a abre novamente.
- A página Novidades agora começa com os destaques de uma versão em cartões, cada um com uma imagem, e agrupa os outros novos recursos e correções abaixo deles, com a quantidade. Ela se abre automaticamente somente após uma atualização que traz destaques (também quando a versão que os tinha foi ignorada); após outras atualizações, um aviso no canto informa que o Arke foi atualizado e a abre.
- Os espaços de trabalho são mais fáceis de encontrar: o menu de clique com o botão direito de uma guia e o menu do cabeçalho Guias têm "Salvar guias como espaço de trabalho…" e listam os espaços de trabalho salvos, cada um aberto com um clique. Um novo espaço de trabalho recebe o nome de suas guias ("Downloads + 2") em vez de "Espaço de trabalho", e ainda pode ser renomeado; um espaço salvo pode ser atualizado com as guias abertas no momento por meio de "Atualizar com as guias atuais", ao lado de Renomear e Excluir em sua linha no painel Espaços de trabalho, e a notificação oferece Desfazer, mas os espaços de trabalho ainda nunca mudam por conta própria. Um espaço de trabalho salvo também lembra quais pastas foram expandidas na lista Detalhes ("Expandir pastas na lista") e as expande novamente quando é aberto. (#445) (#760)

### Correções

- Um arquivo movido da área de trabalho para uma pasta no Arke não deixa mais seu ícone na área de trabalho, e as janelas do Explorador de Arquivos e a área de trabalho agora são atualizadas imediatamente depois que o próprio Arke move, copia, exclui, renomeia ou cria itens (#831)
- Configurações › Sobre e atualizações: "Novidades nesta versão" e "Mostrar novidades após atualizar" agora ficam logo abaixo do cartão de atualização, e a descrição da última opção informa que ela abre uma guia somente para versões com destaques; o caminho de download, o arquivo de configurações e a remoção são linhas simples em "Rede e locais de arquivos", e a data da última verificação é formatada como a lista de arquivos formata datas no seu idioma. Em Configurações › Navegação, "Barra de status sob a lista" é uma linha própria, em vez de uma linha sob "Mostrar caixas de seleção".
- A cor de ênfase "Windows" agora é a mesma mostrada pelas Configurações do Windows, não uma mistura mais escura dela, e acompanha as alterações quando ela muda com o papel de parede. (#958)
- As teclas Browser Back e Browser Forward e os gestos de voltar e avançar de software de mouse e de gestos agora navegam para trás e para frente como Alt+Left e Alt+Right (#472)
- Colar do histórico de um gerenciador de área de transferência (como Ditto ou CopyQ) agora funciona no Arke: o item é colado na caixa de texto com foco ou na lista de arquivos, em vez de nada acontecer.
- Agora você pode arrastar um retângulo de seleção a partir de um espaço vazio na coluna atual da visualização em colunas para selecionar vários itens. (#797)
- Manter Ctrl pressionado e arrastar um de vários itens selecionados copia todos eles, como no Explorador de Arquivos, não apenas aquele sob o ponteiro.
- A cópia de arquivos agora fica visível: os itens copiados piscam por um instante. Os itens recortados também permanecem esmaecidos na coluna esquerda da visualização em colunas depois que você abre uma pasta ao lado deles
- "Extrair para name\" não adiciona mais uma segunda pasta quando o arquivo compactado já é uma única pasta: seu conteúdo vai direto para "name\". Conjuntos RAR nomeados com a regra "último número + 1" do WinRAR (como `name.1.rar` e `name.2.rar`) agora são extraídos com todos os seus volumes, e, no Windows 10, extrair um arquivo RAR, 7z ou tar xz / bzip2 / zstd informa que o Windows 10 não oferece suporte ao formato, em vez de sugerir que o arquivo possa estar danificado; "Abrir com o aplicativo padrão" ao lado passa o arquivo ao programa associado a ele no Windows. (#450) (#858)
- Um arquivo cujo tipo o Windows abre com o Arke (um .7z configurado para abrir com o Arke) agora aparece selecionado em sua pasta com uma observação, em vez de o Arke abrir janela após janela até travar; e uma solicitação que fica indo e voltando entre o Arke e o Explorador de Arquivos em poucos segundos é ignorada
- Um arquivo recente no Início agora tem "Remover dos arquivos recentes" no menu de clique com o botão direito, como no Explorador de Arquivos: isso remove o arquivo da lista imediatamente. (#696)
- A visualização de ícones agora centraliza sua grade: o espaço à esquerda da primeira coluna de ícones é igual ao espaço à direita da última, em vez de cerca de 5 px à esquerda e 30 px à direita. (#854)
- A janela de candidatos do método de entrada aparece sob a caixa de pesquisa e a caixa de nova guia quando a digitação começa nelas vazias, em vez de em um canto da tela. (#876)
- Área de Trabalho, Downloads, Documentos, Imagens, Música e Vídeos mostram seus próprios ícones na lista de arquivos, também depois que você os move para outra unidade, em vez de uma pasta comum (#915)
- Os relatórios de problemas agora incluem o log de antes da última reinicialização do Arke e muito mais linhas recentes, para que o que aconteceu alguns minutos antes ainda esteja lá. Em compilações mais antigas do Windows 10, o log não recebe mais uma linha de erro para cada janela aberta ou fechada, e as linhas de erro da camada de janelas agora informam de qual arquivo vêm.
- Uma janela que estava maximizada quando você fechou o Arke pela última vez agora abre maximizada imediatamente, sem aparecer primeiro no tamanho padrão (#244)
- Com "Selecionar um item quando o ponteiro repousar sobre ele" ativado, mover o ponteiro sobre outro item enquanto um menu de contexto está aberto não altera mais a seleção, para que Excluir e os outros comandos do menu ajam sobre o item em que você clicou com o botão direito. (#935)
- No tema escuro, menus e listas suspensas não têm mais uma borda preta e uma sombra dura, mas uma sombra suave como a das caixas de diálogo, e, com uma tonalidade de plano de fundo definida, menus, listas suspensas, dicas de ferramenta e caixas de diálogo também assumem a tonalidade (#798)
- Os locais de rede não são mais listados duas vezes, e um local removido permanece removido quando você o visita novamente, até digitá-lo na barra de endereços. (#250)
- Digitar uma página do Painel de Controle como o Explorador de Arquivos a mostra (por exemplo, `Control Panel\Hardware and Sound`), uma pasta `shell:` ou um objeto `::{CLSID}` na barra de endereços agora abre esse item no Explorador de Arquivos; uma página que o Windows não lista ali informa que não foi possível encontrá-la, e as pastas continuam sendo abertas no Arke (#504)
- A barra lateral aberta sobre a recolhida agora fecha quando o ponteiro sai da janela, em vez de permanecer aberta. (#841)
- Uma operação aguardando na fila agora mostra sua posição, como "Na fila (2 de 5)". (#741)
- F2 renomeia um favorito, uma unidade ou um local de rede na barra lateral, e um favorito na Página inicial pode ser renomeado mesmo com a barra lateral recolhida e os Favoritos recolhidos. (#795)
- Com a opção "Mostrar extensões de nomes de arquivos" desativada, a renomeação de um arquivo agora mostra apenas o nome sem a extensão, e a extensão é mantida, como no Explorador de Arquivos. Ao clicar em outro item durante a renomeação, a seleção permanece no item clicado; antes, voltava para o item renomeado. (#663) (#874)
- Na exibição Detalhes e na exibição de colunas, arrastar a partir do espaço vazio de uma linha não selecionada (depois do nome, entre colunas, ao lado do tamanho) agora desenha um retângulo de seleção, como no Explorador de Arquivos; os itens selecionados ainda podem ser movidos ou copiados ao serem arrastados de qualquer parte da linha, e qualquer item pode ser movido ou copiado ao ser arrastado pelo ícone ou pelo texto. (#917) (#871) (#973)
- Clicar dentro de texto em persa, árabe ou hebraico na caixa de renomeação, na janela Propriedades, na caixa de pesquisa e na barra de endereços agora posiciona o cursor onde você clicou, e o cursor é desenhado onde realmente está (#868)
- Os leitores de tela leem os nomes dos arquivos como a lista os exibe: sem a extensão enquanto as extensões estiverem ocultas. (#880)
- Com o NVDA já em execução ao abrir uma janela do Arke, ele agora acompanha o foco do teclado nessa janela desde o início, lendo cada item conforme você percorre a lista de arquivos ou o Quick Look. Antes, o NVDA às vezes verificava a janela um instante antes de o suporte a leitores de tela do Arke estar pronto e depois permanecia em silêncio durante a navegação pelo teclado.
- Arrastar a caixa de pesquisa agora move a janela de verdade, como o restante da barra de título; na 0.11, a janela ficava parada.
- Ao clicar na caixa de pesquisa vazia, a pesquisa agora começa no escopo escolhido em Configurações › Pesquisa, assim como Ctrl+F; a configuração foi renomeada para "Escopo de pesquisa padrão". (#896) (#833)
- A pesquisa nas subpastas e no PC inteiro ignora maiúsculas e minúsculas, como o Explorador de Arquivos: "Heronite" agora também encontra heronite.zip
- Ctrl+Alt+Space adiciona o item sob o cursor à seleção ou o remove dela, como Ctrl+Space: use-o onde Ctrl+Space ativa e desativa o método de entrada em chinês. (#944)
- Os atalhos (arquivos `.lnk` e `.url`) agora mostram a pequena seta de atalho no ícone, como no Explorador de Arquivos, em todos os tamanhos de ícone
- A gravação de um atalho como Ctrl+Shift+- agora mostra e anuncia as teclas pressionadas, em vez do símbolo com Shift (Ctrl+_), e os atalhos salvos anteriormente são exibidos da mesma forma (#883)
- Em uma guia dividida, fica mais fácil distinguir o lado ativo: além da borda de destaque, o fundo recebe uma leve tonalidade da cor de destaque
- O gesto de pinça em um touchpad de precisão agora ajusta o tamanho dos ícones, como Ctrl+roda do mouse. (#825)
- Uma pasta que você exclui ou move no Arke agora sai imediatamente da árvore de pastas na barra lateral, e as pastas que outros programas criam ou excluem na pasta que você está visualizando também são adicionadas ou removidas dela; as demais pastas da árvore são atualizadas quando você as expande novamente. (#914)
- Os dígitos da interface agora têm todos a mesma largura, fazendo com que nomes e números como "202611" e "202622" fiquem alinhados como no Explorador de Arquivos.
- O aviso "Movido para a Lixeira" (e outros avisos) agora sempre se fecha sozinho após o tempo habitual, mesmo quando você exclui várias vezes seguidas; ele só permanece aberto enquanto o ponteiro estiver sobre ele. (#887)
- Com as atualizações automáticas ativadas, uma atualização encontrada agora aparece como um único cartão que muda no mesmo lugar ("Versão 0.12.0 encontrada, baixando em segundo plano: 43%", depois "Reiniciar agora"), em vez de primeiro exibir "disponível" com botões por um instante. Ativar as atualizações automáticas faz a verificação imediatamente; uma atualização baixada enquanto o Arke é executado em segundo plano sem nenhuma janela aberta é instalada imediatamente, para que a próxima janela seja a nova versão; uma versão de teste mais recente que a versão estável informa quando ocorrerá a transição; e Configurações mostra quando o Arke verificou pela última vez. A atualização do Arke também não pede mais que você atualize manualmente o serviço de pesquisa em segundo plano todas as vezes; Configurações só oferece a atualização quando o serviço instalado é antigo demais para funcionar com esta versão.
- Win+E continua abrindo o Arke enquanto ele é executado em segundo plano, em PCs em que o Windows envia o Win+E diretamente ao Explorador de Arquivos; antes, o atalho podia voltar a abrir o Explorador de Arquivos após algum tempo, até o Arke ser reiniciado (#34)

## 0.11.2 (2026-12-04)

### Correções

- Na janela Propriedades, Tab e Shift+Tab movem o foco entre os controles, Espaço marca ou desmarca as caixas de seleção Somente leitura e Oculto, e os leitores de tela as leem como caixas de seleção com seu estado, inclusive "some" (#795)
  
Quando uma operação de arquivo falha enquanto o foco do teclado está na lista de arquivos, como ao excluir um arquivo em uso, o foco passa para o botão Repetir ou Fechar da mensagem de erro e os leitores de tela leem a mensagem; Esc volta para a lista, e F6 alcança uma mensagem de erro exibida (#795)
- Os menus de Início, da barra lateral e das guias agora têm teclas de acesso, sublinhadas como no menu da lista de arquivos e informadas aos leitores de tela, e pressionar uma letra executa o item correspondente. O botão Abrir com do Quick Look também tem uma tecla, Ctrl+Shift+Enter, e os botões informam suas teclas. Tab no painel Opções de exibição circula da última opção para a primeira (#795)
- Os leitores de tela podem ler a tecla de atalho (como Alt+Enter) e a tecla de acesso de cada item do menu de contexto, como nos menus do Explorador de Arquivos (#795)
- Os menus dos cartões de Início, das guias, das linhas da barra lateral e do histórico de Voltar e Avançar recebem o foco do teclado ao serem abertos: as teclas de seta, Home, End, Enter e Esc funcionam neles, os leitores de tela leem cada item, e o foco do teclado volta para onde estava quando o menu se fecha (#795)
- Os leitores de tela agora leem o Quick Look (com o tipo e o tamanho do item) enquanto ele está aberto, e a janela Propriedades assim que ela se abre, em vez de permanecerem em silêncio (#795)
- Leitores de tela e teclado: Enter em um item da Lixeira abre seu menu (Restaurar, Abrir local original, Excluir permanentemente); a página exibida quando uma pasta não pode ser aberta deixa o foco do teclado em Repetir ou Entrar, com Tab e as setas para navegar entre seus botões; Entrar não faz mais a mensagem ser lida novamente sobre a caixa de diálogo de entrada; uma restauração ou exclusão permanente que falha na Lixeira coloca o foco do teclado na respectiva mensagem (#795)
- O comando "ler barra de status" do NVDA (NVDA+End) agora lê a contagem de itens e a seleção da pasta atual (#795)
- Com o Arke instalado para todos os usuários e "Abrir pastas no Arke" ativado, os programas executados como administrador (como "Abrir local do arquivo" do Gerenciador de Tarefas) abrem pastas no Arke em vez de falhar com "Classe não registrada"; o Arke continua sendo executado como você, não como administrador (#451)
- Os programas executados como administrador (como "Abrir local do arquivo" do Gerenciador de Tarefas) agora abrem pastas no Arke para todas as cópias do Arke, não apenas em uma instalação para todos os usuários: ativar "Abrir pastas no Arke" solicita uma vez a aprovação do administrador, e o Arke continua sendo executado como você. Se a solicitação for recusada, somente esses programas continuam usando o Explorador de Arquivos, e as Configurações oferecem "Corrigir" para solicitá-la novamente; desativar a configuração desfaz isso novamente (#451, #629)
- Depois de "Gravar com o Explorador de Arquivos" em um disco virgem, as janelas que o Explorador de Arquivos abre nessa unidade durante a gravação permanecem no Explorador de Arquivos em vez de serem abertas novamente no Arke (#470)
- Uma pasta sincronizada por um provedor de nuvem, como o Synology Drive, mantém o próprio nome nos favoritos e em Este PC, em vez de mostrar o nome do provedor. (#801)
- "Mostrar na pasta" de outros programas não falha mais repetidamente com "Classe não registrada" depois que o Arke que eles costumavam iniciar foi movido ou excluído: com "Abrir pastas no Arke" ativado, o Arke recria a cada inicialização o registro usado por eles (#750, #793)
- Na caixa de diálogo "Alguns nomes já estão em uso", o foco do teclado começa em Continuar, Tab alcança todos os botões, incluindo Manter ambos, Substituir e Ignorar de cada item, e Enter e Espaço os acionam, para que usuários de leitores de tela possam respondê-la (#795)
- Início, Lixeira e Configurações na barra lateral se abrem como uma pasta: Ctrl+click abre a página em uma nova guia em segundo plano, Ctrl+Shift+click ou Ctrl+middle click abre uma nova guia em primeiro plano, e Ctrl+click não fecha mais uma página Configurações aberta. (#591, #787)
- Todos os controles da caixa de diálogo de unidade de rede e da caixa de diálogo Workspaces podem ser alcançados com Tab: suas caixas de texto são paradas de Tab, Tab não fica mais preso no nome do workspace, e as linhas de opções (tipo de conexão, letra da unidade, método de entrada) são, cada uma, uma única parada, e as teclas de seta escolhem uma opção. A confirmação da Lixeira recebe o foco do teclado ao se abrir, de modo que Enter, Esc e Tab funcionam nela imediatamente (#795)
- Na densidade compacta, a barra de uso da última unidade em Este PC na barra lateral não é mais cortada. (#673)
- Os ícones de pasta personalizados dos favoritos permanecem nítidos na barra lateral enquanto a página Início ou Configurações está aberta. (#761)
- É possível digitar espaços novamente ao renomear um favorito na barra lateral (#807)
- A filtragem de uma pasta na caixa de pesquisa ignora maiúsculas e minúsculas: digitar "Heronite" agora encontra heronite#2.0.0.zip
- Os favoritos na página Início mostram o ícone personalizado de uma pasta, como na barra lateral
- Renomear no menu de um favorito em Início funciona também com a barra lateral recolhida, e F2 em um favorito em Início o renomeia. Recolher a barra lateral com Ctrl+B enquanto o foco do teclado está nela o move para a pasta em vez de perdê-lo (#795)
- Digitar na caixa de pesquisa de Início agora fecha as opções de pesquisa abaixo dela, como em uma pasta, em vez de deixá-las cobrindo os resultados
- O foco do teclado não fica mais sem destino, situação em que Tab e os atalhos param de funcionar e um leitor de tela fica em silêncio: Esc no menu de uma linha da barra lateral volta para a linha; Voltar e Avançar entre uma pasta e Início ou a Lixeira movem o foco do teclado para o que é exibido; um botão que fica cinza enquanto executa a ação (Corrigir, Continuar no prompt de administrador) mantém o foco do teclado; Parar e Desbloquear na janela Propriedades deixam o foco na janela; Voltar à primeira etapa do guia de configuração coloca o foco no guia. Se algo mais ainda o remover, ele passa para o local mais próximo que ainda está disponível. Com a barra lateral recolhida, Tab em Início e na Lixeira também alcança a caixa de pesquisa da página (#795)
- Os botões na parte inferior do menu de contexto (Recortar, Copiar, Renomear, Excluir) podem ser alcançados com as teclas de seta e são lidos pelos leitores de tela: Seta para baixo a partir do último item leva a eles, Esquerda e Direita movem o foco entre eles, e Enter aciona um deles. Seta para cima a partir do primeiro item ainda leva a "Mais opções" (#795)
- Clicar com o botão direito fora de um menu aberto, inclusive bem junto à borda, agora o fecha e abre o menu do que está sob o ponteiro, como no Explorador de Arquivos (#600)
- Quando um menu do botão direito leva mais de 5 segundos para ser lido, o log agora informa em que etapa está travado e quais extensões estão envolvidas. Um tipo de item cujo menu foi abandonado não é mais lido antecipadamente, para que uma extensão travada não atrase também o próximo menu (#726)
- Os menus de Início, da barra lateral e das guias permanecem abertos quando Ctrl, Shift ou Alt é pressionado sozinho, como faz o menu da lista de arquivos, de modo que pressionar Ctrl para silenciar um leitor de tela não os fecha mais (#795)
- F6 em Início e na Lixeira percorre apenas o que a página mostra, em vez de deixar o foco do teclado na exibição de pastas oculta, e os leitores de tela leem a pasta em que as setas estão nas sugestões da barra de caminhos (#795)
- Na janela Propriedades, o foco do teclado permanece na linha SHA-256 enquanto Calcular se transforma em Cancelar e depois em Copiar, e Tab continua funcionando depois que um botão como Desbloquear desaparece (#795)
- Com a barra lateral recolhida, os favoritos mostram o ícone personalizado da pasta, como na barra lateral completa (#808)
- Na Lixeira, a tecla Menu, Shift+Menu e Shift+F10 abrem o menu do item que está com o foco do teclado, e as teclas de seta, Enter e Esc funcionam nesse menu, que os leitores de tela agora leem (#795)
- Clicar com o botão direito em qualquer lugar de uma caixa de texto (pesquisa, renomeação, barra de endereços) mantém o texto selecionado, de modo que Recortar e Copiar no menu ajam sobre ele, como no Explorador de Arquivos (#693)
- Arrastar arquivos com o botão direito dentro do Arke ou para fora, até o Explorador de Arquivos, mostra o menu para escolher copiar, mover ou criar atalho ao soltar, também na pasta em que estão e em uma pasta de outra guia (#667)
- O texto selecionado em árabe ou hebraico nas caixas de pesquisa, renomeação e endereço agora é realçado por completo, inclusive com Selecionar tudo (#692)
- Com Subpastas ou Este PC como escopo de pesquisa da caixa de pesquisa, a caixa vazia não transforma mais a lista em resultados de pesquisa vazios: a lista mantém os arquivos da pasta até que você digite, como no Explorador de Arquivos, de modo que Tab continua da caixa para os arquivos (#795)
- Tab na caixa de pesquisa vai direto para a lista de arquivos, como no Explorador de Arquivos, em vez de parar nas opções de pesquisa abaixo dela. Alt+Down, ou Enter na caixa vazia, as abre (#795)
- Shift com a tecla Menu abre o menu de contexto com os comandos extras que o Windows mostra apenas com Shift, como Shift+right-click (#795)
- Shift+F10 e a tecla Menu abrem o menu da linha da barra lateral que está com o foco do teclado, o mesmo menu que o clique com o botão direito abre (#795)
- Deixar o ponteiro sobre o botão Maximizar mostra os layouts de encaixe do Windows 11, e um clique duplo na barra de título maximiza ou restaura a janela de primeira, mesmo logo depois de o ponteiro chegar ali
- Em uma guia dividida, um lado no modo de exibição de colunas não tem mais um painel de visualização vazio ao lado da própria coluna de visualização (#806)
- Desfazer a divisão de uma guia mantém o lado em que você está e fecha o outro, em vez de transformá-lo em uma nova guia, para que dividir e desfazer a divisão não acumulem mais guias. Ctrl+Shift+T traz o lado fechado de volta como uma guia. (#796)
- O Quick Look reproduz vídeos panorâmicos e de alta resolução (como um filme 3840x1608) preenchendo a janela, em vez de exibi-los pequenos no centro, com preto ao redor
- Arrastar uma borda da janela sempre a redimensiona; um clique na borda não é mais repassado ao que está sob o ponteiro (#658)
- Em uma pasta do WSL, excluir (inclusive com Shift+Delete), mover, renomear ou criar itens no Arke agora atualiza a lista imediatamente, em vez de somente após uma atualização manual. (#804)

## 0.11.1 (2026-12-03)

### Correções

- Com "Abrir pastas no Arke" ativado, um endereço de servidor sozinho, como `\\192.168.1.5`, digitado no Win+R, abre no Arke e lista seus compartilhamentos, em vez de abrir o Explorador de Arquivos (#676)
- No modo de exibição de ícones, as caixas de seleção dos itens são desenhadas sobre as miniaturas, em vez de ficarem ocultas sob elas (#746)
- No modo de exibição de colunas, os itens na coluna pai podem ser arrastados como qualquer outro item, e a coluna rola quando um arraste se aproxima da parte superior ou inferior (#525)
- As caixas de diálogo de confirmação agora funcionam pelo teclado como as do Explorador de Arquivos: elas abrem no botão de confirmação, Left, Right e Tab movem entre os botões com um anel de foco visível, e Space ou Enter acionam o botão em que o foco está, para que mover para Cancelar e pressionar Space não exclua mais (#564)
- Arrastar arquivos sem manter nenhuma tecla pressionada os move na mesma unidade e os copia para outra, como no Explorador de Arquivos; uma configuração pode fazer com que sempre copie
- As barras de uso das unidades no Início e na barra lateral estão novamente na cor de destaque, para que uma nova cor de destaque apareça no Início imediatamente; uma unidade quase cheia ainda fica vermelha (#716)
- O menu exibido após arrastar com o botão direito lista o que outros programas adicionam para a pasta de destino, como "Extrair aqui" do 7-Zip (#719)
- Os arquivos soltos em um programa (.exe, .bat ou .cmd, ou um atalho) são abertos com ele, como no Explorador de Arquivos (#458)
- Continuar como administrador não pergunta mais uma segunda vez sobre os mesmos nomes já usados: a escolha anterior, como Substituir, é mantida enquanto os arquivos permanecerem inalterados (#586)
- Os itens recusados por falta de permissão (em Arquivos de Programas, por exemplo) agora geram uma pergunta no próprio cartão da operação: Continuar solicita permissão de administrador e conclui a operação, Ignorar os deixa como estão. Já ao renomear ou criar uma pasta, a pergunta aparece em uma caixa de diálogo. Responder não à solicitação do sistema não altera nada, e o Arke pergunta novamente (#586)
- As pastas arrastadas de outro programa para os Favoritos são verificadas ao serem soltas, para que uma pasta temporária, como uma arrastada do 7-Zip, não seja mais fixada
- Um favorito arrastado para fora da barra lateral e solto em uma pasta permanece nos Favoritos, em vez de ser removido
- Voltar ou Subir mantém a pasta de onde você veio selecionada e visível quando os tamanhos das pastas estão ativados e a lista está classificada por tamanho (#161)
- Uma pasta colada em um link para uma pasta com o mesmo nome (uma junção ou um link simbólico) é mesclada a ela, e apenas os arquivos com o mesmo nome dentro dela geram uma pergunta, em vez de oferecer apenas Manter ambos ou Ignorar (#713)
- Uma guia agora acompanha sua pasta quando a pasta, ou uma acima dela, é renomeada em Propriedades ou no Explorador de Arquivos, em vez de permanecer no caminho antigo com "caminho não encontrado" (#690)
- Um arquivo em um compartilhamento cujo caminho tem mais de 260 caracteres abre como ele mesmo, e "Abrir com" mostra sua extensão real, como no Explorador de Arquivos (#712)
- Com monitores em diferentes escalas de exibição, a janela Propriedades abre no monitor da janela que a abriu, em seu tamanho habitual, e uma janela restaurada em outro monitor mantém o tamanho salvo (#466)
- "Mais opções" abre mais rápido e não falha mais quando você clica com o botão direito novamente enquanto ainda está carregando: um novo menu não fica esperando atrás de um já fechado, o processo de menu em espera é preparado com os tipos de itens em que você clica com o botão direito, e os submenus que demoram a ser preenchidos, como "Abrir com", são preenchidos logo após o restante, em vez de atrasá-lo (#726)
- Os atalhos de rede do Explorador de Arquivos aparecem na barra lateral, e um atalho de pasta abre no destino, em vez de em uma pasta contendo target.lnk (#744)
- Os documentos do Word, Excel e PowerPoint mostram uma miniatura nos modos de exibição de ícones quando o Windows tem uma para eles (a imagem que o documento contém ou uma gerada pelo pacote de escritório instalado), como no Explorador de Arquivos
- Abrir vários arquivos selecionados (Abrir no menu ou Enter) os envia ao programa de uma só vez, como faz o Explorador de Arquivos, para que três vídeos sejam abertos como uma lista de reprodução em uma única janela do reprodutor, em vez de três janelas (#747)
- Abrir uma pasta ou arquivo logo após renomeá-lo, como pressionar Enter logo depois de nomear uma nova pasta, o abre com o novo nome, em vez de às vezes falhar com "caminho não encontrado"
- A janela Propriedades acompanha a escala da interface
- "Reabrir guia fechada" está sempre no menu de uma guia, acinzentado quando nenhuma guia foi fechada, e também está no menu da janela, no espaço vazio da barra de título (#668)
- Arrastar arquivos com o botão direito de outro programa, como o Explorador de Arquivos, para o Arke mostra o menu para escolher copiar, mover ou criar atalho ao soltá-los (#667)
- A tecla "Pesquisar neste PC", sem nenhuma janela aberta, coloca o cursor na caixa de pesquisa mesmo quando novas janelas abrem no Início, em vez de o Início abrir sobre a pesquisa (#708)
- Alternar entre versões, como a versão de lançamento e uma versão candidata a lançamento, não redefine mais suas configurações, e as configurações que esta versão não conhece são mantidas
- Os ícones de programas, atalhos e arquivos de ícone ficam nítidos no modo de exibição de ícones, também em telas com escala (#748)
- A pesquisa de atalhos de teclado encontra um comando por qualquer uma de suas teclas, como Próxima guia por Ctrl+PageDown, não apenas pela primeira
- "Mostrar na pasta" de outro programa agora traz uma janela minimizada do Arke para a frente quando a pasta já está aberta (#669)
- O Início na parte superior da barra lateral e Configurações na parte inferior se alinham aos títulos das seções e às guias, em vez de ficarem 4 pixels mais à esquerda (#686)
- As gravações de vídeo `.ts` (fluxos de transporte MPEG) são tratadas como vídeos: um quadro como miniatura, no painel de visualização e em Propriedades, e são reproduzidas no Quick Look. Os arquivos TypeScript com a mesma extensão continuam aparecendo como código
- A configuração de atualização automática agora diz que o Arke verifica cerca de uma vez por hora, como ele faz, não uma vez por dia
- Os leitores de tela leem o estado da atualização em Configurações › Sobre, como "O Arke está atualizado": com o nome do cartão Atualizações, quando ele muda, e Tab agora para nele (#322)
- A exclusão de um espaço de trabalho salvo pode ser desfeita pelo aviso exibido
- O Arke não executa mais o wsl.exe para listar as distribuições do WSL na barra lateral; ele as lê no Registro, já que alguns antivírus sinalizavam o processo, que também podia levar segundos (#734)

## 0.11.0 (2026-12-01)

### Novos recursos

- O Acrílico é um novo material de fundo no Windows 11: a barra lateral e a barra superior mostram a área de trabalho e as janelas atrás delas, desfocadas. Selecione-o em Configurações › Aparência › Material de fundo
- Os arquivos de música mostram a capa do álbum que contêm como miniatura e na visualização; músicas sem capa mantêm o ícone (#449)
- Ao registrar um atalho em Configurações, Backspace agora o limpa, permitindo deixar um comando sem tecla; Redefinir restaura o padrão (#604)
- Ao copiar ou mover itens para locais com nomes já usados, o Arke agora pergunta em sua própria caixa de diálogo, em vez da do Windows: cada item é listado com os dois tamanhos e as duas datas (o mais recente marcado), cada um com suas próprias opções Manter ambos, Substituir ou Ignorar, além de botões para todos. Pastas com o mesmo nome são mescladas, e o Arke também pergunta sobre os arquivos dentro delas; nada que apareça nesse meio-tempo é substituído
- Quando copiar, mover, excluir, renomear ou criar uma pasta exigir permissão de administrador (em Arquivos de Programas ou na raiz de C:, por exemplo), o aviso e a central de operações oferecem "Continuar como administrador": o Windows solicita a permissão e o Arke faz o resto, com seu próprio progresso e a opção Cancelar, perguntando primeiro sobre nomes já usados (#586, #575)
- Ctrl+clique com o botão do meio abre uma pasta em uma nova guia e alterna para ela (#591)
- As pastas com um ícone personalizado definido no Explorador de Arquivos (por meio do desktop.ini) também o mostram no Arke, nítido em todos os tamanhos: em ícones grandes, um ícone de 256 px preenche o bloco como uma capa. Os blocos de favoritos na barra lateral também o mostram (#274)
- Configurações › Pesquisa define onde Ctrl+F pesquisa: esta pasta, suas subpastas ou este PC (#513)
- Os arquivos do Photoshop (PSD, PSB) e do Illustrator (AI) mostram a miniatura salva dentro deles na exibição de ícones e na visualização, sem nenhum suplemento de miniaturas instalado; um arquivo salvo sem miniatura mantém seu ícone (#365)
- As Propriedades de uma unidade inteira calculam o espaço ocupado imediatamente a partir do índice de pesquisa quando Pesquisar neste PC acompanha a unidade pelo serviço de pesquisa: as pastas de build que o índice ignora são contadas durante a criação dele, para não precisarem mais ser percorridas, e uma que mudou desde então é percorrida apenas uma vez
- Uma tecla que traz o Arke para o primeiro plano a partir de qualquer programa, com o cursor em "Pesquisar neste PC": defina-a em Configurações › Atalhos de teclado; nenhuma é definida por padrão (#293)
- A visualização lista a resolução, a duração e a taxa de bits de um vídeo e a duração e a taxa de bits de um arquivo de música, como os detalhes do Explorador de Arquivos; o Quick Look mostra a resolução e a duração ao lado do tamanho (#574)
- Os botões ao lado da barra de endereços agora dependem apenas da largura da janela, não da profundidade da pasta: a barra de endereços mantém seu espaço na linha, e um caminho longo demais para ela é reduzido a "…" (clique na extremidade vazia da barra para vê-lo por inteiro) (#528)
- Nomes em chinês podem ser encontrados pelo pinyin, por extenso ou pelas iniciais: digitar baogao ou bg encontra 报告.docx e 報告.docx, em chinês simplificado e tradicional, ao filtrar uma pasta, pesquisar subpastas e pesquisar neste PC (#217)
- Modo portátil: coloque um arquivo chamado `portable` ou uma pasta `data` ao lado de arke.exe e o Arke mantém suas configurações, índice, log e miniaturas nesse local, e não grava nada além disso no Windows (#345)
- A Lixeira tem uma caixa de pesquisa na barra de título: Ctrl+F filtra a lixeira por nome ou pela pasta da qual um item foi excluído (#559)
- Textos em árabe, hebraico, persa e outros idiomas da direita para a esquerda são exibidos na ordem correta em nomes de arquivos, na barra de endereços, nas visualizações e em todos os outros lugares, em vez de invertidos; nomes longos passam para duas linhas na exibição de ícones, seguindo a ordem de leitura, e um nome abreviado termina com reticências à esquerda, onde a leitura para (#277)
- Arrastar a caixa de pesquisa move a janela, como o restante da barra de título
- A caixa de pesquisa agora mostra os filtros definidos (tipo, tamanho, data) como tokens antes do seu texto, com o escopo à direita, portanto o chip azul na barra de ferramentas da pasta foi removido; Backspace no início da caixa remove o último token e, em uma caixa estreita, eles são exibidos como uma contagem
- A contagem de itens e a seleção (quantidade e tamanho) agora aparecem em uma barra de status fina abaixo da lista, deixando mais espaço para o caminho na linha acima; Configurações › Arquivos e pastas permite ocultá-la (#528)
- Com Pesquisar neste PC ativado, a pesquisa nas subpastas de uma pasta em uma unidade local, incluindo o conteúdo dos arquivos, obtém os resultados do índice em vez de percorrer cada pasta, de modo que uma pasta grande é pesquisada muito mais rapidamente e os arquivos de nuvem somente online continuam sem ser baixados; as pastas ignoradas pelo índice ainda são pesquisadas, e os resultados de Pesquisar neste PC mostram os mesmos atributos que a listagem da pasta (#563)
- O Quick Look reproduz vídeos: eles começam a ser reproduzidos com som, com reprodução e pausa (K), busca (← e → em intervalos de 5 segundos, ou pela barra), volume e tela inteira (F ou clique duplo; Esc sai). Os controles ficam sobre a imagem e se afastam durante a reprodução. Os vídeos são decodificados na placa de vídeo em um processo separado, para que um codec que falhe ou trave nunca derrube o Arke; um vídeo que não possa ser reproduzido ali mostra seu primeiro quadro e a opção Abrir, como antes (#37)
- As miniaturas de vídeo na exibição de ícones têm uma pequena marca de reprodução, para que os vídeos sejam facilmente distinguidos das fotos (#481)

### Correções

- Leitores de tela: as unidades, pastas e itens recentes da Página inicial agora são lidos como botões, não links (#322) Os menus suspensos mudam de valor com Up, Down, Home e End enquanto fechados, como uma caixa de combinação do Windows; Alt+Down ou F4 abre a lista (#322) Tab percorre o painel de pesquisa e os botões da linha de painéis com uma única parada em cada; as teclas de seta navegam dentro deles (#322)
- Arrastar arquivos para fora do Bandizip com o arrastar e soltar rápido ativado os extrai para a pasta em que são soltos, como no Explorador de Arquivos (#553)
- Abrir uma unidade com um disco virgem agora informa que ele está virgem e oferece a opção de gravá-lo com o Explorador de Arquivos, em vez de esperar muitos segundos para não listar nada (#470)
- Pesquisar neste PC por uma única letra voltou a ser mais rápido: uma consulta à qual quase todos os nomes correspondem não faz mais um desvio inicial pelos nomes distintos
- As pastas na nuvem cujo programa de sincronização só adiciona arquivos somente online quando uma janela exibe a pasta são preenchidas com mais confiabilidade ao abri-las, e pressionar F5 em uma delas solicita seus arquivos ao programa de sincronização novamente (#319)
- O botão Visualização agora também ativa e desativa a coluna de visualização na exibição de colunas; ao desativá-la, restam apenas as colunas da pasta pai e da pasta atual (#649)
- Na caixa de diálogo de exclusão permanente, Y confirma e N cancela, como no Explorador de Arquivos (#603)
- Configurações › Menu de contexto dá a cada entrada o mesmo nome do próprio menu, em todos os idiomas (#655)
- Copiar ou mover para uma unidade que não pode manter algumas propriedades de um arquivo (uma unidade USB exFAT) não falha mais: o Arke pergunta, como o Explorador de Arquivos, se deve copiar esses itens sem elas ou ignorá-los (#613)
- Ctrl+D move os itens selecionados para a Lixeira, como no Explorador de Arquivos
- Quando a exclusão de muitos itens falha, a mensagem agora informa quantos falharam, o motivo mais comum e os nomes que você conhece, em vez de uma longa sequência de nomes de arquivos com hash (#575)
- O botão de confirmação da caixa de diálogo fica com aparência de pressionado enquanto Space é mantida pressionada sobre ele (#564)
- Uma unidade de CD ou DVD, ou uma imagem de disco montada, não oferece mais Formatar e Limpeza de Disco no menu, como no Explorador de Arquivos
- Os arquivos mantidos sobre a barra de endereços, Voltar ou uma pasta da barra lateral até que ela seja aberta podem ser soltos na área vazia da pasta aberta; antes, soltá-los não fazia nada (#596)
- Ejetar em uma unidade de CD, DVD ou óptica virtual agora ejeta o disco ou a imagem, como no Explorador de Arquivos, em vez de falhar com "está em uso" (#637, #643)
- Os arquivos arrastados da área de trabalho ou de outro programa agora seguem as teclas mantidas pressionadas, como no Explorador de Arquivos: Shift move, Ctrl copia, Ctrl+Shift cria atalhos, e o cursor mostra qual ação será feita (#609, #639)
- Quando uma operação falha em muitos itens, a mensagem de erro e a central de operações podem mostrar a lista completa dos itens com falha, com o motivo de cada um (#575)
- A Lixeira rápida não fica mais desativada até o Arke ser reiniciado quando a primeira exclusão ocorre com a lixeira vazia: essa exclusão passa pelo Windows, e a seguinte volta a ser rápida
- O cabeçalho Favoritos da barra lateral agora fica acima dos blocos de favoritos, para que eles não pareçam mais fazer parte do Início, e recolher Favoritos também oculta os blocos (#648)
- Abrir uma pasta com barras normais, como `arke /e/notes` no Git Bash, agora abre essa pasta no Arke, em vez do local padrão do Explorador de Arquivos (#550)
- A Prateleira pode ser ocultada da barra lateral como as outras seções: clique com o botão direito em sua linha › Ocultar e clique com o botão direito no espaço vazio da barra lateral para mostrá-la novamente. O conteúdo é mantido
- O Início não mostra mais o bloco "Locais de rede" quando a seção Rede está oculta na barra lateral (#584)
- O Início também tem a barra de endereços: pressione Ctrl+L ou clique nela, digite ou cole um caminho e pressione Enter para acessá-lo na mesma guia; Esc volta ao Início (#479)
- Clicar em Início na barra lateral enquanto uma guia Início é exibida não fecha mais essa guia, então "+" continua adicionando guias ao final (#581)
- O Início também tem uma caixa de pesquisa: Ctrl+F ali pesquisa Este PC na mesma guia, em vez de saltar para a pasta sob o Início (#559)
- As barras de uso das unidades no Início são cinza como as da barra lateral e só ficam vermelhas quando uma unidade está quase cheia
- Em idiomas com rótulos longos, como o espanhol, os rótulos do painel Informações não se sobrepõem mais aos valores (#597)
- A categoria de favoritos da lista de atalhos da barra de tarefas agora se chama Favoritos, para não ter mais o mesmo nome da categoria Fixados do próprio Windows (#551)
- Colar milhares de arquivos quando muitos nomes já estão em uso faz uma única pergunta e continua até o fim; se uma cópia em uma guia em segundo plano fizer uma pergunta, essa guia é trazida para a frente, em vez de a pergunta aguardar sem ser vista (#642)
- As novas janelas após a primeira agora abrem com o tamanho de janela memorizado, centralizadas, em vez do tamanho padrão (#583)
- Configurações › Sobre › Licenças também lista o material de terceiros que não é código, como os dados do Unicode CLDR que a pesquisa pinyin lê
- Caminhos longos: um nome de até 255 caracteres pode ser digitado ou colado (uma colagem maior é cortada para caber, como no Explorador de Arquivos), e itens com mais de 260 caracteres, em uma unidade ou compartilhamento de rede, são renomeados, restaurados pelo Desfazer, copiados e abertos com seus nomes e extensões reais, e uma pasta nessa profundidade se atualiza automaticamente quando seu conteúdo muda (#645)
- Clicar com o botão direito na borda de um menu aberto não o fecha mais (#600)
- Um menu de contexto aberto com o ponteiro sobre "Mais opções" não abre mais essa opção automaticamente; ela só é aberta quando o ponteiro se move (#601)
- Clicar com o botão do meio em Configurações, Lixeira ou Início abre o item em uma nova guia atrás da atual (#599)
- Uma nova guia não exibe mais por um instante uma barra lateral vazia e a página Início ao ser aberta (#588)
- As novas guias abrem onde um navegador as coloca: uma nova guia, Ctrl+T e guias da barra lateral vão para o final, e pastas abertas em novas guias a partir do conteúdo de uma guia vão logo depois dela, na ordem em que foram abertas (#656)
- O cartão de arrastar não permanece mais na tela após uma pasta ser solta em um local em que nada acontece, como sobre ela mesma (#578)
- Uma pasta do OneDrive agora mostra as setas de sincronização enquanto um arquivo dentro dela ainda está sendo enviado, em vez de uma marca de seleção verde (#619)
- Os cartões de unidade mostram o espaço livre e a barra de uso de um disco em uma unidade óptica, e uma unidade vazia continua sendo listada imediatamente (#647)
- "Abrir no Terminal" e "Duplicar guia" estão na paleta de comandos, para que Configurações › Atalhos de teclado possa atribuir uma tecla a eles (#632)
- Uma lista longa de pastas sob uma seta da barra de endereços agora tem uma barra de rolagem (#558)
- A barra de endereços é sempre desenhada como um campo, como a caixa de pesquisa, para se distinguir dos botões ao lado (#646)
- Ctrl+W fecha a janela Propriedades, como Esc (#566)
- A caixa de diálogo de exclusão permanente aberta durante uma renomeação recebe Space e Enter, em vez de Space abrir o Quick Look (#565)
- Na caixa de diálogo de exclusão permanente, Space agora confirma ao ser solto, como um botão no Windows (#564)
- Uma Lixeira grande não fica mais em "Carregando": os primeiros itens aparecem imediatamente, e os demais surgem conforme são lidos (#660)
- Ao atualizar (F5 ou pelo botão de atualização), agora há uma confirmação visual: a lista reaparece gradualmente após a pasta ser lida novamente, como no breve clarão do Explorador de Arquivos; com as animações desativadas, o botão de atualização se ilumina por um instante (#612)
- Ctrl+Shift+T restaura uma guia fechada de Início, Configurações ou Lixeira como a página correspondente, e o clique com o botão do meio em Início o abre em uma nova guia, como já ocorre com Configurações (#599, #657, #660)
- Ao continuar em execução na bandeja do sistema após o fechamento da última janela, o Arke libera a memória gráfica e os threads de miniaturas ociosos que ela deixou, para usar menos memória enquanto nenhuma janela estiver aberta (#658)
- As guias Configurações e Lixeira voltam, em seus lugares, quando as últimas guias são restauradas (#598)
- Nos resultados da pesquisa, a coluna Local pode ser redimensionada arrastando sua borda, um local longo mantém o início e o fim do caminho, e uma coluna Data de modificação estreita corta a data em vez de desenhá-la sobre a coluna seguinte (#624, #625, #626)
- Enquanto os resultados da pesquisa são exibidos em uma guia, a guia, o título da janela e a barra de endereços agora mostram "Resultados da pesquisa em …" em vez de continuar exibindo o nome da pasta (#562)
- Na exibição de dois painéis, o divisor também pode ser arrastado pelo lado direito, em vez de iniciar uma caixa de seleção no painel direito (#567)
- Na exibição dividida, a coluna Tipo agora aparece em painéis com largura suficiente para exibi-la, em vez de ser sempre omitida
- Pastas abertas pelo menu Iniciar (Documentos, Downloads e semelhantes) agora trazem o Arke para o primeiro plano, em vez de apenas fazer seu botão na barra de tarefas piscar (#573)
- As guias na faixa superior mostram o caminho completo da pasta ao passar o ponteiro sobre elas, como as guias na barra lateral (#577)
- O Arke fixado na barra de tarefas a partir de uma de suas janelas abre uma janela ao ser clicado; enquanto o Arke permanecia em execução em segundo plano, o atalho o iniciava em segundo plano e nada aparecia. Os atalhos fixados anteriormente, inclusive esse, são atualizados uma vez e continuam compartilhando o botão das janelas do Arke (#589)
- As miniaturas já vistas reaparecem mais rápido: o cache em disco as mantém em alguns arquivos grandes, em vez de dezenas de milhares de arquivos pequenos, que o antivírus não verifica mais um por um. A antiga pasta de cache é excluída uma única vez, e as miniaturas são recriadas conforme as pastas são abertas
- Em uma tela sensível ao toque, arrastar um dedo agora rola a lista de arquivos, que continua deslizando por inércia após um gesto rápido, em vez de desenhar uma caixa de seleção; para mover arquivos, pressione e segure antes de arrastar, como no Explorador de Arquivos (#378)
- Digitar na lista de arquivos agora também pula para nomes em chinês pelo pinyin: `wd` ou `wendang` seleciona 文档 (#659)
- Botões, rótulos de teclas e caixas de texto têm a mesma aparência e respondem da mesma forma em todos os lugares: um único conjunto de estilos de botão com estado pressionado e anel de foco do teclado, teclas exibidas como rótulos de tecla nas opções de Exibição, na paleta e no Quick Look, e uma aparência única para as caixas de texto
- Controles mais organizados: os comandos Copiar aqui, Mover aqui e Limpar da bandeja são botões de verdade com ícones, as teclas de atalho aparecem como rótulos de tecla simples, as linhas do menu de contexto são reordenadas com a mesma fluidez dos favoritos, o campo do caminho de download mostra a dica inteira e os segmentos selecionados ficam arredondados na base
- Barra lateral mais fluida e uniforme: as guias e os cartões de favoritos do Início são arrastados como os blocos de favoritos (o item arrastado deixa seu lugar vazio e desliza para o novo lugar ao ser solto), o realce da pasta atual e da guia ativa passa para o novo item, em vez de saltar, a linha do Início se alinha às guias e à barra de caminho ao lado, e a Tonalidade do plano de fundo pode deixar a barra lateral e a barra superior da mesma cor da lista de arquivos, branca ou escura (#576, #574)
- Sem o serviço de pesquisa, os arquivos adicionados enquanto o Arke estava em execução ainda são encontrados por Pesquisar neste PC depois que o Arke reinicia, em vez de só após a recriação do índice
- Win+E com o Arke minimizado agora traz a janela para a frente de forma confiável, em vez de às vezes deixá-la atrás do outro programa (#573)
- Janelas abertas em um segundo monitor com outra escala de exibição, como Propriedades, mantêm o tamanho que receberam, em vez de terem a escala aplicada duas vezes (#466)
- Os arquivos no WSL podem ser copiados para uma unidade do Windows, inclusive os com nomes terminados em ponto ou espaço; links do Linux e outros arquivos especiais, que o Windows não consegue ler, são listados como itens com falha, em vez de impedirem o andamento da cópia (#594)
- Os arquivos copiados dentro de uma pasta compactada (zip) no Explorador de Arquivos agora podem ser colados no Arke

## 0.10.3 (2026-11-29)

### Correções

- Um favorito solto sobre a faixa de guias volta ao lugar, em vez de ser removido (#548)
- Os arquivos arrastados do Explorador de Arquivos até a borda de um favorito agora são movidos para dentro dele, em vez de nada acontecer (#556)
- Ativar "Abrir pastas no Arke" não cria mais uma entrada temporária no Registro que alguns programas antivírus sinalizam como um ataque (#540)
- As visualizações de Markdown não mostram mais tags HTML como texto: as imagens mostram sua descrição, as tags de wrapper ficam ocultas, e o texto longo em uma coluna centralizada da tabela tem quebra de linha, em vez de invadir a coluna seguinte (#547)
- A janela Propriedades começa a contar os itens de uma pasta ou unidade assim que lê o item, em vez de esperar pela imagem e pelo nome do programa, para que o tamanho apareça mais cedo e a janela continue responsiva
- A janela Propriedades de uma unidade agora conta em paralelo as pastas ignoradas pelo índice de pesquisa (pastas de build) e mostra os totais aumentando, em vez de parecerem travados
- Os leitores de tela podem usar mais recursos do Arke: cada versão na página Novidades informa se está expandida, e suas notas podem ser lidas; o guia de configuração recebe o foco ao abrir (Tab permanece nele, Esc o fecha e o foco retorna); e os menus Classificar e Opções de exibição são abertos pelo teclado na opção marcada, com as teclas de seta para navegar, Enter ou Space para escolher e Esc para fechar (#322)
- Um submenu do menu de contexto agora fecha quando o ponteiro fica sobre os botões com ícones abaixo das linhas (#549)

## 0.10.2 (2026-11-28)

### Correções

- No modo de exibição de colunas, a primeira coluna na raiz de uma unidade agora lista as unidades do computador, em vez de ficar vazia (#523)
- No modo de exibição de colunas, a coluna pai agora é atualizada quando arquivos são copiados ou movidos para ela ou são alterados em outro local, e F5 a atualiza (#524, #430)
- A lista de atalhos agora chama Ctrl+Shift+F de "Pesquisar subpastas", para que ele possa ser encontrado pela função que executa (#514)
- Entrar em um endereço WebDAV ou SFTP digitado sem nome de usuário agora abre a pasta, em vez de pedir para entrar novamente
- A borda da barra lateral e os outros divisores são realçados quando o ponteiro está em qualquer ponto sobre eles e deixam de ser arrastados quando o botão é solto em qualquer lugar
- O Início não mostra mais os cartões de Favoritos quando a seção Favoritos está oculta na barra lateral (#539)
- Abrir uma nova guia do Início não transforma mais a guia atual do Início na pasta do usuário; várias guias podem mostrar o Início ao mesmo tempo (#530)
- Os botões de ícone na parte inferior do menu de contexto não mostram mais uma letra como "(N)" depois dos nomes em chinês e japonês; quando as teclas de acesso estão visíveis, a letra aparece em tamanho pequeno ao lado do ícone do botão (#422)
- As pastas em algumas unidades de rede (NAS) não são mais recarregadas repetidamente, o que fazia a barra de endereços piscar (#536)
- Os arquivos abertos a partir do Arke agora aparecem nos itens recentes do Windows e na lista de atalhos do aplicativo que os abriu, na barra de tarefas, como no Explorador de Arquivos (#532)
- As ferramentas de exibição da linha do painel também cedem espaço à barra de caminho: quando a linha fica estreita, o seletor de exibição se reduz ao botão de opções de exibição; depois, Classificar passa para "⋯" (com a coluna e a direção atuais marcadas), a contagem de itens é omitida e, na exibição dividida, a navegação sincronizada e a comparação passam para "⋯" (marcadas enquanto ativadas), tudo antes dos botões da seleção e muito antes de a barra de caminho perder um nível (#474, #528)
- A unidade não pisca mais na barra de caminho enquanto seus níveis são recolhidos em "…" conforme o painel fica mais estreito (#538)
- Copiar ou recortar arquivos de um telefone ou de outro local remoto não baixa mais tudo primeiro: a colagem os transmite com progresso e sem limite de tamanho, também para o Explorador de Arquivos. As cópias temporárias restantes são removidas (#529)
- Quando a linha do painel fica estreita, o resumo da seleção é abreviado primeiro; depois, seus botões passam para "⋯", um por vez, começando pelos menos usados, em vez de todos de uma vez; a barra de caminho mantém seus níveis até restar apenas "⋯" (#528, #388)
- Com muitas guias na parte superior, elas não encolhem mais até terem os títulos cortados para uma ou duas letras: ao atingir a largura mínima legível, as guias passam a rolar, com botões de seta nas duas extremidades da faixa, e as guias inativas não reservam mais espaço vazio para um botão Fechar oculto (#533, #541)
- As atualizações automáticas agora procuram uma nova versão cerca de uma vez por hora, em vez de uma vez por dia, de modo que uma versão lançada após outra no mesmo dia aparece em até uma hora

## 0.10.1 (2026-11-27)

### Correções

- Com a abertura por clique simples, Alt+clique (ou Alt+clique duplo) abre as Propriedades do item, como no Explorador de Arquivos (#493)
- Voltar e Avançar agora também passam pelo Início e pela Lixeira, como por qualquer pasta (#490)
- Uma pasta na nuvem (como o WPS Cloud), preenchida pelo programa de sincronização alguns segundos depois de você abri-la, agora mostra os arquivos conforme eles chegam, em vez de permanecer vazia até você sair e voltar (#319)
- Enquanto a pergunta sobre o conflito de nomes estiver aberta, a notificação não diz mais que a movimentação ou cópia foi concluída, e a contagem final reflete suas escolhas
- Os blocos de favoritos agora pertencem a Favoritos: ocultar Início não os oculta mais, e ocultar Favoritos oculta os blocos junto com a lista. Se você ocultou Início apenas para se livrar dos blocos, oculte Favoritos (#463)
- A opção "Pastas: antes dos arquivos" volta a colocar as pastas depois dos arquivos ao classificar em ordem decrescente, como o Explorador de Arquivos. A nova opção "Sempre primeiro" as mantém no topo nas duas ordens; se você preferia o comportamento da 0.10, escolha-a em Configurações (#499, #435, #386)
- Menus mais altos que a tela agora se ajustam a ela e permitem rolagem, para que todos os itens fiquem acessíveis; os botões Recortar, Copiar, Renomear e Excluir permanecem visíveis, e Home e End levam ao primeiro e ao último item
- Os botões Voltar e Avançar do mouse agora agem ao serem soltos, como no Explorador de Arquivos e nos navegadores, em vez de ao serem pressionados (#497)
- A janela Propriedades é aberta no mesmo monitor da janela de origem (#466)
- Manter Shift pressionado ao clicar em Excluir exclui permanentemente após pedir confirmação, e Space confirma a caixa de diálogo "Excluir permanentemente?", ambos como no Explorador de Arquivos (#517, #422)

## 0.10.0 (2026-11-27)

### Novos recursos

- Compactar vários itens nomeia o arquivo com o nome da pasta, e o novo arquivo é selecionado e fica pronto para renomear (#409)
- As cópias e movimentações, além do Space, podem ser direcionadas a qualquer programa que você indicar em Configurações (um programa externo de cópia e um programa de visualização, cada um com uma linha de comando com placeholders como `{sources}`, `{dest}` e `{file}`). Eles substituem as opções de TeraCopy e QuickLook, que são convertidas automaticamente. "Abrir com" não lista mais VS Code, Zed e Cursor por conta própria; adicione você mesmo qualquer programa a essa lista
- Selecionar vários arquivos compactados e escolher Extrair extrai cada um para sua própria pasta, e uma extração ou compactação iniciada enquanto outra está em execução aguarda sua vez na central de operações (onde pode ser cancelada), em vez de ser recusada; zips com muitos arquivos são extraídos mais rapidamente em SSDs (#407)
- O menu do botão direito tem teclas de acesso: pressione a letra sublinhada de um item para escolhê-lo, e os itens que compartilham uma letra se alternam (#422)
- Clicar duas vezes na Localização de um resultado da pesquisa abre sua pasta com o item selecionado; clicar duas vezes em qualquer outro ponto da linha ainda abre o item (#398)
- Os resultados da pesquisa podem ter seleção múltipla como os itens de uma pasta, com Ctrl+A, clique com Ctrl ou Shift, Shift+teclas de seta ou arrastando uma caixa de seleção, e copiar, recortar, excluir, arrastar, o menu de contexto e "Adicionar à prateleira" agem sobre todos os resultados selecionados, mesmo de pastas diferentes (#413)
- Clicar com o botão direito no título de uma seção da barra lateral abre o menu que permite escolher quais seções são exibidas, para que uma seção oculta possa ser reexibida mesmo quando a barra lateral não tem espaço vazio (#465)
- As Configurações agora têm uma caixa de pesquisa: digite para encontrar uma configuração em qualquer página, no seu idioma ou em inglês, e selecione-a para ir até ela (Ctrl+F) (#400)
- Um guia de configuração na primeira execução: escolha o gerenciador de arquivos que você usava (Explorador de Arquivos, Total/Double Commander, Directory Opus/XYplorer ou Finder) para configurar o Arke da mesma forma, escolha a aparência, decida se o Arke abre suas pastas e traga seus itens fixados no Acesso rápido. Ele pode ser reaberto em Configurações › Sobre e na paleta de comandos
- Novas instalações não expandem mais a árvore da barra lateral para acompanhar a pasta atual; clicar com o botão direito no espaço vazio da barra lateral exibe "Expandir para abrir a pasta" para ativar ou desativar o recurso (#416)
- A lista de locais da barra lateral tem a mesma barra de rolagem da lista de guias quando não cabe, para que possa ser arrastada ou clicada para rolar com precisão (#427)
- Tab e Shift+Tab percorrem as listas de arquivos, a barra lateral, a barra de endereços, os botões da barra de ferramentas e a caixa de pesquisa, de modo que o outro painel de uma exibição dividida fica a um Tab de distância (#322)

### Correções

- O Arke iniciado como administrador por outro programa agora é reaberto com a conta do usuário, em vez de permanecer com privilégios elevados
- Os botões Voltar e Avançar agora indicam o nome da pasta de destino, e as guias na barra lateral mostram o caminho completo da pasta ao passar o mouse sobre elas
- Os caracteres chineses, japoneses e coreanos assumem as formas do idioma da interface: o Windows escolhe a fonte de fallback para ele, em vez de uma lista fixa
- Pastas na nuvem, como o WPS Cloud, mostram seus arquivos somente online assim que você as abre, e os arquivos sincronizados não mostram mais uma marca vermelha de "não sincronizado" (#319)
- Na exibição de colunas, arrastar itens para uma pasta ou para o espaço vazio da coluna pai agora os move ou copia para lá, e manter um arrasto sobre o "…" da barra de endereços lista seus níveis como destinos de soltura (#430)
- A densidade da lista compacta agora é tão alta quanto a da exibição compacta do Explorador de Arquivos, e as pastas, os locais e as guias da barra lateral também acompanham a densidade (#438)
- A pesquisa dentro dos arquivos (`content:`) ficou mais rápida
- Ctrl+F na caixa de pesquisa volta a pesquisar nesta pasta após Ctrl+K ou Ctrl+Shift+F (#388)
- Ctrl+Shift+V agora cola na barra de endereços, na caixa de pesquisa, na caixa de renomeação e em outras caixas de texto, como Ctrl+V (#428)
- Na exibição Detalhes, o cabeçalho e as linhas agora permanecem alinhados na rolagem horizontal, mesmo após rolar além do limite ou quando as colunas voltam a caber, e as barras de rolagem permanecem totalmente visíveis quando a opção "Sempre mostrar barras de rolagem" do Windows está ativada (sempre no Windows 10) (#454)
- Clicar rapidamente várias vezes não abre mais algo a cada clique após um clique duplo (#425)
- Arrastar um arquivo agora só começa depois de percorrer a mesma distância usada no Explorador de Arquivos (a configuração de arrasto do sistema, geralmente 4 px), de modo que um clique com um leve tremor não o mova por acidente
- O programa de visualização externo também pode ser acessado por meio de um pipe nomeado, para que um programa que já esteja em execução abra as visualizações instantaneamente; uma linha de comando após `||` o inicia quando não está em execução. As configurações do QuickLook do 0.9 são convertidas para esse formato
- F6 na barra lateral leva à linha da pasta atual ou à pasta mais próxima acima dela, sem abrir a árvore (#416)
- Com pastas antes dos arquivos, as pastas agora permanecem no topo também na ordem decrescente (#435, #386)
- Os cartões do Início abrem com um clique duplo ou com um clique simples quando "Clique simples para abrir" está ativado, como os arquivos recentes (#426)
- O Início funciona com o teclado: Tab mostra um contorno de foco em um cartão, as teclas de seta navegam pelos cartões, Enter abre um e Shift+F10 abre seu menu, e os leitores de tela leem o cartão sob o contorno (#322)
- Tab não fica mais preso na página Início: percorre as seções da página e depois passa para as outras partes da janela, e Tab na página da Lixeira também avança (#322)
- O índice de pesquisa do PC inteiro é recriado uma vez após a atualização (os resultados avisam que podem estar incompletos até que isso termine); agora ele usa cerca de um quinto menos de memória, e a primeira pesquisa após iniciar o Arke espera menos pelo disco
- No tema claro, menus, dicas de ferramenta, caixas de diálogo, flyouts e notas deixam de ter o contorno desenhado: uma sombra suave rente à borda os destaca, para que pareçam elevados, e não contornados (#403)
- A lista de arquivos começa um pouco mais afastada da barra lateral, e o realce de uma linha mantém um pequeno espaço até a próxima, como no Explorador de Arquivos, para que uma seleção retangular iniciada ao lado da barra lateral não capture mais um arquivo (#448)
- No menu de contexto, Abrir no Terminal é selecionado com T, como no Explorador de Arquivos, e Shift com a letra de Excluir exclui permanentemente após pedir confirmação, como Shift+Delete (#422)
- Entradas do menu de contexto de extensões que só aparecem para os sinalizadores de menu do Explorador de Arquivos, como as do FastCopy, agora são exibidas (#439)
- Nova guia agora é um "+" no cabeçalho Guias da barra lateral, deixando a linha para as guias (#301)
- A central de operações ficou mais organizada: seu cabeçalho se alinha à lista e sempre oferece Pausar fila e Limpar concluídos, uma linha separa cada operação, ícones e botões ficam no centro da operação, e um nome de arquivo longo é encurtado em vez da contagem de itens; a notificação de progresso na parte inferior mantém o texto em uma linha; caixas de diálogo, menus suspensos, notificações e visualizações de arrastar ganham uma sombra mais suave e natural (#403)
- O Arke não fecha mais logo após iniciar em instalações do Windows em que alguns componentes do sistema foram removidos (como a API de arquivos de nuvem); esses recursos são apenas desativados (#462)
- As imagens voltam a abrir no Windows Photo Viewer, em vez de ficarem em Carregando (#412)
- A visualização e os detalhes acompanham o arquivo quando ele é salvo novamente, quer o programa o grave no mesmo local, quer o substitua (#434)
- O painel de visualização e o Quick Look mostram arquivos de texto e de log grandes mais rapidamente: apenas as linhas na tela são renderizadas, e rolar além dos primeiros 64 KB continua pelo restante do arquivo
- A exclusão permanente de muitos arquivos (Shift+Delete, esvaziamento da Lixeira) ficou mais rápida
- Unidades USB, cartões SD e discos RAM agora exibem miniaturas e tamanhos de pastas, como as unidades internas
- A dica da caixa de pesquisa agora sempre começa com "Pesquisar", independentemente do escopo escolhido: a pasta, suas subpastas ou Este PC (#388)
- Com itens selecionados, a linha do painel recolhe seus botões em "⋯" antes que eles apertem a barra de endereços, para que as pastas pai continuem ao alcance (#388)
- Os ícones de arquivo do Windows são desenhados no tamanho exibido, para que linhas finas não sejam mais cortadas na borda esquerda (#455)
- Seguir a pasta atual na barra lateral só expande a árvore de Este PC: a linha de um favorito permanece como você a deixou, um favorito que seja a pasta atual é a linha selecionada, e um favorito e a mesma pasta em Este PC são expandidos e recolhidos independentemente; a barra lateral rola até a linha da pasta nesse local, mesmo dentro de um favorito (#424)
- A linha entre os locais e as guias da barra lateral agora se move para cima, sob os locais, quando eles ficam menores (uma seção recolhida, uma Rede oculta), em vez de deixar um espaço vazio (#453)
- No modo "Abrir itens com um único clique", cada clique agora abre, de modo que cliques rápidos descem vários níveis de pastas, como no Explorador de Arquivos (#425)
- Configurações › Sobre tem um botão "Dar uma estrela ao Arke no GitHub", e Novidades termina com uma breve linha sobre isso; ambos só abrem a página do Arke no GitHub. Novidades também pode ser usada pelo teclado: Tab e Shift+Tab percorrem as versões e os links, e Space e Enter os acionam
- Pastas de rede (`\\server\share`, unidades mapeadas) abertas por outros programas agora vão direto para o Arke sem que a janela do Explorador de Arquivos apareça primeiro; a que o Arke não consegue abrir volta para o Explorador de Arquivos (#285)
- A área de conteúdo fica mais próxima das bordas da janela, como a página no Edge, com cantos menores; a densidade de lista Compacta a aproxima ainda mais, e a Confortável mantém o espaçamento antigo (#429)
- A coluna Tipo usa os nomes que o Windows tem para tipos de arquivo, para que a leitura e a classificação sejam como no Explorador de Arquivos, e mostra os nomes que você personalizou
- Arrastar um link da barra de endereços de um navegador, ou outros arquivos virtuais, para uma pasta em outra unidade cria o arquivo em vez de falhar com um erro de modo de thread (#461)
- Uma unidade USB ou um disco externo aparece uma só vez em Este PC, sem aparecer novamente como dispositivo portátil (#437)
- Um arquivo arrastado de uma pasta zip ou de outro programa não mostra mais seu tamanho como um número de itens enquanto é preparado e termina como um item, em vez de dois (#456)
- Copiar ou colar arquivos grandes de programas de controle remoto, como o NetEase UU Remote, não trava mais ao preparar os itens, e Cancelar agora interrompe essa cópia imediatamente (#456)
- No Windows 10, a janela voltou a ter sua borda superior (#420)

## 0.9.2 (2026-11-25)

### Correções

- Pastas de unidades de nuvem cujo aplicativo de sincronização só adiciona arquivos somente online depois que uma pasta é aberta no Explorador de Arquivos (como o WPS Cloud) agora mostram esses arquivos também no Arke, sem antes abrir a pasta no Explorador de Arquivos (#319)
- Com "Abrir pastas no Arke" ativado, as pastas abertas por outros programas vão direto para o Arke em execução, em vez de iniciá-lo novamente, de modo que "Abrir local do arquivo" também funciona em programas que bloqueiam a inicialização de outros programas, como o WPS Office (#340)
- A seção Rede da barra lateral pode ser ocultada, como Favoritos e Este PC: clique com o botão direito em seu cabeçalho e clique com o botão direito no espaço vazio da barra lateral para exibi-la novamente. As unidades de rede mapeadas passam a aparecer em Este PC, como no Explorador de Arquivos (#387)
- A notificação de progresso na parte inferior mostra uma tesoura ao mover arquivos, como a central de operações, em vez do ícone de cópia (#403)
- Pastas acessadas por uma junção, como `current` do Scoop, abrem em uma instância do Arke iniciada pelo instalador após a instalação ou atualização, e nos terminais que ele abre, em vez de falhar com o erro 448. Os arquivos cujo aplicativo foi instalado com o Scoop abrem nesse aplicativo, em vez de perguntar qual aplicativo usar (#406, #392)
- A pesquisa em subpastas ou em Este PC lista apenas os nomes que contêm o texto como digitado; os nomes que apenas compartilham algumas letras ficam sob uma linha fechada de "Resultados semelhantes" e aparecem imediatamente quando nada corresponde exatamente. Comece com `'` para obter apenas correspondências exatas (#396)
- A linha entre os locais e as guias na barra lateral sempre aparece, para que possa ser encontrada e arrastada; clicar nela sem arrastar não fixa mais a altura dos locais
- Com "Abrir pastas no Arke" ativado, uma pasta aberta por outro programa com `explorer.exe <folder>` (ou um arquivo com `/select,`, ou a Lixeira) abre no Arke sem que a janela do Explorador de Arquivos apareça primeiro (#285)
- Selecionar texto arrastando em um campo de texto continua estendendo a seleção quando o ponteiro sai do campo (#410)

## 0.9.1 (2026-11-25)

### Correções

- No tema escuro, os ícones escuros que o Windows atribui aos itens de menu em "Mostrar mais opções" (como Compartilhar) são desenhados na cor do texto, para que possam ser vistos (#394)
- Um link cujo destino tem caracteres que não são Unicode válidos mostra esse destino e navega até ele, em vez de um caminho corrompido que não existe
- O Arke inicia quando recebe um pedido para abrir uma pasta cujo nome o Windows permite, mas que não é Unicode válido, em vez de fechar imediatamente
- Quando uma unidade é removida com uma guia exibindo a Lixeira, nada dessa unidade acompanha mais a guia até a sua pasta de usuário
- Excluir para uma Lixeira com muitos itens não leva mais dezenas de segundos e, quando a lixeira está cheia, os itens mais antigos são removidos para abrir espaço, como no Explorador de Arquivos (#379)
- Leitores de tela como o NVDA podem ler o Arke: a lista de arquivos, a barra lateral, a barra de endereços, as Configurações e o menu de contexto são anunciados conforme o foco se move, em vez de nada ser anunciado (#322)
- Clicar dentro da caixa de pesquisa durante a digitação posiciona o cursor no local, em vez de selecionar todo o texto (#390)
- As configurações podem ser usadas com o teclado: Tab e Shift+Tab percorrem os controles, com um anel indicando onde você está, Space e Enter os acionam, as setas selecionam um bloco de tema, de cor de destaque ou de tonalidade e movem o controle deslizante de opacidade, Up e Down mudam a categoria, e F6 alterna entre as categorias e a página (#322)
- As configurações, os espaços de trabalho salvos, a prateleira, os modos de exibição de pastas e o histórico de pesquisa são gravados em disco antes de substituírem o arquivo antigo, para que uma queda de energia logo após uma alteração não possa mais deixá-los vazios
- O leitor de tela lê cada pasta na árvore da barra lateral com sua profundidade real, em vez de "nível 1", e não diz mais "não selecionado" em linhas alternadas (#322)
- Os inicializadores e scripts podem consultar o `state` do Arke sem os itens selecionados (`"selection": false`), para que as ferramentas que precisam apenas das pastas abertas permaneçam rápidas quando milhares de arquivos estiverem selecionados
- Mensagens de erro longas não são mais cortadas: quando o texto não cabe ao lado dos botões, os botões passam para baixo dele e a mensagem usa toda a largura da notificação
- Os botões da barra de ferramentas podem ser usados com o teclado: F6 agora para na barra de ferramentas após a barra de endereços, Left e Right percorrem seus botões com um anel indicando onde você está, Space e Enter os acionam, e Esc volta para a lista de arquivos; os leitores de tela anunciam o botão em que você está (#322)

## 0.9.0 (2026-11-24)

### Novos recursos

- Ctrl+N abre uma nova janela na pasta atual (#314)
- A classificação funciona como no Explorador de Arquivos: com as pastas primeiro, uma classificação decrescente (por nome, data, tamanho etc.) coloca as pastas depois dos arquivos, de modo que os arquivos mais recentes aparecem primeiro ao classificar por data; ao classificar por tipo, as pastas permanecem primeiro (#177)
- A pasta Downloads abre classificada por Data de modificação, com os mais recentes primeiro, como no Explorador de Arquivos, até você escolher outra classificação nela (#248)
- Agrupadas por data, as pastas vão para a seção da data correspondente, como os arquivos: depois deles quando os mais recentes vêm primeiro e antes deles quando os mais antigos vêm primeiro, como no Explorador de Arquivos (#286)
- As guias fixadas voltam na próxima vez que o Arke iniciar, independentemente do que estiver configurado em "Novas janelas se abrem em" (#298)
- Durante a renomeação, Tab salva o nome e começa a renomear o próximo item, e Shift+Tab, o anterior (#310)
- Os leitores de tela e o teclado podem acessar a barra lateral: F6 (Shift+F6 para voltar) alterna entre a lista de arquivos, a barra lateral, a barra de endereços e a caixa de pesquisa; na barra lateral, as teclas de seta percorrem as linhas, Right e Left expandem e recolhem, e Enter abre. Os leitores de tela podem abrir e expandir linhas da barra lateral mesmo quando estiverem fora da área visível após a rolagem (#322)
- Arquivos zip e 7z criados por 7-Zip, WinRAR, Bandizip e outros são extraídos mesmo quando usam um método de compactação diferente do usual: Deflate64, BZip2, LZMA, XZ, zstd e PPMd em zip, BZip2 e Deflate em 7z. Se o Arke ainda não conseguir ler a forma de compactação, ele oferece a opção de abrir o arquivo com seu aplicativo padrão (#341)
- A extração de um zip ou 7z protegido por senha solicita a senha e a pede novamente se estiver incorreta; há suporte a ZipCrypto e AES (#346)
- `arke.exe --search <text>` abre uma janela que pesquisa o texto no computador inteiro (#188)
- Copiar muitos arquivos pequenos entre SSDs locais está muito mais rápido: o Arke copia vários de uma vez, em vez de entregar cada um ao Windows. A opção Cópia rápida, nas configurações, desativa esse comportamento
- Os grupos podem ser recolhidos e expandidos com a divisa em seu cabeçalho (ou com um clique duplo); a navegação pelo teclado, Selecionar tudo e os intervalos com Shift ignoram os itens recolhidos (#287)
- Página inicial, Favoritos e Este PC podem ser ocultados da barra lateral: clique com o botão direito no título › Ocultar e clique com o botão direito em um espaço vazio da barra lateral para trazê-los de volta; as guias aproveitam o espaço, também na barra lateral recolhida (#323)
- Pastas com nome definido pelo desktop.ini, como Desktop, Documents e Downloads na pasta do usuário em um Windows que não esteja em inglês, exibem esse nome como no Explorador de Arquivos, mesmo quando um programa mais antigo gravou o desktop.ini na codificação herdada do seu idioma: a lista usa esse nome para classificar, filtrar e saltar, e renomear uma delas altera esse nome enquanto a pasta mantém o próprio (#370)
- O menu de contexto está mais curto: Nova pasta e Novo arquivo estão em um submenu Novo, o menu de uma pasta tem um botão Nova pasta ao lado de Recortar e Copiar, e Mover para nova pasta pode ser desativado em Configurações › Menu de contexto (#190)
- As entradas do menu de contexto podem ser reordenadas arrastando-as em Configurações › Menu de contexto, inclusive os comandos fixados do Windows, com a visualização acompanhando enquanto você arrasta; Redefinir restaura a ordem e reativa as entradas desativadas (#263)
- Um submenu inteiro em Mais opções, como Enviar para ou o submenu de um aplicativo, pode ser fixado no menu principal com seu botão de fixar e aparece lá como um submenu (#88)
- Um › antes da unidade na barra de endereços lista Página inicial, Documentos, cada unidade com seu espaço livre e os compartilhamentos de rede que você abriu, para que você possa ir para outra unidade pela barra de endereços (#354)
- Clicar com o botão direito em uma pasta na barra de endereços mostra o mesmo menu da barra lateral; em uma unidade, ele tem as linhas da unidade e Propriedades (#257)
- Telefones e outros dispositivos conectados por USB aparecem em Este PC: navegue por eles, copie arquivos para o PC e abra-os. Por enquanto, o Arke apenas lê dados deles, portanto nada no telefone muda (#292)
- Os leitores de tela podem usar mais recursos do Arke: menus, listas suspensas e cartões expansíveis abrem com Enter (classificação, opções de exibição, listas de pastas da barra de endereços, cada configuração com uma lista, "Mais opções"), a tecla Menu abre o menu de contexto, as configurações têm suas descrições lidas e contam com títulos, as configurações do menu de contexto e as teclas de atalho são identificadas, e Propriedades tem seus detalhes lidos (#322)
- Os resultados da pesquisa em subpastas e em todo este PC podem ser classificados clicando no cabeçalho Nome, Local, Modificado ou Tamanho; um terceiro clique volta à relevância (#55, #217)
- Um botão Classificar ao lado do seletor de exibição e a opção Classificar por no menu do botão direito em um espaço vazio classificam a lista por nome, data, tipo, tamanho, entre outros, em ordem crescente ou decrescente, em todas as exibições (#179)
- As guias verticais ganham uma barra de rolagem quando não cabem, e a guia ativa é rolada até ficar visível (#323)
- As atualizações são assinadas: o Arke só instala downloads com assinatura da própria chave e só exibe notas de atualização também assinadas com ela. Onde o GitHub for lento ou bloqueado, Configurações › Sobre › Atualizações › Rota de download envia as verificações de atualizações e os downloads por um espelho ou proxy HTTP de sua escolha e informa quando precisou usar o GitHub diretamente (#249)
- As guias mostram o nome do espaço de trabalho salvo que deu origem à janela ou em que ela foi salva pela última vez, junto ao título Guias ou, com as guias na parte superior, antes do botão Espaços de trabalho (#269)

### Correções

- Com "Abrir itens com um único clique" ativado, um novo botão de alternância abaixo dele desativa a seleção do item em que o ponteiro está parado, como no Explorador de Arquivos do Windows 11; um dedo ou caneta não seleciona mais ao pairar (#46)
- Alt+clique duplo em um item abre suas Propriedades, como no Explorador de Arquivos (#337)
- `--api run` coloca o Arke em primeiro plano para comandos que movem o foco, como as caixas de pesquisa e a paleta de comandos
- Com uma caixa de diálogo de confirmação aberta, nada atrás dela pode mais ser clicado, receber o ponteiro ou ser rolado, e ela cobre a janela inteira (#368)
- Os blocos de favoritos na barra lateral passam a quatro, três ou dois por linha conforme a largura da barra lateral, para que cada um tenha espaço para um nome legível, em vez de quatro por linha quando houver mais de seis (#371)
- Os arquivos recentes na Página inicial agora seguem "Clique único para abrir": um clique seleciona, um clique duplo abre (#308)
- Na primeira vez que "Mais opções" abre, uma linha no final informa que o alfinete ao lado de um comando o mantém no menu principal
- Uma unidade ou pasta conhecida na lista de favoritos é exibida com seu nome e ícone, como nos blocos ("Disco Local (C:)" em vez de "C:\") (#371)
- Um "Executar como administrador" fixado não aparece mais por um instante em arquivos aos quais não se aplica, como arquivos zip, antes de desaparecer: um comando fixado só é exibido na abertura do menu para os tipos de item em que aparecia antes (#325)
- A Lixeira, depois de removida dos favoritos, pode ser adicionada novamente clicando com o botão direito em um espaço vazio da barra lateral (#308)
- A Lixeira não é mais fechada quando a unidade da pasta sob ela é removida; somente a pasta por trás dela é movida para a pasta do usuário
- Os nomes e a coluna Tipo são ordenados como no Explorador de Arquivos no seu idioma, incluindo japonês, chinês e outros sistemas de escrita, símbolos e caracteres de largura total (#331)
- O cartão de configurações "Posição da guia" agora se chama "Guias e barra lateral"

## 0.8.1 (2026-11-23)

### Correções

- O "Enviar para" é listado pelo Arke a partir de sua própria pasta: os comandos fixados do Enviar para aparecem imediatamente e nunca desaparecem, "Mostrar mais opções" abre mais rápido e seu submenu Enviar para está sempre completo; uma origem lida apenas parcialmente não faz mais um comando fixado desaparecer (#278)
- Os comandos fixados do Windows já vistos, como "Executar como administrador", aparecem no menu de contexto assim que ele é aberto, em vez de um instante depois, com seus ícones mesmo no primeiro menu após o Arke iniciar; o menu de um item é lido enquanto o botão direito ainda está pressionado (#325)
- "Mostrar mais opções" não espera mais por submenus que uma extensão ainda esteja preenchendo: abre com o restante, e esses submenus são preenchidos logo em seguida; o tempo que isso levou e o que ainda estava sendo preenchido vão para o log (#278)
- Logo após a execução de um comando de "Mostrar mais opções", o clique seguinte com o botão direito não espera mais cerca de um segundo por um novo processo de menu: um processo reserva, mantido em cerca de 0.5 MB até ser necessário, assume imediatamente (#278)
- As listas agrupadas não mostram mais cabeçalhos de seção nos lugares errados depois que um arquivo é renomeado, como quando um download termina (#335)
- Pressionar Alt+Tab durante o arraste de arquivos não o cancela mais: os arquivos continuam em um arraste do Windows e podem ser soltos na janela para a qual você alternou, como no Explorador de Arquivos (#326)
- Um arquivo renomeado apenas quanto a maiúsculas e minúsculas, ou relatado pelo nome curto, não aparece mais em duplicidade até F5; a pesquisa também o encontra pelo novo nome (#310)
- A pesquisa neste PC usa menos memória em uma sessão longa: arquivos temporários criados e excluídos desde a criação do índice não deixam mais registros. Uma nova pasta excluída com seu conteúdo não deixa mais esses arquivos nos resultados da pesquisa até a próxima atualização do índice. As guias que nunca pesquisam não mantêm mais um thread de pesquisa
- As visualizações de PDF mantêm no máximo 96 MB de páginas renderizadas em todas as guias, em vez de até 12 páginas em cada guia
- O painel de visualização não mantém mais na memória de vídeo cada imagem exibida, o que fazia o uso crescer cerca de 7 MB por imagem até o Arke ser reiniciado
- Um favorito com nome longo permanece em seu bloco, com o nome cortado e exibido por inteiro na dica de ferramenta, em vez de ser exibido na lista abaixo, onde arrastá-lo de volta para os blocos não fazia nada e novos favoritos com nomes longos sempre iam parar. A lista mantém o que você move para lá (#174)
- "Fixar em Iniciar" não aparece mais em "Mostrar mais opções": o Windows só permite que o Explorador de Arquivos o execute, portanto, pelo Arke, ele sempre falhava com "acesso negado" (#344)
- O menu no espaço vazio de uma pasta tem Propriedades, que abre a janela do Arke para essa pasta (como Alt+Enter sem nada selecionado), em vez da caixa de diálogo do Explorador de Arquivos aberta em "Mostrar mais opções"
- As fontes com nome apenas em outro idioma (algumas fontes chinesas) aparecem na lista de fontes, em vez de ficarem de fora (#343)
- Um download de atualização que falha informa o motivo (tempo esgotado, nome não resolvido, não é possível conectar), em vez de mostrar um motivo vazio (#343)
- Atualizar ou reiniciar o serviço de pesquisa não recria mais o índice inteiro: quando o serviço volta, a pesquisa retoma as alterações de onde parou, incluindo as feitas nesse meio-tempo (#343)
- A página da Lixeira mostra o que foi excluído de unidades exFAT e FAT (a maioria das unidades portáteis) e pode excluí-lo definitivamente; antes, ela listava apenas itens de unidades NTFS (#330)
- Um pendrive ou uma unidade portátil conectado enquanto o Arke está em execução aparece imediatamente na barra lateral e desaparece dela ao ser removido, em vez de somente após uma reinicialização (#330, #356, #359)
- A remoção do Arke instalado com o Scoop devolve as pastas ao Explorador de Arquivos: o Scoop executa a remoção a partir da pasta da versão, enquanto o registro aponta pelo link `current`; assim, os dois eram considerados cópias diferentes, e as pastas continuavam abrindo o Arke excluído
- Com o UAC desativado (todos os programas, incluindo o Explorador de Arquivos, em execução como administrador), as pastas abertas por outros programas voltam a abrir no Arke: apenas uma janela do Explorador de Arquivos em execução em um nível acima do Arke é deixada como está (#343)
- A remoção do Arke mantém sua pasta de configurações quando a devolução das pastas ao Explorador de Arquivos falha, mesmo quando recebe ordem de excluir as configurações: o backup do que deve ser restaurado está nela, de modo que executar a remoção novamente permite concluí-la, em vez de deixar pastas apontando para o Arke removido (#360)

## 0.8.0 (2026-11-22)

### Novos recursos

- Clicar duas vezes em uma pasta na árvore da barra lateral a expande ou recolhe, como no Explorador de Arquivos; o primeiro clique ainda a abre. (#242)
- A árvore de pastas em Este PC acompanha a pasta em que você está: expande até ela e a marca, rolando para exibi-la se necessário, e volta a fechar o que abriu quando você vai para outro lugar. As pastas que você expandiu permanecem abertas. (#241)
- Os blocos de favoritos se movem como ícones de aplicativos em um telefone: um bloco arrastado se eleva sob o ponteiro, os outros deslizam para o lado para abrir espaço, e ele se acomoda no novo lugar quando você solta. Para remover um favorito, arraste-o (um bloco ou um item da lista) para fora da barra lateral e solte, como um aplicativo retirado do Dock do macOS; um selo de lixeira indica que ele será removido, e a notificação seguinte tem Desfazer.
- Um favorito cujo nome não cabe em um bloco é listado como uma linha sob os blocos, em vez de ter o nome cortado. Ele mantém seu lugar entre os favoritos e volta para o bloco quando o nome volta a caber (uma barra lateral mais larga ou um nome mais curto). (#174)
- Os favoritos podem ser renomeados: clique com o botão direito em um bloco ou em uma linha nos favoritos › Renomear. O nome aparece apenas no favorito (a pasta mantém o próprio nome em todos os outros lugares); um nome vazio restaura o nome da pasta. (#259)
- A remoção da Lixeira da barra lateral agora informa que ela está na página Início, ao lado das unidades. (#31)
- Favoritos, Este PC e Rede na barra lateral podem ser recolhidos individualmente clicando em seus cabeçalhos; o Arke lembra quais estão recolhidos.
- O Início mostra seus blocos de favoritos, os mesmos do topo da barra lateral, na mesma ordem e com os mesmos nomes, em vez de um conjunto fixo de pastas. (#173)
- Os modos de exibição de ícones mostram a primeira página de um PDF como miniatura. (#33)
- O painel de visualização e o Quick Look renderizam imagens SVG e mostram o que um arquivo .gz simples contém: o nome e o tamanho do arquivo interno e seu texto quando ele é pequeno. (#174)
- Arraste a divisa entre a visualização e seus detalhes no painel de visualização para redimensioná-lo; clique duas vezes nela para redefinir. (#174)
- Agora você pode entrar em um servidor WebDAV por http simples depois de permitir isso para aquele local específico; o Arke avisa que a senha trafega pela rede sem criptografia. (#252)
- Uma configuração define o que fazer ao fechar a última guia: fechar a janela (padrão) ou mostrar o Início nessa guia. (#253, #255)
- Com "Abrir itens com um único clique" ativado, deixar o ponteiro sobre um item o seleciona, como no Explorador de Arquivos. (#46)
- O Início oculta seus arquivos recentes quando "Mostrar arquivos usados recentemente" está desativado no Windows. (#92)
- Launchers e scripts (ALTRun, Listary, AutoHotkey, PowerShell) podem ler as janelas, as guias, as pastas e a seleção do Arke, abrir uma pasta com itens selecionados e executar comandos por meio de uma única interface JSON: `WM_COPYDATA` para uma janela da classe `ArkeWindow` ou `arke.exe --api`. Comandos que alteram arquivos não estão disponíveis. Consulte docs/integration.md. (#193)
- As pastas fixadas no Acesso rápido no Explorador de Arquivos agora também aparecem nos favoritos do Arke. Se você já tinha organizado seus favoritos, somente as pastas que você fixar de agora em diante serão adicionadas. O Arke não altera o Acesso rápido do Windows. (#45)
- Operações concluídas não exibem mais uma notificação pop-up; elas são listadas na central de operações. Uma notificação de progresso aparece apenas para operações que levam mais de alguns segundos. A movimentação para a Lixeira ainda oferece a opção Desfazer, e as falhas ainda são exibidas. (#266)
- Os ícones e as miniaturas chegam a 256 px com o controle deslizante de tamanho ou Ctrl+roda do mouse, além do tamanho extragrande. (#267)
- Clicar com o botão direito com a tecla Shift pressionada adiciona os comandos do Windows que aparecem somente nesse caso (como Abrir a janela do PowerShell aqui) a Mais opções, como no Explorador de Arquivos. (#272)
- No Início, os favoritos podem ser arrastados para reordená-los (a barra lateral acompanha) e têm o mesmo menu de clique com o botão direito da barra lateral; unidades e arquivos recentes também passam a ter menus de clique com o botão direito. (#173)
- As unidades na barra lateral e no Início passam a ter um menu da unidade: copiar caminho, abrir no Terminal ou no Explorador de Arquivos, ejetar, Formatar, Limpeza de Disco e Propriedades.
- A barra lateral recolhida não abre mais ao passar o ponteiro, a menos que a opção seja ativada (ative-a clicando com o botão direito na coluna ou em Configurações); quando ativada, ela só abre depois que o ponteiro fica parado sobre a coluna, de modo que ir até uma unidade ou guia e clicar nela não a abre mais.
- O Arke agora está disponível em japonês, alemão, espanhol e português brasileiro. Ele segue o idioma de exibição do Windows, ou escolha um em Configurações.

### Correções

- Ao excluir em uma unidade `subst` ou em uma unidade em que a Lixeira está desativada, o Arke agora pergunta antes de excluir permanentemente, em vez de o Windows perguntar atrás da janela.
- Ao excluir algo grande demais para a Lixeira, o Arke agora pergunta se deseja excluí-lo permanentemente, em vez de o Windows perguntar atrás da janela; o restante vai direto para a Lixeira.
- Os Detalhes agrupados mantêm suas seções quando uma pasta é expandida na lista; os itens da pasta permanecem abaixo dela, em sua seção. (#279)
- Os menus de contexto e as listas suspensas têm uma sombra menor e mais suave, mais próxima dos menus do próprio Windows. (#275)
- Os comandos fixados do Windows provenientes do Registro (como Git Bash Here) ou de aplicativos como Windows Terminal, VS Code e Zed agora aparecem e podem ser executados assim que o menu é aberto, em vez de esperar pelo menu inteiro do Windows. (#278)
- Ao arrastar favoritos na barra lateral: um favorito assume a forma de onde está, um bloco sobre os blocos e uma linha sobre a lista, e ambos abrem espaço para ele conforme ele se move; enquanto é um bloco, a lista mostra onde ele pode ficar e, enquanto é uma linha, os blocos fazem o mesmo. Se for solto onde nada o recebe, ele volta para onde estava, e Desfazer depois de arrastá-lo para fora também o coloca de volta lá. Clicar em um favorito não rola mais a barra lateral para baixo até a árvore de pastas.
- Propriedades calcula o espaço de uma pasta ou unidade muito mais rápido: pelo índice de pesquisa, em uma única passagem, quando ele acompanha essa unidade (uma unidade inteira em bem menos de um segundo); caso contrário, por varredura com quatro threads (cerca de 2.6 vezes mais rápido em uma unidade inteira).
- Quando o índice de pesquisa não abrange uma unidade, Propriedades conta a unidade a partir de sua tabela de arquivos por meio do serviço de indexação, como o WizTree faz (C: cai de mais de um minuto para segundos). Para uma pasta grande, a tabela de arquivos assume o lugar de uma varredura que já esteja em execução há tanto tempo quanto a última leitura da tabela levou nessa unidade, e o resultado que ficar pronto primeiro é exibido; o outro para imediatamente, de modo que uma pasta pequena nunca espera pela tabela. Em um disco rígido, a varredura passa o trabalho para a tabela, em vez de as duas lerem ao mesmo tempo.
- A extração de um ZIP protegido por senha informa que o arquivo compactado tem senha, em vez de chamá-lo de danificado. (#282)
- Nas caixas de texto, inclusive ao renomear, um clique duplo seleciona uma palavra e um clique triplo seleciona tudo. (#284)
- Em Configurações, os botões + e Procurar para adicionar um programa em Abrir com ficam alinhados com a caixa de texto. (#281)
- O painel de visualização mantém os detalhes de uma pasta ou arquivo compactado (tipo, datas, localização) abaixo de seu conteúdo, em vez de mostrá-los apenas até o carregamento do conteúdo. (#290)
- Ctrl+clique em uma pasta na barra lateral, no Início ou na barra de endereços para abri-la em uma nova guia em segundo plano ou Ctrl+Shift+clique para alternar para ela; na lista de arquivos, em que Ctrl+clique seleciona, Ctrl+clique duplo faz o mesmo. O clique com o botão do meio agora também funciona na barra de endereços. (#291)
- Um comando fixado do submenu próprio de um aplicativo em "Mostrar mais opções", como "Extrair aqui" do NanaZip ou do WinRAR, agora aparece imediatamente, como outros comandos fixados, em vez de esperar pelo menu inteiro do Windows. (#283)
- Com "Abrir pastas no Arke" ativado, o Arke assume uma janela do Explorador de Arquivos aberta por outro programa (um launcher abrindo a Lixeira, `explorer.exe <folder>`) cerca de meio segundo após ela aparecer, em vez de ela permanecer na tela por até dois segundos. (#285)
- A classificação por tamanho calcula os tamanhos das pastas de cima para baixo na lista, em vez de em uma ordem aleatória, na qual uma pasta lenta poderia atrasar as demais.
- Uma guia arrastada para outra janela do Arke vai para a janela sob o ponteiro, também quando as janelas se sobrepõem ou as telas usam escalas diferentes; uma janela coberta por outro programa não a recebe mais.
- Propriedades conta `C:\Users\Default` em vez de mostrar 0, e uma contagem que deixa de fora perfis de outras pessoas que você não consegue ler (uma unidade, `C:\Users`, o perfil de outra pessoa) agora indica "pelo menos". Em um disco rígido, as pastas são contadas a partir da tabela de arquivos da unidade em uma única varredura, em vez de serem percorridas primeiro (a varredura só é feita quando a tabela não consegue contá-las), e as pastas que a tabela de arquivos não consegue contar não são mais lidas dela inutilmente. "Para onde vai o espaço" já está presente quando a janela Propriedades é aberta e é preenchido quando a contagem termina, em vez de aparecer tudo de uma vez.
- Um PDF danificado não causa mais travamentos nem fechamento inesperado do Arke durante o carregamento das miniaturas de uma pasta. A extração de um zip com alguns arquivos protegidos por senha agora falha logo no início, em vez de deixar uma pasta parcialmente extraída. Um arquivo chamado apenas `.gz` mostra um nome na visualização, e os detalhes da visualização mostram a data de modificação uma única vez, em vez de duas.
- Os menus de pastas na barra lateral e no Início agora são iguais: favoritos (blocos, linhas da lista e cartões do Início), pastas na árvore, unidades e locais de rede têm as mesmas linhas, na mesma ordem, com Abrir no Terminal, Abrir no Explorador de Arquivos do Windows, Copiar caminho e Propriedades para cada pasta. Esses menus também se parecem com os da lista de arquivos: um ícone em cada linha, atalhos à direita (Ctrl+clique para "Abrir em uma nova guia") e linhas entre grupos. Os nomes das unidades mantêm sua letra quando abreviados, o espaço livre de uma unidade tem uma dica de ferramenta, e a opção "Adicionar aos favoritos" não fica mais cortada. Ao arrastar um favorito entre os blocos e a lista, o local onde ele pode ficar é mostrado apenas na outra parte, e o local onde ele será solto permanece fixo enquanto ele se aproxima; a parte de onde ele saiu simplesmente se fecha. As linhas da lista deslizam para o lado para abrir espaço para ele, como fazem os blocos, e começar a arrastá-lo com os blocos fora de vista pela rolagem não empurra mais a lista para baixo. Quando a barra lateral rola até a pasta atual, não deixa mais uma fileira de blocos cortada ao meio na parte superior.
- Ao trabalhar em uma pasta dentro de um favorito ou de uma pasta fixada, a barra lateral permanece no favorito, em vez de rolar para baixo até a pasta em Este PC (#307). Um novo botão de alternância em Configurações, em "Posição da guia", junto das outras opções da barra lateral, impede que Este PC seja aberto na pasta atual (#299).
- Nomes que começam com um símbolo, como `_` ou `(`, são classificados antes dos nomes que começam com um dígito, como no Explorador de Arquivos (#311).
- Os comandos fixados de extensões de menu de terceiros (como o 7-Zip) aparecem assim que o menu é aberto, no local em que apareciam para o mesmo tipo de item, em vez de esperar o carregamento da extensão. Se a extensão não adicionar um deles desta vez, ele desaparece quando ela responde. Os comandos fixados em um menu em cascata criado no Registro (como fazem os gerenciadores de menus de contexto) também não esperam mais pelo menu inteiro do Windows: aparecem imediatamente e são executados por conta própria, inclusive os que uma versão anterior havia deixado para o menu inteiro. Um comando aprende de onde vem assim que é fixado, para aparecer rapidamente já no próximo menu. (#278)
- Em uma janela estreita, os chips de colunas em Configurações › Classificação e exibição são distribuídos em mais linhas, em vez de espremer o título do cartão até ficar com uma letra por linha (#313).
- As unidades removíveis (discos e pendrives USB) exibem o próprio nome, como no Explorador de Arquivos, em vez de "Disco Removível" (#315).
- Com as guias na barra lateral, arraste a linha entre as pastas e as guias para dar mais espaço a uma ou outra parte, como nas guias verticais do Firefox; o Arke memoriza o ajuste, e um clique duplo na linha volta a dividir o espaço automaticamente.
- Ao arrastar um favorito entre os blocos e a lista: ele muda de forma suavemente, com um leve efeito de mola, um bloco e uma linha agora têm aparência semelhante, um bloco levado para a lista e trazido de volta ao seu lugar vazio volta a ser um bloco, e as linhas da lista não ficam mais alternando de lugar sob um ponteiro parado entre elas.
- A visualização não renderiza mais imagens externas apontadas por um SVG quando a tag tem um prefixo de namespace; os erros de formatação de unidade são traduzidos; um comando fixado do Registro continua funcionando ao lado de um menu em cascata que tem um comando com o mesmo nome.

## 0.7.3 (2026-11-20)

### Correções

- As pastas de rede em um computador cujo nome não usa letras do alfabeto inglês (chinês, por exemplo) voltam a abrir, em vez de exibir "Não é possível encontrar um servidor" e tentar novamente. Um servidor cujo nome o Arke não consegue resolver por conta própria não é mais considerado inacessível antes de o Windows tentar acessá-lo. (#262)
- Com pastas expandidas na lista, soltar sobre um arquivo dentro de uma pasta expandida coloca os itens nessa pasta, não na pasta acima dela. (#260)
- A rolagem com dois dedos no touchpad funciona imediatamente sobre uma janela do Arke que ainda não recebeu clique, em vez de somente após um clique. (#258)

## 0.7.2 (2026-11-20)

### Correções

- Quando não é possível acessar um servidor de rede, a mensagem não é mais cortada: agora ela mostra apenas o motivo, que já identifica o servidor.
- Mostrar arquivo de configurações (Configurações › Sobre) e salvar um relatório de problemas como arquivo agora mostram o arquivo no Arke, em vez de no Explorador de Arquivos.
- Abrir com… voltou a funcionar no Windows 10: antes, exibia "Nenhum programa está associado a este tipo de arquivo" em vez da lista de aplicativos (#239).
- O log não é mais preenchido com erros inofensivos a cada fechamento de um menu ou da janela Propriedades, para que os relatórios de problemas mostrem os erros relevantes.
- Enquanto uma pasta está sendo carregada, a barra abaixo do caminho não mostra mais a contagem de itens da pasta de origem.
- As dicas de ferramenta não começam mais sob a ponta do ponteiro do mouse, onde a seta encobria parte delas; agora aparecem abaixo dele, como no Explorador de Arquivos. A dica de ferramenta do botão da barra lateral fica sob o botão, como as de Voltar e Avançar. (#246)
- Abrir um local de rede que o Windows já reconhece como inacessível agora informa isso, com a opção Repetir, e o abre quando o servidor volta, em vez de mostrar um número de erro.

## 0.7.1 (2026-11-19)

### Correções

- As listas suspensas em Configurações voltam a abrir logo abaixo do botão, com a mesma largura dele, em vez de uma altura de botão mais abaixo, e no monitor correto quando o botão está entre dois monitores. O menu de um filtro de pesquisa se alinha ao botão, e clicar em qualquer parte desse botão o fecha. Os menus de pastas › na barra de endereços abrem abaixo da barra ou acima dela perto da parte inferior da tela. Menus e listas suspensas abertos com o mouse realçam apenas a opção sob o ponteiro; as teclas de seta ainda começam pela opção atual.
- Um arquivo podia ficar preso ao ponteiro após ser aberto, quando o programa em que foi aberto capturava a liberação do botão do mouse, e cada clique seguinte o movia. Agora, um arrasto termina assim que o botão deixa de estar pressionado, e Esc sempre o cancela.
- Agora é possível colar arquivos copiados em uma sessão da Área de Trabalho Remota, anexos do Outlook ou arquivos dentro de uma pasta zip, em vez de receber a mensagem de que a área de transferência não contém arquivos. (#221)
- O painel de visualização agora rola horizontalmente para planilhas largas e arquivos CSV ou TSV, com Shift+roda do mouse, um deslize lateral ou uma barra de rolagem na parte inferior, enquanto a roda do mouse normal continua rolando para cima e para baixo.
- Arquivos cujo tipo tem ícone próprio, como scripts do AutoHotkey, não aparecem mais com um pequeno ponto no lugar do ícone.
- As notas de versão exibidas antes da atualização agora usam o idioma da interface, como a seção Novidades faz após a atualização.

## 0.7.0 (2026-11-19)

### Novos recursos

- "Mostrar mais opções", no espaço vazio de uma pasta, agora lista "Conceder acesso a" com seus itens, como o Explorador de Arquivos, e não espera mais cerca de 1.5 segundos por isso. Submenus do Windows que só são preenchidos ao abrir são mantidos e preenchidos quando você os abre. (#129)
- Arquivos arrastados de programas que não os mantêm em disco, como anexos e mensagens do Outlook, imagens de um navegador ou arquivos dentro de uma pasta zip, agora são salvos na pasta sobre a qual são soltos, com progresso e Cancelar na central de operações. (#206)
- Os compartilhamentos de rede na pesquisa do Este PC são indexados e pesquisados muito mais rapidamente: as pastas são listadas várias de cada vez, em lotes grandes; uma nova varredura diária lista novamente apenas as pastas que podem ter sido alteradas; e a pesquisa de nomes ou de conteúdo de arquivos em um compartilhamento indexado obtém os arquivos do índice, em vez de percorrer o compartilhamento. Os resultados aparecem enquanto a primeira varredura ainda está em execução. Os snapshots de um NAS são ignorados onde quer que apareçam, e um compartilhamento acessado tanto como unidade de rede mapeada quanto como `\\server\share` é indexado apenas uma vez.
- Esvaziar a Lixeira e excluir permanentemente itens dela agora são executados como uma operação do próprio Arke, sem caixas de diálogo do Windows: progresso e Cancelar em uma notificação e na central de operações, e os itens que não podem ser excluídos são identificados pelo nome, enquanto os demais são excluídos. Os itens que o Windows informava como "Item não encontrado" (nomes terminados em ponto final, dados já inexistentes) agora são removidos.
- Uma guia fixada mantém sua pasta: abrir outra pasta a partir dela (uma subpasta, a barra de endereços, a barra lateral) abre uma nova guia ao lado, e Voltar nessa guia retorna à guia fixada
- Abrir uma pasta em uma nova guia muda para a guia que já a exibe, em vez de abrir outra; "Uma guia por pasta" em Configurações desativa isso, e Duplicar guia ainda cria uma cópia
- O menu de contexto de uma guia pode fixar a pasta dela na barra lateral ou desafixá-la, se ela já estiver lá
- Uma configuração para definir o que Ctrl+T faz: a caixa Ir para a pasta, uma nova guia com Início ou uma nova guia na pasta atual (#90)
- Clique com o botão direito do mouse no botão Voltar ou Avançar para listar as pastas anteriores ou posteriores e escolha uma para ir até ela em uma única etapa (#152)
- Unidades de rede mapeadas, locais de rede recentes e locais remotos salvos podem ser renomeados: clique com o botão direito do mouse em um deles na barra lateral ou em Início e escolha Renomear (ou pressione F2 enquanto ele estiver aberto). O nome é mantido apenas no Arke, portanto o rótulo da unidade do próprio Windows nunca é alterado, e aparece na barra lateral, em Início, na barra de caminhos, nos títulos da guia e da janela e no escopo da pesquisa. Deixe o nome vazio para restaurar o padrão.
- As caixas de texto agora têm um menu de contexto com Desfazer, Recortar, Copiar, Colar, Excluir e Selecionar tudo, na caixa de renomeação e ao editar o endereço. Ctrl+Z desfaz a digitação em uma caixa de texto.
- Modo de janela única, ativado por padrão: pastas de outros aplicativos, Win+E e iniciar o Arke novamente abrem como uma guia na janela usada por último ("Abrir em nova janela" ainda abre uma). Últimas guias agora lembra todas as janelas abertas, não apenas a última fechada, e restaura todas elas.
- A barra de caminhos agora preenche a linha de título até a caixa de pesquisa: clique na parte vazia para digitar um caminho, arraste-a para mover a janela ou clique duas vezes nela para maximizar. A caixa de pesquisa cresce com textos longos, em vez de cortá-los, e, com o painel de visualização aberto, o espaço antes dela se alinha à divisória da visualização. (#120)
- As atualizações agora são baixadas silenciosamente em segundo plano e instaladas na próxima vez que o Arke reiniciar: ao sair dele, quando o Windows reiniciar ou após meia hora em segundo plano sem nenhuma janela aberta. Em vez de um pop-up, a entrada Configurações na barra lateral mostra "Reiniciar para atualizar"; nada é instalado enquanto arquivos estão sendo copiados, e nada é baixado em uma conexão limitada.
- Adicionada uma escala da interface (80% a 150%) em Configurações, em Aparência; agora a barra lateral pode ser redimensionada arrastando sua borda direita (clique duas vezes na borda para redefinir). (#204)
- Ctrl+Shift+P abre uma paleta de comandos: pesquise qualquer comando do Arke pelo nome, veja seu atalho e pressione Enter para executá-lo (digitar > na caixa do Ctrl+T faz o mesmo). Configurações tem uma nova página Atalhos de teclado, na qual você pode atribuir sua própria tecla a um comando, trocá-la com um comando que já a usa e redefinir um ou todos.
- Os menus agora abrem em janelas próprias, como os menus do Windows: menus de contexto e seus submenus, os menus de guias, da barra lateral e de histórico, o menu de edição das caixas de texto, o menu de pastas da barra de endereços, o menu da Lixeira e as listas suspensas em Configurações. Perto da borda da janela, eles não são mais espremidos e podem se estender além dela até a borda da tela, e um submenu que não cabe à direita abre à esquerda do próprio menu, em vez de saltar além de todos os menus abertos.
- Propriedades agora é uma janela ampla própria do Arke (Alt+Enter ou Propriedades nos menus): uma imagem ou ícone com ações rápidas na parte superior e duas colunas de cartões para as informações gerais, datas e horas, atributos e segurança (desbloquear, SHA-256 sob demanda) e, para pastas, unidades e vários itens, uma barra mostrando a distribuição do espaço. Janelas estreitas passam a usar uma coluna. Tudo é aplicado de uma só vez, e um botão abre as Propriedades do próprio Windows para o restante.
- Arraste uma guia para fora da lista de guias ou da barra de guias para abri-la em uma nova janela no local em que você a soltar, com sua exibição dividida e o histórico de Voltar/Avançar; solte-a em outra janela do Arke para movê-la para lá. Isso também funciona com o modo de janela única ativado.
- Arraste arquivos e pastas para uma guia, na barra lateral ou na barra de guias: a guia vem para a frente após uma breve pausa do ponteiro sobre ela, e soltá-los nela os move ou copia para sua pasta, com as mesmas teclas e o mesmo rótulo de soltura que ao soltar em uma pasta. (#32)
- As pastas agora vão para os favoritos da barra lateral: "Adicionar aos favoritos" no menu de contexto de uma pasta ou de uma guia (primeiro os blocos, depois a lista abaixo), ou arraste uma guia, ou uma pasta do Arke ou do Explorador de Arquivos, para os blocos ou para a lista, em que uma marca mostra onde ela será colocada. A lista abaixo dos blocos agora se chama Favoritos, e "Fixar" é apenas para guias.
- Nova barra superior: a caixa de pesquisa fica centralizada na linha de título e pesquisa no painel ativo, e cada painel tem sua própria linha com Para cima, sua barra de caminhos, seu filtro e seus botões de exibição. A exibição dividida mantém um filtro separado por lado, mostrado nesse lado como um chip sólido, e, em um painel estreito, os botões da seleção são recolhidos em um menu "⋯". Com as guias na parte superior, a linha de título permanece no topo e as guias ficam abaixo dela, como no VS Code. (#216)

### Correções

- O painel dividido ativo é marcado por um contorno fino na cor de destaque, em vez de uma tonalidade; a linha do painel não repete mais a consulta do filtro, e uma caixa de pesquisa estreita mostra um texto de espaço reservado curto.
- A classificação por Tipo agora segue o nome do tipo mostrado na coluna, como no Explorador de Arquivos, em vez da extensão. Os tipos para os quais o Arke não tem nome mostram o nome que o Windows tem para eles (como "AutoCAD Drawing"). Os arquivos cujo ícone registrado é o próprio arquivo agora o exibem.
- Enquanto o quadro de visualização de um vídeo é carregado, o painel de visualização e o Quick Look agora mostram o mesmo espaço reservado de imagem pulsante das imagens, em vez de barras semelhantes a texto.
- O título da janela agora acompanha a guia ativa: ao voltar para uma guia, o nome da pasta da outra guia não permanece mais no título e na barra de tarefas.
- A classificação por tamanho não reordena mais a lista continuamente enquanto os tamanhos das pastas são calculados: as linhas permanecem no lugar e a lista é reordenada uma única vez, quando todos os tamanhos são conhecidos.
- As configurações não voltam mais aos valores padrão quando o arquivo de configurações é lido lentamente (como `%APPDATA%` em uma unidade de rede) e uma pasta é aberta nesse meio-tempo. Janelas em uma segunda tela são reabertas nela, em vez de na tela principal.
- A abertura de um espaço de trabalho salvo não abre mais uma segunda cópia de uma guia fixada quando a pasta é grafada de forma diferente (outra capitalização ou uma barra invertida no final).
- A configuração "Abrir pastas no Arke" agora informa que também faz "Mostrar na pasta" em outros programas (navegadores, editores) abrir o Arke. (#215)
- As caixas de texto agora funcionam por palavra com Ctrl: Ctrl+Left/Right move o cursor, Ctrl+Shift+Left/Right seleciona, Ctrl+Backspace/Delete apaga e Shift+Home/End seleciona até o início ou o fim. Em um caminho, cada nome de pasta é uma palavra. (#219)
- O contorno do bloco da pasta atual na barra lateral não é mais cortado na borda. (#220)
- Quando a extração de um arquivo compactado é interrompida no meio, ela não deixa mais uma cópia danificada do arquivo em que parou. No Windows 10, isso acontecia com arquivos RAR que o leitor do próprio Windows não consegue decodificar totalmente; agora, o Arke informa isso. Cancelar uma extração também remove o arquivo que estava sendo gravado. (#229)
- Em Configurações › Aparência, a escala da interface e a densidade da lista agora são duas linhas nomeadas do cartão, em vez de dois menus suspensos sem nome lado a lado. (#230)
- Com as guias na parte superior, as guias que não cabem agora rolam horizontalmente (também com a roda do mouse) e a guia ativa é trazida para a área visível, em vez de as últimas ficarem cortadas e fora de alcance.

## 0.6.2 (2026-11-18)

### Correções

- Os arquivos de tipos para os quais o Arke não tem um ícone próprio, como desenhos de CAD (.dwg), mostram o ícone do programa registrado para eles, como no Explorador de Arquivos, também em compartilhamentos de rede
- As unidades de rede mapeadas recebem nomes como no Explorador de Arquivos, "compartilhamento (\\server)" ou o seu próprio rótulo, em vez de todas se chamarem "Unidade de Rede".
- O ícone do botão de operações de arquivo foi alterado para um ícone de histórico, para não parecer mais uma marca de verificação pendente
- Abrir com… agora abre a mesma caixa de diálogo Escolher outro aplicativo do Explorador de Arquivos, para que você possa escolher Sempre para continuar usando esse aplicativo para o tipo de arquivo
- Um nome de pasta longo demais para a barra de endereços é cortado com reticências, em vez de invadir a barra de título ao lado
- Os arquivos arrastados de uma pasta para aplicativos de chat, como o WeChat, carregam os mesmos dados do shell que em um arrasto do Explorador de Arquivos: a pasta e seus itens, em vez de caminhos completos na área de trabalho
- As configurações agora oferecem "Espaço abre o QuickLook" sempre que o QuickLook está em execução, incluindo versões portáteis e da Microsoft Store, e localizam o QuickLook instalado em uma pasta escolhida durante a instalação
- Arrastar um arquivo de uma janela do Arke que está atrás de outro programa não traz mais o Arke para a frente, de modo que o Arke maximizado não cubra a janela de chat em que o arquivo é solto; como no Explorador de Arquivos, o Arke vem para a frente quando você clica nele
- As fotos abertas do Arke no aplicativo Fotos permitem navegar para a foto anterior e a próxima da pasta com as setas, na ordem de classificação do Arke, como quando abertas do Explorador de Arquivos

## 0.6.1 (2026-11-18)

### Correções

- Um comando fixado na parte superior do menu de contexto em "Mostrar mais opções" agora aparece imediatamente, em vez de esperar por todas as extensões no menu do Windows: sua extensão é lida separadamente. O primeiro menu após a fixação identifica qual é essa extensão. O tempo que cada extensão leva é gravado no log, para encontrar uma que seja lenta. (#129)
- O processo em segundo plano que lê o menu de contexto do Windows é substituído após 100 menus, de modo que os threads que algumas extensões do Windows deixam para trás a cada menu (Pastas de Trabalho) não se acumulam mais enquanto o Arke permanece dias em execução.
- As unidades de rede mapeadas que o Windows não havia reconectado após uma reinicialização voltam a ser abertas, como no Explorador de Arquivos
- Com a opção Novas janelas abrem em definida como Últimas guias, uma janela aberta com o Arke já em execução é iniciada em Início, em vez de na pasta do usuário (#178)
- A criação do índice de pesquisa usa menos memória no pico, e a memória mantida para alterações é liberada depois que elas são incorporadas ao índice
- A verificação de atualizações funciona onde muitas pessoas compartilham um endereço (escola, escritório, café): quando o limite do GitHub para sua API é atingido, o Arke lê o feed da página de versões (#183)
- Os comandos que os aplicativos adicionam apenas ao menu do espaço vazio de uma pasta, como "Pesquisar Everything..." do Everything, voltam a ser executados, em vez de informar que nenhum aplicativo está associado (#184)

## 0.6.0 (2026-11-17)

### Novos recursos

- A barra lateral é recolhida para uma coluna estreita de ícones com Ctrl+B ou pelo botão em sua parte superior: Início, acesso rápido, as pastas fixadas, a Lixeira e a Shelf, as unidades (como C:, D:...), voltar e avançar, as guias verticais e Configurações ficam a um clique, com os nomes exibidos ao passar o ponteiro. Ao deixar o ponteiro sobre a coluna, a barra lateral completa é aberta sobre o conteúdo até você movê-lo para fora; clique com o botão direito na coluna para desativar isso. O Arke lembra o estado em que você a deixou. (#91) (#122)
- Clique mais uma vez no nome do item selecionado (não com um clique duplo) para renomeá-lo, como no Explorador de Arquivos. (#89)
- Os vídeos mostram um quadro como miniatura nos modos de exibição de ícones, a mesma imagem exibida pelo Explorador de Arquivos (fornecida pelo Windows, portanto os formatos funcionam como lá). Ela é criada em um processo separado em segundo plano, para que um vídeo danificado ou um codec com problemas não possa deixar o Arke lento nem causar uma falha. (#36)
- As miniaturas são mantidas pequenas e compactadas na memória e no disco, de modo que uma pasta de imagens já vista seja preenchida de uma vez, mesmo após reiniciar o Arke, e a rolagem de volta nunca apresente cintilação. Pastas grandes usam muito menos memória: rolar 3,000 imagens agora consome cerca de metade do que antes. Configurações › Arquivos e pastas mostra o tamanho do cache ao lado de Mostrar miniaturas, com um botão para limpá-lo. (#95)
- O painel de visualização mostra o nome, o tipo e as datas de um arquivo por completo, com quebra de linha em um painel estreito em vez de cortá-los, e também lista seu tamanho e data de criação. No Quick Look (Espaço), um nome longo demais para a barra de título é mostrado por completo ao passar o ponteiro.
- No Quick Look (Espaço), Ctrl+wheel (ou Ctrl+= e Ctrl+-, Ctrl+0 para 100%) aumenta ou diminui texto, Markdown, documentos do Word, planilhas, slides, listagens de arquivos compactados e de pastas e páginas de PDF; o zoom é mantido enquanto você passa de um item para outro. Em um PDF ou apresentação, a roda vira as páginas, rolando primeiro uma página ampliada até o fim. As imagens continuam sendo ampliadas ou reduzidas com a roda.
- Com o QuickLook instalado, as Configurações oferecem "Espaço abre o QuickLook" ao lado do botão de alternância do painel de visualização: Espaço então mostra a visualização do item no QuickLook, em vez da visualização rápida do Arke, e pressionar Espaço novamente a fecha.
- As colunas da exibição Colunas podem ser redimensionadas: arraste o divisor na borda direita de uma coluna ou clique duas vezes nele para ajustar a coluna ao nome mais longo. As larguras são lembradas para cada pasta, e os nomes cortados por uma coluna estreita são mostrados por completo ao passar o ponteiro
- O painel de visualização permite rolar por todas as páginas de um PDF e lista todos os slides de um arquivo do PowerPoint, não apenas o primeiro
- Em uma guia dividida, o menu de contexto de arquivos e pastas tem "Copiar para o outro painel" (Alt+C) e "Mover para o outro painel" (Alt+M).

### Correções

- O texto do relatório em Relatar um problema rola com a roda do mouse antes da página e mostra uma barra de rolagem
- As colunas da exibição Detalhes voltam a caber ao lado do painel de visualização: a coluna Nome estreita para abrir espaço para as outras colunas, de modo que a última coluna não seja mais cortada na borda do painel de visualização
- Arrastar arquivos para uma janela que está sobre o Arke, como uma barra de ferramentas de um inicializador ou uma janela sempre no topo, agora os solta nela, em vez de movê-los para a pasta abaixo no Arke. (#128)
- A pesquisa em um local de rede não percorre mais as pastas de instantâneos, lixeira e miniaturas de um NAS (como `#snapshot`, `#recycle` e `@eaDir` da Synology), e para em 2 milhões de itens. Em um compartilhamento com instantâneos, a indexação podia ser executada por horas, mantendo um núcleo da CPU ocupado e a memória do Arke em crescimento.
- O Arke fica inativo quando nada muda: um Arke ocioso, minimizado ou somente na bandeja não é mais redesenhado a cada atualização da tela (antes, ele era ativado mais de mil vezes por segundo). Sem nenhuma janela aberta, ele também libera a memória das miniaturas e passa a ser executado com prioridade em segundo plano, e o anel de progresso das operações de arquivo passa a exigir menos processamento para ser desenhado.
- O envio de milhares de arquivos avulsos para a Lixeira de uma só vez ficou muito mais rápido, e Cancelar agora interrompe a operação.
- A recriação do índice de pesquisa também aguarda enquanto a Economia de energia do Windows está ativada, inclusive com o dispositivo conectado à tomada, e acompanha sua ativação e desativação.
- As miniaturas de fotos grandes usam muito menos memória: os JPEGs são decodificados em tamanho reduzido, e imagens grandes são decodificadas uma por vez.
- O processo auxiliar de Mais opções não é mais ativado 33 vezes por segundo quando ocioso.
- A pesquisa no Este PC não indexa mais em duplicidade uma unidade criada com subst ou uma segunda letra atribuída à mesma unidade.
- Quando muitos arquivos são alterados, o índice de pesquisa incorpora as alterações em vez de ler a unidade inteira novamente, o que, em uma unidade muito ativa, costumava levar dezenas de segundos e ocorria aproximadamente a cada hora. O log agora informa por que cada recriação completa ocorre.
- O índice de pesquisa salva seu progresso com menos frequência, reduzindo suas gravações em disco em unidades muito ativas para cerca de um quarto.
- O serviço de indexação em segundo plano aguarda alterações em vez de verificar a cada 300 ms e é executado no modo de eficiência com baixa prioridade de memória.
- Digitar na pesquisa no Este PC não inicia mais uma thread por núcleo da CPU a cada tecla pressionada, e uma consulta superada pela digitação é interrompida em vez de ser executada até o fim.
- As pastas que recebem milhares de arquivos novos de uma só vez, como ao extrair um arquivo compactado, agora os mostram em vez de manter a lista antiga
- O cálculo do tamanho das pastas usa muito menos CPU: apenas as pastas exibidas na tela são medidas, os resultados recentes são reutilizados quando você volta ou entra em uma subpasta, e no máximo duas pastas são medidas por vez
- As guias abertas não são mais ativadas 20 vezes por segundo, cada uma, para monitorar sua pasta
- Pastas grandes processam muitas alterações de uma só vez sem listar a pasta inteira novamente
- Configurações › Pesquisa não tem mais o tamanho do diário de alterações: o Windows pode aumentar o diário de uma unidade, mas nunca mais reduzi-lo, e o Arke não precisa de um diário maior. Se você aumentou um deles, docs/change-journal.md explica como voltar ao tamanho anterior. (#150)
- Em Configurações › Pesquisa, a roda do mouse agora rola a página enquanto o ponteiro está sobre as seções esmaecidas exibidas quando a pesquisa em todo o PC está desativada.
- A pesquisa não encontra mais arquivos de uma pasta que foi excluída e criada novamente, ou substituída por outra pasta com o mesmo nome (como fazem as ferramentas de compilação e os atualizadores de aplicativos).
- A pesquisa não perde mais alterações quando o monitoramento de pastas excede sua capacidade logo após uma recriação, ou quando o serviço de pesquisa perde sua posição enquanto o índice está sendo atualizado: a recriação agora ocorre em seguida, em vez de ser ignorada. Quando o diário de alterações continua sendo excluído (algumas ferramentas de limpeza fazem isso), as recriações passam a ser mais espaçadas.
- Quando o serviço de pesquisa foi instalado por uma versão anterior do Arke, Configurações › Pesquisa oferece a opção de atualizá-lo: as atualizações do Arke não substituem a cópia do próprio serviço, que por isso continuava executando a versão antiga.
- Em uma janela baixa, o painel de visualização dá menos altura à visualização para que o nome do arquivo e os detalhes abaixo dela permaneçam dentro da janela, em vez de serem cortados na parte inferior.
- Ao subir novamente para uma pasta classificada por tamanho, a pasta da qual você veio é mantida em sua posição enquanto seu tamanho é calculado novamente, em vez de ser movida para o fim. (#161)
- A atualização do serviço de pesquisa pelas Configurações não falha mais com "arquivo em uso" enquanto o serviço está em execução.
- A barra lateral desliza ao ser recolhida ou expandida com Ctrl+B, e uma linha cortada na parte inferior dos locais ou guias da barra lateral é esmaecida para indicar que há mais conteúdo abaixo.
- Aprimoramentos nos novos recursos da versão 0.6: a barra lateral aberta sobre o conteúdo desliza ao entrar e esmaece ao sair, e permanece aberta quando o ponteiro volta diretamente; um movimento rápido até o canto superior direito de uma janela maximizada realça o botão Fechar; os vídeos mostram um quadro no painel de visualização e no Quick Look; em uma janela baixa, as páginas de um PDF se ajustam à visualização e os detalhes dele ganham uma barra de rolagem; as páginas de PDF que ainda estão sendo renderizadas pulsam; a coluna pai da exibição de colunas não comprime mais a coluna atual até retirá-la de uma janela menor; e a linha "mais itens" acompanha o zoom do Quick Look.
- Mover itens para a Lixeira não mostra mais uma quantidade de itens processados maior que a selecionada. Quando uma pasta tinha um arquivo em uso ou o Windows perguntava se ele deveria ser excluído permanentemente, a contagem podia ultrapassar o número de itens selecionados.
- Abrir muitas guias verticais não comprime mais os locais da barra lateral (Este PC, Rede): a lista de guias cede espaço primeiro, até o limite de três guias, e passa a rolar. Os locais só diminuem também quando a janela é baixa demais para isso.
- Recolher e expandir a barra lateral faz uma transição gradual entre a barra lateral completa e a coluna de ícones enquanto ela desliza, em vez de alternar de uma para a outra no final.
- Unidades de disquete (A: e unidades de disquete USB) são listadas no Este PC e em Início, como no Explorador de Arquivos, com ou sem um disco inserido, e nunca são lidas apenas para mostrar a lista. As unidades removíveis omitidas por não terem disco agora são registradas no log. (#125)
- Os arquivos arrastados do 7-Zip, do NanaZip e de outros gerenciadores de arquivos compactados agora chegam: o Arke os solicita novamente à origem quando são soltos, momento em que esse tipo de aplicativo os extrai, e os recebe antes que o aplicativo exclua suas cópias temporárias. (#168)
- A visualização de um arquivo compactado lista cada pasta imediatamente antes de seu conteúdo, pastas antes de arquivos e nomes em ordem, como no Explorador de Arquivos; pastas que um arquivo compactado menciona apenas em caminhos também são listadas.
- Quando a janela está maximizada, o canto superior direito da tela e a borda superior acima dos botões da janela agora são tratados como parte desses botões, de modo que deslizar rapidamente o mouse até o canto e clicar fecha o Arke, como em outros aplicativos do Windows.
- Os menus de contexto e submenus abrem mais rápido: uma breve transição de opacidade no lugar, em vez de deslizarem para dentro.

## 0.5.2 (2026-11-16)

### Correções

- Usa muito menos memória em GPUs integradas: uma janela maximizada não mantém mais cerca de 70 MB de buffers de desenho de que raramente precisa.
- No Este PC, as pastas de nuvem são listadas como no painel de navegação do Explorador de Arquivos: um provedor que registra uma raiz de sincronização para cada pasta sincronizada (como o Nutstore) mostra apenas a pasta que fixa nesse local. (#93)
- Fechar Configurações, Início ou outra página aberta em sua própria guia retorna à guia da qual ela foi aberta, não à guia ao lado.
- Um menu de filtro no painel de pesquisa (Tipo, Tamanho, Data de modificação) agora fecha quando você clica em qualquer lugar fora dele, inclusive em espaços vazios no painel.
- Os arquivos arrastados para fora do Arke agora carregam a mesma lista de itens dos arrastos do Explorador de Arquivos, para que os aplicativos que leem apenas essa lista (como atalhos em barras de ferramentas de launchers) os recebam. (#109)
- Um menu de contexto ou submenu (como Mais opções) mais alto que a janela não é mais cortado: ele permanece dentro da janela e rola, e as teclas de seta rolam até o item em destaque. (#114)
- Relatar um problema abre o formulário de bugs do GitHub com sua versão, o build do Windows, as configurações e as últimas linhas do log já incluídos, para que não haja nada para colar. Um novo botão Mostrar arquivo de log abre o próprio log.
- O Arke agora sempre abre no local definido em Configurações › Inicialização (Início, último local ou últimas guias). Ao ser iniciado sem uma pasta, ele podia permanecer na pasta do usuário quando suas configurações eram lidas mais rápido ou mais devagar que o normal. (#116)

## 0.5.1 (2026-11-16)

### Correções

- Ctrl+W na última guia fecha a janela, como no Explorador de Arquivos, em vez de mostrar Início primeiro. Uma janela fechada com Início aberto volta a abrir em Início quando suas guias são restauradas. (#98)
- Após se atualizar, o Arke reabre com as guias que você tinha aberto.
- Em Início, Configurações, Lixeira e Novidades, Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+L, Alt+Up e Alt+Left/Right funcionam: a página sai de cena (uma guia aberta apenas para ela é fechada), e o atalho age na pasta. (#77)
- Pressionar Enter em uma pasta nos resultados da pesquisa a abre com o cursor na lista, em vez de deixar a caixa de pesquisa em foco, com as opções abertas. (#76)
- Um nome de arquivo longo não deixa mais o menu de contexto muito largo: as opções Compactar para e Extrair para o abreviam no meio e mantêm a extensão. (#87)
- O painel de opções de pesquisa está mais organizado: tudo se alinha à mesma margem, as seções de escopo e filtro ficam mais separadas, e Pesquisar conteúdo dos arquivos aparece mais discreto, claramente desativado quando não pode ser usado.
- Com Início ou Configurações aberto, a barra lateral também não marca a pasta logo abaixo como o local atual, e clicar nessa pasta na barra lateral agora a abre. (#98)

## 0.5.0 (2026-11-15)

### Novos recursos

- As visualizações de Markdown agora se parecem com um README no GitHub: negrito, itálico, código e links (Ctrl+clique para abrir), títulos, listas aninhadas e de tarefas, citações, tabelas e blocos de código realçados. No Quick Look, documentos Markdown e do Word são apresentados em uma página. O painel de visualização mostra o tipo e o tamanho do item abaixo do nome, botões para abri-lo, escolher o aplicativo, copiar seu caminho e ver suas propriedades, e os demais detalhes abaixo, cada um com um ícone; locais longos quebram em várias linhas. As dicas de ferramenta estão mais discretas.
- O tema escuro está mais discreto: fundo quase preto e texto mais suave, também com o Mica ativado. As linhas selecionadas se destacam da mesma forma com qualquer cor de destaque.
- Deslize dois dedos para a esquerda ou para a direita em um touchpad de precisão para voltar e avançar, como em um navegador. Inclinar a roda do mouse para os lados não faz isso, e o recurso pode ser desativado em Configurações › Arquivos e pastas. (#70)
- Configurações › Aparência › Tema tem Cinza-escuro, o tema escuro do Arke 0.4, ao lado do novo tema Escuro, quase preto.

### Correções

- Clicar dentro da caixa de renomeação agora move o cursor em vez de encerrar a renomeação, e clicar duas vezes ali não abre mais o arquivo. (#69)
- As visualizações de texto e CSV não aparecem mais vazias quando o arquivo quebra linhas com um CR isolado (como as exportações antigas do Excel no Mac) ou contém avanços de página, tabulações verticais ou caracteres NEL. Agora, esses caracteres iniciam uma nova linha.
- Recusar a solicitação de aprovação do Windows ao atualizar o Arke instalado para todos os usuários não fecha mais o Arke. Ele permanece aberto, o aviso de atualização informa que a atualização não ocorreu e oferece Tentar novamente, e Configurações › Sobre mostra "Não atualizado".
- Win+E agora abre o Arke da mesma forma que ao iniciá-lo, respeitando "Novas janelas abrem em" (suas últimas guias quando essa opção está selecionada), em vez de sempre abrir Início. (#73)
- Corrigido um travamento raro: se o texto de uma caixa mudasse enquanto você selecionava texto nela com o mouse (por exemplo, ao pressionar Tab para completar a barra de caminhos durante um arrasto), a próxima tecla pressionada poderia fechar o Arke.
- As visualizações de Markdown não ficam mais vazias para arquivos salvos com quebras de linha feitas apenas com CR, e um parágrafo com avanços de página não desaparece mais.
- A pesquisa em todo o PC lista arquivos adicionados desde a indexação em uma ordem fixa quando eles têm a mesma relevância, para que os mesmos resultados permaneçam no topo.
- Em uma janela baixa, a lista vertical de guias não desaparece mais abaixo dos locais na barra lateral: as duas partes têm rolagem própria, e pelo menos três guias permanecem visíveis.
- Voltar de uma pasta aberta a partir de Início agora retorna a Início, como em um navegador, e Voltar em Início mostra a pasta a partir da qual ele foi aberto. (#70)
- Remover uma cópia do Arke enquanto outra está instalada ou em execução (por exemplo, uma cópia portátil ao lado de uma instalada) agora remove apenas essa cópia. O serviço de pesquisa, as configurações, as senhas salvas, o índice e o gerenciamento de pastas da outra cópia são mantidos, e a outra cópia continua em execução.

## 0.4.0 (2026-11-14)

### Novos recursos

- Após uma atualização, o Arke abre uma guia Novidades uma única vez, no seu idioma, e Configurações › Sobre a mostra novamente; uma atualização encontrada gera um aviso com suas notas e a opção Baixar, o menu da bandeja a oferece, e o Arke verifica novamente a cada hora enquanto permanece em execução
- Ctrl+K pesquisa o computador inteiro, assim como Ctrl+F pesquisa nesta pasta e Ctrl+Shift+F em suas subpastas
- O Arke agora tem um instalador: arke-<version>-setup.exe o instala para a sua conta sem aprovação do administrador (ou para todos os usuários), o adiciona ao menu Iniciar e a Configurações › Aplicativos e o atualiza pelo instalador. (#56)

### Correções

- Relatar um problema também informa quem gerencia pastas e o Win+E no momento (Arke, Explorador de Arquivos ou outro programa), para descobrir por que o Win+E abre o Explorador de Arquivos em alguns PCs (#34)
- O cartão de primeira execução permanece no canto inferior direito em vez de cobrir a barra lateral quando as animações estão ativadas
- A troca do canal de atualização em Configurações agora verifica esse canal imediatamente, em vez de mostrar o resultado do canal anterior até a próxima verificação.
- O Win+E volta a abrir o Arke em PCs nos quais o Windows agora o envia diretamente ao Explorador de Arquivos: enquanto o Arke é executado em segundo plano, ele intercepta o Win+E com um hook de teclado que só reage a E com a tecla Windows pressionada. (#34)
- Sair do Arke não deixa mais seu auxiliar do menu de contexto em execução por mais 20 segundos, e arke --quit agora aguarda até que o Arke seja encerrado.
- Quando um antivírus impede a nova versão de iniciar após uma atualização, o Arke agora restaura a versão anterior e avisa sobre isso, em vez de deixar um exe que não pode ser iniciado.
- A compilação no Linux ou macOS agora é interrompida imediatamente com uma mensagem clara de "Somente Windows por enquanto", em vez de um erro de proc-macro. (#57)

## 0.3.0 (2026-11-13)

### Novos recursos

- Voltar e avançar percorrem as guias na ordem em que você navegou: quando uma guia volta à primeira pasta, Voltar retorna à guia de origem; uma configuração mantém os dois na guia atual
- Lixeira rápida: em unidades locais, uma pasta é enviada à Lixeira imediatamente (20,000 arquivos em cerca de 0.25 s, em vez de 40 s) e restaurada normalmente; qualquer outra coisa fica a cargo do Windows, e o recurso pode ser desativado nas configurações

### Correções

- Os botões Voltar e Avançar do mouse funcionam em qualquer lugar da janela, não apenas sobre a lista de arquivos
- Subir ou voltar seleciona a pasta da qual você veio mesmo quando o nome difere em maiúsculas e minúsculas ou quando você volta mais de um nível
- Renomear nos modos de exibição de ícones mostra o nome novamente, em vez de uma fresta vazia

## 0.2.0 (2026-11-13)

### Novos recursos

- Pastas abertas por outros aplicativos abrem como guia na janela usada por último, com uma configuração para continuar abrindo novas janelas
- Win+E e o ícone do Explorador de Arquivos continuam abrindo o Explorador de Arquivos, a menos que você ative a nova opção "Win+E e o ícone do Explorador de Arquivos também abrem o Arke"

### Correções

- O texto longo em uma caixa de texto rola para manter o cursor visível, em vez de ultrapassar a borda
- O Explorador de Arquivos iniciado pela barra de tarefas ou pelo menu Iniciar não é mais redirecionado ao Arke pela opção "Abrir pastas no Arke"
- "Mostrar na pasta" do Edge, Chrome e VS Code seleciona o item em vez de travar por 20 segundos, inclusive quando a pasta já está aberta
- Clicar no ícone da área de notificação restaura a janela aberta em vez de abrir outra
- Fechar a última guia deixa a janela em Início; fechar Início então fecha a janela
- Desativar "Abrir pastas no Arke" desfaz totalmente o registro de um exe de versão (arke-<version>.exe); antes, seus valores permaneciam registrados como se fossem de outro programa

## 0.1.1 (2026-11-12)

### Correções

- Alterar o tamanho do diário de alterações do NTFS não falha mais com código de saída 1
- Os exes de versão incluem um atestado de proveniência de build: verifique um deles com `gh attestation verify`

## 0.1.0

Primeira versão pública.

- **Nunca trava.** A listagem, a ordenação, as miniaturas, os tamanhos de pastas, a pesquisa e as operações de arquivo são executados fora do thread da interface do usuário, para que compartilhamentos de rede lentos e pastas com 100,000 arquivos não percam a fluidez.
- **Pesquise em tudo enquanto digita**: nesta pasta, em suas subpastas ou no computador inteiro, com base em um índice NTFS criado em segundos (serviço opcional em segundo plano), com filtros de tipo, tamanho e data e pesquisa dentro dos arquivos, incluindo documentos PDF e do Office.
- **Várias pastas ao mesmo tempo**: guias verticais que podem ser fixadas e salvas como espaços de trabalho, exibição dividida com navegação sincronizada e comparação de pastas, pastas de abertura automática e uma prateleira.
- **Modos de exibição e visualizações**: detalhes (com pastas que se expandem no local), ícones em qualquer tamanho e colunas; um painel de visualização redimensionável e Quick Look para imagens, PDF, Word, Excel, PowerPoint, código, Markdown e arquivos compactados.
- **Arquivos**: o próprio mecanismo de cópia do Windows, com desfazer e refazer, uma fila por unidade, renomeação em lote e arquivos compactados (zip, 7z, tar, RAR). Uma falha de exclusão informa o nome do arquivo e do programa que o está usando, com a opção Repetir, e o restante da seleção ainda é excluído.
- **Locais**: compartilhamentos de rede que falham sem demora, OneDrive e outras pastas na nuvem com status de sincronização.
- **Remoção limpa**: um atalho opcional no menu Iniciar e a opção Configurações › Sobre › Remover o Arke deste PC (ou `arke --uninstall`), que remove o serviço de pesquisa, os atalhos, as senhas salvas, a lista de atalhos, os dados do Arke e o exe.
- **Relatar um problema** oculta sua conta, a pasta de perfil, os nomes do computador e dos servidores (e, por padrão, os nomes dos arquivos) e mostra o texto exato antes de ser copiado ou salvo.
- Temas claro e escuro, cores de ênfase, suporte a leitores de tela, inglês, chinês simplificado e tradicional, x64 e ARM64. Sem telemetria, um único exe e, exceto pelo serviço de pesquisa opcional, nenhuma gravação no Registro, a menos que você ative "Abrir pastas no Arke".

Experimental nesta versão (testado com testes automatizados e servidores de teste locais, ainda sem uso real generalizado; feedback nas issues é bem-vindo):

- Abertura de pastas no Arke em vez do Explorador de Arquivos (Configurações › Inicialização)
- Locais SFTP e WebDAV
- Selos de nuvem "Sincronizando" e "não sincronizado"
- Delegação de cópias e movimentações ao TeraCopy
- Liberação de uma unidade quando outro aplicativo a ejeta
- O build ARM64 (compilado de forma cruzada, ainda não testado em hardware ARM real)
