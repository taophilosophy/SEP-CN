<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15717786__logic-epistemic", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "logic-epistemic", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Lógica Epistêmica

(II) Lógica Epistêmica1

Título Original: Epistemic Logic Autores: Rasmus Rendsvig e John Symons

Tradução: Mateus Rui Revisão: Jaaziel de Carvalho Costa

Lógica Epistêmica é um subcampo da epistemologia preocupado com as abordagens lógicas para conhecimento, crença, e noções relacionadas. Embora qualquer lógica com uma interpretação epistêmica possa se chamar uma lógica epistêmica, o tipo mais difundido de lógicas epistêmicas em uso atualmente são as lógicas modais. Conhecimento e crenças são representados por meio dos operadores modais K e B, geralmente com um subscrito indicando o agente que sustenta a atitude. Fórmulas 𝐾𝑎𝜑e 𝐵𝑎𝜑são lidas como “o agente a sabe que fi” e “o agente a acredita que fi”, respectivamente. A lógica epistêmica per- mite a exploração formal de implicações de princípios epistêmicos. Por exemplo, a fórmula 𝐾𝑎𝜑→𝜑diz que o que é conhecido é verdadeiro, enquanto 𝐾𝑎𝜑→𝐾𝑎𝐾𝑎𝜑diz que aquilo que é conhecido é conhecido por ser conhecido. As semânticas da lógica epistêmica são tipicamente oferecidas em termos de mundos possíveis via modelos de Kripke, de modo que a fórmula 𝐾𝑎𝜑é lida como afirmando que 𝜑é verdadeira em todos os mundos em que o agente a considera epistemicamente possível, relativamente a sua informação atual. Os

1RENDSVIG, Rasmus; SYMONS, John. “Epistemic Logic”, In: ZALTA, E. N. (ed.). Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Edward N. Zalta (ed.), Dis- ponível em: <https://plato.stanford.edu/archives/sum2019/entries/logic-epistemic/>. Acesso em: 21 de mar. 2022. A seguir está a tradução da entrada sobre Lógica Epistêmica de Rasmus Rendsvig e John Symons na Stan- ford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em https: //plato.stanford.edu/archives/sum2019/entries/logic-epistemic/. Esta versão traduzida pode diferir da versão atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está locali- zada em <https://plato.stanford.edu/entries/logic-epistemic/>. Gostaríamos de agradecer aos editores da Stanford Encyclopedia of Philosophy, principalmente o Prof. Dr. Edward Zalta, por concederem permissão para traduzir e publicar esta entrada.

problemas centrais que têm preocupado os lógicos epistêmicos incluem por exemplo, deter- minar quais princípios epistêmicos são mais apropriados para caracterizar conhecimento e crença, as relações lógicas entre diferentes concepções de conhecimento e crença, e as ca- racterísticas epistêmicas de grupos de agentes. Para além da filosofia propriamente, a lógica epistêmica desenvolve-se nas ciências da computação, economia e campos relacionados.

1. Introdução

Os textos aristotélicos estabelecem a base para discussões da lógica do conhecimento e crença, particularmente De Sophisiticis Elenchis, assim como em Prior e Posterior Analytics. Enquanto Aristóteles se dedicou aos quatro modos aléticos — possibilidade, necessidade, impossibilidade, e contingência — Buridan, Pseudo Scotus, Ockham e Ralph Strode ajuda- ram a estender os insights de Aristóteles para temas e problemas epistêmicos (Boh 1993; Knuuttila 1993). Durante esse período, Pseudo-Scot e Guilherme de Ockham complementa- ram os estudos de Aristóteles de atos mentais da cognição e volição (ver Boh, 1993, p. 130)). Os estudos de Ivan Boh, sobre a história das investigações nos séculos quatorze e quinze sobre lógica epistêmica, proporcionam uma excelente cobertura do tópico, principalmente sua obra Epistemic Logic in the Later Middle Ages (1993).

De acordo com Boh, o filósofo inglês Ralph Strode formulou um sistema amplamente geral das regras epistêmicas proposicionais em seu influente livro de 1387, Consequences (Boh 1993, p. 135). A apresentação de Strode foi desenvolvida sobre os trabalhos lógicos de Ockham e Burley. Problemas de lógica epistêmica também foram discutidos entre os anos de 1330 e 1360 pelos conhecidos Calculadores de Oxford, mais proeminentemente por William Heytesbury e Richard Kilvington. No século quinze, Paulo de Veneza e outros filósofos italianos também se engajaram em sofisticadas reflexões sobre a relação entre conhecimento, verdade e ontologia.

Discussões de lógica epistêmica do período medieval compartilham conjuntos similares de suposições fundacionais com as discussões contemporâneas. De modo mais importante, filósofos medievais exploraram a conexão entre conhecimento e veracidade: se sei que p, então p é verdadeira. Além disso, muitas das discussões medievais iniciam com uma suposição similar as observações de G.E. Moore, de que um agente epistêmico não pode coerentemente asserir “p, mas eu não acredito (sei) que p”. Sentenças com essa forma são geralmente referidas como sentenças mooreanas.

Tratamentos modernos da lógica do conhecimento e crença cresceram a partir do traba- lho de filósofos e lógicos escritos entre os anos de 1948 e a década de 1950. Rudolf Carnap, Jerzy Łoś, Arthur Prior, Nicholas Rescher, G.H. von Wright, entre outros reconheceram que nosso discurso sobre conhecimento e crença admite um tratamento axiomático-dedutivo. Entre os muitos artigos importantes que surgiram na década de 1950, o trabalho pioneiro de von Wright (1951) é amplamente reconhecido como tendo iniciado o estudo formal da ló- gica epistêmica tal como conhecemos hoje. Os insights de von Wright foram estendidos por Jaakko Hintikka em seu livro Knowledge and Belief: An Introduction to the Logic of the Two Notions (1962). Hintikka proporcionou um modo de interpretar conceitos epistêmicos em termos de uma semântica de mundos possíveis, e sua obra tem sido utilizada como texto fundacional para o estudo de lógica epistêmica desde então.

Nas décadas de 1980 e 1990, lógicos epistêmicos se preocuparam com as proprieda- des lógicas de sistemas que contenham grupos de conhecedores, e posteriormente com as características epistêmicas dos chamados contextos “multimodais”. Desde a década de 1990, o trabalho em lógica epistêmica dinâmica 2 tem estendido o trabalho em lógica epistê- mica tradicional ao modelar o processo dinâmico de aquisição de conhecimento e revisão de crença. Nas últimas duas décadas, a lógica epistêmica tem se comprometido com um amplo conjunto de abordagens formais para o estudo interdisciplinar de conhecimento e crença.

O interesse em lógica epistêmica se estendeu para além dos filósofos. As décadas recentes têm visto uma grande troca interdisciplinar na lógica epistêmica com economistas e cientistas da computação, desenvolvendo ativamente o campo em conjunto com lógicos e filósofos. Em 1995, dois importantes livros sinalizaram a fértil interação entre a ciência da computação e a lógica epistêmica: Fagin, Halpern, Moses e Vardi (1995) e Meyer e van der Hoek (1995). O trabalho feito por cientistas da computação tornou-se cada vez mais central para a lógica epistêmica nos anos seguintes.

Entre os filósofos, existe uma crescente atenção na interação entre essas abordagens formais e os problemas epistemológicos tradicionais (ver, por exemplo van Benthem (2006); Hendricks & Symons (2006); Stalnaker (2006); Holliday (2018)).

Existem diversos livros introdutórios de lógica epistêmica, por exemplo van Benthem (2011); Ditmarsch, Hoek e Kooi (2007); Ditmarsch et al. (2015); Gochet e Gribomont (2006); Meyer (2001) e Lenzen (1980) proporcionam uma visão geral dos desenvolvimentos recen- tes.

2N.T.: <https://plato.stanford.edu/entries/dynamic-epistemic/>

2. A Abordagem Modal para Conhecimento

Até bem recentemente, a lógica epistêmica concentrava-se quase que exclusivamente no conhecimento proposicional. No caso de conhecimento proposicional, um agente, ou grupo de agentes, sustenta a atitude proposicional de saber direcionada a uma proposi- ção. Por exemplo, quando alguém diz: “Zoe sabe que há uma galinha no quintal”, ele está afirmando que Zoe é a agente que sustenta a atitude proposicional saber direcionada à pro- posição expressa pela sentença do português “há uma galinha no quintal”. Agora imagine que Zoe não sabe se há uma galinha no quintal. Por exemplo, pode ser o caso que ela não tenha acesso a informação sobre se há ou não uma galinha no quintal. Nesse caso, sua falta de informação significa que ela irá considerar dois cenários como possíveis, um em que há uma galinha no quintal, e outro em que não há.

Talvez ela possua alguma decisão prática que envolva não somente galinhas, mas tam- bém a presença de cães bravos no quintal. Ela pode querer alimentar as galinhas, mas irá fazer isso somente se não houver nenhum cachorro no quintal. Se ela não souber se existe ou não um cachorro no quintal, o número de cenários que ela deve considerar em sua delibe- ração cresce para quatro. Obviamente, alguém precisa considerar alternativas epistêmicas quando não possui informação completa sobre as situações que são relevantes para sua decisão. Como veremos abaixo, a semântica de mundos possíveis tem proporcionado um arcabouço útil para o entendimento sobre a maneira na qual os agentes podem raciocinar sobre alternativas epistêmicas.

Enquanto lógicos epistêmicos concentraram-se tradicionalmente em saber que, pode- mos encontrar uma gama de outros usos de conhecimento na linguagem natural. Como apontou Wang (2015), as expressões saber como, saber o que, saber por que são muito comuns, aparecendo, na linguagem falada e escrita, tão frequentemente quanto (algumas vezes mais frequente) o saber que. Recentemente, lógicas epistêmicas não-padrão para tais expressões têm sido desenvolvidas, apesar de construções para saber quem já estarem presentes em Knowledge and Belief (1962) de Hintikka (ver também Boër & Lycan (1986); e Rendsvig (2012)). Assim, para além do conhecimento proposicional, a lógica epistêmica também sugere modos de sistematizar a lógica de perguntas e respostas (Brendan sabe por que o cachorro latiu). Ela também proporciona insights sobre a relação entre múltiplos modos de identificação (Zoe sabe que esse homem é o presidente). Aqui, pode-se dizer que a agente sabe um fato relacionando múltiplos modos de identificação na medida em que

ela identifica corretamente o presidente, aquele que ela pode reconhecer de matérias nos jornais como o homem que ela vê parado em sua frente, quem ela identifica como um objeto em seu campo visual (Hintikka & Symons 2003). A lógica epistêmica também pode propor- cionar insights sobre questões do “saber-como” processual (Brendan sabe como trocar um fusível). Por exemplo, saber como fazer 𝜑pode ser entendido como sendo equivalente à afirmação de que existe um modo tal que um agente sabe que este é o modo de assegurar que 𝜑(ver Wang (2015), (2018)). O trabalho relativo à justificação do conhecimento tem sido feito a partir das combinações de lógica da justificação com lógica epistêmica (ver, por exemplo Artemov & Nogina (2005); Renne (2008)). Existem trabalhos em andamento sobre esse e outros tópicos, e novos desenvolvimentos estão surgindo constantemente.

2.1 A Linguagem Formal da Lógica Epistêmica

O trabalho recente em lógica epistêmica repousa-se sobre uma concepção modal do co- nhecimento. Para ser claro sobre o papel da modalidade na lógica epistêmica será útil intro- duzir elementos básicos do formalismo moderno. Por razões de simplicidade, começaremos com o caso de conhecimento e crença para um único agente, adiando as considerações de múltiplos agentes para a seção 3.

Um protótipo de linguagem para lógica epistêmica é dado primeiramente fixando o con- junto de variáveis proposicionais 𝑝1, 𝑝2, .... Em aplicações da lógica epistêmica, variáveis proposicionais recebem interpretações específicas: por exemplo, 𝑝1 poderia representar a proposição “há uma galinha no quintal” e 𝑝2 a proposição “há um cachorro no quintal”, etc. As variáveis proposicionais representam proposições que são representadas sem um deta- lhamento mais fino na linguagem formal. Desse modo, elas são geralmente referidas como proposições atômicas, ou simplesmente átomos. Denotaremos Átomo o conjunto de propo- sições atômicas.

Além das proposições atômicas, a lógica epistêmica suplementa a linguagem da lógica proposicional com o operador modal 𝐾𝑎para conhecimento, e 𝐵𝑎para crença.

𝐾𝑎𝜑lê-se “O agente a sabe que 𝜑”

e similarmente

𝐵𝑎𝜑lê-se “O agente a acredita que 𝜑”

Em muitas publicações recentes em lógica epistêmica, o conjunto completo de fórmulas da linguagem é dado utilizando o assim chamado Formalismo de Backus-Naur. Esta é sim- plesmente uma notação técnica derivada da ciência da computação que proporciona uma definição recursiva de fórmulas julgadas gramaticalmente “corretas”, isto é, o conjunto de fórmulas bem formadas:

𝜑∶= 𝑝| ¬𝜑| (𝜑∧𝜑) | 𝐾𝑎𝜑| 𝐵𝑎𝜑, para 𝑝∈́ 𝐴𝑡𝑜𝑚𝑜

Deve-se notar que a letra grega 𝜑representa a categoria sintática da fórmula. Assim, essa definição diz: um átomo 𝑝é uma fórmula; ¬𝜑é uma fórmula, se 𝜑é uma fórmula (leia ¬ como ‘não é o caso que’); (𝜑∧𝜑) é uma fórmula sempre que qualquer duas fórmulas são conectadas pelo símbolo ∧(leia ∧como ‘e’); e 𝐾𝑎𝜑e 𝐵𝑎𝜑são fórmulas sempre que 𝜑for uma fórmula (as leituras foram indicadas acima). Note que em uma especificação recursiva não−𝐵𝑁𝐹da linguagem, a variável grega 𝜑seria usada como uma metavariável variando sobre outras fórmulas, e normalmente alguém afirmaria a cláusula para conjunções como: (𝜑∧𝜓) é uma fórmula sempre que 𝜑e 𝜓são fórmulas. Mas a BNF nos permite usar apenas 𝜑para conseguir o mesmo efeito.

Chamaremos essa linguagem básica, que inclui ambos operadores de Conhecimento e Crença, de ℒ𝐾𝐵. Como na lógica proposicional, conectivos adicionais são definidos a partir de ¬ e ∧: a notação típica é ‘∨’ para ‘ou’, ‘→’ para ‘se ..., então...’ e ‘↔’ para ‘... se, e somente se,...’. Tipicamente, ⊤(top) e ⊥(bottom) também são usados para denotar proposições sempre verdadeiras e proposições sempre falsas, respectivamente.

Como veremos abaixo, 𝐾𝑎𝜑é lido como afirmando que 𝜑é o caso em todos os mundos acessíveis para a. Nesse sentido, K pode ser tomado como se comportando de modo seme- lhante ao operador ‘box’, □, geralmente utilizado para denotar necessidade. Ao avaliar 𝐾𝑎𝜑 em um mundo possível w, alguém está de fato avaliando uma quantificação universal sobre todos os mundos acessíveis de w. O quantificador universal ∀na lógica de primeira ordem, possui um quantificador existencial ∃como seu dual: isso significa que os quantificadores são mutuamente definíveis ao tomar ∀como primitivo e definir ∃𝑥𝜑como abreviação de ¬∀𝑥¬𝜑, ou ao tomar ∃como primitivo e definir ∀𝑥𝜑como ¬∃𝑥¬𝜑. No caso de 𝐾𝑎, nota- se que a fórmula ¬𝐾𝑎¬𝜑forma uma quantificação existencial: ela diz que existe um mundo acessível que satisfaz 𝜑. Na literatura, o operador dual para 𝐾𝑎é geralmente introduzido. A notação típica para ¬𝐾𝑎¬ inclui ⟨𝐾𝑎⟩e b 𝐾𝑎. Essa notação imita a forma diamante 3,

que é o operador dual padrão para o box □, o que por sua vez é a notação padrão para o operador modal de quantificação universal (ver o verbete sobre lógica modal)3).

Linguagens mais expressivas na lógica epistêmica envolvem a adição de operadores para várias noções de conhecimento de grupos (ver seção 3). Por exemplo, como discutire- mos abaixo, o operador de conhecimento comum e os chamados operadores dinâmicos são acréscimos importantes na linguagem da lógica epistêmica. Operadores dinâmicos podem indicar, por exemplo, o pronunciamento público sincero de que 𝜑: [𝜑!]. A fórmula [𝜑!]𝜓é lida como “se 𝜑é um pronunciamento sincero para todos, então, após o pronunciamento, é o caso que 𝜓”. A questão sobre quais tipos de poderes expressivos são adicionados com o acréscimo de operadores é um tópico de pesquisa que vem sendo ativamente investigado na lógica epistêmica dinâmica4. Deste modo, adicionar [𝜑!] por si mesmo a ℒ𝐾𝐵, por exemplo, não adiciona poder expressivo. Contudo, isso ocorre em uma linguagem que também inclui conhecimento comum.

2.2 Atitudes de Ordem Superior

Por exemplo, note que 𝐾𝑎𝐾𝑎𝑝é uma fórmula em uma linguagem que já introduzimos anteriormente. Ela afirma que o agente 𝑎sabe que o agente 𝑎sabe que 𝑝é o caso. Fórmu- las desse tipo, com operadores epistêmicos aninhados, expressam uma atitude de ordem superior: uma atitude sobre a atitude de algum agente.

Atitudes de ordem superior é tema recorrente na lógica epistêmica. As famosas sen- tenças de Moore, por exemplo 𝐵𝑎(𝑝∧𝐵𝑎¬𝑝), expressam uma atitude de ordem superior. Assim fazem muitos dos princípios epistêmicos discutidos na literatura abaixo. Considere o seguinte proeminente princípio epistêmico envolvendo conhecimento de ordem superior: 𝐾𝑎𝜑→𝐾𝑎𝐾𝑎𝜑. É razoável exigir que o conhecimento satisfaça esse esquema, isto é, que se alguém sabe que 𝜑, então ele sabe que sabe que 𝜑? Em parte, podemos hesitar antes de aceitar esse princípio em virtude da atitude de ordem superior envolvida. Essa é uma questão ainda em discussão na lógica epistêmica e na epistemologia.

3N.T.: <https://plato.stanford.edu/entries/logic-modal/> 4N.T.: <https://plato.stanford.edu/entries/dynamic-epistemic/>

2.3 O Princípio de Partição e a Semântica Modal

As semânticas da linguagem formal introduzidas acima são geralmente apresentadas em termos dos chamados mundos possíveis. Na lógica epistêmica, mundos possíveis são interpretados como alternativas epistêmicas. Hintikka(1962) foi o primeiro a articular ex- plicitamente tal abordagem. Temos outra característica central de sua abordagem para a epistemologia que continua auxiliando novos desenvolvimentos hoje, que pode ser descrita, resumidamente5, da seguinte maneira:

Princípio de Partição: Qualquer atitude proposicional particiona o conjunto de mundos possíveis entre aqueles que estão em acordo com a atitude e aqueles que não estão.

O princípio de partição pode ser utilizado para proporcionar uma semântica para o ope- rador de conhecimento. Informalmente,

𝐾𝑎𝜑é verdadeira no mundo 𝑤se, e somente se, 𝜑é verdadeira em todo mundo 𝑤′ compatível com o que 𝑎sabe em 𝑤.

Aqui, o agente 𝑎sabe que 𝜑somente no caso em que o agente possui informação que elimine toda possibilidade de erro e todo caso em que ¬𝜑.

5Em 1969, Hintikka escreveu:

Minha suposição básica (ligeiramente simplificada) é de que a atribuição de qualquer atitude proposicional à pessoa em questão envolve a divisão de todos os mundos possíveis (mais precisamente, todos os mundos nos quais podemos distinguir a parte da linguagem que usamos ao fazer a atribuição) em duas classes: os mundos possíveis que estão de acordo com a atitude em questão, e aqueles mundos que são incompatíveis com ela (p. 25). (Tradução nossa)

Uma visão similar foi defendida através de sua autoria, repercutida em 2007:

Em uma perspectiva puramente lógica, o conceito de conhecimento envolve uma dicotomia do espaço de todos cenários possíveis entre aqueles que são compatíveis com o que eu sei, e aqueles que são incompatíveis com meu conhecimento. Essa observação é tudo que precisa- mos para a maioria da lógica epistêmica (p. 15). (Tradução nossa)

2.4 Modelos de Kripke e a Interpretação da Indistinguibilidade do Conheci- mento

Desde a década de 1960, os modelos de Kripke, definidos abaixo, serviram como base para a maioria das semânticas amplamente utilizadas, em todas variedades de lógica modal. O uso dos modelos de Kripke na representação de conceitos epistêmicos envolve tomar uma posição filosófica no que diz respeito a tais conceitos. Uma interpretação bem compartilhada, principalmente em teorias econômicas e da ciência da computação, entende conhecimento em termos de indistinguibilidade informacional entre mundos possíveis. O que iremos tratar aqui como a interpretação da indistinguibilidade remete, pelo menos, a Lehmann (1984).

Como a interpretação da indistinguibilidade é sobre conhecimento, mas não sobre crença, trabalharemos com uma linguagem sem operador de crença. Assim, seja a linguagem ℒ𝐾 dada por meio do formalismo de Backus-Naur

𝜑∶= 𝑝| ¬𝜑| (𝜑∧𝜑) | 𝐾𝑎𝜑para 𝑝∈Átomo.

Como veremos, a interpretação da indistinguibilidade envolve exigências muito rigoro- sas para algo ser qualificado como conhecimento. Nós a introduziremos aqui por razões pedagógicas, apresentando os detalhes formais da interpretação para introduzir e explicar posteriormente posições relativamente menos extremas.

Considere novamente o caso de Zoe, a galinha e o cachorro. O exemplo envolve duas proposições, as quais iremos identificar com átomos formais:

𝑝é lida como “há uma galinha no quintal”

e

𝑞é lida como “há um cachorro no quintal”.

Vale a pena enfatizar que, para os propósitos de nossa formalização nesse cenário, es- sas são as únicas proposições que nos interessa. Iremos restringir nossa atenção ao Átomo = {𝑝, 𝑞}. Em apresentações recentes de lógica epistêmica, e em muito da lógica epistêmica padrão atual, todos os átomos de interesse são incluídos desde o início. Obviamente, esse é um cenário idealizado. É importante notar o que essa abordagem deixa de fora. Conside- rações que não são capturadas dessa forma inclui o surgimento de novos átomos; a ideia

de que outras proposições atômicas podem ser introduzidas em algum estado futuro, por exemplo, via algum processo de aprendizagem, ou a questão da consciência das proposi- ções do agente; o cenário no qual o agente pode estar temporariamente inconsciente de algum átomo devido a um fator psicológico ou outro fator (ver seção 4 sobre a assim cha- mada consciência lógica). Por enquanto, o ponto central é que a lógica epistêmica padrão começa com a suposição de que o conjunto Átomo esgota o espaço de proposições para o agente.

Com dois átomos, existem quatro diferentes maneiras consistentes para o mundo ser. Podemos retratá-los por caixas:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

As quatro caixas podem ser formalmente representadas pelo conjunto 𝑊= {𝑤1, 𝑤2, 𝑤3, 𝑤4}, tipicamente chamado de conjunto de mundos possíveis. Cada mundo é ainda rotulado com os átomos verdadeiros naquele mundo. Eles são rotulados por meio da função V, a valo- ração. A valoração especifica quais átomos são verdadeiros em cada mundo da seguinte maneira: dado um átomo p, 𝑉(𝑝) é o subconjunto de mundos em que p é verdadeira 6. Que 𝑤1 seja rotulado com 𝑝e 𝑞, significa que 𝑤1 ∈𝑉(𝑝) e 𝑤1 ∈𝑉(𝑞). Na ilustração, 𝑉(𝑝) = {𝑤1, 𝑤2} e 𝑉(𝑞) = {𝑤1, 𝑤3}.

Para fins de apresentação, vamos assumir que realmente há uma galinha no quintal, mas não um cachorro. Então 𝑤2 representará o mundo atual do modelo. Nas ilustrações, o mundo atual geralmente é destacado:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

6Na literatura, a valoração é algumas vezes definida ao contrário, ou seja, definida não como atribuindo a cada átomo um conjunto de mundos, mas atribuindo a cada mundo um conjunto de átomos. No exemplo, olharíamos para 𝑉(𝑤1) como a valoração do mundo, ao invés de 𝑉(𝑝) como a valoração do átomo. 𝑉(𝑤1) seria {𝑝, 𝑞}. Ambas as abordagens são equivalentes. A segunda alternativa utilizada, por exemplo no verbete sobre lógica modal, é deixar a valoração como sendo uma função a partir do conjunto de pares de mundos e átomos 𝑊× Átomo para o conjunto de valores de verdade, verdadeiro e falso, {𝑇, 𝐹}. Então 𝑉(𝑤1, 𝑝) = 𝑇enquanto 𝑉(𝑤2, 𝑞) = 𝐹. Novamente, essa abordagem é equivalente a utilizada aqui.

Agora vamos assumir que a galinha esteja sempre cacarejando, mas o cachorro nunca late, e que, embora Zoe tenha uma audição apurada, ela não consegue ver o quintal. Então existem alguns mundos possíveis que Zoe não é capaz de distinguir: possíveis modos como as coisas podem ser, dos quais ela não pode distinguir. Por exemplo, estando em um mundo com somente a galinha (𝑝, ¬𝑞), Zoe não pode dizer se ela está em um mundo com ambos, galinha e cachorro (𝑝, 𝑞): sua situação é tal que Zoe está consciente de dois modos como as coisas poderiam ser, mas sua informação não lhe permite eliminar nenhuma delas.

Para ilustrar que um mundo possível não pode ser distinguido de outro, uma seta é tipicamente desenhada do primeiro para o segundo:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

Aqui, as setas representam relações binárias sobre mundos possíveis. Geralmente, na lógica modal isso é referido como relação de acessibilidade. Sob a interpretação da indis- tinguibilidade da lógica epistêmica, isso é algumas vezes chamado de relação de indistin- guibilidade. Formalmente, denotamos a relação 𝑅𝑎com o subscrito mostrando a relação pertencente ao agente 𝑎. A relação é um subconjunto do conjunto de pares ordenados de mundos possíveis, {(𝑤, 𝑤′) ∶𝑤, 𝑤′ ∈𝑊}. Um mundo 𝑤“aponta” para outro 𝑤′ se (𝑤, 𝑤′) ∈𝑅𝑎. Nesse caso, 𝑤′ é dito como sendo acessível (indistinguível) a partir de 𝑤. Na literatura, isso é geralmente escrito como 𝑤𝑅𝑎𝑤′, ou 𝑅𝑎𝑤𝑤′. A notação ‘𝑤′ ∈𝑅𝑎(𝑤)’ é também comum: o conjunto 𝑅𝑎(𝑤) é então o conjunto de mundos acessíveis a partir de 𝑤, isto é,

𝑅𝑎(𝑤) ∶= {𝑤′ ∈𝑊∶(𝑤, 𝑤′) ∈𝑅𝑎}

. Uma nota final: o conjunto {(𝑤, 𝑤′) ∶𝑤, 𝑤′ ∈𝑊} é geralmente escrito 𝑊× 𝑊, o produto cartesiano de 𝑊com ele mesmo.

Para 𝑅𝑎representar fielmente a relação de indistinguibilidade, quais mundos devem se relacionar? Por exemplo, se Zoe está imersa em 𝑤1, ela poderia dizer que não está em 𝑤2? Não: a relação de indistinguibilidade é simétrica se a pessoa não é capaz de afirmar 𝑎a partir de 𝑏, e nem pode afirmar 𝑏a partir de 𝑎. Uma relação simétrica é tipicamente desenhada omitindo a ponta da seta, ou colocando ela em ambas as direções:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

Quais dos mundos restantes são indistinguíveis? Dado que a galinha está sempre caca- rejando, Zoe tem a informação que lhe permite distinguir 𝑤1 e 𝑤2, de 𝑤3 e 𝑤4, e vice versa, ou seja, simetria. Desse modo, sem seta entre eles. Os mundos 𝑤3 e 𝑤4 são indistinguíveis. Isso nos gera a seguinte representação:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

Uma vez que nenhuma informação permitirá que Zoe distingua algo de si mesma, qualquer mundo possível está assim relacionado a si mesmo. A relação de indistinguibilidade é refle- xiva:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

A interpretação padrão do exemplo de Zoe, em termos de mundos possíveis, agora está completa. Antes de nos direcionar para a apresentação geral da interpretação da indistin- guibilidade, vamos olhar para o que Zoe sabe.

Recordemos a semântica modal informal do operador de conhecimento visto acima:

𝐾𝑎𝜑é verdadeira em um mundo 𝑤se, e somente se, 𝜑é verdadeira em todo mundo 𝑤′ compatível com a informação que 𝑎possui em 𝑤.

Para conduzir uma definição formal, tome ‘𝑤⊧𝜑’ como significando que 𝜑é verdadeira no mundo 𝑤. Assim, podemos definir a verdade de 𝐾𝑎𝜑em 𝑤por

𝑤⊧𝐾𝑎𝜑sse 𝑤′ ⊧𝜑para todo 𝑤′ tal que 𝑤𝑅𝑎𝑤′.

Essa definição afirma que 𝑎sabe 𝜑em um mundo 𝑤se, e somente se, 𝜑é o caso em todos os mundos 𝑤′ em que 𝑎não pode distinguir de 𝑤.

Assim, onde isso leva Zoe? Primeiramente, a definição nos permite avaliar seu conhe- cimento em cada um dos mundos, mas vendo que 𝑤2 é o mundo atual, esse é o mundo que nos interessa. Aqui estão alguns exemplos do que podemos dizer do conhecimento de Zoe em 𝑤2:

1. 𝑤2 ⊧𝐾𝑎𝑝. Zoe sabe que a galinha está no quintal, pois todos os mundos indistin- guíveis de 𝑤2, que seriam 𝑤1 e 𝑤2, tornam 𝑝verdadeira.

2. 𝑤2 ⊧¬𝐾𝑎𝑞. Zoe não sabe que o cachorro está no jardim, pois um dos mundos indistinguíveis, o próprio 𝑤2, torna 𝑞falsa.

3. 𝑤2 ⊧𝐾𝑎𝐾𝑎𝑝. Zoe sabe que ela sabe que 𝑝, pois a) 𝑤2 ⊧𝐾𝑎𝑝(cf. 1.) e b) 𝑤1 ⊧𝐾𝑎𝑝.

4. 𝑤2 ⊧𝐾𝑎¬𝐾𝑎𝑞. Zoe sabe que ela não sabe que 𝑞, pois a) 𝑤2 ⊧¬𝐾𝑎𝑞(cf. 2.) e b) 𝑤1 ⊧¬𝐾𝑎𝑞.

Poderíamos dizer muito mais sobre o conhecimento de Zoe: toda fórmula da linguagem epistêmica sem operadores de crença pode ser avaliada no modelo. E assim, representar toda informação de ordem superior de Zoe sobre seu próprio conhecimento, dos quais os pontos 3. e 4. são os primeiros exemplos.

Um último ingrediente é exigido antes de apresentar a interpretação da indistinguibili- dade em sua forma completa. No exemplo anterior, vimos que a relação de indistinguibili- dade era ambos: simétrica e reflexiva. Formalmente, tais propriedades podem ser definidas da seguinte maneira:

Definição: Uma relação binária 𝑅⊆𝑊× 𝑊é a. reflexiva sse para todo 𝑤∈𝑊, 𝑤𝑅𝑤 b. simétrica sse para todo 𝑤, 𝑤′ ∈𝑊, se 𝑤𝑅𝑤′, então 𝑤′𝑅𝑤.

O ingrediente perdido é, então, a propriedade relacional de transitividade. ‘Menor que’ é um exemplo de propriedade transitiva: seja 𝑥menor do que 𝑦, e seja 𝑦menor do que 𝑧, então, 𝑥deve ser menor do que 𝑧. Assim, dados 𝑤1, 𝑤2 e 𝑤3, se a relação 𝑅se mantém entre 𝑤1 e 𝑤2, e entre 𝑤2 e 𝑤3, então a seta entre 𝑤1 e 𝑤3 é consequência da exigência de que a relação seja transitiva:

implica

𝑤1 𝑤2 𝑤3 assume assume

Formalmente, a transitividade é definida do seguinte modo:

Definição: A relação binária 𝑅⊆𝑊× 𝑊é transitiva sse para todo 𝑤, 𝑤′, 𝑤″ ∈𝑊, se 𝑤𝑅𝑤′ e 𝑤′𝑅𝑤″, então 𝑤𝑅𝑤″.

Uma relação que é reflexiva, simétrica e transitiva, é chamada de relação de equivalência.

Com todos os componentes no lugar, vamos agora definir o modelo de Kripke:

Definição: Um modelo de Kripke para ℒ𝐾é uma tupla 𝑀= (𝑊, 𝑅, 𝑉) onde

• 𝑊é um conjunto não vazio de mundos possíveis,

• 𝑅é uma relação binária sobre 𝑊, e

• 𝑉: Àtomo⟶𝒫(𝑊) é uma valoração

Na definição, ‘𝒫(𝑊)’ denota o conjunto potência de 𝑊: consiste em todos subconjunto de 𝑊. Assim, 𝑉(𝑝), a valoração do átomo 𝑝no modelo 𝑀, é algum subconjunto de mundos possíveis: aqueles onde 𝑝é verdadeiro. Nessa definição geral, 𝑅pode ser qualquer relação sobre 𝑊.

Para especificar qual mundo é o atual, um último parâmetro é acrescentado ao modelo. Quando o mundo atual é especificado, o modelo de Kripke é comumente chamado desta- cado:

Definição: Um modelo de Kripke destacado [pointed Kripke model] para ℒ𝐾é um par (𝑀, 𝑤) onde

• 𝑀= (𝑊, 𝑅, 𝑉) é um modelo de Kripke, e

• 𝑤∈𝑊

Finalmente podemos definir formalmente a semântica que foi vagamente exposta acima. Isso é feito ao definir a relação entre modelos de Kripke destacados e as fórmulas da lingua- gem formal. A relação é denotada por ‘⊧’, e é geralmente chamada de relação de satisfação.

A definição se segue da seguinte maneira:

Definição: Seja 𝑀= (𝑊, 𝑅𝑎, 𝑉) um modelo de Kripke para ℒ𝐾, e seja (𝑀, 𝑤) um modelo de Kripke destacado. Então, para todo 𝑝∈́ 𝐴𝑡𝑜𝑚𝑜, e para todo 𝜑, 𝜓∈ℒ𝐾

sse 𝑤∈𝑉(𝑝) sse não (𝑀, 𝑤) ⊧𝜑 sse (𝑀, 𝑤) ⊧𝜑e (𝑀, 𝑤) ⊧𝜓 sse (𝑀, 𝑤′) ⊧𝜑para todo 𝑤′ ∈𝑊tal que 𝑤𝑅𝑎𝑤′

(𝑀, 𝑤) ⊧𝑝 (𝑀, 𝑤) ⊧¬𝜑 (𝑀, 𝑤) ⊧(𝜑∧𝜓) (𝑀, 𝑤) ⊧𝐾𝑎𝜑

A fórmula 𝜑é satisfeita no modelo destacado (𝑀, 𝑤) sse (𝑀, 𝑤) ⊧𝜑.

Na íntegra, a interpretação da indistinguibilidade sustenta que para 𝐾𝑎capturar conheci- mento, a relação 𝑅𝑎deve ser uma relação de equivalência. Um modelo de Kripke des- tacado no qual isso é satisfeito é geralmente referido como um estado epistêmico. Em estados epistêmicos, a relação é denotada por um til com subscrito: ∼𝑎.

Dado os modelos de Kripke destacados e a interpretação da indistinguibilidade, temos uma especificação semântica de um conceito de conhecimento. Com essa abordagem, po- demos construir modelos de situações envolvendo conhecimento, tal como fizemos com o exemplo de Zoe e suas galinhas. Podemos usar esses modelos para determinar o que o agente sabe e o que ele não sabe. Também temos fundamentos formais em mãos para começar a formular questões sobre como o conhecimento, ou incerteza, do agente se de- senvolve quando ele recebe novas informações, tópico estudado em lógica epistêmica dinâ- mica7.

Também podemos fazer perguntas mais gerais sobre o conceito de conhecimento mo- delado utilizando os modelos de Kripke destacados com relações de indistinguibilidade: ao invés de olhar para o modelo particular no momento e perguntar quais fórmulas o modelo torna verdadeira, podemos perguntar com quais princípios gerais todos esses modelos con- cordam.

7<https://plato.stanford.edu/entries/dynamic-epistemic/>

2.5 Princípios Epistemológicos na Lógica Epistêmica

Decidir sobre a representação formal correta do conhecimento envolve refletir cuida- dosamente sobre os princípios epistemológicos com os quais alguém se compromete. Um exemplo incontroverso de tal princípio, que a maioria dos filósofos aceitaria, é o de veridica- lidade:

Se uma proposição é conhecida, então ela é verdadeira

𝐾𝑎𝜑→𝜑

Em um contexto formal, esse princípio pode ser entendido como dizendo que se 𝜑é conhe- cida, então ela deve sempre ser satisfeita em algum modelo. Se acontecesse de alguém escolher modelos que falsifiquem o princípio de veridicalidade, então a maioria dos filósofos simplesmente condenaria tais modelos como inaceitáveis.

Retornando aos modelos de Kripke destacados, podemos agora perguntar com quais princípios tais modelos estão comprometidos. Para começar a responder tal questão, preci- samos compreender a característica mais geral de nosso formalismo. A estratégia na lógica modal em geral (ver Blackburn, de Rijke, & Venema 2001) é abstrair qualquer caracterís- tica contingente de um dado modelo. Características contingentes incluiriam, por exemplo o número específico de mundos em consideração, a valoração específica dos átomos, e a es- colha de um mundo atual. Nesse caso, as únicas características que não são contingentes são aquelas exigidas pela definição geral de modelo de Kripke destacado.

Para abstrair adequadamente, tome um modelo de Kripke destacado (𝑀, 𝑤) = (𝑊, 𝑅, 𝑉, 𝑤) Para determinar se a relação desse modelo é uma relação de equivalência, precisamos so- mente considerar os mundos e a relação. O par destes elementos constituem o nível funda- mental do modelo, e é chamado de estrutura do modelo:

Definição: Seja (𝑀, 𝑤) = (𝑊, 𝑅, 𝑉, 𝑤) um modelo de Kripke destacado. Então o par (𝑊, 𝑅) é chamado de estrutura de (𝑀, 𝑤). Qualquer modelo (𝑀′, 𝑤′) que compartilha a estrutura (𝑊, 𝑅) é dito como construído sobre (𝑊, 𝑅).

Considere novamente o estado epistêmico para Zoe apresentado acima:

𝑝, 𝑞 𝑝, ¬𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

Muitos outros modelos podem ser construídos sobre a mesma estrutura. Estes são dois exemplos:

𝑝, 𝑞 𝑝, 𝑞 ¬𝑝, 𝑞 ¬𝑝, ¬𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

¬𝑝, ¬𝑞 𝑝, 𝑞 𝑝, 𝑞 𝑝, 𝑞 𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶ 𝑤4 ∶

Com a noção de estrutura, podemos definir a noção interessante de validade. Este é o segundo termo definido a seguir:

Definição: A fórmula 𝜑é dita como válida na estrutura 𝐹= (𝑊, 𝑅) sse todo modelo de Kripke destacado construído sobre 𝐹satisfaz 𝜑, isto é, sse para todo (𝑀, 𝑤) = (𝐹, 𝑉, 𝑤) = (𝑊, 𝑅, 𝑉, 𝑤), (𝑀, 𝑤) ⊧𝜑. A fórmula 𝜑é válida sobre a classe de estruturas F (escrito F ⊧𝜑) sse 𝜑é válida em toda estrutura 𝐹em F.

O conjunto de fórmulas válidas sobre a classe de estruturas F é chamado de lógica de F. Denotemos essa lógica, isto é, o conjunto {𝜑∈ℒ𝐾∶F ⊧𝜑} por ΛF. Essa é uma abordagem semântica para definir lógicas, sendo cada uma apenas um conjunto de fórmulas. Alguém também pode definir lógicas da prova-teórica [proof-theoretically] ao definir uma lógica como um conjunto de fórmulas passíveis de prova em algum sistema. Com lógicas sendo simplesmente conjunto de fórmulas, resultados de correção e completude podem ser expressos utilizando inclusão de conjuntos. Para exemplificar, seja A um conjunto de axiomas, e escrevemos A ⊢𝜑quando 𝜑pode ser provada a partir de A utilizando algum conjunto de regras de dedução. Seja a lógica resultante do conjunto de teoremas denotada por ΛA. Este é o conjunto de fórmulas de ℒ𝐾passível de prova a partir de A, ou seja, o conjunto {𝜑∈ℒ𝐾∶A ⊢𝜑}. A lógica ΛA é correta relativa à F sse ΛA ⊆ΛF, e completa relativo à F sse ΛF ⊆ΛA

8.

8Esse parágrafo se refere à completude fraca. Sobre a diferença entre completude fraca e forte, e para resultados metateóricos gerais para lógica modal, ver por exemplo Blackburn, de Rijke e Venema (2001)

Retornando à interpretação da indistinguibilidade do conhecimento, podemos então ten- tar encontrar os princípios epistemológicos com os quais a interpretação está comprometida. Existe uma resposta trivial de pouco interesse direto: seja EQ a classe de estruturas com relações de equivalência. Então a lógica da interpretação da indistinguibilidade é o conjunto de fórmulas ℒ𝐾, as quais são válidas sobre EQ, isto é, o conjunto ΛEQ ∶= {𝜑∈ℒ𝐾∶ EQ ⊧𝜑}. Não muito informativo.

No entanto, tomar uma abordagem axiomática para especificar a lógica, conduz a uma apresentação em termos de princípios mais fáceis de entender. Começando com os mais simples, o princípio T afirma que o conhecimento é factual: se o agente sabe que 𝜑, então 𝜑 deve ser verdadeira. O princípio mais incômodo K afirma que se o agente conhece uma im- plicação, então se ele conhece o antecedente ele também conhece o consequente. Ou seja, se incluirmos a regra de derivação modus ponens (de 𝜑→𝜓e 𝜑, concluímos 𝜓) como regra em nossa lógica do conhecimento, K afirma que o conhecimento é fechado sob impli- cação. O princípio B afirma que se 𝜑é verdadeiro, então o agente sabe que ele considera 𝜑possível. Finalmente, 4 afirma que se o agente sabe que 𝜑, então ele sabe que conhece 𝜑. T, B e 4 estão na tabela abaixo (os nomes são históricos e sem muito significado):

𝐾𝑎(𝜑→𝜓) →(𝐾𝑎𝜑→𝐾𝑎𝜓)

K T B

𝐾𝑎𝜑→𝜑 𝜑→𝐾𝑎b 𝐾𝑎𝜑 𝐾𝑎𝜑→𝐾𝑎𝐾𝑎𝜑

No lugar de intuições epistêmicas, poderíamos discutir o conceito de conhecimento ao discutir esses e outros princípios. Devemos aceitar T como um princípio que o conhecimento obedece? E sobre os outros? Antes de continuar, vamos primeiramente deixar claro como os quatro princípios acima relacionam-se com a interpretação da indistinguibilidade. Para fazer isso, precisamos de uma noção de lógica modal normal. Na definição abaixo, assim como nos princípios acima, estamos tecnicamente utilizando fórmulas esquemas. Por exemplo, em 𝐾𝑎𝜑→𝜑, o 𝜑é a variável variando sobre as fórmulas em ℒ𝐾. Assim, falando estritamente, 𝐾𝑎𝜑→𝜑não é uma fórmula, mas um esquema para obter uma fórmula. Uma instância modal de 𝐾𝑎𝜑→𝜑é então uma fórmula obtida ao deixar 𝜑ser uma fórmula concreta de ℒ𝐾. Por exemplo, 𝐾𝑎𝑝→𝑝e 𝐾𝑎(𝑝∧𝐾𝑎𝑞) →(𝑝∧𝐾𝑎𝑞) são ambas instâncias de T.

Definição: Seja Λ ⊆ℒ𝐾o conjunto de fórmulas modais. Então Λ é uma lógica modal normal sse Λ satisfaz tudo a seguir:

1. Λ contém todas instâncias modais das tautologias proposicionais clás- sicas.

2. Λ contém todas instâncias modais de K.

3. Λ é fechada sob modus ponens: Se 𝜑∈Λ e 𝜑→𝜓, então 𝜓∈Λ.

4. Λ é fechada sob generalização (a.k.a. necessitação): Se 𝜑∈Λ, então 𝐾𝑎𝜑∈Λ.

Existe uma única menor lógica modal normal (dado o conjunto Átomo) a qual contém exatamente o que é exigido pela definição, e nada mais. É geralmente chamada de lógica modal normal minimal e é denotada pelo K negrito (não confundir o com K sem negrito denotando o esquema).

A lógica K é simplesmente um conjunto de fórmulas de ℒ𝐾, isto é, K ⊆ℒ𝐾. Os pon- tos 1-4 oferecem uma perspectiva desse conjunto: eles proporcionam uma axiomatização. Geralmente, como abaixo, o esquema K é referido como um axioma, embora realmente as instanciações de K é que são axiomas.

Para K, podemos acrescentar princípios adicionais como axiomas (esquemas de axio- mas) para obter lógicas mais fortes (lógicas que possuem teoremas adicionais: lógicas Λ para a qual K ⊆Λ). De interesse imediato é a lógica S5:

Definição: A lógica S5 é a menor lógica modal normal contendo todas instân- cias modais de T, B, e 4.

Aqui, então, está a relação entre os quatro princípios acima e a interpretação da indistingui- bilidade:

Teorema 1: A lógica S5 é a lógica da classe de modelos de Kripke destacados construídos sobre estruturas com relações de equivalência. ou seja, S5 = ΛEQ.

Então, o que esse teorema nos diz sobre os princípios de conhecimento? Em uma dire- ção, ele nos diz que se alguém aceitar a interpretação da indistinguibilidade, então ela está

implicitamente aceitando os princípios K, T, B e 4 como razoáveis para conhecimento. Na ou- tra direção, ele nos diz que se alguém pensa que S5 é a lógica apropriada do conhecimento, e pensa que modelos de Kripke destacados são modos corretos de representar semantica- mente conhecimento, então ele deve aceitar uma relação de equivalência. Se alguém deve interpretar essa relação em termos de indistinguibilidade, no entanto, é uma questão para a qual a lógica não diz nada.

Ao discutir princípios para o conhecimento, pode ser que algum dos quatro acima sejam aceitáveis, enquanto outros não: alguém pode discordar sobre a aceitabilidade de B e 4, enquanto aceita K e T. Ao entender o relacionamento entre S5 e as relações de equivalência, uma perspectiva mais fina é benéfica: o Teorema 1 pode ser fatiado em pedaços menores refletindo a contribuição dos princípios individuais K, T, 4 e B, para o requisito de equivalência, ou seja, que a relação deva ser ao mesmo tempo reflexiva, simétrica e transitiva.

Teorema 2: Seja 𝐹= (𝑊, 𝑅) uma estrutura. Então:

• Todas instâncias modais de K são válidas em F.

• Todas instâncias modais de T são válidas em F sse R é reflexivo.

• Todas instâncias modais de B são válidas em F sse R é simétrico.

• Todas instâncias modais de 4 são válidas em F sse R é transitivo.

Há inúmeros insights ganhos a partir do Teorema 2. Primeiro, se alguém quer usar qual- quer tipo de modelo de Kripke para capturar conhecimento, então deve aceitar K. Deixando de lado alguns detalhes, alguém deve, de fato, aceitar a lógica completa K como sendo a ló- gica da classe de todos modelos de Kripke (ver, por exemplo Blackburn, de Rijke, & Venema 2001). Em segundo lugar, o teorema mostra que existe um íntima relação entre princípios epis- têmicos individuais e as propriedades sobre relação. Por sua vez, isso significa que alguém, de modo geral, pode abordar a “lógica” na lógica epistêmica de duas maneiras, a partir das intuições sobre relações de acessibilidade, ou a partir de intuições sobre princípios epistê- micos.

Muitos sistemas lógicos modais normais mais fracos do que S5 têm sido sugeridos na literatura. Aqui, vamos especificar as lógicas por seus conjuntos de axiomas modais. Por exemplo, a lógica K é dada por {K}, enquanto a S5 é dada por {K, T, B, 4}. Para estabelecer a nomenclatura, a seguinte tabela contém uma seleção de princípios encontrados na literatura

(cf. Aucher 2014 e Blackburn, de Rijke, & Venema 2001), com as propriedades de estrutura que eles caracterizam na linha de baixo. As condições de estrutura não são todas diretas.

Na Tabela (II).1, o subscrito em 𝑅𝑎é omitido para facilitar a leitura, e também o domínio de quantificação W sobre os quais as variáveis dos mundos x, y, z variam.

K 𝐾𝑎(𝜑→𝜓) →(𝐾𝑎𝜑→𝐾𝑎𝜓) Nenhum: Não aplicável .

D 𝐾𝑎𝜑→b 𝐾𝑎𝜑 Serial: ∀𝑥∃𝑦, 𝑥𝑅𝑦.

T 𝐾𝑎𝜑→𝜑 Reflexivo: ∀𝑥, 𝑥𝑅𝑥.

𝐾𝑎𝜑→𝐾𝑎𝐾𝑎𝜑 Transitivo: ∀𝑥, 𝑦, 𝑧, se 𝑥𝑅𝑦e 𝑦𝑅𝑧, então 𝑥𝑅𝑧.

B 𝜑→𝐾𝑎b 𝐾𝑎𝜑 Simétrico: ∀𝑥, 𝑦, se 𝑥𝑅𝑦, então 𝑦𝑅𝑥.

¬𝐾𝑎𝜑→𝐾𝑎¬𝐾𝑎𝜑 Euclidiano: ∀𝑥, 𝑦, 𝑧, se 𝑥𝑅𝑎𝑦e 𝑥𝑅𝑎𝑧, então 𝑦𝑅𝑧.

.2 b 𝐾𝑎𝐾𝑎𝜑→𝐾𝑎b 𝐾𝑎𝜑 Confluente: ∀𝑥, 𝑦, se 𝑥𝑅𝑦e 𝑥𝑅𝑦′, então ∃𝑧, 𝑦𝑅𝑧e 𝑦′𝑅𝑧.

.3 ( b 𝐾𝑎𝜑∧b 𝐾𝑎𝜓) →( b 𝐾𝑎(𝜑∧b 𝐾𝑎𝜓) ∨b 𝐾𝑎(𝜑∧𝜓) ∨b 𝐾𝑎(𝜓∧b 𝐾𝑎𝜑)) Sem ramificação para a direita: ∀𝑥, 𝑦, 𝑧, se 𝑥𝑅𝑦e 𝑥𝑅𝑧, então 𝑦𝑅𝑧ou 𝑦= 𝑧ou 𝑧𝑅𝑦.

.3.2 ( b 𝐾𝑎𝜑∧b 𝐾𝑎𝐾𝑎𝜓) →𝐾𝑎( b 𝐾𝑎𝜑∨𝜓) Semi-Euclidiano: ∀𝑥, 𝑦, 𝑧, se 𝑥𝑅𝑦e 𝑥𝑅𝑧, então 𝑧𝑅𝑥ou 𝑦𝑅𝑧.

.4 (𝜑∧b 𝐾𝑎𝐾𝑎𝜑) →𝐾𝑎𝜑 Desconhecido para os autores: Não aplicável.

Tabela (II).1: Princípios epistêmicos e suas condições de estrutura

Adicionar princípios epistêmicos como axiomas à lógica modal normal minimal básica K conduz a novas lógicas modais normais. Uma seleção é a Tabela (II).2.

K {K} T {K, T} D {K, D} KD4 {K, D, 4} KD45 {K, D, 4, 5} S4 {K, T, 4} S4.2 {K, T, 4, .2} S4.3 {K, T, 4, .3} S4.4 {K, T, 4, .4} S5 {K, T, 5}

Tabela (II).2: Nomes lógicos e axiomas

Diferentes especificações axiomáticas podem produzir a mesma lógica. Note, por exem- plo que as especificações axiomáticas da tabela {K, T, 5} de S5 não correspondem ao indi- cado na definição anterior do Teorema 1, {K, T, B, 4}. Note também que existe mais de uma axiomatização de S5: todos os axiomas {K, T, 5}, {K, T, B, 4} e { K, D, B, 4}, geram a lógica S5 (cf., por exemplo Chellas 1980). Uma variação geralmente vista é {K, T, 4, 5}, entretanto, é redundante adicioná-la, uma vez que todas suas instâncias podem ser provadas a par- tir de K, T e 5. Mas como ambas, 4 e 5, capturam princípios epistêmicos importantes (ver Seção 2.6), 4 é geralmente incluída para o bem da transparência filosófica. Para ver mais sobre equivalências entre lógicas modais, ver, por exemplo o verbete sobre lógica modal 9, ou Chellas (1980) ou Blackburn, de Rijke, e Venema (2001).

Lógicas podem ser mais fortes ou mais fracas que outras, e conhecer as propriedades da estrutura de seus axiomas pode nos ajudar a entender essa relação. Por exemplo, como 4 é derivável de {K, T, 5}, todos os teoremas de S4 são deriváveis em S5. Assim, S5 é pelo menos tão forte quanto S4. De fato, S5 é também estritamente mais forte: ele pode provar coisas que S4 não pode.

9<https://plato.stanford.edu/entries/logic-modal/>

Que S5 possa ser axiomatizado por ambos, {K, T, B, 4} e {K, T, 5}, pode ser visto atra- vés das propriedades de estrutura dos axiomas: toda relação euclidiana e reflexiva (T e 5) é uma relação de equivalência (T, B e 4). Isso também mostra a redundância de 4: se alguém assume a relação reflexiva e euclidiana, então ele não acrescenta nada novo ao assumir adicionalmente que ela é transitiva. Em geral, ter um entendimento da interação en- tre propriedades relacionais é de grande ajuda para ver relações entre lógicas modais. Por exemplo, notar que toda relação reflexiva é também serial significa que todas as fórmulas válidas sobre a classe de modelos seriais são também válidas sobre a classe de modelos reflexivos. Assim, todo teorema de D também é teorema de T. Logo, T é ao menos tão forte quanto D (isto é, D ⊆T). Que T é também estritamente mais forte (não é o caso que T ⊆ D) pode ser mostrado ao encontrar um modelo serial, não-reflexivo, que não satisfaz algum teorema de T (por exemplo, 𝐾𝑎𝑝→𝑝).

2.6 Princípios do Conhecimento e da Crença

Com o background formal da lógica epistêmica no lugar, é fácil variar ligeiramente a estrutura para acomodar o conceito de crença. Retornemos a linguagem ℒ𝐾𝐵de ambos, conhecimento e crença:

𝜑∶= 𝑝| ¬𝜑| (𝜑∧𝜑) | 𝐾𝑎𝜓| 𝐵𝑎𝜓, para 𝑝∈Àtomo

Para interpretar as fórmulas de conhecimento e crença juntas em um modelo de Kripke destacado, tudo que é necessário é uma relação adicional entre mundos possíveis:

Definição: Um modelo de Kripke destacado para ℒ𝐾𝐵é uma tupla (𝑀, 𝑤) = (𝑊, 𝑅𝐾, 𝑅𝐵, 𝑉, 𝑤) onde

• 𝑊é um conjunto não-vazio de mundos possíveis,

• 𝑅𝐾e 𝑅𝐵são relações binárias sobre 𝑊,

• 𝑉∶́ 𝐴𝑡𝑜𝑚𝑜⟶𝒫(𝑊) é uma valoração, e

• 𝑤∈𝑊

𝑅𝐾é a relação para o operador de conhecimento e 𝑅𝐵a relação para o operador de crença. A definição não faz outras suposições sobre suas propriedades. Na figura abaixo, providenciamos uma ilustração onde as setas são rotuladas de acordo com a relação a qual

correspondem. A curva reflexiva em 𝑤3 é um rótulo indicando que ela pertence a ambas as relações, ou seja, (𝑤3, 𝑤3) ∈𝑅𝐾e (𝑤3, 𝑤3) ∈𝑅𝐵.

𝑤3 ∶

𝑤1 ∶ 𝑤2 ∶

𝑝

𝐾𝐵

𝐵

𝑤4 ∶ 𝐾

𝑝 ¬𝑝

𝐵

¬𝑝

A relação de satisfação é definida como anteriormente, mas com as mudanças óbvias para conhecimento e crença:

(𝑀, 𝑤) ⊧𝐾𝑎𝜑sse (𝑀, 𝑤′) ⊧𝜑para todo 𝑤′ ∈𝑊tal que 𝑤𝑅𝐾𝑤′. (𝑀, 𝑤) ⊧𝐵𝑎𝜑sse (𝑀, 𝑤′) ⊧𝜑para todo 𝑤′ ∈𝑊tal que 𝑤𝑅𝐵𝑤′.

A interpretação da indistinguibilidade coloca requisitos muito fortes sobre a relação de acessibilidade para conhecimento. Esses foram agora despidos e assim possuem algum compromisso com os princípios T, B, D, 4 e 5. Tomando os modelos de Kripke como se- mântica básica, ainda estamos comprometidos com K, embora esse princípio não seja sem problemas, como veremos abaixo na discussão do problema da onisciência lógica.

Na Tabela 1, os princípios T, D, B, 4 e 5 têm sido mais extensivamente discutidos na literatura sobre lógica epistêmica — para ambos, princípios de conhecimento e princípios de crença. O princípio T para conhecimento

𝐾𝑎𝜑→𝜑

é amplamente aceito. Conhecimento é comumente tomado como sendo verídico: somente proposições verdadeiras podem ser conhecidas. Para, por exemplo Hintikka (1962) e Fagin et al. (1995), a falha de T para crença é a diferença definidora entre as duas noções.

Embora crença não seja comumente tomada como verídica, crenças são tipicamente tomadas como consistentes. Isto é, o agente é levado a nunca acreditar em uma contradição, ou seja, qualquer fórmula equivalente à (𝑝∧¬𝑝) ou resumidamente, ⊥. O fato de que crença deveria ser consistente é então capturado pelo princípio

¬𝐵𝑎⊥.

O princípio ¬𝐵𝑎⊥é, nos modelos de Kripke, equivalente ao princípio D, 𝐵𝑎𝜑→b 𝐵𝑎𝜑. Assim, a validade de ¬𝐵𝑎⊥requer estruturas seriais. Observe, por exemplo, sua falha em 𝑤1 acima: como não há mundos acessíveis através de 𝑅𝐵, todos mundos acessíveis satisfazem ⊥. Assim, 𝑤1 satisfaz 𝐵𝑎⊥, violando consistência. Note também que ¬𝐵𝑎⊥ pode ser reescrito como b 𝐵𝑎⊤, o qual é verdadeiro em um mundo somente no caso em que algum mundo é acessível através de 𝑅𝐵. Sua validade assim garante serialidade.

Note que a veracidade de conhecimento garante sua consistência: qualquer estrutura reflexiva é automaticamente serial. Assim, aceitar 𝐾𝑎𝜑→𝜑implica aceitar ¬𝐾𝑎⊥.

Dos princípios D, 4 e 5, os dois últimos têm recebido a maior atenção, ambos para conhecimento e crença. Eles são comumente interpretados como governando os princípios de acesso aos nossos próprios estados mentais. Os princípios 4

𝐾𝑎𝜑→𝐾𝑎𝐾𝑎𝜑

𝐵𝑎𝜑→𝐵𝑎𝐵𝑎𝜑

são geralmente referidos como princípios de introspecção positiva, ou como princípio ‘KK’ para o conhecimento. Ambos princípios são considerados aceitáveis, por exemplo, por Hin- tikka (1962), por motivos diferentes da introspecção. Ele argumenta com base em uma análise autoepistêmica do conhecimento, utilizando uma semântica de mundos possíveis não-Kripkeana chamada sistemas modelo. Hintikka sustenta que quando o agente se com- promete com o conhecimento de 𝜑o agente se compromete em sustentar a mesma atitude, não importa qual nova informação o agente irá encontrar no futuro. Isso implica, para Hin- tikaa, que em todas alternativas epistêmicas do agente, em todos conjuntos de modelos (descrições parciais de mundos possíveis) em que o agente sabe ao menos tanto quanto ele sabe agora, o agente continua sabendo que 𝜑. Como 𝐾𝑎𝜑se sustenta em todas alter- nativas epistêmicas do agente, Hintikka conclui que 𝐾𝑎𝐾𝑎𝜑. Da mesma forma, Hintikka endossa 4 para crença, mas Lenzen levanta objeções (Lenzen 1978: cap. 4).

Williamson argumenta (Williamson 2000: cap. 5) contra a aceitabilidade geral do prin- cípio em um conceito de conhecimento para observações ligeiramente imprecisas, o assim chamado princípio da margem de erro (ver, por exemplo Aucher 2014 para um breve re- sumo).

Os princípios 5

¬𝐾𝑎𝜑→𝐾𝑎¬𝐾𝑎𝜑

¬𝐵𝑎𝜑→𝐵𝑎¬𝐵𝑎𝜑

são geralmente referidos como princípios da introspecção negativa. Introspecção negativa é bastante controverso na medida em que ele representa demandas muito altas para co- nhecimento e crença. O esquema 5 pode ser visto como uma suposição de mundo fechado (Hendricks 2005): o agente possui uma visão completa de todos os mundos possíveis e sua própria informação. Se ¬𝜓é considerado possível ( b 𝐾𝑎¬𝜓ou seja, ¬𝐾𝑎𝜓), então o conhecimento do agente é considerado possível (𝐾𝑎¬𝐾𝑎𝜓). Tal suposição de mundo fe- chado é natural quando são construídos agentes hiper-racionais, por exemplo na ciência da computação ou teoria dos jogos, nas quais se assume que os agentes raciocinam tão du- ramente quanto for logicamente possível sobre suas próprias informações enquanto tomam decisões.

Argumentando contra 5, está Hintikka (1962) utilizando sua concepção de alternativas epistêmicas. Tendo aceitado T para conhecimento, 5 se mantém ou cai com a suposição da relação de acessibilidade simétrica. Contudo, argumenta Hintikka, a relação de acessi- bilidade não é simétrica: se o agente possui alguma quantidade de informação no conjunto modelo 𝑠1, então o conjunto modelo 𝑠2 — no qual o agente aprendeu algo mais — será uma alternativa epistêmica para 𝑠1. Mas 𝑠1 não será uma alternativa epistêmica para 𝑠2, pois em 𝑠1, o agente, por hipótese, não sabe tanto quanto ele sabe em 𝑠2. Assim, a relação não é simétrica, e 5 não é um princípio do conhecimento, na concepção de Hintikka.

Dado a semântica não-padrão de Hintikka, é um pouco difícil definir se ele aceitaria uma lógica modal normal como a lógica do conhecimento e crença, mas se for o caso, então S4 e KD4 seriam os candidatos mais próximos (ver Hendricks & Rendsvig 2018 para esse ponto). Em contraste, para conhecimento, von Kutschera (1976) argumenta por S4.4, Lenzen (1978) sugere S4.2, van der Hoek (1993) argumenta por S4.3, e Fagin, Halpern, Moses e Vardi (1995), e muitos outros usam S5 para conhecimento e KD45 para crença.

Para além dos princípios governando conhecimento e princípios governando crença, alguém também pode considerar princípios governando a interação entre conhecimento e crença. Três princípios interessantes são

𝐾𝑎𝜑→𝐵𝑎𝜑 𝐵𝑎𝜑 → 𝐾𝑎𝐵𝑎𝜑 𝐵𝑎𝜑 → 𝐵𝑎𝐾𝑎𝜑

KB1 KB2 KB3

Os princípios KB1 e KB2 foram introduzidos por Hintikka, que aceita ambos. Hintikka

(1962) notou que Platão também está comprometido com KB1 no Teeteto. O primeiro princí- pio, KB1, captura a intuição de que conhecimento é uma noção mais forte do que crença. O segundo, como 4 e 5, captura a ideia de que o agente possui acesso privilegiado a suas pró- prias crenças. O terceiro, decorrente de Lenzen (1978), captura a noção de que crenças são sustentadas com algum tipo de convicção: se algo é acreditado, acredita-se ser conhecido.

Embora os princípios de interação KB1 e KB3 podem parecer inocentes por si só, eles podem conduzir a conclusões contraintuitivas quando combinados com lógicas específicas para conhecimento e crença. Primeiramente, Voorbraak (1993) mostrou que combinar 5 para conhecimento e D para crença com KB1 implica que

𝐵𝑎𝐾𝑎𝜑→𝐾𝑎𝜑

é teorema da lógica resultante. Assumindo que o conhecimento é verdadeiro, esse teorema implica que agentes não podem crer saber algo que venha a ser falso.

Se adicionalmente, KB3 é adicionado, as noções de conhecimento e crença colapsam. Isto é, pode ser provado que 𝐵𝑎𝜑→𝐾𝑎𝜑, que, em combinação com KB1 implica

𝐵𝑎𝜑↔𝐾𝑎𝜑

Assim, as duas noções colapsaram em uma. Isso foi apontado em 1986, por Kraus and Lehmann.

Se alguém não quer que conhecimento e crença colapsem, ele deve abrir mão de al- guma coisa: ele não pode ter ambos 5 para conhecimento, D para crença, e KB1 e KB3 governando sua interação. Novamente, resultados sobre correspondência entre princípios e propriedades de relação podem auxiliar: em 1993, van der Hoek, baseado em uma análise semântica, mostrou que onde os quatro princípios são conjuntamente suficientes para co- lapsar, nenhum subconjunto deles também colapsa. Abandonar qualquer um dos princípios elimina o colapso. Enfraquecer KB1, valendo apenas para fórmulas não-modais, é também suficiente para evitar o colapso (cf. Halpern 1996).

Para ver mais sobre a interação de princípios epistêmicos, os princípios .2, .3, .3.2. e .4, e relações chamadas crenças condicionais, ver Aucher (2014). Para uma introdução a crenças condicionais e relações com muitos outros tipos de conhecimento da literatura filosófica, ver Baltag e Smets (2008). O último também inclui discussões sobre a interdefinibilidade de várias noções, assim como fazem Halpern, Samet e Segev (2009) para conhecimento e

crença (não-condicional).

3. Conhecimento em Grupos

Nós seres humanos estamos preocupados com estados epistêmicos de outros agentes. Na vida cotidiana, raciocinamos com um variado grau de sucesso sobre o que os outros sabem. Estamos especialmente preocupados com o que os outros sabem sobre nós, e às vezes especificamente sobre o que eles sabem sobre o que nós sabemos.

Ela sabe que eu sei onde ela enterrou o tesouro? Ela sabe que eu sei que ela sabe? E por aí vai.

A lógica epistêmica pode revelar características epistêmicas interessantes de sistemas envolvendo grupos de agentes. Em alguns casos, por exemplo, fenômenos sociais emergen- tes dependem de agentes raciocinando, de modo particular, sobre o conhecimento e crença de outros agentes. Como vimos, sistemas tradicionais de lógica epistêmica se aplicam so- mente a casos de um único agente. Entretanto, eles podem ser estendidos para grupos ou sistemas de múltiplos agentes de uma forma relativamente direta.

Como David Lewis notou em sua obra Convention (1969), muitas características pro- eminentes da vida social dependem de os agentes assumirem que as regras de algumas práticas são questões de conhecimento comum. Por exemplo, os motoristas sabem que a luz vermelha no semáforo indica que eles devem parar em um cruzamento. No entanto, para a convenção das luzes do semáforo funcionar, é primeiramente necessário que os mo- toristas também saibam que os outros motoristas sabem que vermelho significa pare. Além disso, motoristas devem saber também que todo mundo sabe que todo mundo sabe que.... O papel convencional das luzes do semáforo sustenta-se sobre todos os motoristas saberem que todos os motoristas sabem a regra, que a regra é um pedaço de conhecimento comum 10. Uma variedade de normas, práticas linguísticas e sociais, interações de agentes e jo- gos, pressupõe conhecimento comum, primeiramente formalizado por Aumann (1976) e com os primeiros tratamentos na lógica epistêmica por Lehmann (1984) e por Halpern e Moses (1984). Para ver como a lógica epistêmica esclarece esse fenômeno, é necessário introduzir

10<https://plato.stanford.edu/entries/common-knowledge/>

um pouco mais de formalismo. Seguindo o tratamento padrão (ver, por exemplo Fagin et al. 1995), podemos sintaticamente ampliar a linguagem da lógica proposicional com 𝑛operado- res de conhecimento, um para cada agente envolvido no grupo de agentes em consideração. A diferença primária entre semânticas para o agente único e as semânticas para múltiplos agentes é basicamente que 𝑛relações de acessibilidade são introduzidas. Um sistema mo- dal para 𝑛agentes é obtido ao unir 𝑛lógicas modais onde, por simplicidade, assumi-se que os agentes são homogêneos, no sentido em que todos eles podem ser descritos pelo mesmo sistema lógico. Uma lógica epistêmica para 𝑛agentes consiste de 𝑛cópias de uma certa lógica modal. Em tal lógica epistêmica estendida é possível expressar que algum agente no grupo conhece um certo fato, que um agente sabe que outro agente conhece um fato, etc. É possível desenvolver a lógica ainda mais: não somente um agente poderia saber que outro agente sabe um fato, mas todos eles podem conhecer esse fato simultaneamente.

3.1 Linguagens e Modelos para Múltiplos Agentes

Para representar conhecimento para um conjunto 𝒜de 𝑛agentes, primeiro vamos es- tipular uma linguagem. Seja ℒ𝐾𝑛dado pelo formalismo de Backus-Naur

𝜑∶= 𝑝| ¬𝜑| (𝜑∧𝜑) | 𝐾𝑖𝜑para 𝑝∈́ 𝐴𝑡𝑜𝑚𝑜, 𝑖∈𝒜.

Para representar conhecimento para todos os 𝑛agentes em conjunto, em modelos de Kripke destacados, é necessário apenas acrescentar adequadamente várias relações:

Definição: Um modelo de Kripke destacado para ℒ𝐾𝑛é uma tupla (𝑀, 𝑤) = (𝑊, {𝑅𝑖}𝑖∈𝒜, 𝑉, 𝑤) onde

• 𝑊é um conjunto não-vazio de mundos possíveis,

• Para todo 𝑖∈𝒜, 𝑅𝑖é uma relação binária sobre W,

• 𝑉∶́ 𝐴𝑡𝑜𝑚𝑜⟶𝒫(𝑊) é uma valoração, e

• 𝑤∈𝑊

Para incorporar também crenças, simplesmente aplica-se o mesmo movimento como no caso de agente único: aumenta-se a linguagem para que haja duas relações para cada agente.

A definição utiliza uma família de relações {𝑅𝑖}𝑖∈𝒜. Na literatura, o mesmo é denotado por (𝑊, 𝑅𝑖, 𝑉, 𝑤)𝑖∈𝒜. Alternativamente, 𝑅é tomado como sendo uma função enviando agentes para relações, ou seja, 𝑅∶𝒜→𝒫(𝑊× 𝑊). Então, para cada 𝑖∈𝒜, 𝑅(𝑖) é a relação sobre 𝑊, geralmente denotada 𝑅𝑖. Essas são escolhas de estilo.

Quando considerando somente um único agente, é tipicamente irrelevante incluir mais mundos em 𝑊do que possíveis valorações de átomos. No caso de múltiplos agentes, isso não é o caso: para expressar as diferentes formas de conhecimento de ordem superior disponível, muitas cópias do “mesmo” mundo são necessárias. Vamos exemplificar para 𝒜= {𝑎, 𝑏},́ 𝐴𝑡𝑜𝑚𝑜= {𝑝} e cada 𝑅𝑖, 𝑖∈𝒜, uma relação de equivalência. Vamos representar que ambos 𝑎e 𝑏sabem que 𝑝, mas 𝑏não sabe que 𝑎sabe que 𝑝, isto é, 𝐾𝑎𝑝∧𝐾𝑏𝑝∧¬𝐾𝑏𝐾𝑎𝑝. Então precisamos de três mundos:

𝑤1 ∶ 𝑤2 ∶ 𝑤3 ∶

𝑎, 𝑏 𝑏 𝑎

𝑝 𝑝 ¬𝑝

𝑎, 𝑏

Se tentarmos deixar 𝑤1 desempenhar o papel de 𝑤2, então 𝑎perderia conhecimento em 𝑝: ambos os mundos 𝑝são necessários. Em geral, se 𝑊é assumido como tendo qualquer tamanho fixo, finito, haverá alguma fórmula com informação de ordem superior que não poderá ser satisfeita nele.

3.2 Noções de Conhecimento de Grupo

Sistemas de múltiplos agentes são interessantes por outras razões para além de repre- sentar informação de ordem superior. A informação dos agentes individuais pode ser agru- pada para capturar o que os agentes sabem em conjunto, como conhecimento de grupo (ver Baltag, Boddy, & Smets 2018 para uma discussão recente). Uma noção padrão nesse estilo é a de conhecimento distribuído: o conhecimento que o grupo teria se os agentes compar- tilhassem todo seu conhecimento individual. Para representá-lo, aumentamos a linguagem ℒ𝐾𝑛com operadores

𝐷𝐺para 𝐺⊆𝒜,

para tornar 𝐷𝐺𝜑uma fórmula bem formada. Onde 𝐺⊆𝒜é um grupo de agentes, a fórmula 𝐷𝐺𝜑lê-se que é conhecimento distribuído no grupo G, que 𝜑.

Para avaliar 𝐷𝐺𝜑, definimos uma nova relação a partir daquelas já apresentadas no modelo. A ideia por trás da definição é que se algum agente eliminou um mundo como alternativa epistêmica, assim fará o grupo. Definimos a relação como a intersecção das relações dos agentes individuais:

𝑅𝐷

𝐺= ⋂

𝑅𝑖

𝑖∈𝐺

No modelo de três estados, 𝑅𝐷

𝐺contém somente três setas rotacionadas. Para avaliar uma fórmula de conhecimento distribuído, utilizamos o mesmo formalismo como para os outros operadores modais:

(𝑀, 𝑤) ⊧𝐷𝐺𝜑sse (𝑀, 𝑤′) ⊧𝜑para todo 𝑤′ ∈𝑊tal que 𝑤𝑅𝐷

𝐺𝑤′.

Pode ser o caso que um agente muito conhecedor saiba tudo que é conhecimento dis- tribuído em 𝐺, mas isso não é garantido. Para capturar que todos os agentes sabem que 𝜑, podemos utilizar a conjunção de fórmulas 𝐾𝑖𝜑para 𝑖∈𝒜, isto é, ⋀𝑖∈𝒜𝐾𝑖𝜑. Esta é uma fórmula bem definida se 𝒜for finito (o que tipicamente é o caso). Se 𝒜não for finito, então ⋀𝑖∈𝒜𝐾𝑖𝜑não é uma fórmula em ℒ𝐾𝑛, pois ela possui apenas conjunções finitas. Como uma abreviação para ⋀𝑖∈𝒜𝐾𝑖𝜑, é comum introduzir o operador todos sabem, 𝐸𝐺:

𝐸𝐺𝜑∶= ⋀

𝐾𝑖𝜑

𝑖∈𝒜

No modelo de três mundos, 𝐾𝑎𝑝∧𝐾𝑏𝑝, então 𝐸{𝑎,𝑏}𝑝.

Todos saberem algo não significa que esse conhecimento é compartilhado entre os membros do grupo. O modelo de três mundos exemplifica isso: apesar de 𝐸{𝑎,𝑏}𝑝, também é o caso que ¬𝐾𝑏𝐸{𝑎,𝑏}𝑝.

Para capturar que não há incerteza no grupo sobre 𝜑, nem qualquer incerteza de ordem superior sobre 𝜑ser conhecida por todos os agentes, nenhuma fórmula da linguagem ℒ𝐾𝑛 é suficiente. Considere a fórmula

𝐸𝑘

𝐺𝜑

onde 𝐸𝑘

𝐺é a abreviação para 𝑘interações do operador 𝐸𝐺. Então, para nenhum número natural 𝑘a fórmula 𝐸𝑘

𝐺𝜑será suficiente: poderia ser o caso que 𝑏não a conheça! Para retificar essa situação, poderíamos tentar

𝐸𝑘

⋀

𝐺𝜑

𝑘∈ℕ

mas essa não é uma fórmula, pois ℒ𝐾𝑛contém apenas conjunções finitas.

Assim, embora o operador 𝐸𝐺seja definível na linguagem ℒ𝐾𝑛, uma noção apropri- ada de conhecimento comum não o é. Para isso, precisamos novamente definir uma nova relação em nosso modelo. Desta vez, estamos interessados em capturar que ninguém con- sidera 𝜑epistemicamente possível em lugar algum. Para construir a relação, precisamos primeiramente tomar a união das relações de todos os agentes em 𝐺, mas isso não é sufi- ciente: para utilizar a cláusula da semântica modal padrão, devemos ser capazes de atingir todos os mundos nessa relação em um único passo. Assim, seja

∗

𝑅𝐶

𝐺∶= (⋃

𝑅𝑖)

𝑖∈𝐺

onde (⋅)∗é a operação de tomar o fechamento transitivo. Se 𝑅é uma relação, então (𝑅)∗é 𝑅mais todos os pares que faltam para tornar 𝑅uma relação transitiva. Considere o modelo de três mundos: com a relação ⋃𝑖∈{𝑎,𝑏} 𝑅𝑖, podemos atingir 𝑤3 a partir de 𝑤1 em dois passos, parando sobre 𝑤2. Com (⋃𝑖∈{𝑎,𝑏} 𝑅𝑖)∗, 𝑤3 é atingível em um passo: pelo mais recentemente adicionado link transitivo de 𝑤1 para 𝑤3.

Para representar conhecimento comum, aumente o formalismo de Backus-Naur de ℒ𝐾𝑛 com operadores

𝐶𝐺para 𝐺⊆𝒜,

para tornar 𝐶𝐺𝜑uma fórmula bem formada. Avalie tais fórmulas pela cláusula semântica

(𝑀, 𝑤) ⊧𝐶𝐺𝜑sse (𝑀, 𝑤′) ⊧𝜑para todo 𝑤′ ∈𝑊tal que 𝑤𝑅𝐶

𝐺𝑤′.

Variar as propriedades das relações de acessibilidade 𝑅1, 𝑅2, ..., 𝑅𝑛, tal como descrito acima, resulta em diferentes lógicas epistêmicas. Por exemplo, o sistema K com conheci- mento comum é determinado por todas estruturas, enquanto o sistema S4 com conhecimento

comum é determinado por todas estruturas reflexivas e transitivas. Resultados similares po- dem ser obtidos para as lógicas epistêmicas restantes (Fagin et al. 1995). Para saber mais, consulte o verbete sobre conhecimento comum11.

4. Onisciência Lógica

A principal queixa contra a abordagem tomada pelos lógicos epistêmicos é de que eles estão comprometidos com uma imagem excessivamente idealizada do raciocínio humano. Os críticos têm notado que a semântica relacional da lógica epistêmica se compromete com uma propriedade de fechamento que é implausivelmente forte para o conhecimento de um agente, dado as habilidades atuais do raciocínio humano. As propriedades de fechamento dão origem ao que tem sido chamado o problema da onisciência lógica:

Sempre que o agente 𝑐conhece todas as fórmulas em um conjunto Γ, e 𝐴 segue-se logicamente de Γ, então 𝑐também sabe que 𝐴.

Em particular, 𝑐conhece todos os teoremas (sendo Γ = ∅), e conhece todas as con- sequências lógicas de qualquer fórmula que o agente conhece (sendo que Γ consiste em uma única fórmula). A preocupação aqui é que agentes finitos são restringidos por limites so- bre suas capacidades cognitivas e habilidades de raciocínio. A concepção de conhecimento e crença que a lógica epistêmica parece estar comprometida envolve habilidades super- humanas, como o conhecimento de todas as tautologias. Assim, uma preocupação é que a lógica epistêmica seja simplesmente inadequada para capturar conhecimento e crença atual tal como essas noções aparecem na vida humana cotidiana.

Hintikka reconheceu, já nas primeiras páginas de Knowledge and Belief, a discrepância entre as regras da lógica epistêmica e o modo como o verbo “saber” é utilizado ordinaria- mente. Ele aponta que

é claramente inadmissível inferir “ele sabe que 𝑞” a partir de “ele sabe que 𝑝” somente sobre a base de que 𝑞segue-se logicamente de 𝑝, pois a pessoa em questão pode falhar em ver que 𝑝acarreta 𝑞, particularmente se 𝑝e 𝑞são sentenças relativamente complicadas (1962, p. 30-31).

11<https://plato.stanford.edu/entries/common-knowledge/>

A primeira reação de Hintikka, ao que viria a ser chamado de problema da onisciên- cia lógica, foi notar a discrepância entre o uso ordinário de termos como “consistência” e o tratamento formal do conhecimento, como indicando um problema com nossa terminologia ordinária. Se uma pessoa conhece os axiomas de uma teoria matemática, mas é incapaz de formular consequências distantes dessa teoria, Hintikka nega que seja apropriado chamar essa pessoa de inconsistente. Em questões humanas cotidianas, Hintikka afirma, a acu- sação de inconsistência quando atribuída a um agente confere-lhe uma conotação de ser irracional ou desonesto. Assim, da perspectiva de Hintikka, devemos escolher outro termo para capturar a situação de alguém que é racional, aberto a persuasão ou correção, mas não é logicamente onisciente. Agentes racionais, não-oniscientes, podem estar em posição de dizer que “eu sei que 𝑝, mas não sei se 𝑞”, mesmo no caso em que 𝑞segue-se de 𝑝. Ele então sugere que 𝑞deva ser tratada como defensível, dado o conhecimento do agente, e a negação de 𝑞deve ser tratada como indefensível. Essa escolha de terminologia foi criticada na medida em que ela anexa o pejorativo indefensível a algum conjunto de propo- sições, mesmo que a falha atual se repouse sobre as capacidades cognitivas dos agentes (Chisholm 1963; Hocutt 1972; Jago 2007).

A primeira lógica epistêmica de Hintikka pode ser entendida como um modo de raciocinar sobre o que está implícito no conhecimento dos agentes, mesmo em casos onde o próprio agente é incapaz de determinar o que está implícito. Tal abordagem arrisca ser excessi- vamente idealizada e sua relevância para entender as circunstâncias epistêmicas humanas pode ser questionada sobre esses fundamentos.

Poucos filósofos ficaram satisfeitos com a tentativa de Hintikka de revisar nosso uso or- dinário do termo “consistência”, tal como apresentado em Knowledge and Belief. Entretanto, ele e outros rapidamente providenciaram modos mais populares de lidar com a onisciência lógica. Na década de 1970, respostas ao problema da onisciência lógica introduziram enti- dades semânticas que explicam por que o agente parece ser, mas de fato não é realmente culpado pela onisciência lógica. Hintikka chamou essas entidades de “mundos possíveis impossíveis” (1979; ver também o verbete sobre mundos impossíveis12, e Jago 2014). A ideia básica é que um agente pode erroneamente considerar, entre os mundos consisten- tes com seu conhecimento, alguns mundos que contenham contradições lógicas. O erro é simplesmente um produto dos recursos limitados do agente; o agente pode não estar em condição de detectar a contradição e pode erroneamente considerá-los como possibilidades

12<https://plato.stanford.edu/entries/impossible-worlds/>

genuínas. Em algum sentido, essa abordagem pode ser entendida como uma extensão da já mencionada resposta a onisciência lógica que Hintikka já tinha esboçado em Knowledge and Belief.

No mesmo espírito, entidades chamadas de mundos “aparentemente possíveis” são in- troduzidas por Rantala (1975) em sua análise modelo-urna da onisciência lógica. Permitindo mundos possíveis impossíveis, ou aparentemente possíveis, no qual a valoração semântica das fórmulas é arbitrária até certa medida, proporciona um modo de tornar a aparência da onisciência lógica menos ameaçadora. Além disso, em qualquer concepção realista de agên- cia epistêmica, é provável que o agente considere (mesmo que inadvertidamente) mundos em que as leis da lógica não se sustentam. Uma vez que nenhum princípio epistêmico real se sustenta de modo amplo o suficiente para abranger mundos impossíveis ou aparentemente possíveis, algumas condições devem ser aplicadas aos modelos epistêmicos de modo que eles sejam coerentes com princípios epistêmicos (para uma crítica a essa abordagem, ver Jago 2007: 336-337).

Como alternativa ao desenho de lógicas nas quais os operadores de conhecimento não exibem onisciência lógica, a lógica da consciência (awareness logic) oferece uma alternativa: mude a interpretação de 𝐾𝑎𝜑de “𝑎sabe que 𝜑” para “𝑎implicitamente sabe que 𝜑”, e tome conhecimento explícito de 𝜑como sendo conhecimento implícito de 𝜑e consciência de 𝜑. Com consciência não sendo fechada sob consequência lógica, tal movimento permite uma noção de conhecimento explícito não logicamente onisciente. Como agentes não têm que computar seu conhecimento implícito, nem podem ser responsabilizados por responderem dúvidas baseadas sobre ele, onisciência lógica é problemática somente para conhecimento explícito, o problema da onisciência lógica é assim evitado. Embora a onisciência lógica seja uma condição epistemológica para o conhecimento implícito, o próprio agente pode realmente falhar em realizar essa condição. Para saber mais sobre a lógica da consciência, ver o seminal Fagin & Halpern (1987) ou Velazquez-Quesada (2011) e Schipper (2015) para outras visões.

Debates sobre os vários tipos de idealização envolvida na lógica epistêmica estão ocor- rendo em ambos os contextos: filosófico e interdisciplinar.

Referências Bibliográficas

Horacio Arló-Costa, Vincent F Hendricks, Johan van Benthem, Henrik Boensvang, and Ras-

mus K Rendsvig. Readings in formal epistemology. Springer, 2016. Sergei Artemov and Elena Nogina. Introducing justification into epistemic logic. Journal of

Logic and Computation, 15(6):1059–1073, 2005. Guillaume Aucher. Principles of knowledge, belief and conditional belief. In Interdisciplinary

Works in Logic, Epistemology, Psychology and Linguistics, pages 97–134. Springer, 2014. Robert J Aumann. Agreeing to disagree. The annals of statistics, pages 1236–1239, 1976. Alexandru Baltag and Sonja Smets. A qualitative theory of dynamic interactive belief revision.

Logic and the foundations of game and decision theory (LOFT 7), 3:9–58, 2008. Alexandru Baltag, Rachel Boddy, and Sonja Smets. Group knowledge in interrogative epis-

temology. In Jaakko Hintikka on Knowledge and Game-Theoretical Semantics, pages 131–164. Springer, 2018. Patrick Blackburn, Maarten De Rijke, and Yde Venema. Modal logic: graph. Darst, volume 53.

Cambridge University Press, 2002. E Boër Steven and William G Lycan. Knowing who, 1986. Ivan Boh. Epistemic logic in the later middle ages. Psychology Press, 1993. Brian F Chellas. Modal logic: an introduction. Cambridge university press, 1980. Roderick M Chisholm. The logic of knowing. The journal of philosophy, 60(25):773–795,

1963. Hans Ditmarsch, Joseph Y Halpern, Wiebe van der Hoek, and Barteld Pieter Kooi. Handbook

of epistemic logic. College Publications, 2015. Ronald Fagin and Joseph Y Halpern. Belief, awareness, and limited reasoning. Artificial

intelligence, 34(1):39–76, 1987. Ronald Fagin, Yoram Moses, Joseph Y Halpern, and Moshe Y Vardi. Reasoning about kno-

wledge. MIT press, 1995. Paul Gochet and Pascal Gribomont. Epistemic logic. In Handbook of the History of Logic,

volume 7, pages 99–195. Elsevier, 2006. Joseph Y Halpern. Should knowledge entail belief? Journal of Philosophical Logic, 25(5):

483–494, 1996. Joseph Y Halpern and YO Moses. Knowledge and common knowledge in a distributed sys-

tems. In proceedings of the 3rd ACM Conference on Principles of distributed computing,

1984. Joseph Y Halpern, Dov Samet, and Ella Segev. Defining knowledge in terms of belief: The

modal logic perspective. The Review of Symbolic Logic, 2(3):469–487, 2009. VF Hendricks and J Symons. Where’s the bridge? epistemic logic and epistemology. Philo-

sophical Studies, 128(1):2–26, 2006. Vincent F Hendricks. Mainstream and formal epistemology. Cambridge University Press,

2006. Vincent F Hendricks and Rasmus K Rendsvig. Hintikka’s knowledge and belief in flux. In Ja-

akko Hintikka on Knowledge and Game-Theoretical Semantics, pages 317–337. Springer, 2018. Jaakko Hintikka. Knowledge and belief: an introduction to the logic of the two notions. 1962. Jaakko Hintikka. Semantics for propositional attitudes. In Models for modalities, pages 87–

111. Springer, 1969. Jaakko Hintikka. Impossible possible worlds vindicated. In Game-theoretical semantics,

pages 367–379. Springer, 1979. Jaakko Hintikka. (2007) epistemology without knowledge and without belief. From the WAB

archives: A selection from the Bergen Wittgenstein archives’ Working Papers and audio- visual materials, 2005. Jaakko Hintikka and John Symons. Systems of visual identification in neuroscience: Lessons

from epistemic logic. Philosophy of Science, 70(1):89–104, 2003. Max O Hocutt et al. Is epistemic logic possible? Notre Dame Journal of Formal Logic, 13(4):

433–453, 1972. Wesley H Holliday. Epistemic logic and epistemology. In Introduction to Formal Philosophy,

pages 351–369. Springer, 2018. Mark Jago. Hintikka and cresswell on logical omniscience. Logic and Logical Philosophy, 15

(4):325–354, 2006. Mark Jago. The impossible: An essay on hyperintensionality. OUP Oxford, 2014. Simo Knuuttila. Modalities in medieval philosophy, volume 29. Routledge, 2019. Sarit Kraus and Daniel Lehmann. Knowledge, belief and time. In International Colloquium

on Automata, Languages, and Programming, pages 186–195. Springer, 1986. Franz Kutschera. Einführung in die intensionale Semantik. de Gruyter, 1976. Daniel Lehmann. Knowledge, common knowledge and related puzzles (extended summary).

In Proceedings of the third annual ACM symposium on Principles of distributed computing,

pages 62–67, 1984. Wolfgang LENZEN. Recent work in epistemic logic. Acta Philosophica Fennica, 1978. Wolfgang Lenzen. Glauben, wissen und wahrscheinlichkeit. systeme der epistemischen lo-

gik. 1985. David Lewis. Convention: A philosophical study. John Wiley and Sons, 2008. JJ Meyer. Ch., van der hoek, w.: Epistemic logic for ai and computer science. Cambridge

Tracts in Theoretical Computer Science, 41, 1995. John-Jules Ch Meyer. Epistemic logic. In The Blackwell Guide to Philosophical Logic, page

183 – 202. John Wiley & Sons, 2001. F Velázquez Quesada. Small Steps in the Dynamics of Information. PhD thesis, Dissertation,

ILLC, University of Amsterdam, 2011. Veikko Rantala. Urn models: a new kind of non-standard model for first-order logic. In

Game-Theoretical Semantics, pages 347–366. Springer, 1979. Rasmus K Rendsvig. Modeling semantic competence: A critical review of frege’s puzzle

about identity. In New Directions in Logic, Language and Computation, pages 140–157. Springer, 2010. Bryan Renne. Dynamic epistemic logic with justification. Citeseer, 2008. Burkhard C Schipper. Awareness. Available at SSRN 2401352, 2015. Robert Stalnaker. On logics of knowledge and belief. Philosophical Studies: An International

Journal for Philosophy in the Analytic Tradition, 128(1):169–199, 2006. Williamson Timothy. Knowledge and its Limits. Oxford University Press, Oxford, 2000. Johan Van Benthem. Epistemic logic and epistemology: The state of their affairs. Philo-

sophical Studies: An International Journal for Philosophy in the Analytic Tradition, 128(1): 49–76, 2006. Johan Van Benthem. Logical dynamics of information and interaction. Cambridge University

Press, 2011. Wiebe van der Hoek. Systems for knowledge and belief. 1993. Hans Van Ditmarsch and Gabriel Sandu. Jaakko Hintikka on Knowledge and Game- Theoretical Semantics, volume 12. Springer, 2018. Hans Van Ditmarsch, Wiebe van Der Hoek, and Barteld Kooi. Dynamic epistemic logic,

volume 337. Springer Science & Business Media, 2007. Franciscus Petrus Johannes Maria Voorbraak. As far as I know: Epistemic logic and uncer-

tainty. Universiteit Utrecht, Faculteit Wijsbegeerte, 1993.

Yanjing Wang. A logic of knowing how. In International Workshop on Logic, Rationality and

Interaction, pages 392–405. Springer, 2015. Yanjing Wang. Beyond knowing that: A new generation of epistemic logics. In Jaakko Hintikka

on Knowledge and Game-Theoretical Semantics, pages 499–533. Springer, 2018. Georg Henrik Wright. An essay in modal logic, volume 5. North-Holland Publishing Company,

1951.
