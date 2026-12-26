<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701043__turing-machine", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "turing-machine", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Máquinas de Turing

Máquinas de Turing*

Autoria: Liesbeth de Mol Tradução: Guilherme A. Cardoso

Revisão: Sérgio R. N. Miranda

As máquinas de Turing, primeiramente descritas por Alan Turing em Turing 1936-1937, são simples dispositivos computacionais abstratos destinados a ajudar na investigação da extensão e dos limites do que pode ser computado. As “máquinas automáticas” de Turing, como ele mesmo as denominou em 1936, foram especificamente projetadas para a computação de números reais. Elas foram denominadas como “máquinas de Turing” pela primeira vez por Alonzo Church em um parecer dado ao artigo de Turing (CHURCH, 1937). Hoje se considera que elas sejam um dos modelos fundacionais da computabilidade e da

*DE MOL, LIESBETH ”Turing Machines”, In: ZALTA, E. N. (ed.) Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/turing-machine/>. Acesso em: 20 jan. 2022.

The following is the translation of the entry on Turing Machines by Liesbeth De Mol in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/turing-machine/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

ciência da computação (teórica).31

31A atualização desse verbete, publicada em setembro de 2018, foi iniciada em 2015 por S. Barry Cooper, que faleceu inesperadamente logo depois de começar o trabalho. À época, as suas mudanças mais importantes consistiram em esboçar alguns dos pontos que ele estava planejando discutir na atualização do verbete. Nós utilizamos esses pontos como diretrizes para dar forma à versão atualizada de 2018. Em seguida, listamos um sumário desses pontos:

i. A descrição da atividade algorítmica é explicitamente direcionada para a máquina, e não

para um assistente humano. E esta atividade é reduzida por Turing aos seus elementos mais simples, tornando mais honesto o trabalho adequado de medição da complexidade computacional ou permitindo computações mais gerais de comprimento infinito. ii. O papel dos dados a serem manipulados é claro e relativamente flexível dentro da estrutura

lógica do algoritmo, um destaque adequado ao mundo informacional de hoje. iii. O foco em uma ‘máquina’, baseado nos modelos que Turing oferece para elas a partir

do computador humano seguindo instruções, torna mais claro que a implementação de computação abstrata depende do fornecimento de um hospedeiro físico. Conversamente, a descrição clara de Turing dos modelos e o fato de estes modelos incorporarem todas as possibilidades persuadiu Gödel e outros da validade da tese Church-Turing. iv. A predileção de Turing por programas engenhosos surgiu de uma consciência precoce da

flexibilidade do equilíbrio entre hardware e software. Mas foi sua descrição do programa usando uma linguagem representável como dados legíveis pela máquina que antecipou o paradigma de programa como dado [program-as-data paradigm.] E este último levou à máquina Universal de Turing (vide abaixo) e à base teórica da arquitetura lógica de John von Neumann, tão importante na história do computador com programa armazenado de hoje. v. Em Turing 1936-1937, a insolubilidade do Entscheidungsproblem de Hilbert torna-se mais

claramente associada à amostragem de dados computáveis agrupados – esclarecendo a associação de incomputabilidade com descrições envolvendo o uso de quantificadores. A relação de descrições usando linguagem natural com a computabilidade subjacente, ou a falta dela, é uma área contínua de pesquisa e especulação.

Observamos aqui que a Seção 5 foi baseada no ponto iv.

1. Definições da Máquina de Turing

1.1. A Definição de Turing

Turing introduziu as máquinas de Turing no contexto da investigação acerca dos fundamentos da matemática. Mais particularmente, ele utilizou estes dispositivos abstratos para provar que não há um método geral efetivo ou procedimento para resolver, calcular ou computar todas as instâncias do seguinte problema:

Entscheidungsproblem O problema de decidir, para toda afirmação na lógica de primeira ordem (o assim denominado cálculo funcional restrito, consulte o verbete Classical Logic32 da SEP para uma introdução), se ela é derivável nesta lógica ou não.

Note que na sua forma original (HILBERT; ACKERMANN, 1928), o problema foi formulado em termos de validade, ao invés de derivabilidade. Dado o teorema da completude de Gödel (GÖDEL, 1929), provar que existe um procedimento efetivo (ou não) para a derivabilidade é também uma solução para o problema na forma da validade. Para lidar com esse problema, é preciso uma noção formalizada de “procedimento efetivo” e as máquinas de Turing foram destinadas a fazer exatamente isso.

Uma máquina de Turing, ou máquina de computação como Turing a denominava, na definição original de Turing é uma máquina capaz de um conjunto finito de configurações q1, ..., qn (os estados da máquina, denominados m-configurações por Turing). A máquina é suprida com uma fita, unidimensional e unidirecionalmente infinita, dividida em quadrados, cada um dos quais capaz de carregar exatamente um símbolo. Em qualquer momento, a máquina está escaneando o conteúdo de um quadrado r que é em branco (simbolizado por S0) ou contém um símbolo S1, ..., Sm, com S1 = 0 e S2 = 1.

A máquina é uma máquina automática (máquina-a), o que significa que

32N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/logic-classical/>. Acesso em: 20 jan. 2022.

em qualquer momento dado, o comportamento da máquina é completamente determinado pelo seu estado corrente e pelo símbolo que está sendo escaneado (a isso denomina-se a configuração). Isto é conhecido como a condição de determinação (Seção 3). Tais máquinas-a são contrastadas com as, assim denominadas, máquinas de escolha, para as quais o próximo estado depende da decisão de um dispositivo externo ou operador (TURING, 1936-1937: 232). Uma máquina de Turing é capaz de três tipos de ação:

1. Imprimir Si, mover um quadrado para a esquerda (L) e ir para o estado qj 2. Imprimir Si, mover um quadrado para a direita (R) e ir para o estado qj 3. Imprimir Si, não se mover (N) e ir para o estado qj

O ‘programa’ de uma máquina de Turing pode ser escrito como um conjunto de quíntuplas da forma:

qiSjSi,jMi,jqi,j

Em que qi é o estado corrente, Sj é o conteúdo do quadrado que está sendo escaneado, Si,j é o novo conteúdo do quadrado; Mi,j especifica se a máquina deve se mover um quadrado para a esquerda, para a direita ou permanecer no mesmo quadrado, e qi,j é o novo estado da máquina. Tais quíntuplas são também denominadas de regras de transição de uma dada máquina. A máquina de Turing TSimples que, quando iniciada com uma fita em branco, computa a sequência S0S1S0S1... é então dada pela Tabela 1.

Tabela 1: Representação em quíntuplas de TSimples

; q1S0S0Rq2 ; q1S1S0Rq2 ; q2S0S1Rq1 ; q2S1S1Rq1

Observe que TSimples nunca vai entrar em uma configuração na qual esteja escaneando S1 e duas das quatro quíntuplas sejam redundantes. Outro formato típico para representar máquinas de Turing e que foi também utilizado por Turing é a tabela de transição. A Tabela 2 dá uma tabela de transição de TSimples.

Tabela 2: Tabela de transição para TSimples

S0 S1 q1 S0Rq2 S0Rq2 q2 S1Rq1 S1Rq1

Nessa tabela, as definições correntes das máquinas de Turing usualmente tem apenas um tipo de símbolos (usualmente, apenas 0 e 1; foi demonstrado por Shannon que qualquer máquina de Turing pode ser reduzida a uma máquina de Turing binária (SHANNON, 1956)). Em sua definição original das, assim denominadas, máquinas de computação, Turing utilizou dois tipos de símbolos: as figuras, que consistiam inteiramente de 0’s e 1’s, e os, assim denominados, símbolos do segundo tipo. Estes são diferenciados na fita da máquina de Turing utilizando-se um sistema de alternância entre quadrados de figuras e símbolos do segundo tipo. Uma sequência de quadrados alternados contém as figuras e é denominada a sequência de quadrados-F. Ela contém a sequência computada pela máquina; a outra é denominada a sequência de quadrados-E. As últimas são utilizadas para marcar quadrados-F e estão ali para “auxiliar a memória” (Turing 1936-1937: 232). O conteúdo dos quadrados-E é passível de alteração. Os quadrados-F, entretanto, não podem ser alterados, o que significa que não se pode implementar algoritmos pelos quais digitos previamente computados precisem ser alterados. Além disso, a máquina nunca vai imprimir um símbolo em um quadrado-F, se o quadrado-F precedente a este não foi ainda computado. Este uso de quadrados-F e quadrados-E pode ser muito útil (vide Seção 2.3), mas, como foi demonstrado por Emil L. Post, isto produz muitas complicações (vide Seção 1.2).

Há duas coisas importantes a serem observadas sobre a configuração da máquina de Turing. A primeira diz respeito à própria definição da máquina, ou seja, que a fita da máquina é potencialmente infinita. Isso corresponde a uma suposição de que a memória da máquina é (potencialmente) infinita. A segunda diz respeito à definição de Turing computável, ou seja, que uma função será Turing computável se existir um conjunto de instruções que resultará em uma máquina de Turing computando a função, independentemente da quantidade de tempo. Pode- se pensar nisso como assumindo a disponibilidade de tempo potencialmente infinito

para completar a computação.

Com estas duas suposições pretende-se garantir que a definição de computação resultante não seja demasiado estreita. Isto é, garante que nenhuma função computável deixe de ser Turing computável apenas por não haver tempo ou memória suficientes para completar a computação. Segue-se que podem haver algumas funções Turing computáveis que não podem ser executadas pelos computadores existentes, talvez porque não exista uma máquina com memória suficiente para realizar a tarefa. Algumas funções Turing computáveis podem nunca ser computáveis na prática, pois elas podem requerer mais memória do que se pode construir utilizando todos os (em número finito) átomos no universo. Entretanto, se assumirmos que um computador físico é uma realização finita da máquina de Turing, e assim que a máquina de Turing funciona como um bom modelo formal para o computador, então um resultado que mostre que uma função não é Turing computável é muito forte, pois ele implica que nenhum computador que pudéssemos construir poderia realizar a computação. Na seção 2.4, é mostrado que existem funções que não são Turing computáveis.

1.2. A Definição de Post

A definição de Turing foi padronizada por meio de (algumas das) modificações feitas por Post em (POST, 1947). Nesse artigo, Post demonstra que um certo problema da matemática conhecido como problema de Thue ou problema da palavra para semigrupos não é Turing computável (ou, nas palavras de Post, recursivamente insolúvel). A estratégia principal de Post foi mostrar que se fosse decidível, então o seguinte problema de decisão de Turing 1936-1937 seria também decidível:

PRINT? O problema de decidir, para qualquer máquina de Turing M, se ela vai, em algum momento, imprimir um determinado símbolo (por exemplo, 0) ou não.

Entretanto, foi demonstrado por Turing que PRINT? não é Turing computável, assim o mesmo é verdadeiro do problema de Thue.

Enquanto a incomputabilidade de PRINT? desempenha um papel central

na prova de Post, Post acreditava que a prova de Turing fora afetada pela “expúria convenção de Turing” (POST, 1947: 9), viz. o sistema de quadrados-F e quadrados-E. Assim, Post introduziu uma versão modificada da máquina de Turing. As diferenças mais importantes entre as definições de Post e Turing são as seguintes:

1. A máquina de Turing de Post, quando em um dado estado, ou imprime ou se move, e assim suas regras de transição são mais ‘atômicas’ (ela não contém a operação composta de mover e imprimir). Isto resulta em uma notação quádrupla das máquinas de Turing, em que cada quádrupla tem uma das três formas da Tabela 3:

Tabela 3: A notação Quádrupla de Post

; qiSjSi,jqi,j ; qiSjLqi,j ; qiSjRqi,j

2. A máquina de Turing de Post tem apenas um tipo de símbolo e, assim, não depende do sistema de quadrados-F e quadrados-E de Turing. 3. A máquina de Turing de Post tem uma fita bidirecionalmente infinita. 4. A máquina de Turing de Post para quando atinge um estado para o qual nenhuma ação é definida.

Observe que a reformulação de Post da máquina de Turing está muito enraizada em seu artigo (POST, 1936). (Algumas das) modificações de Post da definição de Turing tornaram-se parte da definição de máquina de Turing nos trabalhos padronizados, tais como Kleene (1952) e Davis (1958). Desde esta época, várias definições (logicamente equivalentes) foram introduzidas. Hoje, as definições padrão das máquinas de Turing são, em alguns aspectos, mais próximas das máquinas de Turing de Post do que das máquinas de Turing. No que segue, iremos utilizar uma variante da definição padrão de Minsky (1967), que usa a notação quíntupla, mas não tem quadrados-E, quadrados-F e inclui um estado especial de parada H. Ainda, teremos apenas duas operações de movimento, quais sejam, L e R, e assim a ação por meio da qual a máquina

meramente imprime não é utilizada. Quando a máquina é iniciada, a fita está completamente em branco, excepto por uma porção finita da fita. Note que o quadrado em branco pode também ser representado como um quadrado contendo o símbolo S0 ou simplesmente 0. O conteúdo finito da finita será também denominado o texto da fita.

1.3. A Definição Formalizada

Toda essa conversa sobre “fita” e um “cabeçote de leitura-escrita” destina-se a auxiliar as intuições (e revela algo da época em que Turing estava escrevendo), mas não desempenha nenhum papel importante na definição das máquinas de Turing. Nas situações em que uma análise formal das máquinas de Turing é exigida, é apropriado exprimir as definições do maquinário e do programa em termos mais matemáticos. Em termos puramente formais, uma máquina de Turing pode ser especificada como uma quádrupla T = (Q, Σ, s, δ), na qual:

• Q é um conjunto finito de estados q. • Σ é um conjunto finito de símbolos. • s é o estado inicial s ∈Q. • δ é uma função de transição determinando o próximo movimento:

δ : (Q × Σ) −→(Σ × {L, R} × Q)

A função de transição da máquina T é uma função que leva de estados de computação para estados de computação. Se δ(qi, Sj) = (Si,j, D, qi,j), então, quando a máquina está no estado qi, lendo o símbolo Sj, T substituiSj por Si,j, ela se move na direção D ∈{L, R} e vai para o estado qi,j.

1.4. Descrevendo o Comportamento de uma Máquina de Turing

Introduzimos uma representação que nos permite descrever o comportamento ou dinâmica de uma máquina de Turing Tn fiando-nos na notação da configuração completa (TURING, 1936-1937: 232), também conhecida hoje como descrição instantânea (DI) (DAVIS, 1982: 6). Em qualquer estágio da

computação de Ti, a sua DI é dada por:

(1) o conteúdo da fita, ou seja, seu texto. (2) a localização do cabeçote de leitura. (3) o estado interno da máquina.

Assim, dada uma máquina de Turing T no estado qi escaneando o símbolo Sj, sua DI é dada por PqiSjQ, em que P e Q são textos finitos à esquerda e à direita do quadrado contendo o símbolo Sj. A Figura 1 dá uma representação visual de uma DI de uma máquina de Turing T no estado qi escaneando a fita.

Figura 1: uma configuração completa de alguma máquina de Turing T

Assim, a notação nos permite capturar o desenvolvimento do comportamento da máquina de Turing e sua fita através de suas DI’s consecutivas. A Figura 2 nos dá algumas das primeiras DI’s consecuticas de TSimples utilizando uma representação gráfica.

Figura 2: representação gráfica da dinâmica de TSimples

A animação pode ser iniciada clicando-se na imagem33. Pode-se ainda explicitamente imprimir as DI’s consecutivas, utilizando as suas representações

33N.T.: o leitor pode conferir a animação no endereço online do arquivo.

simbólicas. Esse procedimento resulta em um diagrama de estado espacial de uma máquina de Turing. Assim, para TSimples obtemos (note que 0 significa a repetição infinita de 0s):

0q100 00q200 001q100 0010q200 00101q100 001010q200 ...

2. Computando com Máquinas de Turing

Como foi explicado na Seção 1.1, as máquinas de Turing foram originalmente destinadas a formalizar a noção de computabilidade para enfrentar um problema fundamental da matemática. Independentemente de Turing, Alonzo Church deu uma formulação diferente, mas logicamente equivalente (consulte a Seção 4). Hoje, os cientistas da computação, em sua grande maioria, concordam que a noção formal de Turing, ou qualquer outra noção logicamente equivalente, captura todos os problemas computáveis, ouseja, para qualquer problema computável, existe uma máquina de Turing que o computa. Isso é conhecido como a tese Church-Turing, tese de Turing (quando a referência é apenas ao trabalho de Turing) ou tese de Church (quando a referência é apenas ao trabalho de Church).

Esta tese, se aceita, implica que qualquer problema não computável por máquinas de Turing não é computável por nenhum meio finito. De fato, como era uma ambição de Turing capturar “[todos] os possíveis processos que podem ser realizados na computação de um número” (TURING, 1936-1937: 249), segue-se que, se aceitamos a análise de Turing:

• Qualquer problema que não seja computável por uma máquina de Turing não é “computável” em sentido absoluto (ao menos, absoluto relativamente aos humanos, consulte a Seção 3).

• Para qualquer problema que acreditamos que seja computável, deveríamos ser capazes de construir uma máquina de Turing que o computa. Colocando nas palavras de Turing:

O que estou pontuando é que [as] operações [de uma máquina de computação] incluem todas aquelas que são utilizadas na computação de um número. (TURING, 1936-1937: 231)

Na seção a seguir serão dados exemplos que ilustram o poder computacional e os limites do modelo das máquinas de Turing. A Seção 3 então discute algumas questões filosóficas relacionadas à tese de Turing.

2.1. Alguns Exemplos (Simples)

Para falar sobre máquinas de Turing que fazem algo de útil da perspectiva humana, teremos de fornecer uma interpretação dos símbolos registrados na fita. Por exemplo, se queremos designar uma máquina que compute alguma função matemática, digamos a adição, então precisamos descrever como interpretar os uns e zeros que aparecem na fita como números.

Nos exemplos que se seguem, vamos representar o número n como um bloco de n + 1 cópias do símbolo ‘1’ na fita. Assim, representamos o número 0 como um único ‘1’ e o número 3 como um bloco de quatro ‘1’s. Isto é denominado como notação unária.

Precisamos também fazer algumas suposições acerca da configuração da fita quando a máquina é iniciada e quando ela termina, de modo a interpretar a computação. Vamos assumir que se a função a ser computada requer n argumentos, então a máquina de Turing vai iniciar com seu cabeçote escaneando o ‘1’ mais à esquerda de uma sequência de n blocos de ‘1’s. Os blocos de ‘1’s representando os argumentos devem ser separados por uma única ocorrência do símbolo ‘0’. Por exemplo, para computar a soma 3 + 4, a máquina de Turing vai iniciar na configuração mostrada na Figura 3.

Figura 3: Configuração inicial para uma computação sobre dois números n e m

Aqui a suposta máquina da adição toma dois argumentos representando os números a serem adicionados, iniciando no 1 mais à esquerda do primeiro argumento. Os argumentos são separados por um único 0 como requerido, o primeiro bloco contém quatro ‘1’s, representando o número 3, e o segundo bloco contém cinco ‘1’s, representando o número 4.

Uma máquina deve terminar em uma configuração padrão também. Deve haver um único bloco de símbolos (uma sequência de 1s representando algum número ou um símbolo representando outro tipo de output) e a máquina deve estar escaneando o símbolo mais a esquerda da sequência. Se a máquina computa corretamente a função, então esse bloco deve representar a resposta correta.

Adotar esta convenção para a configuração de término de uma máquina de Turing significa que podemos compor máquinas, indetinficando o estado final de uma máquina com o estado inicial da próxima máquina.

A adição de dois números n e m.

A Tabela 4 nos dá a tabela de transição de uma máquina de Turing TAd2, a qual adiciona dois números naturais n e m. Assumimos que as máquinas são iniciadas no estado q1, escaneando o 1 mais à esquerda de n + 1.

Tabela 4: Tabela de transição para TAd2

q1 / 0Rq2 q2 1Lq3 1Rq2 q3 0Rq4 1Lq3 q4 / 0Rqhalt

A ideia de fazer uma adição com máquinas de Turing por representação unária consiste em deslocar o número n mais à esquerda um quadrado para a direita. Isto é feito apagando-se o 1 mais à esquerda de n + 1 (isso é feito no estado q1) e então alterando o 0 entre n + 1 e m + 1 para 1 (estado q2). Assim, obtemos n+m+2 e ainda precisamos apagar o 1 adicional. Isto é feito apagando- se o 1 mais à esquerda (estados q3 e q4). A Figura 4 mostra essa computação para 3 + 4.

Figura 4: A computação de 3 + 4 por TAd2

Adição de n números

Podemos generalizar TAd2 para uma máquina de Turing TAdi para a adição de um número arbitrário i de inteiros n1, n2, ..., nj. Assumimos novamente que a máquina se inicia no estado q1 escaneando o 1 mais à esquerda de n1 + 1. A tabela de transição para uma tal máquina TAdi é dada na Tabela 5.

Tabela 5: Tabela de transição para TAdi

q1 / 0Rq2 q2 1Rq3 1Rq2 q3 0Lq6 1Lq4 q4 0Rq5 1Lq4 q5 / 0Rq1 q6 0Rqhalt 1Lq6

A máquina TAdi utiliza aquele princípio de deslocamento dos adendos para a direita que foi também utilizado por TAd2. Mais particularmente, TAdi computa a soma de n1 + 1, n2 + 1, ..., ni + 1, da esquerda para a direita, ou seja, ela computa esta soma da seguinte maneira:

N1 = n1 + n2 + 1

N2 = N1 + n3 N3 = N2 + n4

...

Ni = Ni−1 + ni + 1

A diferença mais importante entre TAd2 e TAdi é que TAdi precisa verificar se o adendo mais à esquerda Nj é igual a Ni (com 1 < j ≤i). Isto é realizado checando se o primeiro 0 à direita de Nj é seguido por outro 0 ou não (estados q2 e q3). Se este não é o caso, então existe ao menos mais um adendo nj+1 a ser adicionado. Observe que, assim como foi o caso com TAd2, a máquina precisa apagar um 1 adicional do adendo nj+1, o que é feito no estado q5. Ela então retorna ao estado estado q1. Se, por outro lado, Nj = Ni, a máquina se desloca para o 1 mais à esquerda de Ni = n1 + n2 + ... + ni + 1 e para.

2.2. Números e Problemas Computáveis

O artigo original de Turing se ocupa dos números (reais) computáveis. Um número (real) é Turing computável se existe uma máquina de Turing que computa uma aproximação arbitrariamente precisa desse número. Todos os números algébricos (raízes de polinômios com coeficientes algébricos) e muitas constantes matemáticas transcendentais, tais como e e π, são Turing-computáveis. Turing forneceu vários exemplos de classes de números computáveis por máquinas de Turing (vide a seção 10 de Turing (1936-1937), “Exemplos de Grandes Classes de números computáveis”), como um argumento

heurístico mostrando que uma ampla diversidade de classes de números podem ser computados por máquinas de Turing.

Podemos nos perguntar, entretanto, em que sentido a computação com números, ou seja, cálculo, captura os problemas computáveis não numéricos, e assim, como as máquinas de Turing capturam todos os procedimentos gerais e efetivos que determinam se algo é o caso ou não. Exemplos de tais problemas são:

• “decidir, para um x qualquer, se x denota um primo ou não”. • “decidir, para um x qualquer, se x descreve uma máquina de Turing ou não”.

Em geral, esses problemas são da forma:

• “decidir, para um x qualquer, se x tem a propriedade X ou não”.

Um importante desafio tanto nos avanços teóricos quanto concretos da computação (muitas vezes na interface com outras disciplinas) tornou-se o problema de fornecer uma interpretação de X, tal que, X possa ser abordado computacionalmente. Para dar apenas um exemplo concreto, nas práticas computacionais diárias pode ser importante ter um método para decidir, para qualquer “fonte” digital, se ela é confiável ou não. Portanto, é preciso uma interpretação computacional da confiança.

A “função característica” de um predicado é uma função que dá os valores VERDADEIRO ou FALSO quando recebe argumentos apropriados. Para que tais funções fossem computáveis, Turing se baseou na ideia de Gödel de que problemas desse tipo podem ser codificados como problemas sobre números (vide Os teoremas da Incompletude de Gödel e a próxima Seção 2.3). Nas palavras de Turing:

A expressão “existe um processo geral para determinar...” foi usada [aqui] [...] como sendo equivalente a “existe uma máquina que determina...”. Este uso pode ser justificado se, e somente se, pudermos justificar a nossa definição de “computável”. Pois cada um desses problemas

de “processo geral” pode ser expresso como um problema relacionado ao processo geral de determinar se um dado inteiro n tem uma propriedade G(n) [por exemplo, G(n) pode significar “n é satisfatório” ou “n é a representação de Gödel de uma fórmula demonstrável”], e isto é equivalente a computar um número cuja n-ésima figura é 1 se G(n) é verdadeira e 0 se é falsa. (TURING, 1936-1937: 248)

A possibilidade de codificar os problemas de “processo geral” como problemas numéricos é essencial para a construção de Turing da máquina de Turing universal. Ademais, o seu uso dentro de uma prova mostra que existem problemas que não podem ser computados por uma máquina de Turing.

2.3. A Máquina de Turing Universal

A máquina de Turing universal, que foi construída para provar a incomputabilidade de certos problemas, é, grosso modo, uma máquina de Turing capaz de computar o que qualquer outra máquina de Turing computa. Assumindo que a noção de máquina de Turing captura completamente a computabilidade (e assim que a tese de Turing é válida), isto implica que qualquer coisa que possa ser “computada”, pode também ser computada por aquela máquina universal. Conversamente, qualquer problema que não seja computável pela máquina universal deve ser considerado incomputável.

Este é o poder retórico e teórico do conceito de máquina universal: que um dispositivo formal relativamente simples captura todos “os processos possíveis que podem ser realizados na computação de um número” (TURING, 1936-1937). Esta é também uma das principais razões pelas quais Turing tem sido retrospectivamente identificado como um dos fundadores da ciência da computação (vide a Seção 5).

Mas como construir uma máquina universal U a partir do conjunto de operações básicas que dispomos? A abordagem de Turing é a de construir uma máquina U que é capaz de (1) ‘entender’ o programa de qualquer outra máquina Tn e, baseado nesse ‘entendimento’, (2) ‘imitar’ o comportamento de Tn. Para

esta finalidade, é necessário um método que nos permita tratar o programa e o comportamento de Tn de forma intercambiável, já que ambos os aspectos são manipulados na mesma fita e pela mesma máquina. Isto é feito por Turing em dois passos básicos: o desenvolvimento de (1) um método notacional e de (2) um conjunto de funções elementares que tratam esta notação - independente de se ela está formalizando o programa ou o comportamento de Tn - como texto a ser comparado, copiado, apagado, etc. Em outras palavras, Turing desenvolve uma técnica que permite tratar programa e comportamento no mesmo nível.

Intercambialidade de programa e comportamento: uma notação

Dada uma máquina Tn, a ideia básica de Turing consiste em construir uma máquina T ′

n que, ao invés de imprimir diretamente o resultado de Tn, imprime a sucessão de configurações completas ou descrições instantâneas de Tn. Para tal feito, T ′

n:

[...] poderia ser feita de modo a depender que as regras de operação [...] de [Tn] estejam escritas em algum lugar dela mesma [...] cada passo poderia ser realizado por referência a tais regras. (TURING, 1936–7: 242)

Em outras palavras, pelo fato de ter o programa de Tn escrito na sua própria fita, T ′

n imprime a sucessão de configurações completas de Tn. Assim, Turing precisa de um método notacional que torne possível ‘capturar’ dois aspectos distintos de uma máquina de Turing em uma mesma fita, de tal modo que ambos possam ser tratados pela mesma máquina, quais sejam:

(1) sua descrição em termos do que ela deveria fazer - a notação quíntupla f (2) sua descrição em termos do que ela está fazendo - a notação da

configuração completa.

Assim, um passo inicial e possivelmente mais essencial na construção de U são as notações quíntupla e de configuração completa, juntamente com a ideia de colocá-los na mesma fita. Mais particularmente, a fita é dividida em duas regiões

que denominaremos aqui por regiões A e B. A região A contém uma notação do ‘programa’ de Tn; e a região B, uma notação para a sucessão de configurações completas de Tn. No artigo de Turing, elas eram separadas pelo símbolo adicional “::”.

Para simplificar a construção de U e de modo a codificar qualquer máquina de Turing com um único número, Turing desenvolve uma terceira notação que permite expressar as quíntuplas a as configurações completas apenas com letras. Isto é determinado pelo seguinte [Note que nós estamos utilizando a codificação original de Turing. Claro, existe uma ampla variedade de codificações possíves, incluindo a codificação binária]:

• Substitua cada estado qi em uma quíntupla de Tn por

D A . . . A | {z }

,

i

Assim, por exemplo, q3 torna-se DAAA. • Substitua cada símbolo Sj em uma quíntupla de Tn por

D C . . . C | {z }

,

j

Assim, por exemplo, S1 torna-se DC.

Utilizando este método, cada quíntupla de alguma máquina de Turing Tn pode ser expressa em termos de uma sequência de letras maiúsculas e, assim, o ‘programa’ de qualquer máquina Tn pode ser expresso pelo conjunto de símbolos A, C, D, R, L, N e ;. Esta é a, assim denominada, Descrição Padrão (D.P.) de uma máquina de Turing. Assim, por exemplo, a D.P. de TSimples é:

; DADDRDAA; DADCDRDAA; DAADDCRDA; DAADCDCRDA

Isto é, essencialmente, a versão de Turing da numeração de Gödel. De fato, como mostra Turing, pode-se facilmente obter uma representação por

descrição numérica ou Número de Descrição (N.D.) de uma máquina de Turing Tn substituindo-se:

• “A” por “1” • “C” por “2” • “D” por “3” • “L” por “4” • “R” por “5” • “N” por “6” • “;” por “7”

Assim, o N.D. de TSimples é:

7313353117313135311731133153173113131531

Note que toda máquina Tn tem um único N.D.; um N.D. representa uma, e apenas uma, máquina.

Claramente, o método utilizado para determinar a D.P. de alguma máquina Tn pode ser também utilizado para escrever a sucessão de configurações completas de Tn. Utilizando “:” como um separador entre as sucessivas configurações completas, as primeiras configurações completas de TSimples são:

: DAD : DDAAD : DDCDAD : DDCDDAAD : DDCDDCDAD

Intercambialidade de programa e comportamento: um conjunto básico de funções

O primeiro passo na construção de Turing de U consiste em encontrar um método notacional para escrever o programa e as sucesivas configurações completas de alguma máquina Tn na mesma fita de alguma outra máquina T ′

n. Entretanto, U também deveria ser capaz de “emular” o programa de Tn como escrito na região A, de tal modo que possa realmente escrever as suas

sucessivas configurações completas na região B. Além disso, deveria ser possível “retirar e trocar [...] [as regras de operações de alguma máquina de Turing] por outras” (TURING, 1936-1937: 242). Ou seja, U deveria ser capaz não apenas de calcular, mas também de computar. Essa é uma questão com a qual outros, com seus próprios dispositivos formais, também lidaram, como Church, Gödel e Post. Por exemplo, U deveria ser capaz de “reconhecer” se está na região A ou B, e deveria ser capaz de determinar se uma certa sequência de símbolos é o próximo estado qi a ser executado ou não.

Isto é realizado por Turing através da construção de uma sequência de problemas Turing computáveis, tais como:

• encontrar a ocorrência mais à esquerda ou mais à direita de uma sequência de símbolos. • marcar uma sequência de símbolos por meio de algum símbolo a (lembre-se que Turing utiliza dois tipos de quadrados alternantes). • comparar duas sequências de símbolos. • copiar uma sequência de símbolos.

Turing desenvolve uma técnica notacional, denominada tabelas esqueleto, para estas funções que servem como uma espécie de notação abreviativa para uma tabela completa de máquinas de Turing. Mas essas funções podem ser facilmente utilizadas para construir máquinas mais complicadas a partir das anteriores. A técnica é originada da técnica recursiva de composição (vide o verbete Recursive Functions34 da SEP).

Para ilustrar como tais funções são Turing computáveis, vamos discutir uma delas em mais detalhes, precisamente a função de comparação. Ela é construída com base em várias outras funções Turing computáveis, que são construídas umas sobre as outras. Para entender como essas funções funcionam, lembre-se que Turing utilizava um sistema de alternância de quadrados-E e quadrados-F, em que os quadrados-F contêm as quíntuplas e as configurações completas, enquanto os quadrados-E são usados para marcar certas partes da fita da máquina. Para a comparação de duas sequências S1 e

34N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/recursive-functions/>. Acesso em: 20 jan. 2022

S2, cada símbolo de S1 será marcado por algum símbolo a e cada símbolo de S2 será marcado por algum símbolo b.

Turing definiu nove funções distintas para mostrar como a função de comparação pode ser computada por máquinas de Turing:

FIND(qi, qj, a): essa função de máquina procura a ocorrência mais à

esquerda de a. Se a é encontrado, a máquina se desloca para o estado qi. De outro modo, se desloca para o estado qj. Isso é feito da seguinte maneira: primeiro a máquina se desloca para o início da fita (indicado por uma marca especial). Então ela se desloca para a direita até encontrar a ou alcançar o símbolo mais à direita da fita. FINDL(qi, qj, a): o mesmo que FIND, mas depois de ter encontrado a,

a máquina se desloca um quadrado para a esquerda. Isso é utilizado em funções que precisam computar sobre os símbolos nos quadrados-F que estão marcados por símbolos a nos quadrados-E. ERASE(qi, qj, a): a máquina computa FIND. Se a é encontrado, ela apaga

a e vai para o estado qi. De outro modo, ela vai para o estado qj. ERASE_ALL(qj, a) = ERASE(ERASE_ALL, qj, a): a máquina computa ERASE sobre a repetidamente, até que todas as ocorrências de a tenham sido apagadas. Então, ela se desloca para qj. EQUAL(qi, qj, a): a máquina checa se o símbolo ocorrente é a ou não. Se

sim, ela se desloca para o estado qi. Caso contrário, ela se desloca para qj. CMP_XY (qi, qj, b) = FINDL(EQUAL(qi, qj, x), qj, b): qualquer que

seja o símbolo x ocorrente, a máquina computa FINDL sobre b (e assim procura pelo símbolo marcado por b). Se há um símbolo y marcado com b, a máquina computa EQUAL sobre x e y; de outro modo, ela vai para o estado qj. Em outras palavras, CMP_XY (qi, qj, b) compara se o símbolo ocorrente é o mesmo que o símbolo mais à esquerda marcado com b. COMPARE_MARKED(qi, qj, qn, a, b): a máquina checa se os símbolos mais à esquerda marcados por a e b respectivamente são o mesmo. Se não há símbolos marcado por a nem por b, a máquina vai para o estado qn: se há um símbolo marcado por a e um símbolo marcado por b

e eles são o mesmo, a máquina vai para o estado qi, de outro modo, a máquina vai para o estado qj. A função é computada como FINDL(CMP_XY (qi, qj, b), FIND(qj, qn, b), a). COMPARE_ERASE(qi, qj, qn, a, b): o mesmo que COMPARE_MARKED, mas quando os símbolos marcados por a e b são o mesmo, as marcas a e b são apagadas. Isto é realizado computando ERASE primeiramente em a depois em b. COMPARE_ALL(qj, qn, a, b): a máquina compara as sequências A e B

marcadas com a e b, respectivamente. Isto é feito repetindo-se a computação de COMPARE_ERASE sobre a e b. Se A e B são iguais, todos os a’s e b’s terão sido apagados e a máquina vai para o estado qj; de outro modo, a máquina vai para o estado qn. Esta máquina é computada por

COMPARE_ERASE(COMPARE_ALL(qj, qn, a, b), qj, qn, a, b)

Assim, por invocação recursiva, COMPARE_ALL.

De modo semelhante, Turing define as seguintes funções:

COPY (qi, a): copie a sequência de símbolos marcada com a’s à direita da

última configuração completa e apague as marcas. COPY + n(qi, a1, a2, ..., an) copie as sequências marcadas de a1 a an à

direita da última configuração completa e apague as marcas. REPLACE(qi, a, b): substitua todas as letras a por b. MARK_NEXT_(qi, a): marque a primeia configuração qiSj à direita do

cabeçote da máquina com a letra a. FIND_RIGHT(qi, a): encontre o símbolo a mais à direita.

Utilizando as funções básicas COPY , REPLACE e COMPARE, Turing constrói a máquina de Turing universal.

Abaixo está um esboço da máquina de Turing universal, indicando como essas funções básicas de fato tornam possível a computação universal. Supõe-se que na inicialização, U tem na sua fita a D.P. de alguma máquina de Turing Tn. Lembre-se que Turing utiliza o princípio de alternância de quadrados-E e

quadrados-F e, assim, por exemplo, a D.P. de TSimples será escrita na fita de U como:

; _D_A_D_D_R_D_A_A_; _D_A_D_C_D_R_D_A_A_; _ D_A_A_D_D_C_R_D_A_; _D_A_A_D_C_D_C_R_D_A_

em que “_” indica um quadrado-E não marcado.

• INIT: À direita da quíntupla mais à direita de Tn, U imprime :: _ : _D_A_, em que _ indica um quadrado-E não marcado. • FIND_NEXT_STATE: A máquina primeiramente marca (1) com um y a configuração qCC,iSCC,j da configuração completa mais à direita (portanto, a última) computada por U na parte B da fita e (2) com um x a configuração qq,mSq,n da quíntupla mais à esquerda que não é precedida por um ponto e vírgula marcado (com a letra z) na parte A da fita. As duas coonfigurações são comparadas. Se elas são idênticas a máquina vai para MARK_OPERATIONS, se não, ela marca o ponto e vírgula que precede qq,mSq,n com um z e vai para FIND_NEXT_STATE. Isso é facilmente realizado utilizando-se a função COMPARE −ALL, o que significa que, qualquer que seja o resultado da comparação, as marcas x e y serão apagadas. Por exemplo, suponha que Tn = TSimples e que a última configuração completa de TSimples conforme computada por U é:

(1) : _ D_ |{z}

D_C_ | {z }

D_ |{z}

D_A_A_ | {z } q2

D_ |{z}

S0

S1

S0

Então, U move-se para a região A e determina que a quíntupla correspondente é:

(2) D_A_A_ | {z } q2

D_ |{z}

D_C_ | {z }

R_ |{z} D_A_ | {z }

S0

S1

q1

• MARK_OPERATIONS: A máquina U marca as operações que ela precisa executar para computar a próxima configuração completa de Tn. As operações de imprimir e mover-se (L, R, N) são marcadas com u e o próximo estado com y. Todas as marcas z são apagadas. Continuando com o nosso exemplo, U irá marcar (2) da seguinte maneira:

D_A_A_D_DuCuRuDyAy

• MARK_COMPCONFIG: A última configuração completa de Tn conforme computada por U é marcada em quatro regiões: a configuração qCC,iSCC,j ela mesma fica não marcada; o símbolo que a precede é marcado com um x e os símbolos restantes à esquerda são marcados com v. Finalmente, todos os símbolos à direita, se houver, são marcados com w e um “:” é impresso à direita do símbolo mais à direita para indicar o começo da próxima configuração completa de Tn a ser computada por U. Continuando com o nosso exemplo, (1) será marcada por U da seguinte maneira:

Dv |{z}

DvCv | {z }

Dx |{z}

D_A_A_ | {z } q2

D_ |{z}

: _

S0

S1

S0

U então vai para PRINT • PRINT: É determinado se, nas instruções que foram marcadas em MARK_OPERATIONS, existe uma operação Print 0 ou Print 1. Se este for o caso, 0: ou respectivamente 1: é impresso à direita da última configuração completa. Isso não é uma função necessária, mas Turing insistia que U imprimisse não apenas a configuração completa (codificada) computada por Tn mas também o atual número real (binário) computado por Tn. • PRINT_COMPLETE_CONFIGURATIONL U imprime a próxima configuração completa e apaga todas as marcas u, v, w, x, y. Ela então retorna a FIND_NEXT_STATE. Primeiramente, U pela

letra u mais à direita, para checar qual movimento (R, L, N) é necessário, e apaga a marca u para R, L, N. Dependendo do valor L, R ou N, vai então escrever a próxima configuração completa, aplicando COPY5 a u, v, w, x, y. A operação de movimento (L, R, N) é descrita pela combinação particular de u, v, w, x, y:

Quando ∼L : COPY5(FIND_NEXT_STATE, v, y, x, u, w)

Quando ∼R : COPY5(FIND_NEXT_STATE, v, x, u, y, w)

Quando ∼N : COPY5(FIND_NEXT_STATE, v, x, y, u, w)

Seguindo o nosso exemplo, como TSimples precisa se mover para a direita, a nova configuração completa mais à direita de TSimples escrita na fita de U é:

D_ |{z}

D_C_ | {z }

D_ |{z}

D_C_ | {z }

D_A_ | {z }

q1

S0

S1

S0

S1

Como, para essa configuração completa, o quadrado a ser escaneado por TSimples é um que não fora incluído em configurações completas anteriores (viz. TSimples foi além do ponto prévio mais à direita), a configuração completa como descrita por U é incompleta. Esse pequeno defeito foi corrigido por Post (POST 1947) pela inclusão de uma instrução adicional na função utilizada para marcar a configuração completa na próxima rodada.

Como é claro, a máquina de Turing universal requer, de fato, que o programa e ‘dados’ produzidos por este programa sejam manipulados de maneira intercambiável, ou seja, o programa e seus produtos são pareados e tratado da mesma maneira, como sequências de letras a serem copiadas, marcadas, apagadas e comparadas.

A construção particular de Turing é muito intrincada, com sua

dependência nos quadrados-E e quardados-F, o uso de uma enorme quantidade de símbolos e o uso de uma notação arcana para descrever as diferentes funções discutidas acima. Desde 1936, várias modificações e simplificações foram implementadas. A remoção da diferença entre quadrados-E e quadrados-F já foi discutida na Seção 1.2 e foi demonstrado por Shannon que qualquer máquina de Turing, incluindo a máquina universal, pode ser reduzida a uma máquina de Turing binária (SHANNON 1956). Desde os anos de 1950, tem havido alguma procura por qual seria o menor dispositivo universal possível (com relação ao número de estados e símbolos) e algumas máquinas de Turing universais bem “pequenas” foram encontradas. Esses resultados são usualmente alcançados apelando-se a outros modelos equivalentes de computabilidade, tais como, por exemplo, as máquinas de Post. Para um panorama sobre a pesquisa de pequenos dispositivos universais, vide MARGENSTERN, 2000; WOODS; NEARY, 2009.

2.4. O Problema da Parada e o Entscheindungsproblem

Conforme explicado, o propósito do artigo de Turing era mostrar que o Entscheidungsproblem para a lógica de primeira ordem é incomputável. O mesmo resultado foi estabelecido independentemente por Church (1936a, 1936b), utilizando um tipo diferente de dispositivo formal que é logicamente equivalente a uma máquina de Turing (vide Seção 4). O resultado foi muito contra o que Hilbert esperava alcançar com o seu programa finitário e formalista. De fato, ao lado dos resultados de incompletude de Gödel, eles quebraram muito do sonho de Hilbert em esvaziar a matemática de todo Ignorabimus, o que foi explicitamente expresso nas seguintes palavras de Hilbert :

A verdadeira razão pela qual Comte não conseguiu encontrar um problema insolúvel está, na minha opinião, na afirmação de que não existe problema insolúvel. Em vez do estúpido Ignorabimus, nossa solução deveria ser: nós devemos conhecer. Nós conheceremos. (1930: 963) [traduzido pelo autor]

Observe que a solucionabilidade à qual Hilbert está se referindo aqui diz respeito à solucionabilidade de problemas matemáticos em geral, não apenas os mecanicamente solucionáveis. Entretanto, mostra-se em Mancosu et al. (2009, p.94) que esse objetivo geral de resolver todos os problemas matemáticos sustenta- se em duas convições particulares de Hilbert, quais sejam, (1) que os axiomas da teoria dos números são completos e (2) que não existem problemas indecidíveis na matemática.

Provas diretas e indiretas de problemas de decisão incomputáveis

Como se pode demonstrar, para um problema de decisão particular Di, que ele não é computável? Existem dois métodos principais:

Prova Indireta: tome algum problema Dincomp já reconhecido como sendo

incomputável e mostre que o problema inicial se “reduz” a Dincomp. Prova Direta: demonstre diretamente a incomputabilidade de Di assumindo

alguma versão da tese Church-Turing.

Hoje, o primeiro método é usualmente confiável, mas evidentemente na ausência de um problema Dincom, Turing mas também Church e Post (vide Seção 4) tiveram de se apoiar em uma abordagem direta. A noção de redutibilidade teve a sua origem nos trabalhos de Turing e Post, que consideravam muitas variantes da computabilidade (POST, 1946; TURING, 1939). O conceito foi posteriormente apropriado na contexto da teoria da complexidade computacional e hoje é um dos conceitos básicos tanto da computabilidade quanto da teoria da complexidade computacional (ODIFREDDI, 1989; SIPSER, 1996). Grosso modo, uma redução de um problema Di a um problema Dj consiste em fornecer um procedimento efetivo para traduzir toda instância di,m do problema Di para uma instância dj,n de Dj, de um tal modo que um procedimento efetivo para resolver dj,n também forneça um procedimento para resolver di,m. Em outras palavras, se Di se reduz a Dj, então se Di é incomputável, Dj também o é. Note que a redução de um problema a outro também pode ser utilizada em provas de decidibilidade: se Di se reduz a Dj e Dj é reconhecidamente computável, então Di também o é.

Na ausência de Dincomp, uma abordagem muito diferente foi requerida. Church, Post e Turing utilizaram, cada um deles, mais ou menos a mesma abordagem para esse propósito (GANDY, 1988). Primeiramente, precisa-se de um formalismo que capture a noção de computabilidade. Turing propôs o formalismo da máquina de Turing para esse fim. Um segundo passo é mostrar que existem problemas que não são computáveis dentro desse formalismo. Para conseguir isso, um processo uniforme U que seja capaz de computar todos os números computáveis precisa ser estabelecido em relação ao formalismo. Pode-se então utilizar (alguma forma de) a diagonalização em combinação com U para derivar uma contradição. A diagonalização foi introduzida por Cantor para mostrar que o conjunto dos números reais é “incontável” ou não enumerável. Uma variante do método foi utilizada também por Gödel na prova do seu primeiro teorema da incompletude.

O problema básico de Turing CIRC?, PRINT? e o Entscheidungsproblem

Lembre-se que na versão original da máquina de Turing, as máquinas computam números reais. Isso implica que uma máquina de Turing “bem comportada” de fato nunca deveria parar e imprimir uma sequência infinita de figuras. Tais máquinas foram identificadas por Turing como não-circulares. Todas as outra máquinas são denominadas máquinas circulares. Um número n que é o N.D. de uma máquina não-circular é denominado satisfatório.

Essa diferença básica é utilizada na prova de Turing da incomputabilidade de:

CIRC? O problema de decidir, para todo número n, se n é satisfatório ou não.

A prova da incomputabilidade de CIRC? utiliza a construção de uma máquina hipotética e não-circular Tdecide que computa a sequência diagonal do conjunto de todos os números computáveis computados pelas máquinas não-circulares. Portanto, sua construção depende da máquina de Turing universal e de uma máquina hipotética que seja capaz de decidir CIRC? para cada número

n dado a ela. Mostra-se que a máquina Tdecide se torna uma máquina circular quando é fornecido a ela o seu próprio número de descrição, logo a suposição de uma máquina que seja capaz de resolver CIRC? deve ser falsa.

Com base na incomputabilidade de CIRC?, Turing então mostra que PRINT? também é incomputável. Mais particularmente, ele mostra que se PRINT? fosse computável, CIRC? também seria decidível, viz. ele reformula PRINT? de um tal modo que este se torna o problema de decidir, para qualquer máquina de Turing, se ela vai imprimir uma infinidade de símbolos ou não, o que resultaria em decidir CIRC?.

Finalmente, com base na incomputabilidade de PRINT?, Turing mostra que o Entscheidungsproblem não é decidível. Isso é feito mostrando o seguinte:

(1) como é possível construir, para cada máquina de Turing T, uma fórmula

correspondente T na lógica de primeira ordem e (2) se existe um método geral para determinar se T é demonstrável, então existe

um método geral para demonstrar que T vai imprimir 0. Este é o problema PRINT? e, portanto, não pode ser decidível (desde que aceitemos a tese de Turing).

Assim, segue-se da incomputabilidade de PRINT? que o Entscheindungsproblem não é computável.

O problema da parada

Dado o foco de Turing em números reais computáveis, seu problema de decisão base é determinar se alguma máquina de Turing não vai parar ou se todas param e, portanto, não é exatamente o mesmo que o problema da parada mais conhecido:

HALT? O problema de decidir, para toda máquina de Turing T, se T vai parar ou não.

De fato, o problema PRINT? de Turing é muito próximo a HALT? (vide DAVIS, 1958: Capítulo 5, Teorema 2.3)

Uma prova popular de HALT? é como a seguinte. Suponha que HALT? é computável. Então deveria ser possível construir uma máquina de Turing que decide, para cada máquina Ti e alguma entrada w para Ti, se Ti vai parar com w ou não. Vamos denominar tal máquina TH. Mais particularmente, temos:

(

HALT se Ti para com w LOOP se Ti entra em loop com w

TH(Ti, w) =

Agora definimos uma segunda máquina TD que depende da suposição de que a máquina TH possa ser construída. Mais particularmente, temos:

(

HALT se Ti não para com o seu próprio N.D. LOOP se Ti para com o seu próprio N.D.

TD(Ti, N.D. de Ti) =

Se nós agora considerarmos o caso em que Ti é TD, chegamos a uma contradição: se TD para, isto significa que TD não para, e vice-versa. Uma variante popular mas bastante informal dessa demonstração no contexto da programação foi dada por Christopher Strachey (STRACHEY, 1965).

2.5. Variações da máquina de Turing

Como fica claro a partir das Seções 1.1 e 1.2, há uma variedade de definições de máquinas de Turing. Pode-se utilizar uma notação quíntupla ou quádrupla; pode-se ter diferentes tipos de símbolos ou apenas um; pode-se ter uma fita unidirecionalmente ou bidirecionalmente infinita; etc. Várias outras modificações menos óbvias foram consideradas e utilizadas no passado. Estas modificações podem ser de dois tipos: generalizações ou restrições. Elas não resultam em modelos “mais fortes” ou “mais fracos”. Ou seja, essas máquinas modificadas não computam mais nem menos do que as funções Turing computáveis. Este ponto contribui para a robustez da definição de máquina de Turing.

Máquinas binárias

Em sua nota curta de 1936, Post considera máquinas que marcam ou desmarcam um quadrado, o que significa que temos apenas dois símbolos, S0 e S1, mas ele não provou que essa formulação captura exatamente as funções Turing computáveis. Foi Shannon quem provou que, para qualquer máquina de Turing T com n símbolos, existe uma máquina de Turing com dois símbolos que simula T (SHANNON, 1956). Ele também mostrou que, para qualquer máquina de Turing com m estados, existe uma máquina de Turing com apenas dois estados que a simula.

Máquinas que não apagam

Máquinas que não apagam são máquinas que podem apenas sobrescrever S0. Em Moore (1952), é mencionado que Shannon demonstrou que máquinas que não apagam podem computar o que qualquer máquina de Turing computa. Este resultado foi dado no contexto dos computadores digitais da década de 50 que utilizavam fitas perfuradas (e, assim, não se podia apagá-las). Entretanto, o resultado de Shannon não foi publicado. Foi Wang quem publicou o resultado (WANG, 1957).

Máquinas que não escrevem

Foi Minsky quem mostrou que, para toda máquina de Turing, existe uma máquina de Turing, com duas fitas e que não escreve, que a simula.

Fitas múltiplas

Ao invés de uma fita, pode-se considerar uma máquina de Turing com fitas múltiplas. Isso acaba sendo muito útil em vários contextos distintos. Por exemplo, Minsky utilizou uma máquina de Turing com fita dupla que não escreve para demonstrar que um certo problema de decisão definido por Post (o problema de decisão para as máquinas de Post) não é Turing computável (MINSKY, 1961). Hartmanis e Stearns, em seu artigo inovador para a teoria da complexidade computacional, demonstraram que qualquer máquina de Turing com n-fitas se reduz a uma máquina de Turing com uma única fita e, assim, qualquer coisa que

pode ser computada por uma máquina de Turing com n-fitas, ou máquinas de Turing de fitas múltiplas, pode também ser computado por uma máquina de Turing de fita única, e também conversamente (HARTMANIS; STEARNS, 1965). Eles utilizaram máquinas com fitas múltiplas porque se considerava que elas eram mais próximas dos computadores digitais.

Máquinas de Turing n-dimensionais

Outra variante a ser considerada são as máquinas de Turing nas quais as fitas são não unidimensionais mas n-dimensionais. Essa variante também se reduz à variante unidimensional.

Máquinas indeterminísticas

Uma reformulação aparentemente mais radical da noção de máquina de Turing é a de máquina de Turing indeterminística. Conforme explicado em 1.1, uma condição fundamental das máquinas de Turing é a, assim denominada, condição de determinação, ou seja, a ideia de que, em um dado momento qualquer, o comportamento da máquina é completamente determinado pela configuração ou estado em que ela se encontra e o símbolo que ela está escaneando. Próximo a isso, Turing também menciona a ideia de máquinas de escolha, para as quais o próximo estado não é completamente determinado pelo par símbolo e estado. Ao invés disso, algum dispositivo externo faz uma escolha aleatória do que fazer a seguir. Máquinas de Turing indeterminísticas são um tipo de máquinas de escolha: para cada par símbolo e estado, a máquina indeterminística faz uma escolha arbitrária entre um número finito (possivelmente, zero) de estados. Assim, diferentemente da computação de uma máquina de Turing determinística, a computação de uma máquina de Turing indeterminística é uma árvore de caminhos possíveis de configuração. Um modo de visualizar a computação de uma máquina de Turing indeterminística é que a máquina desova uma cópia exata de si mesma e da sua fita para cada transição alternativa disponível, e cada máquina continua a computação. Se qualquer uma das máquinas termina de modo bem sucedido, então a computação inteira termina e herda a fita resultante daquela máquina. Note a expressão “bem sucedido” na sentença precedente. Nesta formulação, alguns estados são designados como

aceitáveis e quando a máquina termina em um deles, a computação é bem sucedida, de outro modo, a computação é mal sucedida e qualquer outra máquina continua sua busca por um resultado bem sucedido. A adição de máquinas de Turing indeterminísticas não altera a extensão da Turing-computabilidade. O indeterminsimo foi introduzido para autômatos finitos no artigo de Rabin e Scott (1959), no qual se mostrou também que adicionar o indeterminismo não resulta em autômatos mais poderosos. Máquinas de Turing indeterminísticas são um importante modelo no contexto da teoria da complexidade computacional (vide o verbete Computational Complexity Theory35 da SEP).

Máquinas fracas e semi-fracas

Máquinas de Turing fracas são máquinas em que alguma palavra do alfabeto é repetida infinitamente à esquerda e à direita da entrada. Máquinas semi-fracas são máquinas em que alguma palavra é repetida infinitamente à esquerda ou à direita da entrada. Essas máquinas são generalizações do modelo padrão em que a fita inicial contém alguma palavra finita (possivelmente nula). Elas foram introduzidas para determinar máquinas universais menores. Watanabe foi o primeiro a definir uma máquina universal semi-fraca com seis estados e cinco símbolos (WATANABE, 1961). Recentemente, vários pesquisadores determinaram várias pequenas máquinas de Turing universais fracas e semi-fracas (por exemplo, WOODS; NEARY, 2007; COOK, 2004).

Para além dessas variantes do modelo de máquinas de Turing, há ainda variantes que resultam em modelos que capturam, em algum sentido bem-definido, mais do que as funções (Turing)-computáveis. Exemplos de tais modelos são as máquinas oraculares (TURING, 1939), as máquinas de Turing com tempo infinito (HAMKINS; LEWIS, 2008) e as máquinas de Turing que aceleram (COPELAND, 2002). Existem várias razões para introduzir estes modelos mais fortes. Alguns modelos são bem conhecidos na computabilidade e na teoria da recursão e são utilizados na teoria da recursão de ordem superior e na computabilidade relativa (máquinas oraculares); outras, como as máquinas que aceleram, foram introduzidas no contexto das supertarefas (vide o verbete

35N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/> computational-complexity/. Acesso em: 20 jan. 2022.

Supertasks36 da SEP) e da ideia de fornecer modelos físicos que “computem” funções que não sejam Turing-computáveis.

3. Questões Filosóficas em Relação às Máquinas de Turing

3.1. Computação Humana e Computação de Máquinas

Em seu contexto original, a identificação de Turing entre números computáveis e máquinas de Turing se destinava a demonstrar que o Entscheidungsproblem não é um problema computável e, assim, não é um problema de, assim denominado, “processo geral” (TURING, 1936-1937: 248). A suposição básica que deve ser feita para este resultado é que a nossa noção intuitiva de computabilidade pode ser formalmente definida como computabilidade de Turing e que, portanto, não existem problemas “computáveis” que não sejam Turing computáveis. Mas o que era a noção “intuitiva” de computabilidade em Turing e como podemos garantir que ela cobre todos os problemas computáveis, e, de modo mais geral, todos os tipos de computação? Esta é uma questão básica na filosofia da ciência computacional (vide o verbete Philosophy of Computer Science37 da SEP).

Na época em que Turing estava escrevendo seu artigo, o computador moderno ainda não havia sido desenvolvido e, portanto, reformulações da tese de Turing que identificam a computabilidade de Turing com a computabilidade por computadores modernos são apenas interpretações e não afirmações historicamente corretas da tese de Turing. As máquinas de computação existentes na época em que Turing escreveu seu artigo, como o analisador diferencial ou as calculadoras de mesa, eram bastante restritas no que podiam computar e eram usadas em um contexto de práticas computacionais humanas (GRIER, 2007). Portanto, não é surpeendente que Turing não tenha tentado formalizar a computação de máquinas, mas sim a computação humana e, assim,

36N.T.: Disponível em: //plato.stanford.edu/archives/win2021/entries/spacetime-supertasks/. Acesso em: 20 jan. 2022. 37N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/computer-science/>. Acesso em: 20 jan. 2022

os problemas computáveis, no artigo de Turing, se tornam computáveis por meios humanos. Isso é muito explícito na Seção 9 de Turing (1936-1937), na qual ele mostra, analizando o processo da computação humana, que as máquinas de Turing são um modelo “natural” da computação (humana). A análise resulta em uma espécie de “computador” humano abstrato que preenche um conjunto de diferentes condições que estão enraizadas no reconhecimento de Turing de um conjunto de limitações humanas que restringem o que podemos computar (de nosso aparato sensorial, mas também de nosso aparato mental). Esse ‘computador’ calcula números (reais) em uma fita infinita unidimensional dividida em quadrados [Nota: Turing assumiu que a redução do caráter bidimensional do papel em que um matemático humano geralmente trabalha “não é essencial para a computação” (TURING, 1936-7: 249)]. A análise impõe as seguintes restrições (GANDY, 1988; SIEG, 1994):

Condição de Determinação D “Em qualquer momento, o comportamento do

computador é determinado pelos símbolos que ele está observando e pelo seu ‘estado mental’ naquele momento.” (TURING, 1936-1937: 250) Comdição de Limite B1 “existe um limite B para o número de símbolos ou

quadrados que o computador pode observar a cada momento. Se ele deseja observar mais, ele deve então realizar observações sucessivas.” (TURING, 1936-1937: 250) Comdição de Limite B2 “o número de estados mentais que devem ser levado s

em conta é finito” (TURING, 1936-1937: 250) Comdição de Localidade L1 “podemos [...] assumir que os quadrados cujos símbolos são alterados são sempre quadrados ‘observados’.” (TURING, 1936-1937: 250) Comdição de Localidade L2 “cada um dos novos quadrados observados está

dentro de L quadrados de um quadrado imediatamente observado anteriormente.” (TURING, 1936-1937: 250)

É este, assim denominado, “apelo direto à intuição” da análise de Turing e os modelos resultantes que explicam por que a máquina de Turing é hoje considerada por muitos como o melhor modelo padrão da computabilidade (para uma forte defesa deste ponto de vista, vide SOARE, 1996). De fato, do conjunto

de condições acima pode-se facilmente derivar as máquinas de Turing. Isto é feito basicamente analisando as condições restritivas em termos de “‘operações simples’, as quais são tão elementares que não é fácil imaginá-las ainda mais divididas” (TURING, 1936-1937: 250).

Observe que, enquanto a análise de Turing é focada na computação humana, a aplicação dessa indentificação entre computação (humana) e computação por máquina de Turing ao Entscheindungsproblem sugere que ele não considerou a possibilidade de um modelo de computação que de algum modo vá “além” da computação humana e seja capaz de fornecer um procedimento geral e efetivo que resolva o Entscheindungsproblem. Se este não fosse o caso, ele não teria considerado o Entscheindungdproblem como incomputável.

O foco na computação humana pela análise de computação de Turing levou pesquisadores a estender a análise de Turing para a computação por dispositivos físicos. Isso resulta na (versões da) tese física de Church-Turing. Robin Gandy se concentrou em estender a análise de Turing para dispositivos mecânicos discretos (observe que ele não considerou máquinas analógicas). Mais particularmente, como Turing, Gandy parte de um conjunto básico de restrições de computação por dispositivos mecânicos discretos e, com base nisso, desenvolve um novo modelo que provou ser redutível ao modelo de máquina de Turing. Este trabalho é continuado por Wilfried Sieg, que propôs o framework de Sistemas Dinâmicos Computáveis (SIEG, 2008). Outros consideraram a possibilidade de modelos “razoáveis” da física “computarem” algo que não seja Turing computável. Veja, por exemplo, AARONSON; BAVARIAN; GUELTIRNE, 2016, no qual é mostrado que, se existissem curvas fechadas de tipo temporal, o problema da parada se tornaria solucionável com recursos finitos. Outros propuseram modelos alternativos para a computação que são inspirados no modelo da máquina de Turing, mas capturam aspectos específicos das práticas atuais de computação para as quais o modelo da máquina de Turing é considerado menos adequado. Um exemplo aqui são as máquinas de Turing persistentes destinadas a capturar processos interativos. Observe, no entanto, que esses resultados não mostram que existem problemas “computáveis” que não sejam Turing computáveis. Essas e outras propostas relacionadas têm sido consideradas por alguns autores como modelos razoáveis de computação que, de

alguma forma, computam mais do que as máquinas de Turing. É o último tipo de declaração que se afiliou à pesquisa sobre a chamada hipercomputação, resultando no início dos anos 2000 em um debate bastante acirrado na comunidade da ciência da computação (para várias posições, vide, por exemplo, TEUSCHER, 2004).

3.2. Tese, Definição, Axiomas ou Teorema

Como é claro, estritamente falando, a tese de Turing não é demonstrável, pois, em sua forma original, é uma afirmação sobre a relação entre um conceito formal e um conceito vago ou intuitivo. Consequentemente, muitos a consideram como uma tese ou uma definição. A tese seria refutada se alguém fosse capaz de fornecer um procedimento eficaz intuitivamente aceitável para uma tarefa que não é Turing-computável. Até agora, nenhum contra-exemplo foi encontrado. Outras noções de computabilidade definidas independentemente com base em fundamentos alternativos, como funções recursivas e máquinas de ábaco, também se mostraram equivalentes à computabilidade de Turing. Essas equivalências entre formulações bastante diferentes indicam que há uma noção natural e robusta de computabilidade subjacente ao nosso entendimento. Dada essa aparente robustez de nossa noção de computabilidade, alguns propuseram evitar completamente a noção de tese e, em vez disso, propor um conjunto de axiomas utilizados para aguçar a noção informal. Existem várias abordagens, mais notavelmente, uma abordagem de axiomatização estrutural em que a própria computabilidade é axiomatizada (SIEG, 2008) e uma em que uma é dada uma axiomatização a partir da qual a tese de Church-Turing pode ser derivada (DERSHOWITZ; GUREVICH, 2008).

4. Modelos Alternativos Históricos da Computabilidade

Além da máquina de Turing, vários outros modelos foram introduzidos independentemente de Turing no contexto da pesquisa sobre os fundamentos da matemática que resultaram em teses que são logicamente equivalentes à tese de Turing. Para cada um desses modelos foi comprovado que eles capturam as

funções computáveis de Turing. Observe que o desenvolvimento do computador moderno estimulou o desenvolvimento de outros modelos, como máquinas de registradores ou algoritmos de Markov. Mais recentemente, abordagens computacionais em disciplinas como biologia ou física resultaram em modelos bioinspirados e inspirados na física, como redes de Petri ou máquinas de Turing quânticas. Uma discussão de tais modelos, no entanto, está além do escopo deste verbete.

4.1. Funções Recursivas Gerais

A formulação original de funções recursivas gerais pode ser encontrada em Gödel (1934), que se baseou em uma sugestão de Herbrand. Em Kleene (1936) foi dada uma definição mais simples e em Kleene (1943) foi introduzida a forma padrão que usa a chamada minimização ou operador-µ. Para mais informações, vide o verbete Recursive Functions38 da SEP.

Church utilizou a noção de função recursiva geral para enunciar a sua tese:

A Tese de Church Toda função efetivamente calculável é recursiva geral.

No contexto das funções recursivas, usa-se a noção de solucionabilidade recursiva e insolucionabilidade ao invés de computabilidade de Turing e incomputabilidade. Esta terminologia é devida a Post (1944).

4.2. Definibilidade-λ

O Cálculo-λ de Church tem origem nos artigos (CHURCH, 1932, 1933) e que se destinavam a uma fundamentação lógica da matemática. À época, a convicção de Church era a de que esta abordagem formal distinta poderia evitar a incompletude de Gödel (SIEG, 1997: 177). Entretanto, a inconsistência do sistema lógico de Church foi demonstrada por seus dois alunos de doutorado,

38N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/recursive-functions/>. Acesso em: 20 jan. 2022

Stephen C. Kleene e Barkley Rosser e, assim, eles começaram a focar em uma subparte desta lógica, que era basicamente o cálculo-λ. Church, Kleene e Rosser começar a λ-definir todas as funções calculáveis que eles pudessem pensar e logo em seguida Church propôs definir a computabilidade efetiva em termos de definibilidade-λ. Entretanto, foi somente depois de Church, Kleene e Rosser terem estabelecido que a recursividade geral e a definibilidade-λ são equivalentes é que Church anunciou a sua tese publicamente, e em termos das funções recursivas gerais ao invés da definibilidade-λ (DAVIS, 1982; SIEG, 1997).

No cálculo-λ há somente dois tipos de símbolos. Os três símbolos primitivos λ, (, ), também denominados símbolos impróprios, e uma lista infinita de variáveis. Há três regras para definir as fórmulas bem formadas do cálculo-λ, denominadas fórmulas-λ.

1. Primeiramente, as variáveis são, elas mesmas, fórmulas-λ. 2. Se P é uma fórmula-λ contendo x como uma variável livre, então λx[P] é também uma fórmula-λ. O operador-λ é utilizado para ligar variáveis, assim ele converte uma expressão contendo variáveis livres em uma expressão que denota uma função. 3. Se M e N são fórmulas-λ, então {M}(N) também o é, em que {M}(N) deve ser compreendida como a aplicação da função M a N.

As fórmulas-λ, ou fórmulas bem formadas do cálculo-λ, são todas e somente aquelas fórmulas de resultam de aplicações (repetidas) destas três regras.

Existem três operações ou regras de conversão. Vamos definir Sx

NM| como a fórmula que resulta da substituição de N por x em M.

1. Redução. Substituir qualquer parte {λx[M]}(N) de uma fórmula por Sx NM|, desde que as variáveis ligadas de M sejam distintas, tanto de x quanto das variáveis livres de N. Por exemplo, {λx[x2]}(2) reduz para 22. 2. Expansão. Substituir qualquer parte Sx

NM| de uma fórmula por {λx[M]}(N), desde que ((λxM)N) seja bem formada e as variáveis ligadas de M sejam distintas tanto de x quanto das variáveis livres de N. Por exemplo, 22 pode ser expandida para {λx[x2]}(2).

3. Mudança de variáveis ligadas. Substituir qualquer parte M de uma fórmula por Sx

y M|, desde que x não seja uma variável livre de M e y não ocorra em M. Por exemplo, a mudança de {λx[x2]} para {λy[y2]}.

Church introduz as seguintes abreviações para definir os números naturais no cálculo-λ.

1 →λyx.yx,

2 →λyx.y(yx),

3 →λyx.y(y(yx)),

. . .

Utilizando essa definição, é possivel λ-definir funções sobre os inteiros positivos. A função F de um inteiro positivo é λ-definível se podemos encontrar uma fórmula-λ F, tal que, se F(m) = n e m e n são fórmulas-λ para os inteiros m e n, então a fórmula-λ {F}(m) pode ser convertida em n aplicando-se as regras de conversão do cálculo-λ. Assim, por exemplo, a função sucessor S, primeiramente introduzida por Church, pode ser λ-definida da seguinte maneira:

S →λabc.b(abc)

Para dar um exemplo, aplicando S à fórmula de 2, obtemos:

 

 



λabc.b(abc)

λyx.y(yx)

  



→λbc.b

λyx.y(yx)

bc

  



→λbc.b

λx.b(bx)

c

→λbc.b(b(bc))

Hoje, o cálculo-λ é considerado um modelo básico na teoria da programação.

4.3. Sistemas de Produção de Post

Em meados de 1920-1921, Emil Post desenvolveu tipos diferentes, mas relacionados, de sistemas de produção, a fim de desenvolver uma forma sintática que lhe permitisse enfrentar o problema de decisão para a lógica de primeira ordem. Uma dessas formas são os sistemas canônicos de Post C, que mais tarde ficaram conhecidos como sistemas de produção de Post.

Um sistema canônico consiste de um alfabeto finito Σ, um conjunto finito de palavras iniciais W0,0, W0,1, ..., W0,n e um conjunto finito de regras de produção da seguinte forma:

g11Pi1

1g12Pi1 2 . . . g1m1Pi1m1g1(m1+1) g21Pi2

1g22Pi2 2 . . . g2m2Pi2m2g2(m2+1) …………………………… gk1Pik

1gk2Pik 2 . . . gkmkPikmkgk(mk+1) produz g1Pi1g2Pi2 . . . gmPimg(m+1)

Os símbolos g são um tipo de metasímbolos: eles correspondem às sequências de letras atuais nas produções atuais. Os símbolos P são as variáveis operacionais e, assim, podem representar qualquer sequência de letras em uma produção. Assim, por exemplo, considere um sistema de produção sobre o alfabeto Σ = {a, b} com a palavra inicial:

W0 = ababaaabbaabbaabbaba

e a seguinte regra de produção:

P1,1bbP1,2

produz P1,3aaP1,4

Então, começando com W0, há três caminhos possíveis para aplicar a regra de produção e, em cada aplicação, as variáveis P1,i terão valores distintos, mas os valores de g estarão fixados. Qualquer conjunto de sequências finitas de

palavras que podem ser produzidas por um sistema canônico é denominado um conjunto canônico.

Uma classe especial de formas canônicas definidas por Post são os sistemas normais. Um sistema normal N cosiste de um alfabeto finito Σ, uma palavra inicial W0 ∈Σ∗e um conjunto finito de regras de produção, cada uma da seguinte forma:

giP produz

Pg′

i

Qualquer conjunto finito de sequências de palavras que pode ser produzido por um sistema normal é denominado um conjunto normal. Post foi capaz de mostrar que, para conjunto canônico C sobre algum alfabeto Σ, existe um conjunto normal N sobre um alfabeto ∆com Σ ⊆∆, tal que, C = N ∩Σ∗. Era uma convicção de Post que (1) qualquer conjunto de sequências finitas que possa ser gerado por meios finitos pode ser gerado por sistemas canônicos e (2) da prova de que para todo conjunto canônico existe um conjunto normal que o contém, o que resultava na tese de Post I:

Tese de Post I (DAVIS, 1982) Todo conjunto de sequências finitas de letras que pode ser gerado por um processo finito pode também ser gerado por sistemas normais. Mais particularmente, qualquer conjunto de palavras em um alfabeto Σ que possa ser gerado por um processo finito é da forma N ∩Σ∗, em que N é um conjunto normal.

Post percebeu que “[para a validade de sua tese em plena generalidade] uma análise completa teria que ser feita de todas as maneiras possíveis pelas quais a mente humana poderia estabelecer processos finitos para gerar sequências” (POST, 1965: 408) e é bastante provável que a formulação 1 dada em Post (1936) e que é quase idêntica às máquinas de Turing seja o resultado de tal análise.

Os sistemas de produção de Post se tornaram um importante dispositivo formal na ciência da computação e, mais especificamente, na teoria da linguagem

formal (DAVIS, 1989; PULLUM, 2011).

4.4. A Formulação 1

Em 1936, Post publicou uma nota curta a partir da qual se pode derivar a segunda tese de Post (DE MOL, 2013):

Tese de Post II A solucionabilidade de um problema no sentido intuitivo coincide com a solucionabilidade pela formulação 1.

A formulação 1 é muito semelhante às máquinas de Turing, mas o “programa” é dado como uma lista de instruções que um trabalhador humano precisa seguir. Em vez de uma fita unidirecionalmente infinita, a “máquina” de Post consiste em um espaço de símbolos bidirecionalmente infinito e dividido em caixas. A ideia é que um trabalhador esteja trabalhando neste espaço simbólico, sendo capaz de um conjunto de cinco atos primitivos (O1 marque uma caixa, O2 desmarque uma caixa, O3 desloque-se uma caixa para esquerda, O4 desloque-se uma caixa para a direita, O5 determine se a caixa em que ele se encontra está marcada ou desmarcada), seguindo um conjunto finito de direções d1, ..., dn, em que cada direção di tem sempre uma das seguintes formas:

A. Execute uma das operações (O1 −O4) e vá para a direção dj. B. Execute a operação O5 e, conforme a caixa na qual se encontra o

trabalhador esteja marcada ou desmarcada, siga a direção dj′ ou dj′′. C. Pare.

Post também definiu uma terminologia específica para sua formulação 1 a fim de definir a solucionabilidade de um problema em termos da formulação 1. Essas noções são aplicabilidade, processo-1-finito, solução-1 e dado-1. Grosso modo, essas noções asseguram que um problema de decisão é solucionável com a formulação 1 sob a condição de que a solução dada no formalismo sempre termine com uma solução correta.

5. Impacto das Máquinas de Turing na Ciência da Computação

Turing é hoje uma das mais célebres figuras da ciência da computação. Muitos o consideram o pai da ciência da computação e o fato de que o principal prêmio na comunidade da ciência da computação é chamado de “Prêmio Turing” é uma clara indicação disso (DAYLIGHT, 2015). Isso foi reforçado pelas celebrações do centenário Turing de 2012, que foram em grande parte coordenadas pro S. Barry Cooper. Isso resultou não só em um número enorme de eventos científicos em torno de Turing, mas também em numerosas iniciativas que levaram à ideia de Turing como pai da ciência da computação até o grande público (BULLYNCK, DAYLIGHT; DE MOL, 2015). Entre as contribuições de Turing que são hoje consideradas pioneiras, o artigo de 1936 sobre as máquinas de Turing sobressai-se como o que teve maior impacto na ciência da computação. No entanto, a investigação histórica recente mostra também que se deve tratar o impacto das máquinas de Turing com muito cuidado e que se deve ser cauteloso para não distorcer o passado pelo presente.

5.1. Impacto na Ciência da Computação

Hoje, a máquina de Turing e a sua teoria são parte dos fundamentos teóricos da ciência da computação. Trata-se de uma referência padrão na pesquisa sobre questões fundamentais como:

• O que é um algorítmo? • O que é computação? • O que é computação física? • O que é computação eficiente? • etc.

Trata-se também de um dos principais modelos para pesquisa em muitas subdisciplinas na ciência da computação teórica tais como: modelos de computabilidade variante e minimal, computabilidade de ordens superiores, teoria da complexidade computacional, teoria algorítmica da informação, etc. Essa importância d modelo da máquina de Turing para a ciência da computação teórica

tem ao menos duas raízes.

Primeiramente, há a continuação do trabalho em lógica matemática dos anos 1920 e 1930 por pessoas como Martin Davis - que foi aluno de Post e Church - e Kleene. Nessa tradição, a obra de Turing era obviamente bem conhecida e a máquina de Turing foi considerada o melhor modelo de computabilidade já dado. Davis e Kleene publicaram livros nos anos de 1950 sobre tópicos (KLEENE, 1952; DAVIS, 1958) que rapidamente se tornaram referências standard não só para a teoria da computabilidade inicial, mas também para mais reflexões teóricas sobre computação nos finais dos anos de 1950 e 1960.

Em segundo lugar, podemos ver que havia nos anos 1950 a necessidade de modelos teóricos para refletir sobre as novas máquinas computacionais, as suas capacidades e limitações e isso de maneira sistemática. É nesse contexto que o trabalho teórico já realizado foi recebido. Um desenvolvimento importante é a teoria dos automata em que se pode situar, entre outros, o desenvolvimento de outros modelos de máquina como o modelo de máquina registradora ou o modelo de máquina de Wang B que são, basicamente, enraizados nas máquinas de Turing e de Post; há projetos de máquina minimais discutidos na Seção 5.2; e há o uso das máquinas de Turing no contexto do que se tornaria as origens da teoria da linguagem formal, especificamente o estudo de classes diferentes de máquinas com relação a diferentes “linguagens” que elas podem reconhecer e assim também as suas limitações e forças. Foram esses desenvolvimentos mais teóricos que contribuíram para o estabelecimento da teoria da complexidade computacional nos anos de 1960. Obviamente, ao lado das máquinas de Turing, outros modelos também desempenharam e desempenham um papel importante nesses desenvolvimentos. Mesmo assim, na ciência da computação teórica é a máquina de Turing que permanece o modelo, ainda hoje. De fato, quando em 1965 um dos artigos fundacionais da teoria da complexidade computacional (HARTMANIS; STEARNS, 1965) foi publicado, foi a máquina de Turing de fitas múltiplas introduzida como o modelo padrão para o computador.

5.2. As Máquinas de Turing e Computador Moderno

Em muitas narrativas, Turing foi identificado não apenas como o pai da ciência da computação, mas também como o pai do computador moderno. A história clássica para isso é mais ou menos a seguinte: a planta do computador moderno pode ser encontrado no projeto EDVAC de von Neumann e hoje os computadores clássicos são geralmente descritos como tendo a chamada arquitetura von Neumann. Uma ideia fundamental do projeto EDVAC é a chamada ideia de programa armazenado. Grosso modo, isso significa o armazenamento de instruções e dados na mesma memória, permitindo a manipulação de programas como dados. Há boas razões para supor que von Neumann conhecia os principais resultados do artigo de Turing (DAVIS, 1988). Assim, pode-se argumentar que o conceito de programa armazenado se origina na noção de Turing da máquina de Turing universal e, destacando isso como a característica definidora do computador moderno, alguns podem alegar que Turing é o pai do computador moderno. Outro argumento relacionado é que Turing foi o primeiro a “capturar” a ideia de uma máquina de uso geral por meio de sua noção de máquina universal e que, nesse sentido, ele também “inventou” o computador moderno (COPELAND; PROUDFOOT, 2011). Este argumento é então reforçado pelo fato de que Turing também esteve envolvido com a construção de uma importante classe de dispositivos de computação (a Bombe) usada para decifrar o código alemão Enigma e, posteriormente, propôs o projeto do ACE (Automatic Computing Engine) que foi explicitamente identificado como uma espécie de realização física da máquina universal pelo próprio Turing:

Alguns anos atrás, eu estava pesquisando naquilo que pode ser agora descrito como uma investigação das possibilidades teóricas e limitações das máquinas de computação digitais. [...] Máquinas como a ACE podem ser consideradas versões práticas desse mesmo tipo de máquina. (TURING, 1947)

Note, porém, que Turing já conhecia os projetos ENIAC e EDVAC e

propôs o ACE como uma espécie de melhoria nesse projeto (entre outros, tinha uma arquitetura de hardware mais simples).

Essas afirmações sobre Turing como o inventor e/ou pai do computador foram examinadas por alguns historiadores da computação (DAYLIGHT, 2014; HAIGH, 2013; HAIGH, 2014; MOUNIER-KUHN, 2012), principalmente na sequência do centenário de Turing e isso de vários perspectivas. Com base nessa pesquisa, fica claro que as alegações sobre Turing ser o inventor do computador moderno dão uma imagem distorcida e tendenciosa do desenvolvimento do computador moderno. Na melhor das hipóteses, ele é um dos muitos que contribuíram para um dos vários desenvolvimentos históricos (científicos, políticos, tecnológicos, sociais e industriais) que resultaram, em última análise, no (nosso conceito de) computador moderno. De fato, os “primeiros” computadores são o resultado de um grande número de inovações e, portanto, estão enraizados no trabalho de não apenas uma, mas várias pessoas com diversas origens e pontos de vista.

Na década de 1950, a máquina de Turing (universal) começa a se tornar um modelo aceito em relação aos computadores reais e é usada como ferramenta para refletir sobre os limites e o potencial dos computadores de uso geral por engenheiros, matemáticos e lógicos. Mais particularmente, no que diz respeito aos projetos de máquinas, foi a percepção de que apenas um pequeno número de operações era necessário para construir uma máquina de uso geral que inspirou as reflexões dos anos 1950 sobre arquiteturas de máquinas mínimas. Frankel, que (parcialmente) construiu o MINAC declarou o seguinte:

Um resultado notável da investigação de Turing é que ele foi capaz de descrever um único computador que é capaz de computar qualquer número computável. Ele chamou esta máquina de computador universal. Ela é portanto o “melhor computador possível” que já foi mencionado.

[...] Este resultado surpreendente mostra que, ao examinar a questão de quais problemas são, em princípio, solucionáveis por máquinas de computação, nós não precisamos considerar uma

série infinita de computadores de complexidade cada vez maior, mas podemos apenas pensar em uma única máquina.

Ainda mais surpreendente do que a possibilidade teórica de um tal “melhor computador possível” é o fato de que ele não precisa ser muito complexo. A descrição dada por Turing de um computador universal não é única. Muitos computadores, alguns de complexidade muito modesta, satisfazem os requisitos para um computador universal. (FRANKEL, 1956: 635)

O resultado foi uma série de máquinas experimentais como o MINAC, TX- 0 (Lincoln Lab) ou a máquina ZERO (van der Poel), que por sua vez se tornaram predecessoras de várias máquinas comerciais. Vale ressaltar que também o design da máquina ACE de Turing se encaixa nessa filosofia. Também foi comercializado como a máquina BENDIX G15 (DE MOL; NULLYNCK; DAYLIGHT, 2018).

É claro que, ao minimizar as instruções da máquina, a codificação ou programação tornou-se uma tarefa muito mais complicada. Para colocar nas palavras de Turing, que percebeu claramente essa troca entre código e instruções (hard-wired) ao projetar o ACE: “Muitas vezes simplificamos o circuito às custas do código” (TURING, 1947). E, de fato, pode-se ver que, com esses designs iniciais mínimos, muito esforço é dedicado ao desenvolvimento de estratégias de codificação mais eficientes. Aqui também se pode situar uma raiz histórica da conexão entre a máquina de Turing universal e o importante princípio da intercambialidade entre hardware e programa.

Hoje, a máquina de Turing universal ainda é considerada por muitos como o principal modelo teórico do computador moderno especialmente em relação à chamada arquitetura de von Neumann. Obviamente, outros modelos foram introduzidos para outras arquiteturas, como o modelo paralelo síncrono em massa para máquinas paralelas ou a máquina de Turing persistente para modelagem de problemas interativos.

5.3. Teorias da Programação

A ideia de que qualquer máquina de uso geral pode, em princípio, ser modelada como uma máquina de Turing universal também se tornou um princípio importante no contexto da programação automática na década de 1950 (DAYLIGHT, 2015). No contexto do projeto de máquina, foi a minimização das instruções de máquina que foi a consequência mais importante desse ponto de vista. No contexto da programação, então, tratava-se da ideia de que se pode construir uma máquina que seja capaz de ‘imitar’ o comportamento de qualquer outra máquina e, portanto, em última análise, a intercambialidade entre o hardware da máquina e as implementações de linguagem. Isso foi introduzido de várias formas na década de 1950 por pessoas como John W. Carr III e Saul Gorn - que também estiveram ativamente envolvidos na formação da Association for Computing Machinery (ACM) - como a ideia teórica unificadora para a programação automática que de fato é sobre a “tradução” (automática) de ordem superior para o nível inferior e, em última análise, o código de máquina. Assim, também no contexto da programação, a máquina de Turing universal começa a assumir seu papel fundacional na década de 1950 (DAYLIGHT, 2015).

Enquanto a máquina de Turing foi e ainda é um modelo teórico fundamental delimitando o que é possível e não é possível no nível geral, ela não teve um impacto real na sintaxe e semântica das linguagens de programação. Nesse contexto, foram os sistemas de cálculo-λ e de produção de Post que tiveram efeito (embora também aqui se deva ter cuidado ao exagerar a influência de um modelo formal em uma prática de programação). Na verdade, as máquinas de Turing eram muitas vezes consideradas como modelos de máquina e não como um modelo para a programação:

As máquinas de Turing não são conceitualmente distintas dos computadores automáticos no seu uso geral, mas elas são muito pobres no seu controle de estrutura. [...] Claro, muito da teoria da computabilidade lida com questões que não estão relacionadas com os modos particulares pelos quais as computações são representadas. É

suficiente que as funções computáveis sejam representadas de algum modo por expressões simbólicas, por exemplo, números, e que as funções computáveis em termos das funções dadas sejam de algum modo representadas por expressões computáveis em termos das expressões que representam as funções originais. Entretanto, uma teoria da computação prática deve ser aplicável a algoritmos particulares. (MCCARTHY, 1963: 37)

Assim, vê-se que o papel da máquina de Turing para a ciência da computação deve situar-se mais no nível teórico: a máquina universal é hoje por muitos ainda considerada como o modelo para o computador moderno, enquanto sua capacidade de imitar máquinas através de sua manipulação de programas-como-dados é um dos princípios básicos da computação moderna. Além disso, sua robustez e naturalidade como modelo de computabilidade a tornaram o principal modelo a ser desafiado se alguém estiver atacando versões da chamada tese (física) de Church-Turing.

Bibliografia

BARWISE, J.; ETCHEMENDY, J. Turing’s World, Stanford, CA: CSLI Publications, 1993. BOOLOS, G.; JEFFREY, R. Computability and Logic, Cambridge: Cambridge

University Press; 5a edição, 2007 [1974] BROMLEY, A. “Stored Program Concept. The Origin of the Stored Program Concept”, Technical Report 274, Basser Department of Computer Science, Nov. [disponível em: https://web.archive.org/web/20171002030127/http: //sydney.edu.au/engineering/it/research/tr/tr274.pdf]. BULLYNCK, M. , DAYLIGHT, E. ; DE MOL, L. “Why Did Computer Science Make

a Hero Out of Turing?”, Communications of the ACM, 58(3): 37–39. 2015. CHURCH, A. “A Set of Postulates for the Foundation of Logic”, Annals of

Mathematics, 33(2): 346–366, 1932. CHURCH, A. “A Set of Postulates for the Foundation of Logic (Second Paper)”,

Annals of Mathematics, 34(4): 839–864, 1933. CHURCH, A. “An Unsolvable Problem of Elementary Number Theory”, American

Journal of Mathematics, 58(2): 345–363, 1936a. CHURCH, A. “A Note on the Entscheidungsproblem”, Journal of Symbolic Logic,

1(1): 40–41, 1936b. CHURCH, A. “Review of: On Computable Numbers with An Application to the

Entscheidungsproblem by A.M. Turing”, Journal of Symbolic Logic, 2(1): 42–43, 1937. COOK, M. “Universality in Elementary Cellular Automata”, Complex Systems,

15(1): 1–40, 2004. COOPER, S., LEEUWEN, J. V. Alan Turing: His Work and Impact, Amsterdam:

Elsevier, 2013. COPELAND, B. “Accelerating Turing Machines”, Minds and Machines, 12(2):

281–301, 2002. COPELAND, B., PROUDFOOT, J. , PROUDFOOT, D. “Alan Turing: Father of the

Modern Computer”, The Rutherford Journal, 4: 1, 2011 [disponível em: http://www.rutherfordjournal.org/article040101.html]. DAVIS, M. Computability and Unsolvability, Nova York: McGraw-Hill. Reimpressão Dover, 1982[1958]. DAVIS, M. The Undecidable. Basic papers on undecidable propositions, unsolvable problems and computable functions, Nova York: Raven Press. 1965. DAVIS, M. “What is a Computation?”, in: STEEN (ed.), Mathematics Today:

Twelve Informal Essays, Nova York: Springer, p. 241–267, 1978. DAVIS, M. “Why Gödel Didn’t Have Church’s Thesis”, Information and Control,

54:(1–2): 3–24., 1982. DAVIS, M. “Mathematical Logic and the Origin of the Modern Computer”, in:

HERKEN 1988: 149–174, 1988. DAVIS, M. “Emil Post’s Contribution to Computer Science”, Proceedings of the

Fourth Annual Symposium on Logic in Computer Science, IEEE Computer Society Press, p. 134–137, 1989.

DAVIS, M.; SIEG, W. “Conceptual Confluence in 1936: Post and Turing”, in:

SOMMARUGA; STRAHM (ed.) Turing’s Revolution: The Impact of His Ideas about Computability, Cham: Springer, 2015. DAYLIGHT, E. “A Turing Tale”, Communications of the ACM, 57(10): 36–38,

2014. DAYLIGHT, E. “Towards a Historical Notion of ‘Turing—The Father of Computer

Science’”, History and Philosophy of Logic, . 36(3): 205–228, 2015. DE MOL, L. “Generating, Solving and the Mathematics of Homo Sapiens. Emil

Post’s Views On computation”, in: ZENIL (ed.) A Computable Universe. Understanding Computation & Exploring Nature As Computation, Hackensack, NJ: World Scientific, p. 45–62, 2013 [disponível em: https://hal.univ-lille.fr/hal-01396500/document]. DE MOL, L., BULLYNCK, M.; DAYLIGHT, E. “Less is More in the Fifties: Encounters between Logical Minimalism and Computer Design during the 1950s”, IEEE Annals of the History of Computing, 40(1): 19–45. 2018. DEUTSCH, D. “Quantum Theory, the Church-Turing Principle and the Universal

Quantum Computer”, Proceedings of the Royal Society A, 400(1818): 97– 117, 1985. DERSHOWITZ, N.; GUREVICH, Y. “ A Natural Axiomatization of Computability

and Proof of Church’s Thesis”, Bulletin of Symbolic Logic, 14(3): 299–350, 2008. FRANKEL, S. “Useful Applications of a Magnetic-Drum Computer”, Electrical

Engineering, 75(7): 634–39, 1956. GANDY, R. “Church’s Thesis and Principles for Mechanism”, in: BARWISE, KEISLER; KUNEN (eds.) The Kleene Symposium: Proceedings of the Symposium Held June 18–24, 1978 at Madison, Wisconsin, U.S.A., (Studies in Logic and the Foundations of Mathematics, 101), Amsterdam: North-Holland, 1980, p. 123–148. GANDY, R. “The Confluence of Ideas in 1936”, in: HERKEN, op. cit. p. 55–111,

1988. GÖDEL, K. “Die Vollständigkeit der Axiome des logischen Funktionenkalkül”,

Monatshefte für Mathematik und Physik, 37: 349–360, 1929. GÖDEL, K. “On Undecidable Propositions of Formal Mathematical Systems,

mimeographed lecture notes by S. C. Kleene and J. B. Rosser”, Institute for Advanced Study, Princeton, NJ, 1934; corrigidas e ampliadas em DAVIS, M. op.cit. 41–74, 1965. GRIER, D. When Computers Were Human, Princeton, NJ: Princeton University

Press, 2007. HAIGH, T. “‘Stored Program Concept’ Considered Harmful: History and Historiography”, in: BONIZZONI; BRATTKA; LÖWE, The Nature of Computation. Logic, Algorithms, Applications: 9th Conference on Computability in Europe, CiE 2013, Milan, Italy, July 1–5, 2013 Proceedings (Lecture Notes in Computer Science, 7921), Berlin: Springer, p. 241–251, 2013. HAIGH, T. “Actually, Turing Did Not Invent the Computer”, Communications of

the ACM, 57(1): 36–41., 2014. HAMKINS, J.; LEWIS, A. “Infinite Time Turing Machines”, Journal of Symbolic

Logic, 65(2): 567–604, 2000 HARTMANIS, J.; STEARNS, R. E. “On the Computational Complexity of Algorithms” Transactions of the American Mathematical Society, 117: 285–306, 1965. HERKEN, R. (ed.) The Universal Turing Machine: A Half-Century Survey,

Nova York: Oxford University Press, 1988. HILBERT, D. “Naturerkennen und Logik”, Naturwissenschaften, 18(47–49): 959–

963, 1930. HILBERT, D.; ACKERMAN, W. Grundzüge der Theoretischen Logik, Berlin:

Springer, 1928. HODGES, A. Alan Turing: The Enigma, Nova York: Simon and Schuster, 1983. KLEENE, S. C. “General Recursive Functions of Natural Numbers”, Mathematische Annalen, 112: 727–742, 1936. KLEENE, S. C. “Recursive predicates and quantifiers”, Transactions of the

American Mathematical Society, 53(1): 41–73, 1936, 1943. KLEENE, S. C. Introduction to Metamathematics, Amsterdam: North Holland,

1952. LAMBECK, J. “How to Program an Infinite Abacus”, Canadian Mathematical

Bulletin, 4: 295–302, 1961.

LEWIS, H. ; PAPADIMITRIOUS, C. Elements of the Theory of Computation,

Englewood Cliffs, NJ: Prentice-Hall, 1981. LIN, S.; TIBOR, R. “Computer Studies of Turing Machine Problems”, Journal of

the Association for Computing Machinery, 12(2): 196–212, 1965. MANCOSU; ZACH; BADESA “The Development of Mathematical Logic from

Russell to Tarski, 1900–1935”, in: HAAPARANTA, L. (ed.) The Development of Modern Logic, Nova York: Oxford University Press, p. 318–470, [disponível em: https://people.ucalgary.ca/~rzach/papers/history.html]. MARGENSTERN, M. “Frontier Between Decidability and Undecidability: A Survey”, Theoretical Computer Science, 231(2): 217–251, 2000. McCARTHY, J. “A Basis for a Mathematical Theory of Computation”, in:

BRAFFORT; HIRSCHBERG, Computer Programming and Formal Systems, Amsterdam: North-Holland, p. 33–70, 1963 [disponível em: http://www-formal.stanford.edu/jmc/basis1/basis1.html]. MINSKY, M. “Recursive Unsolvability of Post’s Problem of ‘Tag’ and other Topics

in Theory of Turing Machines”, Annals of Mathematics, 74(3): 437–455, 1961. MINSKY, M. Computation: Finite and Infinite Machines, Englewood Cliffs, NJ:

Prentice Hall, 1967. MOORE, E.F. “A simplified universal Turing machine”, Proceedings of the

Association of Computing Machinery (meetings at Toronto, Ontario), Washington, DC: Sauls Lithograph, 50–55, 1952. MOUNIER-KUHN, P. “Logic and Computing in France: A Late Convergence”, in:

AISB/IACAP World Congress 2012: History and Philosophy of Programming, University of Birmingham, 2-6 July 2012 [disponível em: https://www.academia.edu/5252629/Logic_and_Computing_in_France_A_ Late_Convergence]. ODIFREDDI, P. Classical Recursion Theory, Amsterdam: Elsevier, 1989. PETZOLD, C. The Annotated Turing: A Guided Tour Through Alan Turing’s

Historic Paper on Computability and Turing Machines, Indianapolis, In: WILEY (2008). POST, E. “Finite Combinatory Processes-Formulation 1”, Journal of Symbolic

Logic, 1(3): 103–105, 1936. POST, E. “Recursively Enumerable Sets of Positive Integers and Their Decision

Problems”, Bulletin of the American Mathematical Society, 50(5): 284–316., [disponível em: https://projecteuclid.org/journals/ bulletin-of-the-american-mathematical-society-new-series/volume-50/ issue-5/ Recursively-enumerable-sets-of-positive-integers-and-their-decision-problems/ bams/1183505800.full]. POST, E. “Recursive Unsolvability of a Problem of Thue”, Journal of Symbolic

Logic, 12(1): 1–11, 1947. POST, E. “Absolutely Unsolvable Problems and Relatively Undecidable Propositions—Account of an Anticipation”, in: DAVIS, M. (ed.) The Undecidable: Basic Papers on Undecidable Propositions, Unsolvable Problems and Computable Functions, Nova York: Raven Press, 1965. Ediçãorevisada em 2004, Dover publications, Nova York, p. 340–433. PULLUM, G. K. “On the Mathematical Foundations of Syntactic Structures”,

Journal of Logic, Language and Information, 20(3): 277–296, 2011. RABIN, M. O.; SCOTT, D. “Finite Automata and their Decision Problems”, IBM

Journal of Research and Development, 3(2): 114–125, 1959.. RADÓ, T. “On Non-Computable Functions”, Bell System Technical Journal,

41(3/Maio): 877–884, 1962. SHANNON, C.E. “A Universal Turing Machine with Two Internal States”, in:

SHANNON; McCARTHY, op. cit., 157–165, 1956. SHANNON, C.E.; McCARTHY, J. (eds.) Automata Studies, (Annals of Mathematics Studies, 34), Princeton: Princeton University Press, 1956. SHAPIRO, S. “Computability, Proof, and Open-Texture”, in: OLSZEWSKI, J.;

JANUSZ, R. (eds.) Church’s Thesis After 70 years, Berlin: Ontos Verlag, p. 420–455, 2007. SIED, W. “Mechanical Procedures and Mathematical Experience”, in: GEORGE,

A. (ed.) Mathematics and Mind, Oxford: Oxford University Press, p. 71– 117, 1994. SIED, W. “Step by Recursive Step: Church’s Analysis of Effective Calculability”,

The Bulletin of Symbolic Logic, 3(2): 154–180, 1997.

SIED, W. “Church without Dogma: Axioms for Computability”, in:COOPER, LÖWE;

SORBI (eds.) New Computational Paradigms: Changing Conceptions of What is Computable, Nova York: Springer Verlag, p. 139–152, 2008. SIPSER, M. Introduction to the Theory of Computation, Boston: PWS Publishing, 1996. SOARE, R. “Computability and Recursion”, Bulletin for Symbolic Logic, 2(3): 284–

321, 1996. STRACHEY, C. “An Impossible Program (letter to the editor )”, The Computer

Journal, 7(4): 313, 1965. TEUSCHER, C. (ed.)Alan Turing: Life and Legacy of a Great Thinker, Berlin:

Springer, 2004. TURING, A.M. “On Computable Numbers, With an Application to the Entscheidungsproblem”, Proceedings of the London Mathematical Society, 2-42: 230–265 (1936); correção ibid., 2-43: 544–546 (1937). TURING, A.M. “Computability and λ-Definability”, Journal of Symbolic Logic,

2(4): 153–163, 1937. TURING, A.M. “Systems of Logic Based on Ordinals”, Proceedings of the

London Mathematical Society, s2-45: 161–228, 1939. TURING, A.M. “Lecture to the London Mathematical Society on 20 February 1947”,

reimpresso em CAPERPENTER, B. E.; DORAN R. W. (eds.) Turing’s ACE Report of 1946 and Other Papers: Papers by Alan Turing and Michael Woodger, Cambridge, MA: MIT Press, 1986. TURING, A.M. “Solvable and Unsolvable Problems”, Science News, (February,

Penguin), 31: 7–23, 1954. WANG, H. “A Variant to Turing’s Theory of Computing Machines”, Journal of the

ACM, 4(1): 63–92, 1957. WATANABE, S. “5-Symbol 8-State and 5-Symbol 6-State Universal Turing

Machines”, Journal of the ACM, 8(4): 476–483, 1961. WOODS; D. NEARY, T. “Small Semi-Weakly Universal Turing Machines”, in:

DURAND-LOSE, J.; MORGENSTERN, M. (eds.) Machines, Computations, and Universality: 5th International Conference, MCU 2007 Orléans, França, September 10–13, 2007, (Lecture Notes in Computer Science, 4664), Berlin: Springer, p. 303–315, 2007.

WOODS; D. NEARY, T. “The Complexity of Small Universal Turing Machines: A

Survey”, Theoretical Computer Science, 410(4–5): 443–450, 2009.
