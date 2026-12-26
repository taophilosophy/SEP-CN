<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701043__diagrams", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "diagrams", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Diagramas

Diagramas*

Autoria: Sun-Joo Shin, Oliver Lemon e John Mumma Tradução: Hulian Ferreira de Araujo & Sérgio R. N. Miranda

Revisão: Guilherme A. Cardoso

Todos nós fazemos uso de raciocínios válidos, embora o raciocínio que de fato realizamos difira em vários aspectos das inferências estudadas pela maioria dos lógicos (formais). Os raciocínios realizados pelos seres humanos usualmente envolvem informações obtidas através de mais de um meio. A Lógica formal, por sua vez, tem como principal ocupação o raciocínio válido baseado em informaçoes numa única forma: a forma sentencial. Recentemente, muitos filósofos, psicólogos, lógicos, matemáticos e cientistas da computação se atentaram para a importância dos raciocínios multimodais e, além disso, muitas pesquisas têm sido feitas na área de sistemas de representações não simbólicas,

*SHIN, SUN-JOO; LEMON, OLIVER; MUMMA, JOHN, “Diagrams”, In: ZALTA, E. N. (ed.) Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/diagrams/>. Acesso em: 05 jan. 2022.

The following is the translation of the entry on Diagrams by Shin, Lemon and Mumma in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/diagrams/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

especialmente as diagramáticas.39 Esse verbete oferece um panorama das direções gerais dessa nova área de pesquisa e dá ênfase ao status lógico dos diagramas em provas, na sua função representacional e adequação, nos diferentes tipos de sistemas diagramáticos e no papel dos diagramas na cognição humana.

1. Introdução

Diagramas ou imagens provavelmente estão entre as mais antigas formas de comunicação humana. Eles são usadas não só para representar, mas também podem ser usados para executar certos tipos de raciocício; desse modo, desempenham um papel especial na lógica e na matemática. No entanto, sistemas de representação sentencial (como a lógica de primeira ordem) têm sido dominantes na história da lógica moderna, enquanto os diagramas têm sido largamente encarados como possuindo um interesse menor. Diagramas são usualmente adotados como ferramentas heurísticas ao se explorar uma prova, mas não como uma parte mesmo da prova.40 É um movimento recente entre filósofos, lógicos, cientistas cognitivos e cientistas da computação dar ênfase aos diferentes tipos de sistemas representacionais, e muitos pesquisadores têm particularmente se interessado por sistemas de representação diagramáticas.

Desafiando assim um longo e insistente preconceito contra representações diagramáticas, aqueles que trabalham com raciocício multimodal têm adotado diferentes tipos de abordagens que podemos categorizar em três grupos distintos. Um desses desdobramentos pode ser encontrado na filosofia da mente e ciências cognitivas. Visto que os limites das formas linguísticas são claros para aqueles que trabalham com raciocínio e representações mentais,

39A título de ilustração, a mais recente conferência sobre o tópico, Diagrams, 2018 [http://www. diagrams-conference.org/2018/.], mostra a dimensão interdisciplinar da pesquisa na área. 40É uma questão interessante o porquê disso ser assim. A possibilidade de engano decorrente do uso dos diagramas e seu limitado poder expressivo têm sido vistos como as razões principais para seu abandono. Mark Greaves (2002) explora as raízes históricas e filosóficas para a aceitação e a rejeição dos diagramas no contexto das provas lógicas e geométricas, e conclui que a questão da invenção ou uso de um sistema diagramático envolve se o inventor ou usuário aceita uma certa metafísica.

alguns filósofos e cientistas cognitivos adotaram essa nova direção dos raciocínios multimodais com entusiasmo e têm explorado o raciocínio humano e representação modal envolvendo formas não-linguísticas. (CUMMINS, 1996; CHANDRASEKARAN et al., 1995). Outra frente de trabalho em raciocínios diagramáticos mostra que não há diferença intrínseca entre sistemas representacionais simbólicos e diagramáticos no que diz respeito ao seu status lógico. Alguns lógicos apresentaram estudos de caso a fim de provar que sistemas diagramáticos são completos e corretos do mesmo modo que sistemas simbólicos o são. Esse tipo de resultado refuta diretamente a difundida suposição de que diagramas são inerentemente enganadores, e extingue objeções teóricas a respeito do uso de diagramas em provas (SHIN, 1994; HAMMER, 1995a). Uma terceira direção dentro dos raciocínios multimodais foi tomada pelos cientistas da computação, que posssuem um interesse muito mais prático do que os outros grupos. De maneira não surpreendente, esses que se debruçam sobre as várias áreas da ciência da computação - por exemplo, representação de conhecimento, design de sistemas, programação visual, design GUI, entre outros - encontraram novas oportunidades empolgantes nesse conceito de “sistema heterogêneo” e têm implementado representações diagramáticas nas suas áreas de pesquisa.

Os nossos objetivos com este verbete são os seguintes. Antes de tudo, gostaríamos de familiarizar o leitor com os detalhes de alguns sistemas diagramáticos. Ao mesmo tempo, o verbete irá tratar de questões teóricas ao explorar a natureza dos sistemas diagramáticos e do raciocínio em termos de poder expressivo e correção. O estudo de caso da segunda seção irá não só safisfazer nosso primeiro objetivo, mas também fornecerá um material robusto para uma discussão mais geral e teórica na terceira seção. A quarta seção apresenta outro estudo de caso e o considera sob a luz da discussão geral da terceira seção. Conforme mencionado acima, o tópico dos diagramas tem atraído muita atenção com resultados importantes em vários domínios de pesquisa. Portanto, nossa quinta seção visa introduzir várias abordagens aos raciocínios diagramáticos presentes nesses diferentes domínios.

Para a discussão abaixo, precisamos clarificar dois usos distintos, embora relacionados, da palavra “diagrama”: diagrama enquanto representações mentais internas e diagrama enquanto representações externas. Esta citação de

Chandrasekaran et al. (1995, p. xvii) expressa sucintamente a distinção entre representações diagramáticas internas e externas:

• Representações diagramáticas externas: Construídas pelo agente num meio no mundo externo (papel, etc.), mas tomadas como representações pelo agente. • Diagramas internos ou Imagens: Incluem as (controversas) representações internas postuladas de modo a possuirem algumas propriedades pictóricas.

Como veremos, enquanto os lógicos direcionam a atenção para os sistemas diagramáticos externos, o debate acerca das imagens na filosofia da mente e nas ciências cognitivas é majoritariamente a respeito dos diagramas internos, e a pesquisa do papel cognitivo dos diagramas aborda ambas as formas.

2. Diagramas enquanto Sistemas Representacionais

A predominância dos sistemas de representação sentencial na história da lógica moderna ocultou vários fatos importantes sobre os sistemas diagramáticos. Um desses fatos é que vários sistemas diagramáticos bem conhecidos estavam disponíveis enquanto ferramentas heurísticas antes mesmo do surgimento da lógica moderna. Círculos de Euler, diagramas de Venn e os quadrados de Lewis Carroll eram amplamente adotados para certos tipos de argumentos silogísticos (EULER, 1768; VENN, 1881; CARROLL, 1896). Outro ponto intreressante da história, embora negligenciado, foi que um dos fundadores da lógica simbólica moderna, Charles Peirce, não apenas revisou os diagramas de Venn como também criou um sistema gráfico, chamado de Grafos Existênciais, que se provou ser equivalente à linguagem de predicados (PEIRCE, 1933; ROBERTS, 1973; ZEMAN, 1964).

Esses diagramas inspiraram alguns pesquisadores que recentemente chamaram a nossa atenção para as representações multimodais. Lógicos que participam desse projeto exploram o tópico em duas frentes distintas. A primeira delas é a ênfase nas representações externas, em detrimento das representações internas. A segunda consiste em estabelecer o status lógico dos sistemas

representacionais, em vez de explicar o seu poder heurístico, avaliando a correção e o poder expressivo de uma classe de sistemas representacionais. Caso um sistema falhe ao estabelecer a sua correção ou mesmo possua poder expressivo insatisfatório, o interesse do lógico nesse sistema em específico desaparecerá (SOWA, 1984; SHIN, 1994).

Nessa seção, oferecemos um panorama do desenvolvimento histórico dos diagramas de Euler e de Venn como estudo de caso com o propósito de evidenciar os seguintes aspectos. Primeiramente, esse processo mostra como a simples intuição dos matemáticos acerca dos raciocínios silogísticos diagramáticos foi gradualmente desenvolvida em direção aos sistemas de representações formais. Em segundo lugar, observamos diferentes ênfases dadas nos diferentes estágios de modificação dos sistemas diagramáticos. Em terceiro lugar, e não menos importante, esse desenrolar histórico ilustra uma tensão interessante num balanço entre o poder expressivo e a clareza visual desses sistemas. Mais importante ainda, o leitor verá que os lógicos colocam em questão se há alguma razão intrínseca por que os sistemas sentenciais, mas não os sistemas diagramáticos, fornecem provas rigorosas, e que eles com sucesso respondem negativamente a essa questão.

Desse modo, o leitor não ficará surpreso com a seguinte conclusão de Barwise e Etchementdy, os primeiros lógicos a se debruçarem numa investigação das provas diagramáticas na lógica,

[que] não há a princípio uma distinção entre os formalismos inferenciais que adotam textos e aqueles que usam diagramas. Podemos ter sistemas formais rigorosos e logicamente corretos (e completos) baseados em diagramas (BARWISE; ETCHEMENDY, 1995, p.214)

Essa convicção foi necessária para o nascimento do inovador programa de computador hyperproof, que adota linguagens de primeira ordem e diagramas (num sistema multimodal) para ensinar lógica elementar (BARWISE & ETCHEMENDY, 1993 e 1994).

2.1. Diagramas de Euler

Leonhard Euler, um matemático do século XVIII, adotou curvas fechadas (círculos) para ilustrar o raciocínio silogístico (EULER, 1768). Os quatro tipos de sentenças categóricas são representados por ele conforme mostrado na figura 1.

Todo A é B Nenhum A é B Algum A é B Algum A não é B

B

A

A B A B A B

Figura 1: Diagramas de Euler

Para os enunciados universais, o sistema emprega relações espaciais entre os círculos de uma maneira bem intuitiva: se o círculo denominado “A” está incluído no círculo “B”, então o diagrama representa a informação de que todo A é B. Se não há sobreposição entre os dois círculos, então o diagrama transmite a informação de que nenhum A é B.

Essa representação segue a seguinte convenção:41

Todo objeto x no domínio corresponde a uma única posição l(x) no plano de tal modo que l(x) está na região R se e somente se x é membro do conjunto que a região R representa.

O poder dessa representação reside no fato de que um objeto ser membro de um conjunto é facilmente conceitualizado como um objeto caindo dentro de um conjunto, tal como posições na página são consideradas como caindo dentro ou fora dos círculos desenhados. O poder do sistema consiste no fato de que não é

41Notemos que, embora a convenção soe natural, ainda assim ela é arbitrária. Por exemplo, os sistemas de Lambert e Englebretsen visualizam indivíduos como pontos e conjuntos como linhas (LAMBERT, 1764; ENGLEBRETSEN, 1992)

preciso convencões adicionais para estabelecer o significado dos diagramas que recorrem a mais que um círculo: relações entre conjuntos são asseridas por meio das mesmas relações presentes nos círculos que as representam. A representação das duas afirmações universais, “Todo A é B” e “Nenhum A é B” ilustra a força do sistema.

Essa clareza já não é mais preservada na afirmações existenciais. Euler justifica o diagrama de “Algum A é B” dizendo que podemos inferir visualmente que algo em A está contido em B porque parte da área A está contida na área B (EULER, 1768, p.233). Obviamente, o próprio Euler acreditava que o mesmo tipo de relação de contenção visual poderia ser nesse caso assim como era no caso dos enunciados universais. No entanto, a crença de Euler não é correta e essa representação coloca uma ambiguidade danosa. No diagrama, não apenas parte do círculo B está contido em A (como Euler mesmo descreve), mas o seguinte também é verdadeiro: (i) parte do círculo B está contido em A, (ii) parte do círculo A não está contido em B, (iii) parte do círculo B não está contido em A. Ou seja, o terceiro dos diagramas pode ser lido não só como “Algum A é B”, mas também como “Algum B é A”, “Algum A não é B” ou “Algum B não é A”. Para evitar essa ambiguidade, precisamos estabelecer outras convenções.42

Os próprios exemplos de Euler ilustram bem as forças e as fraquezas de seu sistema.

Exemplo 1: Todo A é B. Todo C é A. Logo, todo C é B.

A B

C

42Para mais detalhes, vide HAMMER; SHIN, 1998.

Exemplo 2: Nenhum A é B. Todo C é B. Logo, nenhum C é A.

B

A C

Em ambos os exemplos, o leitor pode facilmente inferir a conclusão, e isso ilustra o poder visual dos diagramas de Euler. Todavia, quando os enunciados existenciais são representados, as coisas ficam bastante complicadas, conforme exposto acima. Por exemplo:

Exemplo 3. Nenhum A é B. Algum C é A. Logo, algum C não é B. Não há um diagrama único que representa as duas premissas, uma vez que a relação entre os conjuntos B e C não pode ser inteiramente especificada com um único diagrama. Em vez disso, Euler sugere os três possíveis casos seguintes:

(Caso 1) (Caso 2) (Caso 3)

A C B A C B A C B

Euler afirma que a proposição “Algum C não é B” pode ser extraída de todos esses diagramas. No entanto, está longe de ser visualmente claro como o usuário pode extrair essa proposição nos dois primeiros casos, uma vez que pode extrair “Nenhum C é B” do caso 1 e “Todo B é C” do caso 2.

Desse modo, a representação de enunciados existenciais não só ofusca a clareza visual dos Círculos de Euler, mas também coloca sérios problemas

interpretativos no sistema. O próprio Euler parece reconhecer esse problema potencial e introduz um novo dispositivo sintático, “*” (representando o não-vazio), como uma tentativa de reparo a esse problema (1768; carta 105). Não obstante, um problema mais sério se coloca quando esse sistema falha ao representar certos fragmentos compatíveis (isto é, consistentes) de informação num único diagrama. Por exemplo, o sistema de Euler impede, apenas recorrendo a um único diagrama, de representar o seguinte par de enunciados: (i) “Todo A é B” e “Nenhum A é B” (que é consistente caso A seja um conjunto vazio). (ii) “Todo A é B” e “Todo B é A” (que é consistente quando A=B). (iii) “Algum A é B” e “Todo A é B” (suponha que desenhamos um diagrama de Euler para o primeiro enunciado e tente adicionar um fragmento de informação, ou seja, o segundo enunciado, ao diagrama existente). Tal falha é intimamente relacionada com as motivações de Venn para a criação do seu próprio sistema diagramático (vide seção 3.1 para outras falhas do sistema de Euler).

2.2. Diagramas de Venn

A crítica de Venn aos círculos de Euler pode ser resumidas na seguinte passagem:

O ponto fraco nesse [diagrama de Euler] e em outros esquemas similares consiste no fato de que apenas ilustra estritamente as relações atuais das classes entre si, em vez do conhecimento imperfeito dessas relações que podemos ter ou querer transmitir por meio de uma proposição. (VENN, 1881; p. 510)

Devido ao seu rigor, o sistema de Euler por vezes falha em representar fragmentos consistentes de informações em um único diagrama, conforme mostrado acima. Além da limitação expressiva, o sistema de Euler também sofre de outros tipos de limitações expressivas com respeito aos conjuntos não vazios, por conta de restrições topológicas presentes nas figuras planas (vide Seção 3.1).

O sistema proposto por Venn (1881) superou essas limitações

expressivas de tal modo que essas informações parciais pudessem ser representadas. A solução foi sua ideia de “diagramas primários”. Um diagrama primário representa todas as relações conjuntistas entre um número de conjuntos sem fazer quaisquer comprometimentos existenciais sobre esses conjuntos. Por exemplo, a figura 2 mostra o diagrama primário sobre os conjuntos A e B.

A B

Figura 2: Diagramas Primários de Venn

No sistema de Venn, esse diagrama não transmite nenhuma informação específica sobre a relação desses dois conjuntos. Essa é uma diferença crucial entre os diagramas de Euler e de Venn.

Para a representação de enunciados universais, distintamente das visualmente claras relações de contenção dos diagramas de Euler, a solução de Venn é “sombrear [as áreas apropriadas]” (VENN, 1881; p. 122). Ao empregar esse dispositivo sintático, obtemos diagramas para enunciados universais conforme mostra a figura 3.

Todo A é B Nenhum A é B

A B A B

Figura 3: Sombreamento de Venn

A escolha por Venn pelo sombreamento não é inteiramente arbitrária se considerarmos que o sombreamento pode ser interpretado como a visualização da vacuidade de conjuntos. Contudo, deve-se notar que o sombreamento é

também um novo dispositivo sintático não adotado por Euler. Essa revisão deu flexibilidade para o sistema de tal modo que certos fragmentos de informações podem ser representados num único diagrama. No que se segue, o diagrama à esquerda combina dois fragmentos de informações, “Todo A é B” e “Nenhum A é B”, para visualmente transmitir a informação de que “Nada é A”. O diagrama à direita, que representa ambas “Todo A é B” e “Todo B é A”, mostra claramente que A é igual a B.

A B A B

O uso de diagramas primários acaba evitando outros problemas de expressividade (a respeito das propriedades espaciais dos objetos do diagrama) tratados abaixo na Seção 3. Surpreendentemente, Venn nada disse a respeito da representação dos enunciados existenciais, que foram uma dificuldade para os diagramas de Euler. Podemos imaginar que ele poderia ter introduzido outro tipo de objeto sintático representando o comprometimento existencial. Foi exatamente o que Charles Peirce fez vinte anos mais tarde.

2.3. Extensão de Peirce

Peirce ressalta que o sistema de Venn não tem recursos para representar os seguintes tipos de informação: enunciados existenciais, informação disjuntiva, probabilidades e relações. Ele procurou estender o sistema de Venn a fim de representar os dois primeiros tipos, a saber, enunciados existenciais e disjuntivos. A extensão foi feita através de três dispositivos. (i) Substituição da representação do vazio feita por meio do sombreamento do vazio com um novo símbolo, “o”. (ii) Introdução do símbolo “x” com significação existencial. (iii) Para a informação disjuntiva, introdução de um símbolo linear “-” que conecta “o” e “x”.

Por exemplo, a Figura 4 representa o enunciado, “Todo A é B ou algum

A é B”, que nem Euler e nem Venn com seus sistemas poderiam representar num simples diagrama.

A B

o x

Figura 4: Diagrama de Peirce

A razão por que Peirce substituiu o sombreamento de Venn pelo símbolo “o” é clara: não seria fácil conectar sombreamentos ou sombreamentos com “x” para representar a informação disjuntiva. Desse modo, Peirce de fato ampliou o poder expressivo do sistema, mas essa mudança teve os seus custos.

Por exemplo, o diagrama abaixo representa o enunciado “Ou todo A é B e algum A é B, ou nenhum A é B e algum B não é A”:

A B

o o x o x o

o x

Ler esse diagrama requer mais do que notar a contenção visual dos círculos (como nos diagramas de Euler) ou sombreamentos (como nos diagramas de Venn), mas também demanda convenções extras na leitura das combinações dos símbolos “o”, “x” e das linhas. De fato, essas novas convenções de Peirce ampliaram o poder expressivo dos diagramas, mas a arbitrariedade das suas convenções e representações mais confusas (como no diagrama acima)

sacrificaram a clareza visual presente no sistema original de Euler. Nesse ponto, o próprio Peirce confessa que “há uma grande complexidade na expressão que é essencial ao significado (...)”(PEIRCE, 1933, p. 4365). Assim, com a revisão de Peirce, grande parte das motivações de Euler quanto à visualização que esses diagramas forneceriam foi perdido, com a exceção de que um objeto geométrico (um círculo) é usado para representar conjuntos (possivelmente vazios).

Outra contribuição importante de Peirce para o estudo dos diagramas consiste na seguinte observação:

“Regra” aqui é empregado no mesmo sentido que falamos das “regras” da álgebra; isto é, como uma permissão sob condições estritamente definidas (PEIRCE, 1933, p. 4361).

Peirce provavelmente foi o primeiro a propor a discussão sobre regras de transformação num sistema de representação não sentencial. Assim como efetivamente fazem as regras da álgebra, as regras de manipulação de diagramas deveriam nos dizer quais manipulações de símbolos são ou não permitidas. Algumas das seis regras propostas por Peirce demandam clarificação e acabam se mostrando incompletas - um problema que ele mesmo já antecipara. Todavia, e mais importante ainda, Peirce não tinha a disposição nenhuma ferramenta teórica - como por exemplo uma distinção clara entre sintaxe e semântica - para convencer o leitor que cada regra é correta ou para determinar se mais regras são necessárias. Em suma, a justificação da sua importante intuição (que pode haver regras de tranformação para diagramas) fica em aberto.

2.4. Diagramas enquanto sistemas formais

Shin (1994) seguiu os esforços de Peirce em duas direções. Uma foi desenvolver a versão Peirceana dos diagramas de Venn, a outra foi provar a correção e completude desse sistema.

O trabalho de Shin ajusta as modificações feitas por Peirce nos diagramas de Venn a fim de obter um aumento no poder expressivo sem incorrer em uma grande perda de clareza visual. Tal revisão se deu em dois estágios: (i) Venn- I: preserva o sombreamento de Venn (para representar o vazio), o “x” proposto

por Peirce (com a significação existencial) e a linha que conecta os “x’s” (para a informação disjuntiva). (ii) Venn-II: esse sistema, provado como equivalente ao cálculo de predicados monádico, é o mesmo que Venn-I, exceto pela introdução de uma linha que conecta diagramas para representar a informação disjuntiva.

Se voltarmos a um dos exemplos propostos por Euler, veremos o contraste entre essas diferentes versões:

Exemplo 3. Nenhum A é B. Algum C é A. Logo, algum C não é B.

Euler mesmo admite que não pode ser desenhado um único diagrama que represente as duas premissas, mas três casos possíveis devem ser construídos. O sistema de Venn não diz nada sobre enunciados existenciais. Agora, os sistemas de Peirce e Shin representam as duas premissas num diagrama único do seguinte modo:

C

x x

o A B o

A B

Peirce Shin

No caso do diagrama de Shin, a convenção de sombreamento para a vacuidade, diferentemente do “o” sugerido por Peirce, leva o leitor mais naturalmente à conclusão “Algum C não é B” do que no caso do diagrama de Peirce.

Entretanto, Venn-I não representa a informação disjuntiva entre enunciados universais ou entre enunciados universais e existenciais. Venn-II, por sua vez, preservando o poder expressivo de Venn-I, permite a conexão entre diagramas com uma linha. Desse modo, o diagrama de Peirce acima, de visualização confusa, equivale ao seguinte diagrama no sistema Venn-II:

A x B A x B

Além dessa revisão, Shin (1994) apresentou cada um dos dois sistemas com uma representação formal munida de sua própria sintaxe e semântica. A sintaxe nos diz quais dos diagramas são aceitáveis, isto é, quais são bem-formados, e quais manipulações são permitidas em cada sistema. A semântica define as consequências lógicas entre diagramas. Com esses recursos, prova-se que os sistemas são corretos e completos, no mesmo sentido que algumas lógicas simbólicas o são.

Essa abordagem colocou desafios fundamentais a algumas suposições sobre sistemas representacionais. Dado o desenvolvimento da lógica moderna, conceitos importantes (como sintaxe, semântica, inferência, consequência lógica, validade e completude) foram empregados apenas em sistemas de representação sentenciais. No entanto, nenhum desses conceitos se mostrou como intrínseco a esses sistemas. Para qualquer sistema representacional, seja sentencial ou diagramático, podemos realizar discussões em dois níveis, um sintático e um semântico. O que as regras de inferência nos dizem é como manipular uma dada unidade, seja simbólica ou diagramática, em outra. A definição de consequência lógica é também independente de qualquer forma específica de sistema representacional. O mesmo argumento se segue para as provas de correção e completude. Quando se prova que um sistema é correto, devemos ser capazes de adotá-lo em provas. De fato, muitas pesquisas exploram atualmente o emprego de diagramas em provas automáticas de teoremas (BARKER-PLUMMER; BAYLIN, 1997; JAMNIK et al., 1999).

2.5. Círculos de Euler revisitados

É interessante e importante notar que essas mudanças graduais feitas dos círculos de Euler até os sistemas de Shin compartilham de um tema: o aumento do poder expressivo e lógico do sistema de tal modo a torná-lo correto, completo e logicamente equivalente ao cálculo de predicados monádico. A principal revisão de Euler para Venn, ao introduzir os diagramas primários, nos permite representar o conhecimento parcial sobre as relações entre conjuntos. A extensão nos diagramas de Venn para os de Peirce é feita de tal modo que a informação existencial e a disjuntiva possam ser representadas mais eficientemente.

Ambos Venn e Peirce adotam o mesmo tipo de solução buscando aperfeiçoamentos em seus sistemas: introduzir novos objetos sintáticos, isto é, os sombreamentos de Venn e os “x’s”, “o’s” e as linhas de Peirce. No entanto, de modo negativo, esses sistemas revisados sofrem pela perda da clareza visual, conforme vimos acima, exatamente devido a introdução de convenções um tanto quanto arbitrárias. As modificações nos diagramas de Peirce e Shin visam restaurar a clareza visual, mas sem perda do poder expressivo.

Hammer e Shin adotam um caminho diferente nessas revisões: reviver a relação homomórfica entre círculos e conjuntos - contenção entre círculos representa a relação de subconjunto entre conjuntos, e a não-sobreposição de regiões representa a relação de disjunção - e ao mesmo tempo adotar os diagramas primários como padrão. Por outro lado, esse sistema de Euler com acréscimos não é suficiente para expressar raciocínios silogísticos, pois não representa enunciados existenciais. Para mais detalhes sobre o sistema, vide HAMMER; SHIN, 1998.

Esse estudo coloca uma questão interessante para as futuras pesquisas sobre o raciocínio diagramático. No decorrer dos diferentes desenvolvimentos feitos a partir dos diagramas de Euler, acrescentar poder expressivo e aperfeiçoar a clareza visual parecem ser complementares entre si. A depender dos propósitos, precisamos priorizar um em relação ao outro. O sistema proposto por Hammer e Shin fornece um modelo simples para o desenvolvimento de outros sistemas de representação não sentencial, um tópico que tem recebido atenção crescente nas ciências da computação e nas ciências cognitivas.

3. Consequências das propriedades espaciais dos diagramas

Embora seja possível oferecer aos diagramas o mesmo status lógico das fórmulas (conforme defendido acima), ainda há diferenças importantes (que podem ter ramificações para a correção do sistema) entre diagramas e os tradicionais cálculos lineares. Um ponto importante a se notar acerca dos diagramas (comparar com RUSSELL, 1923) é que as relações espaciais entre os objetos do diagrama podem ser usadas para representar relações entre objetos de outra natureza. Linguagens sentenciais (lógica simbólica, linguagem natural), contudo, usam apenas a relação de concatenação para representar relações entre objetos. O uso representacional das relações espaciais no caso dos diagramas é direto e intuitivo, conforme visto no desenvolvimento dos diagramas de Euler, mas também possui seus riscos, como veremos. Pode-se esperar que as relações espaciais, peculiares aos sistemas diagramáticos, sejam fontes importantes tanto da força quanto de suas fraquezas. Considerações psicológicas acerca da capacidade humana para o processamento visual da informação e a habilidade na consecução de raciocínios espaciais qualitativos também têm ramificações relevantes para a eficácia de raciocínios com diagramas, mas não as abordaremos nesse verbete.

Uma característica peculiar de diagramas é que obedecem a certas restrições “nômicas” ou “intrínsecas” devidas ao uso de superfícies planas como meio de representação. O ponto é que as linguagens sentenciais são baseadas em sinais acústicos que são sequenciais por natureza, devendo haver, portanto, uma sintaxe complexa para que se possa representar certas relações - por sua vez, diagramas, por serem bi-dimensionais, podem apresentar algumas relações sem o intermédio de uma sintaxe complexa (STENNING & LEMON, 2001). Diagramas exploram essa possibilidade - o uso das relações espaciais para representar outras relações. A questão é: em que medida relações espaciais e objetos podem representar bem outros (possivelmente mais abstratos) objetos e relações?

O raciocínio lógico com diagramas é realizado com frequência em virtude de ser uma representação de todos os modelos possíveis de uma situação, até a equivalência topológica dos diagramas (isso, claro, depende do sistema

diagramático particular em questão). Um diagrama é muitas vezes uma abstração de uma classe de situações, e, uma vez construído o diagrama adequado, inferências podem simplesmente ser lidas na representação sem qualquer manipulação. Em alguns sistemas diagramáticos (por exemplo, círculos de Euler) inferências são feitas por meio da construção correta do diagrama e da extração das informações do diagrama construído. A complexidade presente no uso de regras de inferência na lógica simbólica é substituída em sistemas diagramáticos pelo problema de construir corretamente diagramas.43 Por exemplo, um diagrama de Euler empreende capturar relações entre conjuntos com relações topológicas entre regiões do plano de tal modo que represente todas as maneiras possíveis que uma certa coleção de enunciados conjuntistas possa ser verdadeira. Isso tem duas consequências importantes: (1) se um certo diagrama não pode ser desenhado, então a situação descrita deve ser impossível (chamada de “auto-consistência”); (2) se uma certa relação entre objetos do diagrama deve ser desenhada, então a relação correspondente é uma relação logicamente válida (vide vários exemplos na seção 2). Esse fenômeno por vezes é chamado de “carona” (BARWISE; SHIMOJIMA, 1995). Esse modo de raciocínio diagramático é dependente de um uso representacional particular dos diagramas - que eles representam uma classe de modelos. Se uma dada classe de modelos não pode ser representada por um sistema diagramático, então tais casos não serão considerados nas inferências desse sistemas, e inferências incorretas poderiam ser feitas. Tal fato faz a adequação representacional dos diagramas, restritas pela sua natureza espacial, de importância primordial, como exploraremos abaixo.

3.1. Limitações da representação e do raciocinio diagramático

O uso representacional de relações espaciais num plano restringe de modo significativo a representação diagramática e, portanto, o raciocínio com diagramas. Em especial, há propriedades geométricas e topológicas (que agrupamos como “espaciais”) que limitam o poder expressivo desses sistemas. Por exemplo, dentro da teoria dos grafos é um fato que algumas estruturas

43Esses problemas têm sido estudados com a nomenclatura de “inferência topológica” e na sua grande maioria são NP-difíceis (GRIGNI et al, 1995; LEMON & PRATT, 1997; LEMON, 2001).

simples não podem ser desenhadas no plano. Por exemplo, o grafo K5 é um grafo com 5 nós, cada um dos quais está conectado com outro por um arco. Esse grafo não é planar, ou seja, ele não pode ser representado sem que ao menos dois arcos se cruzem. Isso é um exemplo do tipo de restrição para possíveis diagramas que limitam seu poder expressivo. Agora, uma vez que raciocínios diagramáticos podem ocorrer pela enumeração de todos os modelos possíveis de uma situação, essa inadequação (um tipo de incompletude) torna muitos sistemas incorretos para o emprego em raciocínios lógicos. (ver a crítica de ENGLEBRETSEN, 1992 em LEMON & PRATT, 1998).

Um dos exemplos mais simples desse tipo de impasse nos é dado por Lemon e Pratt (1997).44 Consideremos diagramas de Euler - em que regiões do plano representam conjuntos, e a sobreposição dessas regiões representa interseção não vazia de conjuntos. Um resultado oriundo da topologia convexa conhecido como Teorema de Helly diz (para o caso de 2 dimensões) que se qualquer tripla de 4 regiões convexas possui uma interseção não vazia, então todas as quatro regiões devem ter uma interseção não vazia.

Para compreender as ramificações desse resultado, considere o seguinte problema:

Exemplo 4. Usando círculos de Euler, represente as premissas abaixo:

• A ∩B ∩C̸ = ∅ • B ∩C ∩D̸ = ∅ • C ∩D ∩A̸ = ∅

Note que, em termos da teoria de conjuntos, apenas consequências triviais se seguem das premissas acima. Entretanto, como podemos notar no diagrama de Euler abaixo, os diagramas conduzem à conclusão incorreta de que que A ∩ B ∩C ∩D̸ = ∅(devido à região sobreposta quatro vezes no centro).

44Atualmente, Ian Pratt-Hartmann.

A

B C

D

Figura 5: uma representação por círculos de Euler ilustrando o Teorema de

Helly

Dito de outro modo, ao adotar os círculos de Euler para representar a relação entre conjuntos, somos forçados45 a aceitar uma relação entre conjuntos que não é logicamente necessária. Isso significa que há situações logicamente possíveis que o sistema não pode representar e que o usuário viria a fazer inferências incorretas apoiando-se nesse sistema para raciocinar. De forma geral, resultados como esse podem ser gerados em diferentes tipos de sistemas diagramáticos, a depender das relações espaciais e os objetos assumidos no sistema - um programa de pesquisa ainda em desenvolvimento.

Por exemplo, usar regiões não convexas (por exemplo, “borrões” em vez de círculos) conduz a um problema similar, mas dessa vez envolvendo grafos não-planares em vez do Teorema de Helly. Um resultado relacionado versa sobre diagramas lineares para representação de silogismos (ENGLEBRETSEN, 1992), no qual linhas representam conjuntos, pontos representam indivíduos, interseção linha-ponto representa pertencimento e interseção de linhas representa interseção de conjuntos. Mais uma vez, restrições de planaridade restringem o poder expressivo do sistema e levam a inferências incorretas.

A “hipótese de restrição” de Atsushi Shimojima expressa bem o que está em questão:

Representações são objetos no mundo e

45Como uma exemplificação prática do teorema de Helly.

enquanto tais obedecem restrições estruturais no que diz respeito a sua construção. A variação no potencial inferencial dos diferentes modos de representação é atribuível aos diferentes modos que essas restrições estruturais nas representações coincidem com as restrições nos objetos de representação. (SHIMOJIMA, 1996a; SHIMOJIMA, 1999)

3.2. Eficácia dos diagramas

Conforme discutido acima, muito do interesse nos diagramas surgiu a partir da crença de que para certos tipos de tarefa eles são de algum modo mais “efetivos” em comparação com as representações lógicas tradicionais. Por exemplo, um mapa certamente auxilia mais a navegação do que uma descrição detalhada da paisagem. Não obstante, embora haja claras vantagens psicológicas obtidas através do uso de diagramas, eles são muitas vezes inficazes para representar objetos abstratos e relações (como no caso dos círculos de Euler). Antes uma noção puramente intuitiva, afirmações não psicológicas sobre a “eficácia” de sistemas diagramáticos podem ser examinadas em termos de propriedades formais de linguagens (LEMON et al., 1999). Em particular, muitos sistemas diagramáticos são auto-consistentes, incorretos, incompletos e a complexidade das inferências com diagramas é NP-difícil. Em comparação, grande parte das lógicas sentenciais, embora capazes de expressar inconsistências, são completas e corretas.46

Por outro lado, não ser capaz de representar contradições pode nos prover com insights interessantes acerca da natureza da representação diagramática. Se um dos objetivos centrais de uma linguagem é representar o mundo ou um estado de coisas, então representar contradições e tautologias é um ponto em questão. Contradições e tautologias não fazem parte do mundo. Como podemos representar a imagem, ou ter uma imagem, da contradição “está

46Para estudos mais recentes desse tópico, remetemos aos artigos de Aiello e van Benthem, Fisler e Lemon, todos presentes em BARKER-PLUMMER et al, 2002.

chovendo e não está chovendo”? E quanto à imagem da informação disjuntiva “está chovendo ou não está chovendo”? Agora estamos mais perto da clássica concepção pictórica wittgensteiniana da linguagem (WITTGENSTEIN, 1921).

4. Sistemas diagramáticos na geometria

Matemáticos usaram, e seguem usando, diagramas amplamente. A comunicação de conceitos e provas matemáticas - em manuais, no quadro-negro - não é uniformemente sentencial. Imagens e figuras são comuns. Alinhados com a concepção prevalente da lógica sendo essencialmente sentencial, entretanto, matemáticos não os tomam como tendo papel essencial e rigoroso no raciocínio matemático. Seu uso é restrito a auxiliar a compreensão de uma prova e não são usualmente considerados como constituintes da prova.

Essa atitude é bem ilustrada pela avaliação padrão da metodologia de Euclides na obra Os Elementos. Não há área da matemática em que diagramas são tão proeminentes quanto na geometria elementar desenvolvida por Euclides nesse texto. Em certo sentido, as provas nessa área parecem ser sobre os diagramas de triângulos e círculos que aparecem com elas. Esse é o caso especialmente das provas geométricas em Os Elementos. Os diagramas para Euclides não eram meramente ilustrativos. Alguns passos inferenciais dependem de uma construção adequada de um diagrama. Na história oficial, esses passos indicam falhas nas provas. Eles mostram como Euclides não conseguiu completamente seguir com seu projeto de desenvolver axiomaticamente a geometria.

Ken Manders buscou explorar essa história no seu trabalho seminal “O Diagrama Euclidiano”(2008[1995]). Sua análise do método de prova diagramático de Euclides mostra que Euclides emprega os diagramas de maneira sistemática e controlada. Isso coloca em questão a avaliação negativa do rigor em Os Elementos. Além disso, especificidades da análise de Manders sugerem que as provas do texto podem ser entendidas como aderindo a uma lógica formal diagramática. Subsequentemente isso foi confirmado no desenvolvimento de sistemas diagramáticos formais para caracterizar tal lógica. O primeiro desses sistemas foi o sistema FG (apresentado em MILLER, 2007), seguido do sistema

Eu (Mumma, 2010).

Esta seção é dedicada à exposição da análise de Manders e aos sistemas formais que se seguiram. Após uma breve exposição de como os diagramas de Euclides foram vistos através dos séculos, a ideia de Manders sobre o papel do diagramas nas provas geométricas é apresentada. Então se segue uma descrição de como os sistemas FG e Eu apresentam essa ideia em termos formais e como eles caracterizam a lógica dos diagramas euclidianos.

4.1. Percurso nos diagramas euclidianos do século IV a.C. até o século XX d.C.

A geometria elementar presente em Os Elementos fora considerada fundacional para a matemática desde a sua origem na Grécia antiga até o século XIX. Desse modo, filósofos preocupados com a natureza da matemática se viram obrigados a comentar o estatuto das provas diagramáticas presentes na obra. Um tópico central, se não o tópico central, é o problema da generalidade. O diagrama presente numa prova euclidiana é uma instanciação singular do tipo de configuração geométrica de que se trata a prova. Ainda assim, as propriedades presentes no diagrama também são tomadas como presentes em quaisquer configuração de um dado tipo. O que justifica esse salto do particular para o geral?

Como ilustração, considere a prova da proposição 16 do livro I de Os Elementos. A proposição é:

Em um triângulo qualquer, se um de seus lados for prolongado, o ângulo exterior é maior que cada um dos ângulos interiores e opostos.

E sua prova é a seguinte:

• Seja ABC um triângulo, prolongue o lado BC até D. • Podemos dizer que o ângulo ACD é maior que os ângulos internos e o ângulo oposto BAC. • suponhamos que AC sofra uma bisseção em E [I, 10] e seja o lado BE prolongados por uma linha reta até F.

• Suponha que EF é igual à BE [I, 15] e conecte o lado FC. • Então, uma vez que AE é igual à EC, e BE é igual à EF, os dois lados AE, EB são iguais aos dois lados CE, EF, respectivamente; e o ângulo AEB é igual ao ângulo FEC [I, 15] • Logo, a base AB é igual a base FC, e o triângulo ABE é igual ao triângulo CFE [I, 4]; logo o ângulo BAE é igual ao ângulo ECF (que também é o ângulo ACF). • Mas o ângulo ACD é maior que o ângulo ACF; • Logo o ângulo ACD é maior que o BAE.

A

F

E

B

C

D

A prova parece fazer referência às partes do diagrama presente na prova. Contudo, ela não busca estabelecer um resultado sobre o diagrama específico, mas sim um resultado sobre todos os triângulos. Portanto, o diagrama visa representar, de algum modo, todos os triângulos.

O papel representacional dos diagramas é observado por Aristóteles no livro A, capítulo 10 dos Analíticos Posteriores:

O geômetra não funda conclusões na linha em particular desenhada e descrita, mas [refere-se] ao que é ilustrado pela figura. (traduzido por T. Heath, em EUCLIDES, 1956, v.1, p. 119)

Aristóteles não enfrenta a questão do modo como os geômetras usam diagramas para raciocinar sobre o que é ilustrado. Todavia, alguns séculos mais tarde, Proclo o faz em seus comentários sobre Os Elementos. Ele afirma que passar de uma instância particular para uma conclusão universal é justificado porque os geômetras

...usam os objetos colocados no diagrama não enquanto figuras particulares, mas sim figuras similares a outras do mesmo tipo. Não é enquanto tem tal e tal comprimento que o ângulo diante de mim é bissectado, mas sendo reto e nada mais... Suponha que um dado ângulo é um ângulo reto... se não faço uso de sua retilinearidade e o considero apenas no seu caráter retilinear, a proposição se aplica para todos os ângulos com lados retilineares (A Commentary on The First Book of Euclid’s Elements, MORROW, 1970; p. 207)

O lugar dos diagramas na geometria seguiu sendo um tópico no início da era moderna. Grandes personalidades filosóficas no século XVII e XVIII avançaram posições a esse respeito. Antecipando a posição predominante nesse período, Leibniz afirma:

Não são as figuras que constituem a prova dos geômetras, embora seu estilo conduza a essa impressão. A força da demonstração é independente da figura presente na prova, ocorrendo apenas para facilitar o conhecimento (...) e fixar a atenção; são proposições universais, isto é, definições, axiomas e teoremas já demonstrados, que constituem a argumentação e se mostram suficientes mesmo com a exclusão das figuras (1974, p. 403 - Novos Ensaios sobre o Entendimento Humano)

Na introdução de seu Tratado sobre os Princípios do Conhecimento Humano (1710, seção 16), Berkeley reitera a questão colocada há 13 séculos atrás por Proclo sobre o problema da generalidade. Embora sempre deparemos com um triângulo em particular ao lidar com uma demonstração, não há “nem mesmo a menção” dos detalhes particulares desse triângulo. A demonstração prova, segundo Berkeley, uma proposição geral sobre triângulos.

Identificamos em Kant o mais desenvolvido e complexo tratamento dos diagramas geométricos presente no período moderno. Ele viu algo de profunda significância epistemológica no uso geométrico de diagramas em particular para raciocinar acerca dos conceitos geométricos. Ao raciocinar dessa maneira, o geômetra:

considera o conceito in concreto, e embora não empiricamente, mas apenas e simplesmente como exposto a priori, ou seja, construído, e no qual aquilo que se segue das condições gerais da construção deva também se seguir universalmente do objeto do conceito construído(...)(1781, Crítica da Razão Pura, A716/B744).

Para visões díspares sobre o que essa passagem revela a respeito do lugar dos diagramas na filosofia da geometria de Kant, vide SHABEL, 2003, e FRIEDMAN, 2012.

No século XIX, a geometria e a matemática como um todo passaram por uma revolução. Conceitos com maior grau de abstração do que os que ocorrem em Os Elementos emergiram na matemática. Não apenas questões acerca do recurso aos Diagramas por Euclides perderam a sua significância, como também tal método foi mesmo tomado como matemáticamente falho. Esse ponto é expresso precisamente no trabalho inovador de Moritz Pasch, que forneceu a primeira axiomatização da geometria elementar em Pasch (1882). Nessa obra, Pasch mostrou como o tema poderia ser desenvolvido sem qualquer apelo aos diagramas ou mesmo conceitos geométricos que os diagramas instanciavam. A norma metodológica vigente nessa obra é bem expressa na seguinte passagem:

Efetivamente, se a geometria é genuinamente dedutiva, o processo de dedução deve em todos os aspectos ser independente do sentido presente nos conceitos geométricos, assim como deve ser independente das figuras; apenas as relações estabelecidas entre os conceitos geométricos ocorrentes nas proposições (respectivamente, definições) devem ser levadas

em conta. (PASCH, 1882, p.98; com ênfase no original. A tradução aqui se deve a SCHLIMM, 2010).

Tal norma desde então é arraigada tanto na matemática como também nas discussões filosóficas acerca da matemática. É contra esse arraigamento nas discussões filosóficas que Manders se opõe em Manders (2008)[1995]. Ele argumenta que o recurso aos diagramas na geometria antiga não evidencia uma falha dedutiva e, pelo contrário, que diagramas em conjunção com o texto formam provas matemáticas genuínamente dedutivas e rigorosas.

4.2. Distinção de Manders entre exato/co-exato e o problema da generalidade

4.2.1. A distinção entre propriedades exatas e co-exatas

Para tratar da divisão do trabalho entre o componente textual e o componente diagramático na geometria antiga, Manders (2008[1995]) distingue as propriedades de um diagrama geométrico entre exatas e co-exatas. Subjacente a essa distinção temos a noção de variação. As condições co-exatas realizadas por um diagrama são “as condições que não são afetadas por algum intervalo de toda variação contínua de um diagrama especificado”. Condições exatas, por outro lado, são sensíveis a qualquer tipo de variação presente no diagrama. Grosso modo, as propriedades co-exatas de um diagrama compreendem os modos que as suas partes definem um conjunto finito de regiões no plano, como também as relações de contenção entre essas regiões. Uma relação exata proeminente é a igualdade entre duas grandezas (magnitudes) num diagrama. Por exemplo, uma mudança mínima na posição de CF no diagrama da proposição 16 faz com que os ângulos BAE e ECF se tornem diferentes.

O ponto central para Manders seria que os diagramas euclidianos contribuem para uma prova apenas através de suas propriedades co-exatas. Euclides nunca infere uma propriedade exata a não ser que ela se siga diretamente de uma propriedade co-exata. As relações de grandezas que não são apresentadas como relações de contenção são ou assumidas no ponto de partida ou são fornecidas no texto via uma cadeia de inferência. Isso pode ser

facilmente confirmado na prova da proposição 16: a única inferência que recorre ao diagrama é a penúltima, ou seja, que o ângulo ACD é maior que o ângulo ACF. Isso é crucialmente baseado no fato de o ângulo ACD conter o ângulo ACF. Há muitas outras relações presentes na prova e, embora o diagrama as instancie, elas estão devidamente justificadas no corpo do texto. E quanto às relações, os relata são também grandezas espacialmente separadas.

Não é difícil supor as razões de Euclides para se restringir às propriedades co-exatas, uma vez que é apenas pela capacidade de representar tais propriedades e relações que diagramas se mostram capazes de desempenhar um papel legítimo como símbolos de prova. As propriedades exatas, por sua vez, são muito específicas para serem reproduzidas e dar suporte a determinados julgamentos. De acordo com Manders,

A prática possuí recursos para limitar o risco de desacordo sobre atribuições co-exatas (explícitas) de um diagrama; mas nela faltam esses mesmos recursos para as atribuições exatas, e portanto não poderia admití-las (...) sem se dissolver numa confusão de julgamentos insolúveis.

Seu insight conduz naturalmente à ideia de que os argumentos euclidianos podem ser formalizados do mesmo modo que os diagramas de Venn o foram em Shin (1994). As informações co-exatas nos diagramas de Euclides são discretas. Quando um diagrama é consultado para essas informações, o que importa é como suas linhas e circulos fazem a partição uma região plana delimitada em um conjunto finito de sub-regiões. Isso possibilita tomar os diagramas euclidianos como parte da sintaxe do método de prova de Os Elementos.

4.2.2. O problema da generalidade nas construções euclidianas

Conforme Shin (1994), realizar provas euclidianas dentro de um sistema formal equivale a especificar a sintaxe e semântica dos diagramas. Na dimensão sintática, isso significa definir precisamente os diagramas como objetos formais e fornecer regras pelas quais os diagramas figurarão nas derivações das

proposições euclidianas. Na semântica, equivale a especificar como as expressões derivadas serão interpretadas geometricamente, ou em outras palavras, como exatamente esses diagramas serão compreendidos como representando proposições euclidianas.

O situação da semântica dos diagramas de Euclides é, portanto, distinta da situação semântica dos diagramas de Venn. Os diagramas de Venn são empregados para provar resultados lógicos. As inferências feitas são neutras com relação ao conteúdo. Os diagramas euclidianos, por sua vez, serão empregados para a prova de resultados geométricos. As inferências são específicas de um tópico. Embora os objetos tratados na geometria euclidiana plana sejam abstratos (por exemplo, linhas geométricas não têm largura), ainda assim são espaciais. Consequentemente, questões acerca da espacialidade dos diagramas e seu escopo representacional não surgem em relação aos diagramas de Euclides como como surgiram em relação aos diagramas de Euler. No caso da geometria, a espacialidade dos diagramas conta a seu favor. Restrições espaciais do que é possível com configurações geométricas também restringem os diagramas euclidianos espaciais.

Não obstante, conforme reconhecido nos comentários filosóficos sobre a geometria euclidiana da antiguidade em diante, há questões a respeito do escopo representacional dos diagramas para as quais se deve atentar. Quais são as razões para se tomar as propriedades de um diagrama em particular como representativo de todas as configurações possíveis contidas no escopo da prova? Como um diagrama pode fornecer um resultado geral? A distinção entre propriedades exatas e co-exatas fornece uma resposta, ainda que parcial. As propriedades co-exatas são compartilhadas por todas as configurações possíveis no escopo da prova; em tais casos, portanto, parece ser justificado se basear nessas propriedades. Por exemplo, em uma prova acerca de triângulos, a variação entre as configurações no escopo da prova é uma variação de propriedades exatas - por exemplo, as medidas dos ângulos dos triângulos, as proporções entre seus lados. Todas elas compartilham das mesmas propriedades co-exatas - isto é, todas consistem em regiões circunscritas por três linhas que conjuntamente definem uma área.

Entretanto, a distinção não serve como uma resposta completa ao

problema, pois as provas usualmente recorrem a construções sobre um certo tipo de configuração inicial. Na prova da proposição 16, por exemplo, uma construção sobre um triângulo com um lado prolongado é especificada. Nesses casos, um diagrama pode representar fielmente as propriedades co-exatas da configuração inicial. Mas não se pode assumir que o resultado de aplicar uma construção de prova ao diagrama represente as propriedades co-exatas de todas as configurações que resultam da construção. Nem precisamos considerar construções complexas a fim de ilustrar o ponto. Suponhamos uma prova que tenha como configuração inicial um triângulo. O diagrama

serve para representar todas as propriedades co-exatas desse tipo. Suponhamos também que o primeiro passo da prova é traçar uma semirreta perpendicular de um vértice até o lado oposto a esse vértice. O resultado desse primeiro passo no diagrama

deixa de ser representativo. O fato que uma perpendicular está contida dentro de um triângulo é uma característica co-exata. Mas há triângulos com propriedades exatas distintas do diagrama inicial em que o passo construtivo resulta em uma perpendicular fora do triângulo. Por exemplo, com o triângulo

o resultado da aplicação acima é

4.3. Os sistemas formais FG e Eu

Desse modo, realizar uma construção euclidiana num diagrama representativo pode, por vezes, resultar num diagrama não representativo. Uma tarefa central ao se formalizar as provas diagramáticas euclídianas é explicar o fato acima - ou seja, prover, através de regras, um método para distinguir as propriedades co-exatas entre gerais e não-gerais em representações diagramáticas de construções. Os sistemas FG e Eu seguem duas vias distintas para lidar com essa tarefa.

Ao se adotar o método de FG, temos de produzir com um diagrama todo caso que poderia se seguir da construção. Uma relação co-exata geral seria aquela que aparece em todos os casos. A demanda por parte de FG de que todo caso seja produzido seria pouco interessante se também não fornecesse um método para produzir todos eles. O método que FG oferece depende do fato de que linhas e círculos nos sistemas diagramáticos sejam definidas em termos puramente topológicos. A flexibilidade resultante torna possível formular e

implementar em um programa computacional um método para gerar casos.47

As linhas e círculos dos diagramas especificados em Eu já não são tão flexíveis quanto em FG e, por conseguinte, não pode lidar com o problema da generalidade por meio de uma mera análise de casos. A ideia central dessa abordagem é permitir que diagramas tenham certas informações parciais de início. Numa derivação de Eu, o diagrama produzido por uma construção possui um conteúdo inicial, consistindo em todas as relações qualitativas presentes no diagrama inicial. As relações qualitativas acerca dos objetos adicionadas na construção não podem ser extraídas imediatamente do diagrama, e sim devem ser derivadas a partir de certas regras do sistema.48

As diferenças identificadas entre as abordagens de FG e Eu na formalização das construções euclidianas podem ser entendidas como concepções distintas e gerais acerca do papel dos diagramas na matemática. FG incorpora a concepção na qual diagramas expõem concretamente uma miríade de possibilidades matemáticas, e seu suporte para as inferências matemáticas se dão no acesso direto a tais possibilidades. Já em Eu se encontra uma concepção na qual diagramas servem para representar, num único símbolo, vários componentes de uma situação matemática complexa e lidam com as inferências matemáticas permitindo que o matemático considere todos os componentes num único lugar, selecionando destes componentes os relevantes para a feitura da

47O nome do programa é CDEG (Geometria Elementar Diagramática Computadorizada) (vide MILLER, 2008). À medida que as linhas e círculos dos diagramas de FG não possuem as propriedades métricas de linhas e círculos euclidianos, as faixas das possibilidades matemáticas que os diagramas de FG realizam não se alinham com as faixas de possíveis configurações na geometria euclidiana. Em especial, há diagramas de FG cujas relações topológicas não podem ser realizadas numa configuração euclidiana. Determinar se um dado diagrama de FG possui essa propriedade é um problema decidível, embora seja NP-difícil (vide MILLER, 2006). 48Caso estejamos interessados apenas no modo que a informação dos diagramas se situa logicamente nas provas euclidianas segundo a abordagem oferecida por Eu, os diagramas não necessitam de serem formalizados como símbolos do sistema. Podemos simplesmente representar a informação extraída diretamente dos diagramas na forma sentencial. Isso foi feito na construção do sistema formal E, apresentado em Avigad et al. (2009), e é completo com relação às axiomatizações modernas da geometria euclidiana elementar. A inferência diagramática é capturada nesse sistema pela noção de consequência diagramática direta. Decidir se algo é uma relação diagramática direta em E é um problema de tempo polinomial.

prova.

5. Diagramas e cognição: aplicações

A despeito das limitações formais de alguns sistemas diagramáticos, como os tratados nas seções anteriores, vários sistemas são empregados numa ampla gama de contextos; ensino de lógica, raciocínio automatizado, especificação de programas computacionais, raciocinios acerca de situações na física, interfaces para programas de computador, e assim por diante. Em geral, não é bem conhecido o quão efetivo (no sentido explorado acima) são muitos desses sistemas. Oferecemos abaixo um breve panorama sobre outros sistemas diagramáticos e suas aplicações, assim como também abordaremos questões filosóficas suscitadas pelo debate acerca do estatuto do raciocínio diagramático.

5.1. Outros sistemas diagramáticos

Vale notar que vários matemáticos e filósofos propuseram sistemas diagramáticos, muitas vezes com motivações didáticas. Alguns deles, como o sistema de Lewis Carroll em “The Game of Logic” (1896), são apenas variações dos sistemas de Euler e Venn. Outros, como Frege (1879), recorrem a linhas em vez de regiões planas na construção dos diagramas (para uma descrição da notação Fregeana, vide a seção “Afirmações complexas e Generalidade” no verbete Gottlob Frege49 na SEP, e também ENGLEBRETSEN, 1992). O sistema de Carroll supera o de Venn porque acrescenta recursos para a expressão da relação de complemento entre conjuntos e, como resultado disso, é capaz de construir inferências acerca de relações com complemento de propriedades, com o custo de representar certas propriedades como regiões disjuntas (isto é, não conectadas). Essa mudança reflete de perto a mudança na lógica da argumentação baseada em sujeito-predicado para uma representação funcional, em termos de função e argumento (STENNING, 1999).

Um dos fundadores da lógica quantificada, Peirce, também criou um sistema gráfico, nomeado Grafos Existenciais, o qual se prova como logicamente

49N.T.: Disponível em: <https://plato.stanford.edu/entries/frege/>. Acesso em: 05 jan. 2022.

equivalente com a lógica de predicados. Com os trabalhos de Don Roberts nos Grafos Existenciais e a aplicação inovadora desses Grafos por John Sowa, recentemente um grupo de pesquisadores nessa área desenvolveu várias abordagens para esse sistema representacional em contextos teóricos mais amplos (SHIN, 2003).

Guiados por questões práticas, pesquisadores de inteligência artificial (AI), com especial atenção ao poder heurístico dos sistemas em conjunção com poder expressivo, têm discutido acerca das diferentes formas representacionais por décadas (SLOMAN, 1971, 1985, 1995). Naturalmente, se interessam em discussões a respeito do papel do raciocínio visual e se engajam em simpósios interdisciplinares sobre raciocínio diagramático em conferências de IA.50 Sob o mesmo aspecto, ao considerar que humanos adotam diferentes formas representacionais a depender do tipo de problema com o qual se lida, alguns pesquisadores na área de IA e teóricos do design se dedicam a abordagens específicas ao domínio com o propósito de fornecer formas representacionais bem adaptadas a problemas particulares.51

Por exemplo, Harel (1988) inventou os Higraphs para representar especificações de sistemas na ciência da computação. Essa ideia é adotada em aplicações na área industrial (por exemplo, UML, em BOOCH, et al., 1998). Barker-Plummer e Bailin (1997) apresentam um estudo de caso no desenvolvimento de computadores capazes de realizar raciocínios analógicos do tipo que os humanos normalmente realizam na prova de certos teoremas matemáticos. Recentemente, um resultado interessante foi apresentado por Mateja Jamnik, membro do grupo de Raciocínio Matemático Alan Bundy, em Edimburgo (JAMNIK, 2001). Ele mostra como um sistema de provas formais

50Como exemplo de conferências, temos: Reasoning with Diagrammatic Representations: 1992 AAAI Spring Symposium; Cognitive and Computational Models of Spatial Representation: 1996 AAAI Spring Symposium; Reasoning with Diagrammatic Representations II: 1997 AAAI Fall Symposium e Formalizing Reasoning with Visual and Diagrammatic Representations: 1998 AAAI F all Symposium (vide também NARAYANAN, 1993). 51As seguintes conferências são boas evidências desse esforço: VISUAL ’98: Visualization Issues in Formal Methods(Lisboa); International Roundtable Conference on Visual and Spatial Reasoning in Design (MIT, 1999) e Theories of Visual Languages - Track of VL ’99: 1999 IEEE Symposium on Visual Languages.

semi-automático pode executar algumas das inferências perceptuais naturalmente feitas por humanos. Por exemplo, que a soma dos primeiros n números ímpares consiste em n ao quadrado é facilmente visualizado ao se decompor uma tabela n × n em muitos “L’s” (JAMNIK et al., 1999).

Pesquisadores da Universidade de Brighton realizam projetos interessantes tanto no desenvolvimento de sistemas diagramáticos quanto na sua aplicação em sistemas visuais e desenvolvimento de softwares.

Por fim, vale mencionar que cientistas como químicos e físicos também recorrem a diagramas para a realização de certas computações. Diagramas de Feynman, por exemplo, são utilizados para a execução de cálculos na física sub-atômica. Recentemente, raciocínios diagramáticos formais estão sendo desenvolvidos para a teoria quântica (COECKE; KISSINGER, 2017). Na teoria dos nós (que possuí aplicações na física, em KAUFFMAN, 1991) os três movimentos de Reidemeister são operações diagramáticas que se figuram num cálculo completo para provar equivalência de nós. De maneira não surpreendente, diagramas de nós têm despertado o interesse de pesquisadores (DE TOFFOLI; GIARDINO, 2014). O papel que diagramas e raciocínios diagramáticos desempenham na matemática abstrata da teoria das categorias também vêm sendo investigado (HALIMI, 2012; DE TOFFOLI, 2017).

5.2. Diagramas como representações mentais

Nossas representações mentais possuem como componentes entidades análogas a diagramas ou a imagens? Tal questão possui um longo histórico, em certo sentido independente, na filosofia e na psicologia. Recentemente, entretanto, filósofos têm participado do “debate sobre as imagens”, uma das questões mais duradouras e controversas na psicologia, com alguns cientistas cognitivos tomando certas teorias epistemológicas na filosofia como úteis na sustentação de suas teses em relação a essa questão.

A natureza das representações mentais é uma questão perene na filosofia, e podemos facilmente rastrear discussões sobre imagens e representações mentais na era antiga.52 Vemos como um tópico central nos

52vide Da Alma e Da Memória e da Revocação de Aristóteles.

escritos de Hobbes, Locke, Berkeley e Hume uma discussão sobre o discurso mental, o significado das palavras, imagens mentais, ideias particulares e abstratas, impressões, e assim por diante. A distinção cartesiana entre imaginar e conceber algo gerou um volume grande de discussão sobre o papel das imagens visuais nas representações mentais . O desenvolvimento das ciências cognitivas no século XX naturalmente aproximou certo grupo de filósofos e psicólogos e identificamos uma série de autores cujos trabalhos são de ambas as áreas (BLOCK, 1983; DENNETT, 1981; FODOR, 1981).

A concepção imagética baseada na introspecção foi o foco no período inicial do desenvolvimento da psicologia até o momento da predominância da abordagem behaviorista nessa disciplina. Nesse período, qualquer noção que remetia à introspecção mental, incluindo imagens, era excluído de qualquer agenda de pesquisa. Finalmente, em meados dos anos 1960, o tópico das imagens mentais ressurgiu na psicologia com uma agenda um tanto quanto humilde em relação ao que se tinha anteriormente: nem todos os tipos de representações mentais são imagéticas, e representação via imagens é um dos vários modos de tratamento da informação na mente. Além disso, graças à influência do Behaviorismo, é reconhecido que a mera introspecção não é suficiente para investigar imagens, e uma afirmação sobre imagens mentais deve ser confirmavel experimentalmente para mostrar a nossa externalização dos eventos mentais é bem sucedida. Ou seja, se o que uma certa introspecção mental diz é genuíno, então deve haver consequências experimentais observáveis desse estado mental.

Desse modo, o debate sobre as imagens entre os cientistas cognitivos versa sobre a afirmação de que nossas representações mentais são como imagens e sobre como interpretamos certos experimentos a esse respeito.53

Kosslyn (1980, 1994) e outros pictorialistas (SHEPARD; METZLER, 1971) apresentam dados experimentais na sustentação da afirmação de que algumas imagens mentais são mais similares a fotografias do que a uma

53BLOCK, 1981, é uma das melhores coletâneas de artigos sobre o debate e em BLOCK, 1983, é apresentado um resumo sucinto da controvérsia e coloca questões elucidativas acerca do debate. Nos capítulos 1-4 de TYE, 1991, temos uma boa visão geral tanto do que dizem os filósofos quanto do que dizem os cientistas cognitivos sobre a questão.

linguagem linear (como são linguagens naturais e linguagens simbólicas artificiais) em importantes aspectos, ainda que nem todas essas imagens mentais sejam exatamente do mesmo tipo. Em contraste, Pylyshin (1981) e outros descritivistas (DENNETT, 1981) colocam questões acerca do traço imagético das imagens mentais e argumentam que imagens mentais são constituídas de descrições estruturadas. Para eles, imagens mentais representam mais ao modo de uma linguagem do que uma fotografia e, consequentemente, não há imagens mentais visuais fotográficas.

Ambos os lados do debate por vezes recorrem a teorias filosóficas como um suporte. Por exemplo, pictorialistas nesse debate simpatizam com as teorias modernas dos sense-data e, contrariamente, os críticos de teorias do sense-data argumentam que o erro da concepção pictórica das imagens mentais decorre principalmente da nossa confusão acerca da linguagem ordinária e afirmam que imagens mentais são meros epifenômenos.

5.3. O papel cognitivo dos diagramas

Sem um envolvimento direto no debate sobre as imagens, alguns pesquisadores têm dado ênfase ao papel distintivo que diagramas e imagens - e em oposição às formas sentenciais - desempenham em nossas atividades cognitivas (SHIN, 2015; HAMAMI; MUMMA, 2013). Partindo da conjectura que humanos adotam representações internas, sejam diagramáticas ou espaciais, na realização de raciocínios sobre situações concretas e abstratas (conferir HOWELL, 1976; SOBER, 1976), alguns cientistas cognitivos têm se concentrado no papel das imagens e diagramas em atividades cognitivas diversas, por exemplo, na memória, imaginação, percepção, navegação, inferência, resolução de problemas, e assim por diante. Aqui, a natureza da “informação visual”, obtida seja por imagens mentais internas seja por diagramas construídos externamente, tem sido um tópico crescente de pesquisa. Embora grande parte desses desenvolvimentos assumam a existência de imagens mentais (ou seja, aceitem a tese pictorialista), num sentido estrito não precisam se comprometer com a posição de que essas imagens existem como unidades básicas da nossa cognição. Descritivistas não descartam discussões acerca do papel das imagens,

mas apenas se vêem obrigados a afirmar que essas imagens não são unidades primitivas armazenadas em nossa memória, mas sim formadas a partir de descrições estruturadas de maneira similar às sentenças de uma linguagem (vide PYLYSHYN, 1981).

A busca pelo papel distintivo dos diagramas levou muitos pesquisadores a explorar as diferenças entre as formas diversas de representações externas e internas, e majoritariamente entre representações sentenciais e diagramáticas. Muitos resultados a esse respeito foram obtido nas ciências cognitivas. Partindo do clássico estudo de caso de Larkin e Simon (1987), que estabeleceram a diferença entre equivalência informacional e equivalência computacional em sistemas representacionais, o trabalho de Lindsay localiza o ponto em que reside a diferença computacional, denominado por ele de um método “não-dedutivo”. Como brevemente apontado acima, esse processo inferencial é chamado de “carona” por Barwise e Shimojiima (1995), ou seja, o tipo de inferência na qual as conclusões parecem ser lidas automáticamente a partir da representação das premissas. Em Gurr, Lee e Stenning (1998), e em Stenning e Lemon(2001), temos uma explicação da singularidade da inferência diagramática em termos de graus de “instantaneidade” da interpretação, e é argumentado que é uma propriedade relativa, e desse modo “algumas caronas saem mais baratas do que outras”. Ciente do papel dos gráficos na nossa mente, Wang e Lee (1993) apresentam um framework formal como um guia para linguagens visuais corretas. Neste ponto, estamos bem perto das aplicações da pesquisa em raciocínios multimodais - teoria do design e pesquisa em IA - e provendo essas disciplinas de suporte computacional para o raciocínio visual.

Também relacionado com a questão das representações mentais imagéticas é o exame da semântica de vários sistemas diagramáticos e o que nos ensinam a respeito da natureza geral das linguagens (por exemplo, GOODMAN, 1968). Por exemplo, Robert Cummins (1996) e outros argumentam que a pouca atenção dada para representações diagramáticas e o foco na noção de “representação estrutural” podem ajudar a explicar a natureza da representação ela mesma. Acreditamos que as considerações apresentadas acima nos forneçam um tratamento empírico para esse tipo de afirmação - a depender dos objetos imagéticos e das relações adotadas, padrões de inferências incorretas

devem ser detectáveis e predizíveis. Um artigo importante, embora pouco reconhecido, sobre o tema é Malinas (1991). No artigo, Malinas explora os conceitos de representação pictórica e “verdade em” uma figura via a noção de semelhança, e desse ponto considera alguns puzzles semânticos sobre representação pictórica. Ele desenvolve a “Tese Central” da representação de Peacocke (PEACOCKE, 1987), em que similaridades entre as propriedades de objetos pictóricos e seus referentes no campo visual dão origem à relação de representação. A partir disso, ele fornece uma semântica formal para figuras “análoga a uma semântica para uma linguagem ideal”.

Sumário

Começamos por motivar o interesse filosófico nos diagramas por meio do seu papel no raciocínio humano e sua relação com o estudo da linguagem em geral, e no processamento de informações multimodais. Então explicamos o balanço entre poder expressivo e clareza visual nos sistemas diagramáticos ao examinar o desenvolvimento histórico dos sistemas diagramáticos, de Euler e Venn, seguindo o trabalho feito por Peirce até os desenvolvimentos recentes de Shin e Hammer. Foi argumentado que podemos oferecer o mesmo status lógico dos sistemas lineares de prova para sistemas diagramáticos. Expomos também algumas dificuldades dos sistemas diagramáticos ao examinar algumas restrições espaciais nesses sistemas e como afetam sua correção e seu poder expressivo. Fechamos a exposição oferecendo um panorama sobre outros sistemas diagramáticos, como também o interesse nos diagramas pelas áreas de ciências da computação e ciências cognitivas, e uma breve incursão no debate acerca das imagens na filosofia da mente.

Bibliografia

Referências

ALLWEIN, G; BARWISE, J (eds. ) Logical Reasoning with Diagrams. Oxford:

Oxford University Press, 1964.

AVIGAD, J; DEAN, E; MUMMA, J. “A Formal System for Euclid’s Elements”.

Review of Symbolic Logic, v.2, p. 700-768, 2009. BARKER-PLUMMER, D; BAILIN, S. “The role of Diagrams in Mathematical

Proofs”. Machine GRAPHICS and VISION, v.6(1), p. 25-56, 1997 (Special issue on Diagrammatic Representation and Reasoning) BARKER-PLUMMER, D; BEAVER, D; VAN BENTHEM, J; SCOTTO DI LUZIO, P.

Words, Proofs and Diagrams. Stanford: CSLI Publications, 2002. BARWISE, J. “Heterogeneous Reasoning” em MINEAU, G; MOULIN, B; SOWA,

J (eds). ICCS 1993: Conceptual Graphs for Knowledge representation (Lecture Notes in Artificial Intelligence: Volume 699). Berlim: Springer Verlag, p. 64-74, 1993. BARWISE, J; ETCHEMENDY, J. “Information, Infons and Inference” em COOPER, R; MUKAI, K; PERRY, J (eds). Situation Theory and its Applications, volume 1. Stanford: CSLI Publications, 1989. BARWISE, J; ETCHEMENDY, J. “Visual Information and Valid Reasoning”, em

ZIMMERMAN, W; CUNNINGHAM, S (eds). Visualization in Teaching and Learning Mathematics. Washington: Mathematical Association of America, p. 9-24, 1991. BARWISE, J; ETCHEMENDY, J. The Language of First Order Logic. Stanford:

CSLI Publications, 1993. BARWISE, J; ETCHEMENDY, J. Hyperproof. Stanford: CSLI Publications, 1994. BARWISE, J; ETCHEMENDY, J. “Heterogeneous Logic” em GLASGOW, J;

HARI NARAYANAN, N; CHANDRASEKARAM, B (eds). Diagrammatic Reasoning: Cognitive and Computational Perspectives. Cambridge: AAAI Press/MIT Press, p. 209-232, 1995. BARWISE, J; SHIMOJIMA, A. “Surrogate Reasoning”. Cognitive Studies: Bulletin of Japanese Cognitive Science Society, v.4(2), p.7-27, 1995. BERKELEY, G. Principles of Human Knowledge (1710) In: ARMSTRONG, D

ed). Berkeley’s Philosophical Writings. Londres: Macmillian, 1965. [BERKELEY, G. , Tratado sobre os Princípios do Conhecimento Humano, in: Obras Completas, São Paulo: UNESP, 2010] BLOCK, N. (ed) Imagery. Cambridge: MIT Press, 1981.

BOOCH, G; RUMBAUGH, J; JACOBSON, I. The Unified Modeling Language

Reference Manual. Reading: Addison-Wesley, 1999. COECKE, B; KISSINGER, A. Picturing Quantum Processes. A First Course in

Quantum Theory and Diagrammatic Reasoning. Cambridge: Cambridge University Press, 2017. CARROLL, L. Symbolic Logic. Nova Iorque: Dover, 1896. CHANDRASEKARAN, B; GLASGOW, J; HARI NARAYANAN, N (eds).

Diagrammatic Reasoning: Cognitive and Computational Perspectives. Cambridge: AAAI Press/MIT Press, 1995. CUMMINS, R. Representations, Targets and Attitudes. Cambridge: MIT Press,

1996. DE TOFFOLI, S. “Chasing The Diagram - The Use of Visualizations in Algebraic

Reasoning”. Review of Symbolic Logic, v.10(1), p. 158-186, 2017. DE TOFFOLI, S; GIARDINO, V. “Forms and Roles of Diagrams in Knot Theory”,

Erkenntnis, v. 79(4), p. 829-842, 2014. DENNETT, D. “The nature of images and introspective trap” em BLOCK, N.

Imagery. Cambridge: MIT Press, 1981, p.87-107. ENGLEBRETSEN, G. “Linear Diagrams for Syllogisms (with Relationals)”. Notre

Dame Journal of Formal Logic. v.33(1), p. 37-69, 1992. EUCLIDES The Thirteen Books of the Elements. Tradução: Sir Thomas L.

Heath. 2° ed, v. 1-111, Nova Iorque: Dover Publications, 1956. [EUCLIDES, Os Elementos, São Paulo: UNESP, 2009] EULER, L. Lettres à une Princesse d’ Allemagne. São Petersburgo: l’Academie

Imeriale des Sciences. FODOR, J. “Imagistic Representation” em BLOCK, N. Imagery. Cambridge: MIT

Press, 1981, p.63-85. FREGE, G. Begriffsschrift: eine der arithmetischen nachgebildete Formelsprache des reine Denkers. Halle: Louis Nebert, 1879. [FREGE, G. Conceitografia, São Paulo: Nau, 2019] FRIEDMAN, M. “Kant on geometry and spatial intuition”. Synthese. v.186, p. 231-

255, 2012. GARDNER, M. Logic Machines and Diagrams. Sussex: Harverster Press, 1958.

GOODMAN, N. Languages of Art: an approach to a theory of symbols.

Londres: Oxford University Press, 1968. [GOODMAN, N. Linguagens da Arte, Lisboa: Gradiva, 2006] GREAVES, M. The Philosophical Status of Diagrams. Stanford: CSLI Publications, 2002. GRIGNI, M; PAPADIAS, D; PAPADIMITRIOU, C. “Topological Inference” em International Joint Conference on Artificial Intelligence (IJCAI ’95), Cambridge: AAAI Press, p. 901-907, 1995. GURR, C; LEE, J; STENNING, K. “Theories of diagrammatic Reasoning: Distinguishing component problems”. Minds and Machines, v. 8, p. 533-557, 1998. HALIMI, B. “Diagrams as Sketches”. Synthese, v. 186(1), p. 387-409, 2012. HAMAMI, Y; MUMMA, J. “A Prolegomena to a Cognitive Investigation of Euclidian

Diagrammatic Reasoning”. Journal of Language, Logic and Information, v. 22(4), p. 421-448, 2013. HAMMER, E. “Reasoning with Sentences and Diagrams”. Notre Dame Journal

of Formal Logic, v. 35(1), p. 73-87, 1995a. HAMMER, E; SHIN, S. “Euler’s Visual Logic”. History and Philosophy of Logic,

v.19, p.1-29, 1998. HAREL, D. “On Visual Formalisms”. Communications of the ACM, v.31(5), p.514-530, 1988. HOWELL, R. “Ordinary Pictures, Mental Representations and logical forms”.

Synthese, v. 33, p. 149-174, 1976. JAMNIK, M. Mathematical Reasoning with Diagrams. Stanford: CSLI Publications, 2001. JAMNIK, M; BUNDY, A; GREEN, 1. “On Automating Diagrammatic Proofs of Arithmetic Arguments”. Journal of Logic, Language and Information, v.8(3), p.297-321, 1999. KANT, I. Critique of Pure Reason. Tradução: P. Guyer e A. Wood. Cambridge:

Cambridge University Press, 1998(1781); [KANT, I. Crítica da Razão Pura, Rio de Janeiro: Vozes, 2015] KAUFFMAN, L. Knots and Physics. Singapura: World Scientific, 1991. KOSSLYN, S. Image and Mind. Cambridge: Harvard University Press, 1980.

KOSSLYN, S. Image and Brain: the resolutions of the imagery debate. Cambridge: MIT Press, 1994. LAMBERT, J. H. Neues Organon. Berlim: Akademie Verlag, 1990(1764). LARKIN, J; SIMON, H. “Why a Diagram is (Sometimes) Worth 10000 Words”.

Cognitive Science, v.11, p.65-99, 1987. LEIBNIZ, G. New Essays Concerning Human Understanding. LaSalle(...): Open Court Publishing, 1949(1704). LEMON, O. “Comparing the Efficacy of Visual Languages” em BARKER-PLUMMER, D; BEAVER, D; VAN BENTHEM, J; SCOTTO DI LUZIO, P. Words, Proofs and Diagrams. Stanford: CSLI Publications, 2002, p.47-69. LEMON, O; DE RIKJE, M; SHIMOJIMA, A. “Efficacy of Diagrammatic Reasoning”. Journal of Logic, Language and Information. v. 8(3), p.265-271, 1999. LEMON, O; PRATT, I. “Spatial Logic and the Complexity of Diagrammatic

Reasoning”. Machine Graphics and Vision, v.6(1), p.89-108, 1997. LEMON, O; PRATT, I. “On the insufficiency of linear diagrams for syllogisms”.

Notre Dame Journal of Formal Logic, v. 39(4), p.573-580, 1998. MALINAS, G. “A Semantics for Pictures”. Canadian Journal of Philosophy, v.

21(3), p.275-298, 1991. MILLER, N. Euclid and His Twentieth Century Rivals: Diagrams in the Logic

of Euclidian Geometry. Stanford: CLSI Publications, 2007. MILLER, N. “Computational complexity of diagram satisfacton in Euclidian

Geometry”. Journal of Complexity, v.22, p.250-274, 2006. MORROW, G. Proclus: A commentary on the first book of Euclid’s Elements.

Princeton: Princeton University Press, 1970. NARAYANAN, N. “Take issue/forum: The imagery debate revisited”. Computational Intelligence, v.9(4), p.303-435, 1993. PASCH, M. Vorlesunger über neuere Geometrie. Leipzig: Teubner, 1882. PEACOCKE, C. “Depiction”. The Philosophical Review, v;96, p.383-410, 1987. PEIRCE, C.S. Collected Papers. Cambridge: Harvard University Press, 1933. PYLYSHYN, Z. “Imagery and Artificial Intelligence” em BLOCK, N (ed). Readings

in Philosophy of Psychology. Cambridge: Harvard University Press, v.2,

p.170-196, 1981. ROBERTS, D. The Existential Graphs of Charles S. Peirce. Haia: Mouton,

1973. RUSSELL, B. “Vagueness” em SLATER, J (ed). Essays on Language, Mind and

Matter: 1919-26 (The Collected Papers of Bertrand Russell. Londres: Unwin Hyman, p.145-154, 1923. SCHLIMM, D. “Pasch’s Philosophy of Mathematics”. Review of Symbolic Logic,

v.3(1), p.93-118, 2010. SHABEL, L. Mathematics in Kant’s Critical Philosophy: Reflections on Mathematical Practice. Nova Iorque: Routledge, 2003. SHEPARD, R; METZLER, J. “Mental rotation of three-dimensional objects”.

Science, v.171, p.701-703, 1971. SHIMOJIMA, A. On the Efficacy of Representation. Phd Thesis(...) - Indiana:

Indiana University, 1996a SHIMOJIMA, A. “Constraint-Preserving Representations” em MOSS, L; GINZBURG, J; DE RIJKE, M (eds). Logic, Language and Computation: Volume 2. Stanford: CSLI Publications, p.296-317, 1999. SHIN, S. The Logical Status of Diagrams. Cambridge: Cambridge University

Press, 1994. SHIN, S. The Iconic Logic of Peirce’s Graphs. Cambridge: MIT Press, 2003. SHIN, S. “The Mistery of Deduction and Diagrammatic Aspects of Representation”. Review of Philosophy and Psychology: Pictorial and Spatial Representation, v.6, p.49-67, 2015. SLOMAN, A. “Interaction between philosophy and AI: The role of intuition and

non-logical reasoning in intelligence” em Proceedings Second International Joint Conference on Artificial Intelligence. Los Altos: Morgan Kaufmann, 1971. SLOMAN, A. “Why we need many knowledge representation formalisms” em

BRAMER, M (ed).Research and Development in Expert Systems.Cambridge: Cambridge University Press, p.163-183, 1985. SLOMAN, A. “Musings on the roles of logical and nonlogical representations in

intelligence” em CHANDRASEKARAN, B; GLASGOW, J; HARI NARAYANAN, N (eds). Diagrammatic Reasoning: Cognitive and

Computational Perspectives. Cambridge: AAAI Press/MIT Press, 1995, p.7-32. (...) SOBER, E. “Mental Representations”. Synthese. v. 33, p.101-148, 1976.

SOWA, J. Conceptual Structures: Information Processing in Minf and Machine. Londres: Addison Wesley, 1984. STENNING, K. “Review of Das Spiel der Logik, by Lewis Carrol”. Journal of

Symbolic Logic, v. 64, p.1368-1370, 1999. STENNING, K; LEMON, O. “Aligning Logical and Psychological Perspectives on

Diagrammatic Reasoning”. Artificial Intelligence Review, v. 15(1-2), p.29- 62, 2001. (reimpresso em Thinking with Diagrams, Kluwer, 2001) TYE, M. The Imagery Debate. Cambridge: MIT Press, 1991. VENN, J. Symbolic Logic. Londres: Macmillan, 1881. WANG, D; LEE, J. “Visual Reasoning: its Formal Semantics and Applications”.

Journal of Visual Languages and Computing, v.4, p.327-356, 1993. WITTGENSTEIN, L. Tractatus Logico-Philosophicus. Tradução de B. PEARS

e B, MCGUINESS. Londres: Routledge, 1961(1921) [WITTGENSTEIN, L. Tractatus Logico-philosophicus, São Paulo: EDUSP, 2017] ZEMAN, J. The Graphical Logic of C S. Peirce. PHD Thesis (...). Chicago:

University of Chicago, 1964.

Obras Relevantes

BARWISE, J; HAMMER, E. “Diagrams and the Concept of a Logical System” em

GABBAY, D (ed). What is a Logical System?. Nova Iorque: Oxford University Press, 1994. HAMMER, E. Logic and Visual Information, Studies in Logic, Language and

computation. Stanford: CSLI Publications e FoLLI, 1995b. HAMMER, E. “Semantics for Existential Graphs”. Journal of Philosophical Logic. v. 27, p.489-503, 1998. HAMMER, E; SHIN, S. “Euler and the Role of Visualization in Logic” em

SELIGMAN, J; WESTERSTAHL, D (...)(eds). Logic, Language and Computation: Volume 1. Stanford CSLI Publications, p.271-286, 1996.

KNEALE, W; KNEALE, M. The Development of Logic. Oxford: Clarendon Press, 1962. [KNEALE, W; KNEALE, M. O Desenvolvimento da Lógica, Lisboa: Fundação Calouste Gulbenkian, 1962] LEMON, O. “Review of Logic and Visual Information by E. M. Hammmer”.

Journal of Logic, Language and Information, v.6(2), p.213-216, 1997. ROBERTS, D. “The Existential Graphs of Charles S. Peirce”. Computer and

Math. Applic., (23) (...), p.639-663, 1992. SHIMOJIMA, A. “Operational constraints in diagrammatic reasoning” em BARWISE, J; ALLWEIN, G (eds). Logical Reasoning with Diagrams. Nova Iorque: Orxord University Press, p.27-48, 1996b. SHIMOJIMA, A. “Reasoning with Diagrams and Geometrical Constraints” em

SELIGMAN, J; WESTERSTAHL, D (eds)(...). Logic, Language and Computation: Volume 1. Stanford: CSLI Publications, p.527-540, 1996c. SHIN, S. “A Situation-Theoretic Account of Valid Reasoning with Venn Diagrams”

em BARWISE, J; GAWRON, J; PLOTKIN, G; TUTIYA, S (eds). Situation Theory and its Applications: Volume 2. Stanford: CSLI Publications, p.581-605, 1991. SHIN, S. “Reconstituting Beta Graphs into a Efficacious System”. Journal of

Logic, Language, and Information, v.8, p.273-295, 1999. SHIN, S. “Reviving the Iconicity of Beta Graphs” em ANDERSON, M; CHENG,

P; HAARSLEV, V (eds). Theory and Application of Diagrams. Berlim: Springer-Verlag, p.58-73, 2000. SHIN, S. The Iconic Logic of Peirce’s Graphs. Cambridge: MIT Press, 2002a. SHIN, S. “Multiple Readings of Peirce’s Alpha Graphs” em ANDERSON, M;

MEYER, B; OLIVIER, P (eds). Diagrammatic Representation and Reasoning. Londres: Springer-Verlag, p. 297-314, 2002b. SOWA, J. Knowledge Representation: Logical, Philosophical, Computational Foundations. Belmont: Brooks/Cole, 2000. STENNING, K. Seeing Reason: image and language in learning to think.

Oxford: Oxford University Press, 2002. STENNING, K; OBERLANDER, J. “A Cognitive Theory of Graphical and Linguistic

Reasoning”. Cognitive science, v.19(1), p.97-140, 1995. TUFTE, E. The Visual Display of Quantitative Information. Connecticut:

Graphic Press, 1983. TUFTE, E. Envisioning Information. Connecticut: Graphics Press, 1990
