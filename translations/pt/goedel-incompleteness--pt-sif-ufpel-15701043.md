<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701043__goedel-incompleteness", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "goedel-incompleteness", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Gödel

Os Teoremas da Incompletude de

Gödel*

Autoria: Panu Raatikainen Tradução: Guilherme A. Cardoso

Revisão: Sérgio R. N. Miranda

Os dois teoremas da incompletude de Gödel estão entre os mais importantes resultados da lógica contemporânea e têm implicações profundas para várias questões. Esses teoremas dizem respeito aos limites da demonstrabilidade em teorias axiomáticas formais. O primeiro teorema da incompletude afirma que em qualquer sistema formal consistente F no qual uma certa quantidade de aritmética pode ser feita, há afirmações da linguagem de F

*RAATIKAINEN, P. ”Gödel’s Incompleteness Theorems”, In: ZALTA, E. N. The Stanford Encyclopedia of Philosophy, Spring Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/goedel-incompleteness/>. Acesso em: 20 jan. 2022.

The following is the translation of the entry on Gödel’s Incompleteness Theorems by Panu Raatikainen in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/> goedel-incompleteness/. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

que não podem ser demonstradas e nem refutadas em F. De acordo com o segundo teorema da incompletude, tal sistema formal não pode demonstrar que ele mesmo é consistente (assumindo que seja realmente consistente). Esses resultados tiveram grande impacto na filosofia da matemática e na lógica. Há tentativas de aplicar os resultados também em outras áreas da filosofia, como a filosofia da mente, mas essas tentativas são mais controversas. (Para uma discussão que contextualiza os teoremas da incompletude no trabalho matemático e filosófico de Gödel, vide o verbete Kurt Gödel9 da SEP.)

1. Introdução

1.1. Panorama

Os teoremas da incompletude de Gödel estão entre os mais importantes resultados da lógica contemporânea.Essas descobertas revolucionaram o entendimento da matemática e da lógica, e tiveram implicações dramáticas para a filosofia da matemática. Há também tentativas de aplicá-las em outras áreas da filosofia, mas a legitimidade de muitas dessas aplicações é mais controversa.

Para entender os teoremas de Gödel, primeiramente temos de explicar os conceitos-chave que lhes são essenciais, como “sistema formal”, “consistência” e “completude”. Grosso modo, uma sistema formal é um sistema de axiomas equipado com regras de inferência, que permitem a geração de novos teoremas. Há a exigência de que o conjunto de axiomas seja finito ou ao menos decidível, isto é, tem de haver um algorítmo (um método efetivo) que permita decidir mecanicamente se uma dada afirmação é ou não um axioma. Se essa condição é satisfeita, a teoria é chamada de “recursivamente axiomatizável”, ou, simplesmente, “axiomatizável”. As regras de inferência (de um sistema formal) são também operações efetivas, de tal modo que possamos sempre decidir mecanicamente se temos em mãos uma aplicação legítima de uma regra de inferência. Portanto, é também possível decidir para qualquer sequência finita de fórmulas se essa sequência é uma derivação genuína, ou uma prova, no sistema -

9N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/goedel/>. Acesso em: 20 jan. 2022

dados os axiomas e as regras de inferência desse sistema.

Um sistema formal é completo se para toda afirmação da linguagem do sistema ou a afirmação ou a sua negação pode ser derivada (isto é, demonstrada) no sistema. Um sistema formal é consistente se não há uma afirmação tal que tanto a afirmação ela mesma quanto a sua negação sejam deriváveis no sistema. Somente sistemas consistentes são de algum interesse nesse contexto, pois é um fato elementar da lógica que em um sistema formal inconsistente qualquer afirmação é derivável e, consequentemente, esse sistema é trivialmente completo.

Gödel estabeleceu dois teoremas da incompletude diferentes, embora relacionados, usualmente chamados de “primeiro teorema da incompletude” e “segundo teorema da incompletude”. A expressão “Teorema de Gödel” é algumas vezes usada para se referir à conjunção desses dois teoremas, mas pode se referir a cada um deles separadamente - usualmente ao primeiro. Com um desenvolvimento devido a J. Barkley Rosser em 1936, o primeiro teorema pode ser colocado, grosseiramente, nos seguintes termos:

Primeiro Teorema da Incompletude Todo sistema formal consistente F no qual uma certa quantidade de aritmética elementar possa ser executada é incompleto; ou seja, há afirmações na linguagem de F que não podem ser demonstradas e nem refutadas em F.

O teorema de Gödel não só diz que tais afirmações existem: o método da prova de Gödel explicitamente produz uma sentença especial que não é demonstrada e nem refutada em F; a afirmação “indecidível” pode ser produzida mecanicamente a partir de uma especificação de F. A sentença em questão é uma afirmação relativamente simples da teoria dos números, uma sentença pura da aritmética universal.

Um mal-entendido frequente é interpretar o primeiro teorema de Gödel como tendo mostrado que há verdades que não podem ser demonstradas. Contudo, isso é um erro, porque o teorema da incompletude não trata da demonstrabilidade em um sentido absoluto, mas só diz respeito à derivabilidade em algum sistema formal particular. Para qualquer afirmação A que não pode ser demonstrada em um sistema formal particular F, há, trivialmente, outros sistemas

formais em que A é provável (considere A como axioma). Por outro lado, há o sistema axiomático padrão extremamente poderoso da teoria de conjuntos de Zermelo-Fraenkel (denotado por ZF, ou, com o Axioma da Escolha [Choice], ZFC; vide a seção sobre os axiomas de ZFC no verbete sobre a Teoria dos Conjuntos publicado neste livro), que é mais do que suficiente para a derivação de toda a matemática ordinária. Pelo primeiro teorema de Gödel, há verdades aritméticas que não são prováveis em ZFC. Portanto, seria necessário um sistema que incorporasse métodos que fossem além de ZFC para prová-las. Há assim um sentido em que tais verdades não são prováveis com o uso dos métodos matemáticos e axiomas “ordinários” atuais e nem podem ser demonstradas de um modo que os matemáticos encarariam hoje como não problemático e conclusivo.

O segundo teorema de Gödel diz respeito aos limites das provas de consistência. Uma apresentação grosseira é a seguinte:

Segundo Teorema da Incompletude Para qualquer sistema consistente F no qual uma certa quantidade de aritmética elementar possa ser executada, a consistência de F não pode ser demonstrada em F mesmo.

No caso do segundo teorema, F tem de conter um pouco mais de aritmética do que no caso do primeiro teorema, que vale em condições muito fracas. É importante notar que esse resultado, como o primeiro teorema da incompletude, é um teorema sobre demonstrabilidade formal, ou derivabilidade (que é sempre relativa a algum sistema formal; nesse caso, o próprio F). Ele não diz qualquer coisa sobre se, para uma teoria particular T que satisfaz as condições do teorema, a afirmação “T é consistente” pode ser demonstrada, no sentido de ser mostrada verdadeira por um argumento conclusivo ou por uma prova geralmente aceita pelos matemáticos. Para muitas teorias, isso é perfeitamente possível.

1.2. Algumas Teorias Formalizadas

A existência de teorias incompletas é dificilmente surpreendente. Pegue uma teoria, mesmo uma teoria completa (vide exemplos abaixo), e retire algum axioma; a não ser que o axioma seja redundante, o sistema resultante será

incompleto. Os teoremas da incompletude, no entanto, lidam com um tipo de fenômeno de incompletude muito mais radical. Diferentemente do tipo de teorias trivialmente incompletas acima, que podem ser facilmente completadas, não há como completar as teorias relevantes; todas as suas extensões, enquanto forem ainda sistemas formais e por isso axiomatizáveis, são também incompletas. Elas permanecem, por assim dizer, eternamente incompletas e jamais podem ser completadas. Elas são “essencialmente incompletas”.

Nas primeiras (e um tanto relaxadas) apresentações dos teoremas da incompletude oferecidas acima, ocorre a exigência vaga de que “uma certa quantidade de aritmética elementar possa ser executada”. Agora é o momento de tornar isso mais preciso.

1.2.1. Teorias Aritméticas

O sistema de aritmética mais fraco que é usualmente considerado em conexão com a incompletude e indecidibilidade é a assim chamada “Aritmética de Robinson” (devida a Raphael M. Robinson; vide TARSKI; MOSTOWSKI; ROBINSON, 1953), denotada de maneira padrão por Q. Como axiomas, ela tem as sete seguintes suposições:

• ¬(0 = x′) • x′ = y′ →x = y • ¬(x = 0) →∃y(x = y′) • x + 0 = 0 • x + y′ = (x + y)′

• x × 0 = 0 • x × y′ = (x × y) + x

A interpretação pretendida de “x′” é a função de sucessor, e, obviamente, de + e ×, as funções de adição e multiplicação, respectivamente. “0” é a única constante e denota o número zero.

Acrescentando a esses axiomas elementares o axioma esquema da indução:

(IND) ϕ(0) ∧∀x[ϕ(x) →ϕ(x′)] →∀xϕ(x),

obtemos como resultado a Aritmética de Peano [Peano Arithmetic (PA)] de primeira ordem. Note que, diferentemente de Q, PA contém infinitamente muitos axiomas, porque todas as instâncias (infinitamente muitas) do esquema de indução, uma correspondente a cada fórmula ϕ(x) (com ao menos uma variável livre) da linguagem, são consideradas axiomas. Mas é uma tarefa mecânica e rotineira checar se uma dada sentença é uma instância desse esquema. PA é geralmente considerado o sistema padrão de aritmética de primeira ordem.

Outro sistema de aritmética natural e muito estudado, cuja força fica entre Q e PA, é a Aritmética Primitiva Recursiva (APR). Ela contém não só os axiomas de Q acima governando as funções de sucessor, adição e multiplicação, mas também axiomas definidores para todas as funções recursivas (vide o verbete Recursive Functions10 da SEP), e a aplicação do esquema de indução é restrita a fórmulas não quantificadas (isto é, não se permite que ϕ(x) contenha quaisquer quantificadores (ilimitados)).

No entanto, essencialmente o mesmo sistema é obtido se consideramos apenas os axiomas de Q e o esquema de indução restrito a, grosseiramente falando, fórmulas puramente existenciais (em termos técnicos, Σ0

1-fórmulas; vide abaixo) (isso foi primeiramente mostrado por PARSONS, 1970). Além disso, pode-se mostrar que a Σ0

1-indução é equivalente ao esquema de indução restrito a (grosseiramente falando) fórmulas puramente universais (Π0

1-fórmulas) (vide PARIS; KIRBY, 1978). APR pode também ser formulada como um cálculo equacional de “lógica livre”. APR é frequentemente considerada como a teoria de fundo não problemática em que vários outros sistemas, a legitimidade dos quais pode ser mais controversa, são estudados.

Um sistema muito mais forte do que PA, importante para os fundamentos da matemática, que será mencionado agora e na sequência, é a aritmética de segunda ordem PA2 (também frequentemente denotada por Z2). Ele é mais do que suficiente para desenvolver toda a análise e álgebra ordinárias. A sua linguagem é uma linguagem de primeira ordem duplamente sortida, ou seja, ela contém dois tipos de variáveis, variáveis de números x1, x2, ... (ou x, y, z...) e variáveis de propriedades X1, X2, ... (ou X, Y, Z), em que propriedades são

10N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/recursive-functions/>. Acesso em: 20 jan. 2022

extensionalmente concebidas (vide o verbete Second-order and Higher-order Logic11 da SEP). Como axiomas, ele inclui, além dos axiomas básicos de PA, todas as instâncias do esquema de compreensão de segunda ordem:

∃X∀x[Xx ↔ϕ(x)]

em que ϕ(x) pode ser qualquer fórmula da linguagem de PA2 na qual X não ocorra livre. (Deve-se mencionar que PA2 pode também ser formulado com o acréscimo à linguagem da noção primitiva de pertinência a conjuntos (∈), encarando as variáveis X, Y, Z... como percorrendo explicitamente conjuntos e reformulando a compreensão de segunda ordem nos seguintes termos: ∃X∀x [x ∈X ↔ϕ(x)].)

PA2 é uma teoria muito forte. Pelo método de interpretações (vide abaixo), pode-se mostrar que ela é, do ponto de vista da teoria da prova, tão forte quanto a teoria dos conjuntos de Zermelo-Fraenkel ZFC sem o axioma do conjunto potência [Power-set], que podemos chamar de ZFC −Pow (enquanto a teoria padrão, PA de primeira ordem, é similarmente equivalente, do ponto de vista da teoria da prova, a ZFC sem o axioma da infinitude, ZFC −Inf). (vide a seção sobre os axiomas de ZFC no verbete sobre a Teoria dos Conjuntos publicado neste livro).

Obviamente, assume-se que os nossos sistemas formais são todos equipados com um sistema de regras de inferência (e possivelmente de alguns axiomas lógicos), usualmente algum sistema padrão de lógica clássica (embora os teoremas da incompletude não pressuponham essencialmente a lógica clássica, mas também se apliquem a sistemas como a lógica intuicionista). Os sistemas padrões acima vêm com a lógica clássica. A notação padrão F ⊢A é usada para exprimir (no nível metalógico) que A é derivável de F, ou seja, que há uma prova de A em F, ou, em outros termos, que A é um teorema de F. De acordo com isso, F̸ ⊢A significa que A não é derivável em F.

Para resumir: quando se diz, no contexto dos teoremas da incompletude, que “uma certa quantidade de arimética elementar possa ser executada” no sistema, isso usualmente significa que o sistema contém ARP ou ao menos Q.

11N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/logic-higher-order/>. Acesso em: 20 jan. 2022.

Para o primeiro teorema da incompletude, Q é suficiente; para as provas padrão do segundo teorema, algo como ARP, no mínimo, é necessário. Há uma versão do segundo teorema da incompletude para Q (vide BEZBORUH; SHEPHERDSON, 1976), mas tem havido algum debate sobre se a afirmação relevante em Q pode realmente ser entendida como exprimindo a consistência, visto ser Q muito fraco (vide KREISEL, 1958; BEZBORUAH; SHEPHERDSON, 1976; PUDlÁK, 1996; FRANKS, 2009).

1.2.2. Teorias não Formuladas na Linguagem da Aritmética

Obviamente, há muitas teorias importantes e interessantes na matemática que não são formuladas na linguagem da aritmética. No entanto, a aplicabilidade dos teoremas da incompletude podem ser dramaticamente estendidas para fora da linguagem da aritmética de primeira ordem e suas extensões, quando se nota que tudo o que é preciso é que teorias fracas como Q e ARP possam ser interpretadas no sistema em questão. Mais importante ainda, isso envolve vários sistemas de teoria dos conjuntos. Por exemplo, os teoremas da incompletude valem para ZFC −Inf (isto é, ZFC sem o axioma da infinitude) e todas as suas extensões, não importa quão fortes (à medida que sejam axiomatizáveis).

Grosso modo, uma teoria T1 é interpretável em outra teoria T2 se os conceitos primitivos e o escopo das variáveis de T1 são definíveis em T2 de tal modo que é possível traduzir todo teorema de T1 em um teorema de T2. Não se deve entender essas interpretações como oferecendo algo como a sinonímia intuitiva. Duas teorias podem dizer respeito a assuntos radicalmente diferentes e, ainda assim, como sistemas formais, uma pode ser interpretada na outra. (Como ilustração: uma teoria simples de ancestrais pode ser, tomada como um sistema formal, interpretada na aritmética; obviamente, isso não quer dizer que coisas como avós sejam números). O que é importante é que a interpretabilidade preserva certas propriedades formais de teorias, sendo a consistência a mais importante: se T1 é interpretável em T2 e T2 é consistente, T1 é também consistente. É certo que qualquer sistema em que Q possa ser intepretada é essencialmente incompleto. Para qualquer teoria em que Q possa ser

interpretada, a incompletude poderia ser demonstrada também diretamente; por exemplo, em várias teorias da teoria dos conjuntos, pode-se codificar fórmulas e derivações (em vez de números) por conjuntos, “Conjuntos de Gödel”, e proceder de modo usual (vide FITTING, 2007). No entanto, para a maioria dos propósitos, é muito mais simples estabelecer a interpretabilidade de Q na teoria em questão.

Em suma, quando se diz que “uma certa quantidade de aritmética elementar pode ser executada no sistema”, o que se quer dizer é ou que o sistema é uma extensão axiomatizável de Q ou que Q pode ser interpretada nesse sistema. (No caso envolvendo (provas padrão do) segundo teorema da incompletude, substitua ARP por Q).

1.2.3. Algumas exceções: Teorias Completas

Por outro lado, nem todas as teorias da aritmética são incompletas. A teoria com apenas a adição de números naturais sem a multiplicação (frequentemente chamada de “Aritmética de Presburger”), por exemplo, é completa (e decidível) (PRESBURGER, 1929), assim como é a teoria da multiplicação de inteiros positivos (SKOLEM, 1930). Essas teorias, no entanto, são muito fracas. E de qualquer modo, ao menos uma teoria que trata tanto da adição quanto da multiplicação é necessária. Mais importante ainda, a teoria da aritmética dos números reais de primeira ordem mais natural (com tanto adição quanto multiplicação), a assim chamada “teoria de campos fechados reais” (CFR), é tanto completa quanto decidível, como foi mostrado em TARSKI, 1948; ele também demonstrou que a teoria de primeira ordem da geometria euclidiana é completa e decidível. Assim, deve-se ter em mente que há algumas teorias não triviais e interessantes às quais os teoremas de Gödel não se aplicam.

1.3. A Relevância de Tese de Church-Turing

Gödel originalmente estabeleceu apenas a incompletude de uma teoria P particular, embora muito compreensiva, uma variante do sistema de Russell de teoria dos tipos PM (de Principia Mathematica, vide as seções sobre Paradoxos

e Teorias dos Tipos de Russell nos verbetes Type Theory12 e Principia Mathematica13 da SEP), e toda extensão de P com a mesma linguagem, cujo conjunto de axiomas seja primitivo recursivo. Ele também sugeriu, embora não tenha demonstrado, que a prova poderia ser adaptada a fim de também ser aplicada a sistemas de axiomas padrão da teoria dos conjuntos, como ZFC. Embora tenha sido mostrado que Gödel de fato já tinha um resultado muito geral, na época não era claro quão geral era esse resultado (vide Seção 5.)

O que então faltava era uma análise da noção intuitiva de decidibilidade, necessária na caracterização da noção de um sistema formal arbitrário. Lembre-se que o conjunto de axiomas e a relação de prova de um sistema formalizado são necessários para a decidibilidade. Os matemáticos e lógicos têm implicitamente usado a noção intuitiva de método de decisão desde a antiguidade, e quando se perguntava por uma solução positiva, era suficiente que se apresentasse um método concreto que fosse intutivamente percebido por todos como um método mecânico. Para os resultados limitativos gerais, como os teoremas gerais da incompletude, ou os resultados de indecidibilidade (vide Seção 4.2), no entanto, uma explicação matemática precisa da noção seria necessária. Em vez de conjuntos decidíveis ou propriedades, geralmente se considera funções ou operações efetivas ou computáveis, mas de fato esses são apenas dois lados da mesma moeda - a conversa sobre um pode ser facilmente transcrita na conversa sobre o outro.

Gödel (1934), Alonzo Church (1936a,1936b) e Alan Turing (1936-1937) chegaram independentemente a diferentes propostas para uma definição matemática exata de funções computáveis, e, consequentemente, de conjuntos decidíveis (de números). Essas propostas, no entanto, se mostraram equivalentes. A cuidadosa análise conceitual de Turing que usa máquinas ficcionais e abstratas (hoje em dia convencionalmente chamadas de “Máquinas de Turing”; vide o capítulo sobre as Máquinas de Turing publicado neste livro) foi particularmente importante, como o próprio Gödel enfatizou (vide GÖDEL, 1963).

12N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/type-theory/index.html#> ParaRussTypeTheo. Acesso em: 20 jan. 2022. 13N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/principia-mathematica/>. Acesso em: 20 jan. 2022.

A equação da noção intuitiva com algumas dessas explicações matemática é geralmente chamada de “A Tese de Church-Turing”. Por razões históricas, o rótulo “função recursiva” tem sido dominante na literatura lógica. Consequentemente, conjuntos decidíveis são frequentemente chamado de “conjuntos recursivos”. (vide os verbetes Computability and Complexity14, Recursive Functions15 e Church-Turing Thesis16 da SEP).

Para uma compreensão adequada dos resultados de incompletude e indecidibilidade, é vital entender a diferença entre duas noções centrais a respeito de conjuntos. Em primeiro lugar, pode haver um método mecânico que decide se algum número dado pertence ou não ao conjunto em questão (e nesse caso o conjunto é chamado de “decidível” ou “recursivo”), e, em segundo lugar, pode haver um método mecânico que gera ou lista os elementos do conjunto, número por número. Neste último caso, o conjunto é chamado de “recursivamente enumerável” (r.e.), quer dizer, ele pode ser efetivamente gerado ou é “semi-decidível”. É um resultado fundamental da teoria da computabilidade (ou “Teoria das Funções Recursivas”) que há conjuntos semi-decidíveis, conjuntos que podem ser efetivamente gerados (isto é, são recursivamente enumeráveis), mas não são decidíveis (isto é, não recursivos). De fato, essa é, em um nível bem abstrado, a essência do primeiro teorema da incompletude. No entanto, se tanto um conjunto quanto o seu complemento são recursivamente enumeráveis, o conjunto é recursivo, ou seja, decidível.

2. O Primeiro Teorema da Incompletude

Nesta seção, as linhas principais da prova do primeiro teorema da incompletude são esboçadas. Para mais detalhes da prova, o leitor interessado pode consultar os complementos deste capítulo: Numeração de Gödel e O Lema da Diagonalização.

14N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/computability/>. Acesso em: 20 jan. 2022. 15N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/recursive-functions/>. Acesso em: 20 jan. 2022. 16N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/church-turing/>. Acesso em: 20 jan. 2022.

2.1. Preliminares

O termo formal (“numeral”) que canonicamente denota o número natural n é abreviado como n. Na linguagem padrão da aritmética usada neste verbete, o número n é denotado pelo termo 0′...′, em que o símbolo de sucessor “′” é repetido n vezes. Ou seja, numerais que nomeiam 1,2,3,... são 0′, 0′′, 0′′′,... e abreviados por 1, 2, 3, ...

Em sua prova original, Gödel usou a sua noção específica de ω-consistência, e para alguns propósitos é ainda conveniente seguir a abordagem inicial de Gödel. Uma teoria formalizada F é ω-consistente se não é o caso que para alguma fórmula A(x), tanto F ⊢ ¬A(n) para todo n quanto F ⊢∃xA(x). Naturalmente, isso implica a consistência normal, e segue-se da suposição de que os números naturais satisfazem os axiomas de F.

Na verdade, um caso especial simples de ω-consistência é aqui suficiente: a suposição é apenas necessária com respeito ao que os lógicos chamam de Σ0

1-fórmulas; essas são, grosseiramente falando, as fórmulas existenciais puras; de modo mais preciso, fórmulas da forma ∃x1∃x2...∃xnA, em que A não contém qualquer quantificador livre (A pode conter quantificadores universais ligados ∀x < t e existenciais ligados ∃x < t). Essa ω-consistência restrita é chamada de 1-consistência.

A ω-consistência e a 1-consistência são noções puramente sintáticas. Se o uso das noções de verdade e falsidade é permitido, a suposição de 1-consistência pode ser exprimida intuitivamente simplesmente como a exigência de que o sistema formal em questão não prove quaisquer Σ0

1-sentenças falsas (isto é, o sistema é correto ao menos no caso de tais sentenças). De agora em diante, assume- se que os sistemas formalizados sob consideração contêm Q e são ao menos 1- consistentes, a não ser que seja de outro modo especificado.

2.2. Representabilidade

A prova de Gödel também requer a noção de representabilidade de conjuntos e relações no sistema formal F. Mais precisamente, duas noções relacionadas são necessárias.

Um conjunto S de números naturais é fortemente representável em F se há uma fórmula A(x) da linguagem de F com uma variável livre x tal que para todo número natural n:

n ∈S ⇒ F ⊢A(n); n /∈S ⇒ F ⊢¬A(n),

Um conjunto S de números naturais é fracamente representável em F se há uma fórmula A(x) na linguagem de F tal que para todo número natural n:

n ∈S ⇔F ⊢A(n).

É óbvio como todas essas noções são generalizadas para relações de muitos lugares. Há também noções relacionadas de representabilidade para funções. Como os resultados de incompletude em particular nos ensinam, há conjuntos que são apenas fracamente, mas não fortemente, representáveis (o exemplo central sendo o conjunto de afirmações prováveis no sistema).

[Aviso: Aqui a terminologia na literatura varia um pouco: “fortemente representa” é algumas vezes denominado por expressões como “representa”, “exprime numericamente”, “bi-numera”, “define” ou “define fortemente”; “fracamente representa” é por sua vez exprimido por expressões como “representa”, “define”, “define fracamente” ou “numera”. Deve-se ter cuidado aqui, focar nas definições relevantes e não se deixar enganar pelas palavras].

No caso de ambos os tipos de representabilidade (fraca e forte), há sempre uma Σ0

1-fórmula existencial simples, que (fraca ou fortemente) representa o conjunto em questão, e usualmente tal fórmula é usada para representar S.

Embora essas noções sejam relativas ao sistema formal, mostrou-se que a representabilidade forte e fraca são extremamente estáveis. De modo bem independente do sistema formal particular escolhido, exatamente os conjuntos (relações) decidíveis, ou recursivos, são fortemente representáveis, e exatamente os conjuntos (relações) semi-decidíveis, ou recursivamente enumeráveis, são fracamente representáveis. Isso vale para todos os sistemas formalizados que contêm a aritmética de Robinson Q, da própria aritimética de Robinson até os sistemas de axiomas mais fortes da teoria dos conjuntos como ZFC e além

(enquanto forem (recursivamente) axiomatizáveis). Em vez de usar a noção de “representabilidade”, Gödel fez uma abordagem diferente falando de conjuntos como sendo “decidíveis no sistema formal F” (“entscheidungsdefinit”). Se as provas de F são sistematicamente geradas, será eventualmente determinado, para qualquer número dado n, se ele pertence a S ou não - dado que S é fortemente representável em F.

Em suma, temos:

Teorema da Representabilidade: Em qualqeur sistema formal consistente que contém Q:

1 Um conjunto (ou relação) é fortemente representável se, e somente se, é recursivo; 2 Um conjunto (ou relação) é fracamente representável se, e somente se, é recursivamente enumerável.

Ambas as noções de representabilidade - forte e fraca - têm de ser claramente distinguidas da mera definibilidade (no sentido padrão da palavra). Um conjunto S é definível na linguagem da aritmética se há uma fórmula A(x) na linguagem tal que A(n) é verdadeiro na estrutura padrão dos números naturais (a interpretação pretendida) se, e somente se, n ∈S. Há muitos conjuntos que podem ser definidos na linguagem da aritmética, mas não (mesmo fracamente) representados em algum F, tal como o conjunto das fórmulas consistentes, o conjunto de sentenças que não podem ser demonstradas no sistema F, ou o conjunto de equações Diofantinas sem soluções (vide abaixo).

2.3. Aritmetização da Linguagem Formal

O próximo passo essencial na prova de Gödel é tomar a linguagem de um sistema formal, que é sempre precisamente definida (isso é parte de ser um sistema formal), e fixar uma correspondência de um certo tipo entre as expressões dessa linguagem e o sistema de números naturais - uma codificação, “aritmetização”, ou “numeração de Gödel”, da linguagem. Há muitos modos possíveis de realizar essa tarefa, e os detalhes não importam realmente (para

mais detalhes de uma abordagem bem padrão, vide o complemento deste capítulo sobre a Numeração de Gödel). O ponto essencial é que o mapeamento escohido seja efetivo: é sempre possível passar, de um modo puramente mecânico, de uma expressão ao seu número de codificação, e do número à expressão correspondente. Hoje em dia, devido à familiaridade com computadores e com o fato de que tantas coisas podem ser coficiadas com os números 0 e 1, a possibilidade de tal aritmização dificilmente é surpreendente.

Grosso modo, o procedimento é o seguinte. Em primeiro lugar, os símbolos primitivos da linguagem são emparelhados com números naturais distintos, “números simbólicos”. Um pouco de teoria dos números é então suficiente para codificar sequências de números por números singulares. Consequentemente, a cada uma das fórmulas bem formadas, como sequências de símbolos primitivos, é atribuído um único número. Finalmente, derivações, ou provas, do sistema, sendo sequências de formulas, são aritmetizadas, e elas recebem números específicos. Tal código, o “número de Gödel” de uma fórmula, é denotado como ⌜A⌝, e similarmente para derivações.

Desse modo, propriedades sintáticas, relações e operações são refletidas na aritmética: por exemplo, neg(x) é a função aritmética que envia o número de Gödel de uma fórmula ao número de Gödel de sua negação; em outros termos, neg(⌜A⌝) = (⌜¬A⌝); similarmente, impl(x, y) é a função que mapeia os números de Gödel de um par de fórmulas ao número de Gödel da implicação das fórmulas: impl(⌜A⌝, ⌜B⌝) = ⌜A →B⌝; e assim por diante. Há uma fórmula aritmética, chamada de Fmla(x), que é verdadeira para n sse n é o número de Gödel de uma fórmula bem formada do sistema. Há também uma fórmula aritmética M(x, y, z) que é verdadeira exatamente se temos uma aplicação válida da regra de inferência do modus ponens para algumas fórmulas A e B com x = ⌜A⌝, y = ⌜A →B⌝e z = ⌜B⌝; etc. Desse modo, todas as propriedades e operações sintáticas podem ser simuladas ao nível numérico, e, além disso, elas são fortemente representáveis em todas as teorias que contêm Q.

Como é decidível (pela definição de sistemas formais) se uma dada sequência de fórmulas constitui uma prova de uma dada sentença, de acordo com as regras do sistema formal F escolhido, a relação binária “x é (o número de

Gödel de) uma prova da fórmula (com o número de Gödel) y” pode ser fortemente representada em todos os sistemas que contêm Q, e assim em F em particular. Vamos denotar a fórmula que fortemente representa essa relação em F mesmo como PrfF (x, y). A propriedade de ser provável em F pode então ser definida como ∃xPrfF (x, y). Vamos abreviar esse predicado de demonstrabilidade formalizado como ProvF (x). Segue-se que este último é fracamente representável (embora, como se verificou, não fortemente):

F ⊢A ⇒F ⊢ProvF (⌜A⌝).

Sempre é possível escolher o predicado de demonstrabilidade ProvF (x) como sendo uma Σ0

1-fórmula.

2.4. Diagonalização ou “Auto-referência”

O próximo e talvez um tanto surpreendente ingrediente da prova de Gödel é o seguinte lema importante (ainda assumimos que F é um sistema formal que contém Q):

Lema da Diagonalização Seja A(x) uma fórmula arbitrária da linguagem de F com uma única variável livre. Então, uma sentença D pode ser mecanicamente construída, tal que:

F ⊢D ↔A(⌜D⌝).

(para um esboço da prova, vide o complemento deste capítulo sobre o Lema da Diagonalização)

Na literatura, esse lema é algumas vezes chamado de “lema da auto-referência” ou “lema do ponto fixo”. Ele tem muitas aplicações importantes além dos teoremas da incompletude.

Diz-se com frequência que, dada uma propriedade denotada por A(x), a sentença D é uma sentença auto-referencial que “diz acerca de si mesma” que ela tem a propriedade A. Tais figuras de linguagem podem ser heuristicamente

úteis, mas elas são também facilmente enganadoras e sugerem em excesso. Por exemplo, note que o lema só oferece uma equivalência material (provável) entre D e A(⌜D⌝) (que afirma que ambos os lados têm de ter o mesmo valor de verdade) e não afirma qualquer tipo de semelhança de significado. Em particular, D e A(⌜D⌝) não são de forma alguma idênticas - e nem o são ⌜D⌝e ⌜A(⌜D⌝)⌝.

2.5. O Primeiro Teorema da Incompletude - Prova Completada

Para completar a prova, o Lema da Diagonalização é aplicado ao predicado de demonstrabilidade negada ¬ProvF (x): isso nos dá a sentença GF tal que:

(G) F ⊢GF ↔¬ProvF (⌜GF ⌝).

Assim, pode-se mostrar, mesmo em F, que GF é verdadeira se e somente se não é provável em F.

Não é difícil mostrar que GF não é nem provável e nem refutável em F, se F é somente 1-consistente.

Para a primeira parte, assuma que GF seja provável. Então, pela representabilidade fraca de demonstrabilidade-em-F por ProvF (x), F provaria também ProvF (⌜GF ⌝). No entanto, porque F de fato também prova a equivalência (G), ou seja, F ⊢GF ↔¬ProvF (⌜GF ⌝), F então demonstraria ¬GF também. Mas isso significaria que F é inconsistente. Em suma, se F é consistente, então GF não é provável em F. Para essa primeira parte, a suposição da simples consistência é suficiente.

Para a segunda parte, tem-se de assumir que F é 1-consistente (se ProvF (⌜GF ⌝) foi escolhido de tal modo que é uma Σ0

1-sentença; de outro modo, a suposição mais geral da ω-consistência é exigida).

Assuma que F ⊢¬GF . Então F não pode demonstrar GF , pois, de outro modo, F seria simplesmente inconsistente. Por isso, nenhum número natural n é o número de Gödel de uma prova de GF , e porque a relação de prova é fortemente representável, para todo n, F ⊢¬PrfF (n, ⌜GF ⌝). Se também F ⊢∃xPrfF (x, ⌜GF ⌝), F não é 1-consistente, contrariamente à suposição.

Portanto, F não prova ∃xPrfF (x, ⌜GF ⌝); em outros termos, pela definição de ProvF (x), F não prova ProvF (⌜GF ⌝). Pela equivalência (G), F também não prova ¬GF .

O Primeiro Teorema da Incompletude de Gödel Assuma que F é um sistema formalizado que contém a aritmética de Robinson Q. Então uma sentença GF da linguagem de F pode ser mecanicamente construída de F, tal que:

i. Se F é consistente, então F̸ ⊢GF . ii. Se F é 1-consistente, então F̸ ⊢¬GF .

Uma tal afirmação independente ou “indecidível” (ou seja, nem provável e nem refutável em F) GF em F é geralmetne chamada de “sentença de Gödel de F”.

De fato, em circunstâncias favoráveis, pode-se mostrar que GF é verdadeira, desde que F seja realmente consistente. Esse é o caso se, por exemplo, o predicado de demonstrabilidade ProvF (x) for escolhido como uma Σ0

1-fórmula: a sentença de Gödel pode então ser provada como equivalente à fórmula universal ∀x¬ProfF (x, ⌜GF ⌝). Tais fórmulas podem ser provadas falsas sempre que forem de fato falsas: se falsa, haveria um número n tal que F ⊢ProfF (n, ⌜GF ⌝) (isso já vale para Q). Isso, no entanto, contradiria o teorema da incompletude. Portanto, GF não pode ser falsa, e tem de ser verdadeira. Por essa razão, a sentença de Gödel é frequentemente chamada de “verdadeira mas não provável”.

Não se deve ficar confuso sobre este ponto: “O Teorema de Gödel” é o resultado geral de incompletude que diz respeito a uma grande classe de sistemas formais, enquanto a “sentença de Gödel” é a sentença construída, formalmente indecidível, que varia de um sistema formal para outro. Essa é a razão por que é importante incluir o subscrito F em GF . Além disso, não se deve confundir dois sentidos diferentes de “indecidível” nesse contexto. Por um lado, uma sentença particular, como a sentença de Gödel, pode ser indecidível no sentido de ser independente, ou seja, nem provável e nem refutável no sistema escolhido. Por outro lado, uma teoria pode ser indecidível (vide abaixo) no

sentido de que não há um método de decisão para determinar, a respeito de uma dada sentença arbitrária da linguagem, se ela é derivável na teoria (assim, este último sentido de “indecidível” diz respeito, por assim dizer, a uma classe infinita de afirmações).

Em explicações informais do primeiro teorema da incompletude, frequentemente se diz que a sentença de Gödel GF “diz de si mesma que ela não é provável”. Essas afirmações imprecisas, no entanto, não deveriam ser tomadas literalmente. Há inúmeras razões para concluir que, ao menos em geral, as sentenças de Gödel não dizem realmente algo substancial acerca de si mesmas (MILNE, 2007, é uma análise cuidados dessas questões); por exemplo, como anteriormente notamos sobre o Lema da Diagonalização, usualmente trabalha-se aqui com equivalências materiais.

O Desenvolvimento de Rosser - da ω-consistência à Consistência

Em 1936, J. Barkley Rosser fez um avanço importante que tornou possível nos livrarmos da suposição desajeitada da ω-consistência na prova do primeiro teorema de Gödel. Para esse fim, Rosser introduziu um “predicado de demonstrabilidade” novo, e em certa medida artificial, Prov∗(x), que era construído, informalmente, do seguinte modo:

Existe um y tal que y é o número de Gödel de uma prova da fórmula com o número de Gödel x, e não existe um z menor do que y tal que z é o número de Gödel de uma prova da negação da fórmula com o número de Gödel x.

Mais formalmente:

Prov∗(x) =def ∃y[PrfF (y, x) ∧∀z < y(¬PrfF (z, neg(x)))],

em que PrfF (y, x) é a relação de prova padrão discutida anteriormente. Se o sistema formal F sob consideração é realmente consistente, o predicado de demonstrabilidade de Rosser é co-extensional com o predicado

ordinário de demonstrabilidade. Aplicando o Lema da Diagonalização à negação do predicado de demonstrabilidade de Rosser Prov∗(x), obtemos:

A Modificação de Rosser do Primeiro Teorema (Rosser 1936) Seja F um sistema consistente formalizado que contém Q. Então há uma sentença RF da linguagem de F tal que nem RF nem ¬RF é provável em F.

2.6. Incompletude e Modelos não-standard

É esclarecedor refletir sobre o primeiro teorema da incompletude também de uma perspectiva da teoria de modelos - embora o teorema em si mesmo de modo nenhum exija tal coisa. É possível concluir que qualquer teoria F que satisfaz as condições que o teorema coloca deve possuir, além da interpretação pretendida ou “modelo padrão” (no caso da teorias aritiméticas, a estrutura dos números naturais), interpretações não pretendidas ou “modelos não standard” - que nenhuma dessas teorias pode excluir estes últimos e fixar univocamente a interpretação pretendida. Se há afirmações independentes tais como GF , F tem de ter modelos que satisfazem GF e modelos que pelo contrário satisfazem ¬GF . Como ¬GF é equivalente a ∃xPrfF (x, ⌜GF ⌝), os últimos modelos têm de ter entidades que satisfazem à fórmula PrfF (x, ⌜GF ⌝). E ainda sabemos (visto que PrfF (x, y) fortemente representa a relação de prova) que para qualquer numeral n, F pode provar ¬PrfF (n, ⌜GF ⌝). Portanto, nenhum número natural n pode servir de testemunha para a fórmula. Segue-se que qualquer modelo não standard como esse tem de conter, além dos números naturais (denotações dos numerais n), “infinitos” números não naturais depois dos números naturais.

O estudo dos modelos não standard não começou com os resultados de Gödel - Skolem, em particular, já estava anteriormente ciente desses modelos em um contexto diferente (ele descobriu que as teorias de primeira ordem da teoria dos conjuntos têm modelos reduzidos não naturais, que são os modelos

contáveis, em SKOLEM, 1922; vide o verbete Skolem’s Paradox17 da SEP) - mas o primeiro teorema da incompletude esclarece a existência de modelos não standard no contexto da aritmética, enquanto os modelos não standard esclarecem o primeiro teorema da incompletude. Modelos não standard têm se tornado desde então um área rica na lógica matemática (vide BOOLOS; JEFFREY, 1989: cap. 17; KAYE, 1991).

3. O Segundo Teorema da Incompletude

3.1. Preliminares

Informalmente, o raciocínio que conduz ao segundo teorema da incompletude é relativamente simples. Dado o predicado da demonstrabilidade aritmetizado, é também fácil apresentar uma afirmação de consistência aritmetizada: escolha alguma fórmula manifestadamente inconsistente (nas teorias aritméticas, uma escolha padrão é (0 = 1); vamos denotá-la por ⊥; (a contraparte artimetizada de) a consistência do sistema pode ser então definida como ¬ProvF (⌜⊥⌝). Vamos abreviar essa fórmula por Cons(F). A prova da primeira parte do primeiro teorema da incompletude (isto é, o caso (i) acima) pode ser presumivelmente formalizada em F (na prática, isso certamente seria intrincado). Obtemos então:

F ⊢Cons(F) →GF ,

em que GF é a sentença de Gödel para F oferecida pelo primeiro teorema. Se Cons(F) fosse provável em F, então GF também seria provável, por lógica simples. Isso contradiria o primeiro teorema de Gödel. Consequentemente, Cons(F) também não pode ser provável em F.

O Segundo Teorema da Incompletude de Gödel Assuma que F é um sistema consistente formalizado que contém a aritmética elementar. Então F̸ ⊢Cons(F).

17N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/paradox-skolem/>. Acesso em: 20 jan. 2022.

Há uma questão filosófica importante que deveria ser aqui mencionada: como se encontra, o segundo teorema da incompletude de Gödel só estabelece a não demonstrabilidade de uma sentença, Cons(F). Mas essa sentença realmente exprime que F é consistente? (Compare essa questão com a observação acima de que GF não exprime, estritamente falando, a sua própria não demonstrabilidade). Além disso, não poderia haver outras sentenças que são prováveis e também exprimem a consistência de F?

Oferecer uma prova rigorosa do segundo teorema em uma forma mais geral cobrindo todas essas sentenças, no entanto, mostrou-se muito complicado. A razão básica para isso é a seguinte: diferentemente do primeiro teorema, não é qualquer predicado de demonstrabilidade que seja meramente extensionalmente adequado que funciona para a formalização da afirmação de consistência. O modo de apresentação faz toda a diferença. Por exemplo, o predicado de demonstrabilidade de Rosser mencionado acima não serviria; pode-se provar a “consistência” de F em F, se a consistência é exprimida nos termos do predicado de demonstrabilidade de Rosser. Tem-se então de acrescentar algumas condições para o predicado de demonstrabilidade para a prova do segundo teorema da incompletude seguir em frente. Seguindo Feferman (1960), costuma-se dizer que enquanto o primeiro teorema e seus relativos são resultados extensionais, o segundo teorema é intensional: tem de ser possível pensar que Cons(F) em algum sentido exprime a consistência de F - que ele realmente significa que F é consistente.

3.2. Condições de Derivabilidade

A prova do segundo teorema da incompletude requer que o predicado de demonstrabilidade em F satisfaça algumas condições que são usadas nos detalhes da prova. Há vários conjuntos diferentes de condições que servem a esse propósito.

A primeira prova detalhada do segundo teorema da incompletude apareceu em Hilbert e Bernays 1939 (principalmente redigido por Bernays), embora para só uma teoria específica, PA. Ela usa um complicado conjunto de condições para o predicado de demonstrabilidade. Essas condições eram mais

lemas técnicos requeridos para uma prova particular do que algum tipo de análise dos predicados de demonstrabilidade “naturais”. Uma lista mais elegante, e agora padrão, de “condições de derivabilidade” foi apresentada por Löb (1955) - embora o seu uso pretendido fosse um pouco diferente (vide abaixo).

As Condições de Derivabilidade de Löb

(D1) F ⊢A ⇒F ⊢ProvF (⌜A⌝). (D2) F ⊢ProvF (⌜A⌝) →(⌜ProvF (⌜A⌝)⌝). (D3) F ⊢ProvF (⌜A⌝) ∧ProvF (⌜A →B⌝) →ProvF (⌜B⌝).

(D1) é simplesmente a reafirmação da exigência da prova do primeiro teorema de que a demonstrabilidade seja fracamente representável. Grosso modo, (D2) exige que a totalidade da demonstração de (D1) para o candidato ao predicado de provabilidade ProvF possa ser ela mesma formalizada em F. Finalmente, (D3) exige que o predicado de demonstrabilidade seja fechado sob o Modus Ponens.

Se a aritmetização do predicado de demonstrabilidade realmente satisfizer essas condições, o segundo teorema pode ser provado. Seja GF mais uma vez a sentença de Gödel para F dada no primeiro teorema. Não é difícil mostrar, usando as condições de derivação, que:

F ⊢GF ↔Cons(F).

Isso imediatamente produz a não demonstrabilidade de Cons(F), dado o primeiro teorema da incompletude.

Além disso, Jeroslow (1973) demonstrou, com um artifício engenhoso, que é de fato possível estabelecer o segundo teorema sem (D3). No entanto, em alguns outros casos (como quando se prova o teorema de Löb; vide abaixo), e na Lógica da demonstrabilidade, todas as três condições são ainda requeridas.

3.3. A Abordagem Alternativa de Feferman do Segundo Teorema

Sob a suposição de que o predicado de demonstrabilidade para uma teoria satisfaz as condições de derivabildiade (ou, pelo artifício de Jeroslow, ao menos D1 e D2), é relativamente simples provar o caso relevante do segundo teorema da incompletude. No entanto, na prática temos de estabelecer caso a caso se um predicado de demonstrabilidade aritmetizado proposto realmente satisfaz as condições, e tipicamente esse procedimento é longo e tedioso.

Essa desvantagem, entre outras coisas (vide FEFERMAN, 1997), levou Solomon Feferman no final da década de 1950 a buscar uma linha alternativa de ataque ao segundo teorema (vide FEFERMAN, 1960). Feferman aborda a questão em dois passos. Primeiramente, ele isola a fórmula ProvFOL(x) que aritmetiza alguma noção padrão de derivabilidade na lógica de primeira ordem a fim de permitir-nos fixar uma fórmula escolhida para a demonstrabilidade na lógica. Como o conjunto de axiomas não lógicos do sistema em questão são apresentados é deixado em aberto nesse estágio. Em segundo lugar, Feferman busca uma restrição adequada para apresentar os axiomas. Entre as fórmulas da linguagem da aritmética, ele isola o que ele chama de PR- e RE-fórmulas. As primeiras correspondem às definições canônicas primitivas-recursivas (PR) na aritmética, e as segundas às generalizações existenciais das primeiras. Todo conjunto recursivamente enumerável (RE) pode ser definido por uma fórmula do segundo tipo; essas são justamente as Σ0

1-fórmulas. Essas duas classes são facilmente discriminadas puramente por suas formas sintáticas. (De fato, pelo Teorema MRDP (vide abaixo), pode-se - ao invés das RE-fórmulas - focar em casos mais simples de equações diofantinas existencialmente quantificadas).

Acima, notamos o fato importante de que, em todas as teorias aritméticas F contendo Q, um conjunto é fortemente representável em F se, e somente se, ele é recursivo, e um conjunto é recursivamente enumerável se, e somente se, ele é fracamente representável. Além disso, pode-se sempre tomar a fórmula representando fraca ou fortemente o conjunto como sendo uma RE-fórmula (isto é, uma Σ0

1-fórmula; e, pelo teorema MRDP, mesmo uma equação diofantiana existencialmente quantificada). É então natural exigir que o conjunto de axiomas não lógicos do sistema em questão seja representado por tal

fórmula. Se a definição artimetizada do conjunto dos números de Gödel de axiomas refletir como os axiomas, se infinitos, são indutivamente definidos, a fórmula resultante será Σ0

1. (Para teorias que são axiomatizáveis com um número finito de axiomas, há uma única representação dos axiomas na forma de uma lista, e, consequentemente, uma única afirmação de consistência relativa a ProvFOL(x).) Em vez de determinar se as condições de derivabilidade são satisfeitas, é uma tarefa relativamente rotineira determinar que uma dada fórmula que formaliza os axiomas é realmente da forma exigida (Σ0

1). Agora a versão do segundo teorema da incompletude apresentada em Feferman 1960 é:

Uma Variante do Segundo Teorema da Incompletude (FEFERMAN, 1960) Seja F uma extensão consistente de PA, seja AxF (x) uma Σ0

1-fórmula que fracamente representa os axiomas F, e Cons(F) uma afirmação de consistência construída a partir de AxF (x) e ProvFOL(x). Então Cons(F) não é provável em F.

Para outras abordagens diferentes ao segundo teorema da incompletude, vide Feferman, 1982, 1989a; Visser, 2011. Para algumas complicações filosóficas a respeito do segundo teorema, vide DETLEFSEN, 1979, 1986, 1990, 2001; AUERBACH, 1985, 1992; ROEPER, 2003; FRANKS, 2009 (vide também a seção sobre incompletude no verbete Hilbert’s Program18 da SEP).

4. Resultados Relacionados aos Teoremas da Incompletude

4.1. O Teorema da Indefinibilidade de Tarski

Primeiramente, Gödel chegou nos resultados de incompletude (vide Seção 5 abaixo) observando que a verdade (da linguagem de um sistema) deve

18N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/hilbert-program/index>. html#4. Acesso em: 20 jan. 2022.

ser indefinível no sistema, um resultado convencionalmente atribuído a Tarski (há certas virtudes reais na maneira de Tarski de apresentar a questão; vide GÖMEZ TORRENTE, 2004). Vejamos agora o resultado no contexto da abordagem de Tarski à verdade.

Tarski distinguiu claramente a linguagem objeto, ou seja, a linguagem das sentenças cuja verdade está em jogo e a metalinguagem na qual a primeira é discutida. Ele também exigia que (vide o verbete Tarski’s Truth Definitions19 na SEP) qualquer definição satisfatória da verdade T(x) para a linguagem objeto deveria satisfazer a sua “Convenção T”, ou seja, que a definição deveria ter como consequências todas as equivalências (“Equivalências T”) da forma

(T) T(⌜A⌝) ↔B,

em que ⌜A⌝é um nome da sentença da linguagem objeto, e B é a sua tradução na metalinguagem.20 Se a metalinguagem coincide com a linguagem objeto ou se é uma extensão dela, então B é simplesmente a sentença A, ela mesma, e as equivalências-T são da forma:

T(⌜A⌝) ↔A

O que o teorema da indefinibilidade nos mostra é que a linguagem objeto e a metalinguagem não podem coincidir, que elas devem ser linguagens distintas.

O Teorema da Indefinibilidade de Tarski Seja F um sistema consistente formalizado que contém um fragmento suficiente da aritmética. Então não existe uma fórmula T(x) na linguagem de F, tal que, para toda sentença A da linguagem de F:

19N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/tarski-truth/>. Acesso em: 20 jan. 2022. 20N.T.: Optamos por manter a letra “T” como notação do predicado-verdade, ao invés da alternativa evidente para o português, “V ”. O uso da notação “T” neste contexto já foi bastante difundido também na língua portuguesa. Em alguns trechos do original em inglês, o autor utiliza ainda “True(x)” e “Tr(x)”. Nestes casos, mantivemos a notação “T(x)” para evitar confusão com a opção de tradução.

F ⊢T(⌜A⌝) ↔A.

A ideia da prova: Se houvesse uma tal fórmula da linguagem de F, uma simples aplicação do Lema da Diagonalização à sua negação resultaria na sentença paradoxal M (de “Mentiroso”; vide o verebete Liar Paradox21

na SEP), tal que:

F ⊢¬T(⌜M⌝) ↔M,

o que, juntamente com as equivalências-T, assumidas como deriváveis, levaria rapidamente a uma explícita contradição, contradizendo assim a suposição de que F é consistente

Similarmente, pode ser demonstrado que o conjunto das sentenças verdadeiras de F não é definível na interpretação pretendida de F - no sentido já padronizado de “definibilidade” (vide acima).

4.2. Os Resultados de Indecibilidade

As ferramentas utilizadas nas provas dos teoremas de Gödel também fornecem vários e importantes resultados de indecidibilidade. Uma teoria é dita decidível se o conjunto dos seus teoremas (sentenças deriváveis na teoria) é decidível, isto é (pela tese Church-Turing), recursivo. De outro modo, a teoria é indecidível. Informalmente, que ela seja decidível significa que existe um procedimento mecânico que nos habilita a decidir se uma dada sentença arbitrária (da linguagem da teoria) é ou não um teorema.

Se uma teoria é completa, ela é decidível (esboço da prova: dada uma sentença A, produza sistematicamente os teoremas da teoria. Pela completude, fatalmente, A ou ¬A será produzida em um tempo finito). A conversa, entretanto, não vale sempre: existem teorias incompletas que são decidíveis. Todavia, a

21N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/liar-paradox/>. Acesso em: 20 jan. 2022.

incompletude ao menos torna possível a indecidibilidade. Ademais, todas as teorias que contém a aritmética de Robinson Q (contém diretamente Q ou Q pode ser interpretada nelas) são tanto incompletas quanto indecidíveis. Portanto, para uma classe muito ampla de teorias, a incompletude e a indecibilidade caminham lado a lado.

Um modo elegante e simples de demonstrar a indecidibilidade das extensões de Q é o seguinte: seja F uma teoria consistente qualquer que contém Q. Suponha que o conjunto dos seus teoremas é decidível, ou seja (pela tese Church-Turing), recursivo. Seguir-se-ía então que o conjunto (dos números de Gödel) dos teoremas de F seria fortemente representável em F, ela mesma. Lembre-se, isto significa que existe uma fórmula B(x) da linguagem de F, tal que, não apenas F ⊢B(⌜A⌝) quando F ⊢A (o que é garantido mesmo pela representabilidade fraca), mas ainda que F ⊢¬B(⌜A⌝) quando F̸ ⊢A. No entanto, a técnica utilizada na prova do primeiro teorema da incompletude também mostra que sempre existem sentenças para as quais esta última consequência não vale: é possível construir uma sentença de Gödel GB relativa a B(x) para F, tal que:

(D) F ⊢GB ↔¬B(⌜GB⌝).

Como antes, segue-se que F̸ ⊢GB. Foi antes assumido que B(x) representa fortemente o conjunto dos teoremas, isso então acarreta que F ⊢¬B(⌜GB⌝), e portanto, por (D), F ⊢GB, uma contradição. Logo, F deve ser indecidível.

Uma teoria F é dita essencialmente indecidível se toda extensão consistente dela na linguagem de F é indecidível. Em verdade, o esboço de prova acima estabelece que Q é essencialmente indecidível. (Existem algumas teorias muito fracas que são indecidíveis mas que não são essencialmente indecidíveis.)

Lembre-se que Q tem apenas finitamente muitos axiomas e tome AQ por uma única sentença consistindo em uma conjunção dos axiomas de Q. Então, para qualquer sentença B da linguagem da aritmética,

Q ⊢B se, e somente se, AQ →B é um teorema da lógica de primeira ordem.

Mas então um procedimento de decisão para a lógica de primeira ordem forneceria um método de decisão para Q. Como já foi mostrado, tal método é impossível. Portanto, pode-se concluir o seguinte:

Teorema de Church A lógica de primeira ordem é indecidível.

(Este resultado de indecidibilidade foi primeiramente estabelecido por CHURCH, 1936a,b; o método de derivá-lo pela indecidibilidade de Q deve-se a TARSKI, MOSTOWSKI e ROBINSON, 1953).

Subsequentemente, várias teorias e problemas de diferentes áreas da matemática mostraram-se indecidíveis (vide, por exemplo, DAVIS, 1977; MURAWSKI, 1999, Cap. 3).

4.3. Princípios de Reflexão e o Teorema de Löb

Heuristicamente, pode-se ver a sentença de Gödel GF como exprimindo a sua própria indemonstrabilidade - como dizendo “eu não sou provável” -; no entanto, como já foi enfatizado, tais afirmações não deveriam ser interpretadas literalmente. Leon Henkin levantou a questão de se a sentença exprimindo a sua própria indemonstrabilidade (“eu não sou provável”) é verdadeira ou falsa, e provável ou não (HENKIN, 1952). Georg Kreisel apontou em seguida que a questão depende vitalmente de como se exprime demonstrabilidade; diferentes escolhas dão respostas opostas (KREISEL, 1953).

O artigo de Martin Löb (1955), ampliado pelos comentários de um parecerista, trouxe avanços substanciais em várias frentes. Em primeiro lugar, ele introduz as, hoje padronizadas, condições de derivabilidade, anteriormente discutidas no contexto do segundo teorema da incompletude. Em segundo lugar, o artigo contém a solução de Löb para o problema de Henkin acerca das sentenças que “exprimem a sua própria indemonstrabilidade”. Em terceiro lugar, o artigo contém uma generalização hoje conhecida como “Teorema de Löb”, mas que Löb creditava ao parecerista anônimo (este era niguém menos que o próprio Henkin; a história completa é narrada em Smoryński (1991)).

No intuito de compreender adequadamente o Teorema de Löb, é útil

considerar os assim denominados “princípios de reflexão”. Acima, o foco tinha sido em expressar, dentro de um sistema formal, que o sistema formal é consistente, isto é, em Cons(F). Naturalmente, a teoria não deveria ser meramente consistente, mas também correta, isto é, provar apenas sentenças verdadeiras. Como a correção de um sistema, isto é, a alegação de que tudo aquilo que é derivável no sistema é vedadeiro, deveria ser expressa? Se queremos expressar tal coisa na própria linguagem do sistema, não podemos fazê-lo por meio de uma única afirmação, pois, pela indefinibilidade da verdade, não existe um predicado-verdade adequado disponível na linguagem. Entretanto, várias alegações de correção restritas e irrestritas podem ser expressas na forma de um esquema, os assim denonimados Princípios de Reflexão:

(Ref) ProvF (⌜A⌝) →A.

Substituindo A por ⊥no esquema e considerando que ⊥é refutável em F, é fácil de ver que o Princípio de Reflexão acarreta a afirmação de consistência Con(F), isto é, ¬ProvF (⌜⊥⌝); logo, ele não pode ser demonstrado de forma generalizada no sistema.

O esquema também pode ser restrito. Equivalente à suposição de 1-consistência ou Σ0 1-correção, por exemplo, o Princípio de Reflexão é restrito às Σ0

1-sentenças (isto é, exige-se que a sentença A no esquema seja uma Σ0

1-sentença). Ou ele pode ser restrito às Π0 1-sentenças universais; e assim por diante.

Exatamente quais instâncias do Princípio de Reflexão são de fato prováveis no sistema? O Teorema de Löb dá uma resposta precisa para esta questão (assumindo que ProvF (x) satisfaça as condições de derivabilidade):

Teorema de Löb Seja A uma sentença qualquer da linguagem de F. Então: F ⊢ProvF (⌜A⌝) →A se, e somente se, F ⊢A.

Portanto, as instâncias da correção (princípio de reflexão) prováveis em um sistema são exatamente aquelas que concernem às sentenças que são, elas mesmas, prováveis no sistema. Consequentemente, isso também resolve o

problema original de Henkin: assumindo que o predicado de demonstrabilidade aritmetizado seja “normal” (isto é, satisfaça as condições de derivabilidade), todas as sentenças “exprimindo a sua própria demonstrabilidade” são prováveis.

Em verdade, o Teorema de Löb pode ser provado rapidamente como uma consequência do segundo teorema da incompletude. Kreisel também notou que, na direção oposta, o segundo teorema da incompletude pode ser facilmente derivado como uma consequência do teorema de Löb.

4.4. O Décimo Problema de Hilbert e o Teorema MRDP

O décimo ítem na famosa lista de Hilbert dos problemas em aberto na matemática em 1900 pede por um método de decisão para as assim denominadas equações Diofantinas. Embora o termo “Diofantina” não seja familiar, o que está em jogo aqui é de fato elementar. Considere qualquer equação com uma ou mais variáveis, coeficientes inteiros e que envolva apenas adição e multiplicação, tais como x2 + y2 = 2 e 3x2 + 5y2 + 2xy = 0. Se soluções com números reais são requisitadas, em geral fala-se simplesmente em uma “equação”. Entretanto, na teoria dos números é tipicamente requisitado que uma solução consista apenas de inteiros. Isto faz uma grande diferença. A primeira das equações acima tem infinitamente muitas soluções entre os números reais, mas apenas quatro entre os inteiros. A equação x2 + y2 = 3 também tem infinitas soluções entre os reais, mas nenhuma solução entre os inteiros. Quando o foco é nas soluções com inteiros, fala-se em “equações Diofantinas” (em homenagem ao antigo teórico dos números Diofanto de Alexandria).

Para uma solução positiva do décimo problema de Hilbert, bastaria apresentar um método concreto particular que teria sido intuitivamente um método de decisão “mecânico”. No entanto, a análise pioneira de Turing da noção de método de decisão colocou em foco a possibilidade de uma solução negativa. A partir do início dos anos 1950, Julia Robinson e Martin Davis trabalharam nesse problema, mais tarde acompanhados por Hilary Putnam. Como resultado de sua colaboração, o primeiro resultado importante nesse sentido foi alcançado. Chame uma equação de “equação diofantina exponencial” se ela envolver também exponenciação, bem como adição e multiplicação (ou seja, pode-se ter

constantes e variáveis como expoentes); naturalmente, o foco ainda está nas soluções inteiras. Davis, Putnam e Robinson (1961), mostraram que o problema da solubilidade de equações diofantinas exponenciais é indecidível. Em 1970, Yuri Matiyasevich acrescentou a última peça que faltava e demonstrou que o problema da solubilidade das equações diofantinas é indecidível. Portanto, o resultado geral é frequentemente chamado de Teorema MRDP (para uma exposição, vide, por exemplo, DAVIS, 1973; MATIYASEVICH, 1993).

A essência dessa façanha técnica é que a todo conjunto semidecidível (recursivamente enumerável) pode se dada uma representação Diofantina, ou seja, eles podem ser representados por uma fórmula simples da forma ∃x1, ..., xn(s = t), em que (s = t) é uma equação Diofantina. Mais exatamente, dado um conjunto recursivamente enumerável qualquer S, existe uma equação Diofantina (s(y, x1, ..., xn) = t(y, x1, ..., xn)), tal que, n ∈S se, e somente se, ∃x1...∃xn(s(n, x1, ..., xn) = t(n, x1, ..., xn)).

Na medida em que existem conjuntos semidecidíveis (recursivamente enumeráveis) que não são decidíveis (recursivos), a conclusão geral segue-se imediatamente:

Teorema MRDP Não existe um método geral para decidir se uma dada equação Diofantina tem solução ou não.

Isso também fornece uma variante elegante dos teoremas da incompletude em termos de equações Diofantinas:

Corolário Para qualquer sistema formal axiomatizável 1-consistente F, existem equações Diofantinas insolúveis, mas cuja insolubilidade não pode ser provada em F.

(A questão de evitar a exigência da 1-consistência aqui é intrincada; vide DYSON, JONES; SHEPHERDSON, 1982).

4.5. Casos Concretos de Sentenças Indemonstráveis

As sentenças indecidíveis fornecidas pelas provas de Gödel são (tal como escritas) fórmulas extremamente complicadas e sem qualquer significado intuitivo, construídas apenas para os propósitos das provas de incompletude. Levanta-se então a questão de se existem quaisquer afirmações matemáticas simples e naturais igualmente indecidíveis nas teorias básicas escolhidas, por exemplo, em PA. Existem hoje várias afirmações matemáticas específicas, de conteúdo claro e que são reconhecidamente indecidíveis em algumas teorias padrão (no entanto, tem sido disputado o quão naturais são essas afirmações; vide FEFERMAN, 1989b). Alguns exemplos naturais e bem conhecidos são listados abaixo, começando com algumas afirmações matemáticas bastante naturais que são independentes de PA e prosseguindo para teorias cada vez mais poderosas. Ocasionalmente, tais resultados são designados como variantes dos teoremas de Gödel; ou suas provas de independência como provas alternativas dos teoremas de Gödel, mas isso é um erro: por mais interessante que sejam, esses resultados não têm a generalidade dos teoremas de Gödel propriamente ditos, eles apenas fornecem afirmações independentes de uma teoria particular.

Tem sido frequentemente afirmado que, antes do celebrado teorema de Paris-Harrington (vide abaixo), não eram conhecidas afirmações matemáticas naturais independentes. Estritamente falando, contudo, isso é incorreto. Muito antes, por volta de 1935, Gerhard Gentzen (vide o verbete The Development of Proof Theory22 da SEP) havia fornecido uma tal afirmação. É muito natural generalizar a ideia de indução do domínio dos números naturais para o domínio dos números ordinais. Na teoria de conjuntos, tais generalizações são denominadas princípios de indução transfinita. Muito embora alguns construtivistas possam ser céticos acerca da legitimidade da teoria de conjuntos plena, existem casos mais concretos e limitados de indução transfinita (nos quais lida-se apenas com alguma classe bem definida de ordinais contáveis) perfeitamente aceitáveis do ponto de vista construtivista ou intuicionista. Um caso importante é o princípio da indução transfinita até o ordinal ε0. Gentzen mostrou

22N.T.:Disponível em: <https://plato.stanford.edu/archives/win2021/entries/proof-theory-development>. Acesso em: 20 jan. 2022.

que a consistência de PA pode ser demonstrada se este princípio de indução transfinita for assumido. Logo, em virtude do segundo teorema da incompletude, o princípio ele mesmo não pode ser demonstrável em PA (GENTZEN, 1936).

O teorema de Ramsey é um resultado em combinatória infinitária, estabelecido por Frank Ramsey (1930), e lida com possibilidades de “coloração” para certos grafos. Jeff Paris e Leo Harrington formularam uma variante finitária do teorema de Ramsey e mostraram que ela não era demonstrável em PA (PARIS; HARRINGTON, 1977). Isso nos dá uma afirmação bastante natural de combinatorial finita que é independente de PA. Um exemplo talvez ainda mais limpo é o teorema de Goldstein, devido a Reuben Goldstein (1944), cuja natureza é pura teoria dos números. Primeiro define-se uma certa classe de sequências de números naturais, agora conhecidas como “sequências de Goodstein”. O teorema afirma que toda sequência de Goodstein cedo ou tarde termina em 0. O teorema de Goodstein é certamente uma afirmação matemática natural, pois foi formulada e demonstrada (obviamente por métodos de prova que vão além de PA) por Goodstein muito antes (isto é, em 1944) de ser mostrado, em 1982, que o teorema não é demonstrável em PA (KIRBY; PARIS, 1982).

Em se tratando de teorias mais fortes, para além de PA, pode-se mencionar, por exemplo, o Teorema de Kruskal. Esse é um teorema que diz respeito a certas ordenações de árvores finitas (KRUSKAL, 1960). Harvey Friedman demonstrou que este teorema é indemonstrável mesmo em subsistemas de aritméticas de segunda ordem muito mais fortes que PA (vide SIMPSON, 1985). Em particular, o teorema não é demonstrável em qualquer teoria que seja predicativamente justificável (sob uma explicação de “predicativo” amplamente aceita; vide seção sobre predicativismo no verbete Philosophy of Mathematics23 da SEP).

Existem alguns exemplos concretos de afirmações matemáticas indecididas mesmo em teorias mais fortes advindas da assim denominada teoria descritiva dos conjuntos. Esta área da matemática está relacionada com a topologia e foi iniciada pelos semi-intuicionistas franceses (Lebesque, Baire, Borel; vide a seção sobre teoria descritiva dos conjuntos, etc., no verbete sobre o

23N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/philosophy-mathematics/> index.html#Pre. Acesso em: 20 jan. 2022.

Intuitionism in the Philosophy of Mathematics24 da SEP). Nessa área, estudam-se conjuntos que possuem definições relativamente simples (em constradistinção às ideias de conjuntos arbitrários e de vários conjuntos potência superiores), denominados conjuntos projetivos ou conjuntos analíticos. Classicamente, esses conjuntos foram definidos como conjuntos que podem ser construídos de uma interseção contável de conjuntos abertos tomando-se, finitamente muitas vezes, imagens contínuas e complementos; eles coincidem com os conjuntos que são definíveis na linguagem de P2. Em particular, os assim denominados conjuntos de Borel podem ser definidos tanto por uma fórmula da forma ∃XA(x), quanto por uma fórmula da forma ∀XB(x), em que A e B não possuem quaisquer variáveis de conjuntos (na terminologia dos lógicos, conjuntos de Borel são conjuntos ∆1

1). Uma função de Borel é definida de modo análogo (vide, por exemplo, MARTIN, 1977).

Harvey Friedman estabeleceu o seguinte teorema: grosso modo, se S é um conjunto de Borel, então existe uma função de Borel f tal que ou o grafo de f está incluído em S ou é disjunto de S. Muito embora esse teorema soe tão simples, Friedman mostrou que ele não é demonstrável, mesmo na aritmética de segunda ordem plena P2, mas que a sua prova requer necessariamente toda a força de ZFC (vide SIMPSON, 1999: 23).

Mais além, uma questão tradicional da teoria descritiva de conjuntos (uma questão que pode ser formulada na linguagem da aritmética de segunda ordem) era se todos os conjuntos projetivos (vide acima) são Lebesque mensuráveis. Isso permaneceu como um problema aberto por muitas décadas, e por uma boa razão: acontece que a afirmação é independente mesmo da teoria de conjuntos plena ZFC (vide SOLOVAY 1970). Apenas pela postulação da existência de cardinais extremamente grandes (os assim denominados cardinais de Woodin), a hipótese de que todos os conjuntos projetivos são Lebesque mensuráveis pode ser demonstrada (isso foi estabelecido como uma consequência do seu trabalho na assim denominada determinação projetiva, por Woodin, Martin e Steel; vide WOODIN, 1988; MARTIN; STEEL,1988,1989).

Eventualmente, inclui-se ainda nessa lista o celebrado resultado de Paul

24N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/intuitionism/index.html#> DesSetTheTopTopThe. Acesso em: 20 jan. 2022.

Cohen de que a Hipótese do Contínuo (CH) é independente de ZFC (COHEN, 1963, 1964); vide o verbete Independence and Large Cardinals25 da SEP). No entanto, esse caso é muito diferente. Em todos os resultados de independência acima, as afirmações relevantes são ainda teoremas da matemática, tomadas como afirmações cujas verdades se demonstrou (o último caso, que requer axiomas de grandes cardinais que vão além de ZFC é mais controverso; ainda assim, ao menos muitos especialistas da teoria de conjuntos consideram tais axiomas plausíveis). E mesmo com o primeiro teorema da incompletude, a verdade da afirmação indemonstrável facilmente se segue, dado que a suposição de consistência do sistema é, de fato, correta. Todavia, no caso do resultado de Cohen, não existe absolutamente nenhuma indicação de se CH deveria ser considerada como verdadeira, falsa, ou mesmo como carente de valor-verdade.

5. A História e a Recepção Inicial dos Teoremas da Incompletude

Os resultados de Gödel foram certamente surpreendentes, mas algum tipo de fenômeno de incompletude não era completamente inesperado. A possibilidade de incompletude no contexto da teoria de conjuntos havia sido discutida por Bernays e Tarski em 1928, e von Neumann, em contraste com o espírito dominante do programa de Hilbert, considerava possível que a lógica e a matemática não fossem decidíveis. O próprio Gödel havia mencionado a possibilidade de um problema indecidível acerca dos números reais na sua tese em 1929 (vide DAWSON, 1985). Hilbert (1928), por outro lado, assumiu que a Aritmética de Peano e outras teorias padrão eram completas. Aparentemente, Gödel também se impressionou com Brouwer, que em sua palestra de 1928 em Viena sugeriu que a matemática não seria exaustível e que não poderia ser completamente formalizada (vide WANG, 1987, 84); e a seção sobre a visão de Brouwer do programa formalista no verbete The Development of Intuitionistic

25N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/> independence-large-cardinals/. Acesso em: 20 jan. 2022.

Logic26 da SEP).

Seja como for, parece que Gödel realmente chegou às primeiras observações exatas sobre a incompletude por uma rota diferente, durante suas tentativas de contribuir para o programa de Hilbert, e não de miná-lo (vide DAWSON, 1997: Cap. IV). Ou seja, em 1930, Gödel fez um esforço para avançar o programa de Hilbert, tentando provar a consistência da análise (ou aritmética de segunda ordem) com os recursos da aritmética e, assim, reduzir a consistência da primeira à consistência da segunda. Em sua tentativa de prova, ele precisava da noção de verdade. Gödel logo se deparou com vários paradoxos (como o paradoxo do Mentiroso), e teve que concluir que a verdade aritmética não pode ser definida na aritmética. Assim, Gödel chegou pela primeira vez a uma versão do teorema da indefinibilidade da verdade, geralmente associada a Tarski (vide MURAWSKI, 1998). Isso também produz facilmente uma versão fraca do resultado de incompletude: o conjunto de sentenças demonstráveis na aritmética pode ser definido na linguagem da aritmética, mas o conjunto de sentenças aritméticas verdadeiras não pode, portanto os dois não podem coincidir. Além disso, sob a suposição de que todas as sentenças demonstráveis são verdadeiras, segue-se que deve haver sentenças verdadeiras que não podem ser demonstradas. Essa abordagem, contudo, não exibe uma sentença específica.

No entanto, o ambiente intelectual de Gödel era aquele do Círculo de Viena, com sua atitude radicalmente antimetafísica. Em particular, a própria noção de verdade era considerada como suspeita ou mesmo sem sentido à época, ao menos por alguns positivistas lógicos (por exemplo, Neurath, Hempel). Portanto, Gödel trabalhou duro para eliminar qualquer apelo à noção de verdade e na tentativa de dispensá-la. Ele então introduziu a noção de ω-consistência, que pode ser definida rigorosamente e em termos puramente sintáticos. Isso levou aos teoremas da incompletuda na forma que eles são hoje conhecidos.

Quanto ao Lema da Diagonalização, o próprio Gödel, de fato, demonstrou apenas um caso especial do lema, ou seja, apenas para o predicado de demonstrabilidade. Aparentemente, o lema geral foi primeiramente descoberto

26N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/> intuitionistic-logic-development/index.html#BrouViewFormProgGodeIncoTheo. Acesso em: 20 jan. 2022.

por Carnap 1934 (vide GÖDEL, 1934, 1935). Versões ainda mais gerais, para fórmulas com variáveis livres, foram apresentadas em Ehrenfeucht e Feferman (1960) e Montague (1962) (vide SMORYŃSKI, 1981).

A recepção dos resultados de Gödel foi mista. Algumas figuras importantes no campo da lógica e dos fundamentos da matemática assimilaram rapidamente os resultados e entenderam sua relevância, mas também houve muitos mal-entendidos e resistências (para relatos detalhados da recepção, vide DAWSON, 1985; MANCOSU, 1999).

Gödel revelou seus resultados para Carnap em Viena no dia 26 de agosto de 1930 e os anunciou (o primeiro teorema) em um comentário de discussão casual na famosa Conferência de Königsberg, no dia 7 de setembro de 1930. John von Neumann, que estava na audiência e trabalhava à época no contexto do programa de Hilbert, compreendeu imediatamente a grande importância do resultado. No dia 20 de novembro, ele escreveu uma carta para Gödel sobre um “notável” corolário do resultado de Gödel que ele teria descoberto: a indemonstrabilidade da consistência (o segundo teorema). Enquanto isso, entretanto, o próprio Gödel tinha já chegado à mesma ideia e enviado a versão final do seu artigo para publicação, o qual incluía também agora uma versão do segundo teorema da incompletude. O artigo foi publicado em janeiro de 1931 (GÖDEL, 1931; introduções úteis ao artigo original de Gödel são KLEENE, 1986, e ZACH, 2005). A notícia desses resultados de importância aparentemente grande para os fundamentos da matemática rapidamente começou a espalhar - embora as opiniões variassem sobre a moral de tais resultados. Paul Bernays, que talvez fosse o mais importante colaborador de Hilbert, mostrou grande interesse nos resultados, embora ele tivesse, primeiramente, dificuldades em compreedê-los apropriadamente. A sua correspondência com Gödel também mostra que Gödel já estava à época completamente ciente da indefinibilidade da verdade.

Na medida em que a abordagem original de Gödel estava focada no seu específico, embora muito abrangente, sistema P e em suas (primitivo recursivas) extensões, duvidou-se da generalidade de seus resultados. Alonzo Church, por exemplo, em uma carta endereçada a Gödel em julho de 1932, sugeriu que os resultados de Gödel não se aplicariam ao seu sistema de λ-conversão (Kleene

e Rosser provaram mais tarde que esse sistema é inconsistente). Gödel estava ansioso para generalizar as suas descobertas e estendeu os resultados para uma classe mais ampla de sistemas nos artigos de 1932 e 1934. Ele também sugeriu que esses métodos seriam aplicáveis a sistemas padrão da teoria de conjuntos (no entanto, foi apenas depois da caracterização satisfatória de decidibilidade e da tese Church-Turing, alguns anos depois, que se tornou possível dar uma formulação geral dos teoremas da incompletude (vide acima); isso foi feito primeiramente em KLEENE, 1936). O eminente especialista em teoria dos conjuntos, Ernst Zermelo, dirigiu algumas críticas bastante duras ao trabalho de Gödel, mas os dois também se corresponderam sobre o assunto. Zermelo parece ter tido sérias dificuldades em compreender os conceitos e resultados relevantes.

Em março de 1933, Gödel recebeu uma carta de Paul Finsler, de Zurique, que sugeria que ele já havia feito antes (em FINSLER, 1926) um trabalho intimamente relacionado, mas com uma relevância mais geral. Gödel respondeu que o sistema de Finsler não estava realmente definido. Em sua resposta acalorada, Finsler afirmou que não era necessário que um sistema fosse definido com precisão para que para que se pudesse estudá-lo, e que não havia diferença de princípio entre suas ideias e as de Gödel. Retrospectivamente, fica bastante claro que as abordagens de Finsler e Gödel eram muito diferentes: para o trabalho de Gödel, a noção de sistema formalizado era essencial, enquanto Finsler rejeitou a própria noção como artificialmente restritiva. Na verdade, está longe de ser claro que as ideias de Finsler façam algum sentido – quaisquer que sejam as analogias vagas que possam existir entre elas e a prova de Gödel.

É justo dizer, por outro lado, que Emil Post antecipou em alguns aspectos as descobertas de Gödel. Ele obteve, aparentemente já em 1922, versões abstratas dos resultados de incompletude. Em particular, ele observou que seus métodos forneceriam afirmações indecidíveis nos Principia Mathematica. Esses resultados eram, entretanto, baseados na versão própria de Post da “tese Church-Turing”, com a qual ele estava insatisfeito, e seu trabalho não foi publicado. Isso foi relatado muito mais tarde em POST, 1941.

A correção dos teoremas de Gödel permaneceu um debate vívido ao longo da década de 1930 (vide DAWSON, 1985). Em 1939, veio à tona o segundo volume de Die Grundlagen der Mathematik de Hilbert e Bernay, incluindo uma

prova detalhada do segundo teorema da incompletude. Depois disso, oposições sérias às conclusões de Gödel desapareceram, ao menos entre aqueles que estavam trabalhando ativamente em lógica matemática e nos fundamentos da matemática. No entanto, em círculos mais filosóficos, permaneceu alguma resistência. Em um famoso exemplo, Wittgenstein fez alguns comentários críticos em relação ao toerema de Gödel em sua obra publicada póstumamente, Observações sobre a Filosofia da Matemática. A reação inicial predominante foi a de que Wittgenstein teria simplesmente falhado em compreender o resultado. Interpretações mais caridosas emergiram e esse debate permanece ainda muito vivo (vide a seção sobre Gödel e as proposições indecidíveis no verbete Wittgenstein’s Philosophy of Mathematics27 da SEP).

6. Implicações Filosóficas - Reais e Alegadas

6.1. Filosofia da Matemática

De todos os campos da filosofia, os teoremas de Gödel são, obviamente, mais imediatamente relevantes para a filosofia da matemática. Para começar, eles colocam sérios problemas para o programa de Hilbert, ao menos prima facie (essa questão é discutida em algum detalhe na seção sobre o impacto da incompletude no verbete Hibert’s Program28 da SEP). Mais uma vez, os resultados de Gödel tem também importantes consequências para o intuicionismo (vide o verbete Intuitionism in the Philosophy of Mathematics29 da SEP) (vide também GÖDEL, 1933, 1941; RAATIKAINEN, 2005).

Houve alguma disputa sobre se os teoremas de Gödel refutam conclusivamente o logicismo (vide o verbete Logicism and Neologicism30 da

27N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/wittgenstein-mathematics/> index.html#WittGodeUndeMathProp. Acesso em: 20 jan. 2022. 28N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/hilbert-program/#1.4>. Acesso em: 20 jan. 2022. 29N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/intuitionism/>. Acesso em: 20 jan. 2022. 30N.T.: Disponível em: <https://plato.stanford.edu/archives/win2021/entries/logicism/>. Acesso em: 20 jan. 2022.

SEP). Henkin (1962) e Musgrave (1977), por exemplo, argumentam que sim; Sternfield (1976) e Rodriguez-Consuegra (1993) discordam (vide também HELLMAN, 1981; RAATIKAINEN, 2005).

O próprio Gödel desenvolveu um argumento, baseado nos resultados de incompletude, contra a filosofia convencionalista da matemática do positivismo lógico e a de Carnap em particular (GÖDEL, 1953/59). Esse argumento é discutido em GOLDFARB; RICKETTS, 1992; RICKETTS, 1995; GOLDFARB, 1995; CROCCO, 2003; AWODEY; CARUS, 2003, 2004; TENNANT, 2008.

6.2. Verdades analíticas e autoevidentes

Pode-se dar ainda interpretações epistemológicas mais gerais dos teoremas de Gödel. Quine e Ullian (1978), por exemplo, consideram a imagem filosófica tradicional segundo a qual todas as verdades poderiam ser demonstradas por passos autoevidentes a partir de verdades autoevidentes e da observação. Eles então apontam que mesmo as verdades da teoria elementar dos números presumivelmente não são em geral deriváveis por passos autoevidentes a partir de verdades autoevidentes (QUINE; ULLIAN 1978: 64-65.) Hilary Putnam (1975), por sua vez, sustenta que, sob uma certa compreensão natural de “analítico”, deve haver, pelos teoremas de Gödel, verdades sintéticas na matemática. De fato, o próprio Gödel fez observações semelhantes em espírito, segundo as quais mesmo a teoria dos inteiros é demonstravelmente não-analítica (GÖDEL, 1944).

6.3. Argumentos Gödelianos contra o mecanicismo

Houve repetidas tentativas de se aplicar os teoremas de Gödel para demonstrar que os poderes da mente humana superam qualquer mecanismo ou sistema formal. Um destes argumentos Gödelianos contra o mecanicismo foi já considerado, apenas no intuito de refutá-lo, por Turing no final da década de 1940 (vide PICCININI, 2003). Uma conclusão antimecanicista não qualificada foi retirada dos teoremas da incompletude em uma exposição popular amplamente lida, A Prova de Gödel de Nagel e Newman (1958). Pouco depois, J.R. Lucas

famosamente proclamou que o teorema da incompletude de Gödel

prova que o Mecanicismo é falso, ou seja, que mentes não podem ser explicadas como máquinas.

Ele afirma que

dada uma máquina qualquer que seja consistente e capaz de executar aritmética simples, existe uma fórmula que ela é incapaz de produzir como verdadeira... mas cuja verdade nós somos capazes de ver.

Mais recentemente, alegações muito semelhantes foram apresentadas por Roger Penrose (1989, 1994). John Searle (1997) juntou-se à discussão e parcialmente defendeu Penrose contra seus críticos. Crispin Wright (1994, 1995) endossou ideias relacionadas de um ponto de vista intuicionista (para críticas, vide DETLEFSEN, 1995). Todos eles insistem que os teoremas de Gödel implicam que a mente humana supera infinitamente o poder de qualquer máquina finita ou sistema formal.

Esses argumentos Gödelianos antimecanicistas são, no entanto, problemáticos, e há um amplo consenso de que eles falham. A resposta padrão a este argumento segue as seguintes linhas (esta objeção remonta a PUTNAM, 1960; vide também BOOLOS, 1968, SHAPIRO, 1998): o argumento assume que para qualquer sistema formalizado, ou uma máquina finita, existe a sentença de Gödel que é indemonstrável naquele sistema, mas que a mente humana pode ver como verdadeira. No entanto, o teorema de Gödel tem na realidade uma forma condicional, e a suposta verdade da sentença de Gödel de um sistema depende da suposição da consistência do sistema. O argumento do antimecanicista, portanto, também requer que a mente humana sempre possa ver se uma determinada teoria formalizada é consistente ou não. No entanto, isso é altamente implausível (cf. DAVIS, 1990). Lucas, Penrose e outros tentaram responder a essas críticas (vide, por exemplo, LUCAS, 1996; PENROSE, 1995, 1997). Para críticas detalhadas de Penrose, vide BOOLOS, 1990; DAVIS, 1990, 1993; FEFERMAN, 1995; LINDSTRÖM,2001; PUDLÁK, 1999; SHAPIRO, 2003; muitas dessas considerações também são relevantes para o que diz Lucas.

6.4. Gödel e Benacerraf sobre Platonismo e Mecanicismo

Curiosamente, o próprio Gödel apresentou um argumento antimecanicista, embora mais cauteloso e publicado apenas postumamente (em seu Collected Works, Vol. III, em 1995). Assim, em sua Gibbs lecture de 1951, Gödel tirou a seguinte conclusão disjuntiva dos teoremas da incompletude:

ou ... a mente humana (mesmo dentro do reino da matemática) supera infinitamente os poderes de qualquer máquina finita, ou existem problemas diofantinos absolutamente insolúveis.

Gödel fala sobre esta afirmação como um “fato matematicamente estabelecido” (GÖDEL, 1951); para mais discussão sobre a disjunção de Gödel, vide, por exemplo, SHAPIRO, 1998). De acordo com Gödel, a segunda alternativa

parece refutar a visão de que a matemática é apenas nossa própria criação ... que objetos e fatos matemáticos ... existem objetivamente e independentemente de nossos atos e decisões mentais.

Gödel, no entanto, estava inclinado a negar a possibilidade de problemas absolutamente insolúveis e, embora acreditasse no Platonismo matemático, suas razões para essa convicção eram diferentes, e ele não sustentou que os teoremas da incompletude sozinhos estabelecem o Platonismo. Assim Gödel acreditava na primeira disjunção, que a mente humana supera infinitamente o poder de qualquer máquina finita. Ainda assim, essa conclusão de Gödel se sustenta, como o próprio Gödel explica claramente, apenas se alguém negar, como Gödel, a possibilidade de problemas humanamente insolúveis. Isso não é uma consequência necessária dos teoremas da incompletude.

Gödel era, ao contrário dos defensores posteriores do assim chamado argumento antimecanicista Gödeliano, razoável o suficiente para admitir que tanto o mecanicismo quanto a alternativa de que existem problemas humanamente absolutamente insolúveis são consistentes com seus teoremas da incompletude. Suas razões fundamentais para não gostar da última alternativa são muito mais filosóficas. Gödel pensava, de uma maneira um tanto kantiana, que a razão

humana seria fatalmente irracional se fizesse perguntas que não pudesse responder (para uma discussão crítica, vide KREISEL, 1967; BOOLOS, 1995; RAATIKAINEN, 2005).

Como reação ao argumento de Lucas, mas antes da publicação da Gibbs lecture de Gödel, Paul Benacerraf (1967) apresentou conclusões mais qualificadas que curiosamente se assemelham a algumas das ideias de Gödel. Ele argumentou que é consistente com todos os fatos que eu sou de fato uma máquina de Turing, mas que não posso determinar qual. Para alguma discussão crítica, vide CHIHARA, 1972, e HANSON, 1971.

6.5. Misticismo e a existência de Deus?

Às vezes, conclusões bastante fantásticas são tiradas dos teoremas de Gödel. Foi até sugerido que os teoremas de Gödel, se não provam exatamente, pelo menos dão um forte apoio ao misticismo ou à existência de Deus. Essas interpretações parecem assumir um ou mais mal-entendidos que já foram discutidos acima: ou é assumido que Gödel forneceu uma sentença absolutamente indemonstrável, ou que os teoremas de Gödel implicam o Platonismo, ou o antimecanicismo, ou ambos.

Para mais discussão sobre os aspectos filosóficos dos teoremas da incompletude, vide RAATIKAINEN, 2005, e FRANZÉN, 2005.

Leitura adicional

Uma referência padrão para os teoremas da incompletude é:

SMORYŃSKI, C. “The incompleteness theorems”, in Handbook of Mathematical

Logic, BARWISE, J. (ed.), Amsterdam: North-Holland, 1977, pp. 821–866 [https://www2.karlin.mff.cuni.cz/~krajicek/smorynski.pdf]

Existem vários livros introdutórios em lógica matemática que dão uma boa exposição dos teoremas da incompletude e tópicos relacionados; por exemplo:

BOOLOS, G.; JEFFREY, R. Computability and Logic, 3a Edição Revisada,

Cambridge: Cambridge University Press, 1989.

ENDERTON, H. A Mathematical Introduction to Logic, New York: Academic

Press, 1972. VAN DALEN, D. Logic and Structure, 4th edition, Berlin: Springer, 2004.

Dois livros que são dedicados aos teoremas da incompletude são:

SMULLYAN, R. Gödel’s Incompleteness Theorems, Oxford: Oxford University

Press, 1991. SMITH, P. An Introduction to Gödel’s Theorems, Cambridge: Cambridge University Press, 2007.

Outro livro útil sobre os teoremas da incompletude e tópicos relacionados é:

MURAWSKI, R. Recursive Functions and Metamathematics: Problems of

Completeness and Decidability, Gödel’s Theorems. Dordrecht: Kluwer, 1999.

Um livro abrangente e mais avançado sobre esses temas é:

HÁJEK, P.; PUDLÁK, P. Metamathematics of First-Order Arithmetic, Berlin:

Springer, 1993.

Outro livro útil, incluindo também alguns tópicos avançados é:

FRANZÉN, T. Inexhaustibility: A Non-Exhaustive Treatment, Lecture Notes in

Logic 16, ASL, Wellesley: A.K. Peters, 2004.

Os aspectos mais filosóficos em torno dos teoremas da incompletude são examinados nas duas fontes a seguir (Franzén é uma explicação acessível, informal e ainda confiável dos teoremas da incompletude):

RAATIKAINEN, P. “On the Philosophical Relevance of Gödel’s Incompleteness

Theorems”, Revue Internationale de Philosophie, 59: 513–534, 2005 [https://www.cairn.info/ revue-internationale-de-philosophie-2005-4-page-513.htm]

FRANZÉN, T. Gödel’s Theorem: An Incomplete Guide to its Use and Abuse,

Wellesley: A.K. Peters, 2005.

Os dois artigos a seguir examinam várias questões em torno do primeiro teorema da incompletude:

BEKLEMISHEV, L. D. “Gödel incompleteness theorems and the limits of their

applicability. I”, Russian Mathematical Surveys, 65: 857–898, 2010. BULDT, B. “The scope of Gödel’s first incompleteness theorem”, Logica Universalis, 8: 499–552, 2004.

Por fim, há um e-book de código aberto que contém uma apresentação dos teoremas da incompletude:

ZACH, R. Incompleteness and Computability, e-Book publicado pelo Open

Logic Project. [https://ic.openlogicproject.org/], 2019.

Bibliografia

AUERBACH, D.J. “Intensionality and the Gödel theorems”, Philosophical Studies, 48 (3):337-51, 1985. AUERBACH, D.J. “How to say things with formalisms”, in Proof, Logic, and

Formalization, M. Detlefsen (ed.), London: Routledge, 77–93, 1992 [disponível em: https: //www.academia.edu/1861652/How_to_Say_Things_With_Formalisms]. AWODEY, S.; CARUS, A.W. “Carnap versus Gödel on Syntax and Tolerance,” in

Logical Empiricism: Historical and Contemporary Perspectives, P. Parrini et al. (eds.), Pittsburgh: University of Pittsburgh Press, pp. 57–64, [disponível em: https: //www.cmu.edu/dietrich/philosophy/docs/tech-reports/106_Awodey.pdf]. AWODEY, S.; CARUS, A.W. “How Carnap Could Have Replied to Gödel,” in S.

Awodey and C. Klein (eds.), Carnap Brought Home: The View from Jena, LaSalle, IL: Open Court, pp. 203–223, 2004 [disponível em: https: //www.cmu.edu/dietrich/philosophy/docs/tech-reports/123_Awodey.pdf].

BARZIN, M. “Sur la portée du théorème de M. Gödel”, Académie Royale de

Belgique, Bulletin de la Classe des Sciences, Series 5, 26: 230–39, 1940. BENACERRAF, P. “God, the Devil, and Gödel,” The Monist, 51: 9–32, 1967

[disponível em: http://www2.units.it/etica/2003_1/3_monographica.htm]. BEZBORUAH, A.; SHEPHERDSON, J.C. “Gödel’s Second Incompleteness Theorem for Q,” The Journal of Symbolic Logic, 41: 503–512, 1976. BOOLOS, G. “Review of ‘Minds, Machines and Gödel’, by J.R. Lucas, and ‘God,

the Devil, and Gödel’,” Journal of Symbolic Logic, 33: 613–15, 1968. BOOLOS, G. “On ‘Seeing’ the Truth of Gödel Sentence”, Behavioral and Brain

Sciences, 13: 655–656, 1990. BOOLOS, G. “Introductory Note to *1951”, in Gödel: 290–304, 1995. BOOLOS, G.; JEFFREY, R. Computability and logic, 3rd revised edition, Cambridge: Cambridge University Press, 1989. CARNAP, R. Logische Syntax der Sprache, Vienna: Julius Springer, 1934. CHIHARA, C. “On Alleged Refutations of Mechanism Using Gödel’s Incompleteness Results,” Journal of Philosophy, 69: 507–26, 1972. CHURCH, A. “An Unsolvable Problem of Elementary Number Theory”, American

Journal of Mathematics, 58: 354–363, 1936a. Republished in Davis 1965, 89–107. CHURCH, A. “A Note on Entscheidungsproblem,” Journal of Symbolic Logic, 1:

40–41, 1936b; correction, ibid., 101–102. Republished in Davis 1965, 110– 115. COHEN, P.J. “The Independence of the Continuum Hypothesis I”, Proceedings of

the National Academy of Sciences, (U.S.A.), 50(6): 1143–48, 1963. COHEN, P.J. “The Independence of the Continuum Hypothesis II”, Proceedings

of the National Academy of Sciences, (U.S.A.), 51(1): 105–110, 1964. CROCCO, G. “Gödel, Carnap, and the Fregean Heritage”, Synthese, 137: 21–41,

2003. DAVIS, M. The Undecidable: Basic Papers on Undecidable Propositions,

Unsolvable Problems and Computable Functions, Hewlett, NY: Raven Press, 1965. DAVIS, M. “Hilbert’s Tenth Problem is Unsolvable”, The American Mathematical

Monthly, 80: 233–269, 1973. DAVIS, M. “Unsolvable Problems”, in Handbook of Mathematical Logic, J.

Barwise (ed.), Amsterdam: North-Holland, pp. 567–594, 1977. DAVIS, M. “Is Mathematical Insight Algorithmic?”, Behavioral and Brain Sciences, 13: 659–660, 1990. DAVIS, M. “How Subtle is Gödel’s Theorem? More on Roger Penrose”, Behavioral

and Brain Sciences, 16: 611–612, 1993. DAVIS, M. & PUTNAM, H. & ROBINSON, J. “The decision problem for exponential diophantine equations”, Annals of Mathematics (2), 74(3): 425–436, 1961. DAWSON, J. “The Reception of Gödel’s Incompleteness Theorems”, PSA:

Proceedings of the Biennial Meeting of the Philosophy of Science Association 1984, vol. II, pp. 253–271, 1985. DAWSON, J. Logical Dilemmas: The Life and Work of Kurt Gödel, Natick, MA:

A. K. Peters, 1997. DETLEFSEN, M. “On Interpreting Gödel’s Second Theorem”, Journal of Philosophical Logic, 8(1): 297–313, 1979. DETLEFSEN, M. Hilbert’s Program: An Essay in Mathematical Instrumentalism, Dordrecht: Reidel, 1986. DETLEFSEN, M. “On an Alleged Refutation of Hilbert’s Program Using Gödel’s

First Incompleteness Theorem”, Journal of Philosophical Logic, 19(4): 343–377, 1990. DETLEFSEN, M. “Wright on the Non-mechanizability of Intuitionist Reasoning”,

Philosophia Mathematica, 3(1): 103–118, 1995. DETLEFSEN, M. “What Does Gödel’s Second Theorem Say?”, Philosophia

Mathematica, 9: 37–71, 2001. DYSON, V.; JONES, J.P. & SHEPHERDSON, J.C. “Some Diophantine Forms of

Gödel’s Theorem”, Archiv für Mathematische Logik und Grundlagenforschung, 22: 51–60, 1982. EHRENFEUCHT, A.; FEFERMAN, S. “Representability of recursively enumerable

sets in formal theories”, Arch. Math. Logik Grundlag., 5(1–2), 37–41, 1960. FEFERMAN, S. “Arithmetization of Metamathematics in a General Setting”,

Fundamenta Mathematicae, 49: 35–92, 1960.

FEFERMAN, S. “Inductively Presented Systems and the Formalization of

Meta-mathematics”, in Logic Colloquium ’80, D. van Dalen et al. (eds.), Amsterdam: North-Holland, pp. 95–128, 1982. FEFERMAN, S. “Finitary Inductively Presented Logics,” in Logic Colloquium

‘88, R. Ferro, et al. (eds.), Amsterdam: North-Holland, pp. 191–220, 1989a. [disponível em: https://web.archive.org/web/20170311004001/http: //math.stanford.edu/~feferman/papers/presentedlogics.pdf] FEFERMAN, S. “Infinity in Mathematics: Is Cantor Necessary?”, Philosophical

Topics, 17(2): 23–45, 1989b. FEFERMAN, S. “Penrose’s Gödelian argument: A Review of Shadows of Mind, by

Roger Penrose”, Psyche, 2 (7), 1995. FEFERMAN, S. “My Route to Arithmetization”, Theoria, 63: 168–181, 1997. FINSLER, P. “Formale Beweise und die Entscheidbarkeit”, Mathematische

Zeitschrift, 25: 676–82, 1926. FITTING, M. Incompleteness in the land of sets, London: College Publications.

Series: Studies in logic ; v. 5, 2007. FRANKS, C. The Autonomy of Mathematical Knowledge. Hilbert’s Program

Revisited, Oxford: Oxford University Press, 2009. GAIFMAN, H. “Naming and Diagonalization, From Cantor to Gödel to Kleene,”

Logic Journal of the IGPL, 14: 709–728, 2006. [disponível em: https://haimgaifman.net/naming-diag.pdf] GENTZEN, G. “Die Widerspruchsfreiheit der reinen Zahlentheorie”, Mathematische Annalen, 112: 493–565, 1936. GÖDEL, K. “Über formal unentscheidbare Sätze der Principia Mathematica und

verwandter Systeme I”, Monatshefte für Mathematik Physik, 38: 173–198, 1931. English translation in van Heijenoort 1967, 596–616, and in Gödel 1986, 144–195. GÖDEL, K. “Über Vollständigkeit und Widerspruchsfreiheit”, Ergebnisse eines

mathematischen Kolloquiums, 3: 12–13, 1932. English translation “On Completeness and Consistency” in Gödel 1986: 235–7. GÖDEL, K. “The Present Situation in Foundations of Mathematics”, in Gödel 1995:

45–53, 1933. GÖDEL, K. “On Undecidable Propositions of Formal Mathematical Systems”,

(mimeographed lecture notes; taken by S. Kleene and J. Rosser), reprinted with corrections in Davis 1965, 41–81, and Gödel 1986, 346–371, 1934. GÖDEL, K. “Review of Carnap 1934”, in Gödel 1986: 389, 1935. GÖDEL, K. “In What Sense is Intuitionistic Logic Constructive?” in Gödel 1995:

189–200, 1941. GÖDEL, K. “Russell’s Mathematical Logic,” in The Philosophy of Bertrand

Russell, P. A. Schilpp (ed.), Evanston, Il.: Northwestern University, pp. 125–153. Reprinted in Gödel 1990: 119–141, 1944. GÖDEL, K. “Some Basic Theorems on the Foundations of Mathematics and their

Implications” (Gibbs Lecture), in Gödel 1995: 304–323, 1951. GÖDEL, K. “Is Mathematics a Syntax of Language?”, lecture manuscript (two

versions), in Gödel 1995: 334–362, 1953/9. GÖDEL, K. “Note added 28 August 1963” (to Gödel 1931), in Gödel 1986: 195,

1963. GÖDEL, K. Collected Works I. Publications 1929–1936, S. Feferman et al.

(eds.), Oxford: Oxford University Press, 1986. GÖDEL, K. Collected Works II. Publications 1938–1974, S. Feferman et al.

(eds.), Oxford: Oxford University Press, 1990. GÖDEL, K. Collected Works III. Unpublished Essays and Lectures, S.

Feferman et al. (eds.), Oxford: Oxford University Press, 1995. GOLDFARB, W. “Introductory Note to *1953/9,” in Gödel 1995: 324–334, 1995. GOLDFARB, W.; RICKETTS, T. “Carnap and the Philosophy of Mathematics,” in

Science and Subjectivity, D. Bell and W. Vossenkuhl (eds.), Berlin: Akademie Verlag, pp. 61–78, 1992. GÓMEZ TORRENTE, M. “The Indefinability of Truth in the Wahrheitsbegriff”,

Annals of Pure and Applied Logic, 126(1–3): 27–37, 2004. [disponível em: https://www.sciencedirect.com/science/article/pii/ S0168007203000903?via%3Dihub] GOODSTEIN, R. “On the Restricted Ordinal Theorem”, The Journal of Symbolic

Logic, 9: 33–41, 1944. GRELLING, K. “Gibt es eine Gödelsche Antinomie?”, Theoria, 3: 297–306, 1937. HANSON, W.H. “Mechanism and Gödel’s theorems”, The British Journal for the

Philosophy of Science, 22: 9–16, 1971.

HELLMAN, G. “How to Gödel a Frege-Russell: Gödel’s Incompleteness Theorems

and Logicism”, Nous, 15: 451–468, 1981. HELMER, O. “Perelman versus Gödel”, Mind, 46: 58–60, 1938. HENKIN, L. “Problem”, The Journal of Symbolic Logic, 17: 160, 1952. HENKIN, L. “Are Mathematics and Logic Identical?”, Science, 138: 788–794,

1962. HILBERT, D. “Die Grundlagen der Mathematik”, Abhandlungen aus dem

Mathematischen Seminar der Hamburgischen Universität, 6: 65–85, 1928. English translation in van Heijenoort 1967. HILBERT, D.; BERNAYS, P. Grundlagen der Mathematik, vol. 2, Berlin: Springer, 1939. JEROSLOW, R. “Redundancies in the Hilbert-Bernays Derivability Conditions for

Gödel’s Second Incompleteness Theorem”, Journal of Symbolic Logic, 38: 359–367, 1973. KAYE, R. Models of Peano Arithmetic, (Oxford Logic Guides), Oxford: Clarendon

Press, 1991. KIRBY, L.; PARIS, J. “Accessible Independence Results for Peano Arithmetic”,

Bull. London. Math. Soc., 14: 285–93, 1982. KLEENE, S.C. “General recursive functions of natural numbers”, Mathematische

Annalen 112(1): 727–742, 1936. KLEENE, S.C. “Review of Perelman 1936”, Journal of Symbolic Logic, 2: 40–41,

1937a. KLEENE, S.C. “Review of Helmer 1937”, Journal of Symbolic Logic, 2: 48–49,

1937b. KLEENE, S.C. “Introductory note to 1930b, 1931 and 1932b”, in Gödel 1986, pp.

126–141, 1986. KREISEL, G. “On a Problem of Henkin’s”, Proc. Netherlands Acad. Sci. 56:

405–406, 1953. KREISEL, G. “Mathematical significance of consistency proofs”, The Journal of

Symbolic Logic, 23: 159–182, 1958. KREISEL, G. “Mathematical Logic: What Has it Done For the Philosophy of

Mathematics?” in Bertrand Russell: Philosopher of the Century, R. Schoenman (ed.), London: George Allen and Unwin, 1967.

KRUSKAL, J.B. “Well-quasi-ordering, the Tree Theorem, and Vazsonyi’s Conjecture”, Transactions of the American Mathematical Society, 95 (2): 210–225, 1960. LINDSTRÖM, P. “Penrose’s New Argument”, Journal of Philosophical Logic,

30(3): 241–250, 2001. LUCAS, J.R. “Minds, Machines, and Gödel”, Philosophy, 36(137): 112–137,

1961 [disponível em: https://web.archive.org/web/20200301170651/http: //users.ox.ac.uk/~jrlucas/Godel/mmg.html]. LUCAS, J.R. “Minds, Machines, and Gödel: A Retrospect”, in Machines and

Thought. The Legacy of Alan Turing, Vol. 1, P.J.R. Millican and A. Clark (eds.), Oxford: Oxford University Press, 103–124, 1996. LÖB, M.H. “Solution of a Problem of Leon Henkin”, in Journal of Symbolic Logic,

20: 115–118, 1955. MANCOSU, P. “Between Vienna and Berlin: The Immediate Reception of Gödel’s

Incompleteness Theorems”, History and Philosophy of Logic, 20: 33–45, 1999. MARTIN, D. “Descriptive Set Theory: Projective Sets,” in Handbook of Mathematical Logic, J. Barwise (ed.), Amsterdam: North-Holland, 783–815, 1977. MARTIN, D.; STEEL, J. “Projective Determinacy”, Proceedings of the National

Academy of Sciences, (U.S.A.), 85: 6582–86, 1988. MARTIN, D.; STEEL, J. “A Proof of Projective Determinacy”, Journal of the

A.M.S., 2: 71–125, 1989. MATIYASEVICH, Y. “Diofantovost’ perechislimykh mnozhestv”, Dokl. Akad. Nauk SSSR, 191(2): 297–282 (Russian), 1970. (English translation, 1970, “Enumerable sets are Diophantine”, Soviet Math. Dokl., 11(2): 354–358.) MATIYASEVICH, Y. Hilbert’s Tenth Problem, Cambridge, MA: MIT Press, 1993. MILNE, P. “On Gödel Sentences and What They Say”, Philosophia Mathematica,

15: 193–226, 2007. MONTAGUE, R. “Theories Incomparable with Respect to Relative Interpretability”,

The Journal of Symbolic Logic, 27: 195–211, 1962. MURAWSKI, R. “Undefinability of Truth. The Problem of Priority: Tarski vs. Gödel”,

History and Philosophy of Logic, 19: 153–160, 1998.

MURAWSKI, R. Recursive Functions and Metamathematics: Problems of

Completeness and Decidability, Gödel’s Theorems, Dordrecht: Kluwer, 1999. MUSGRAVE, A. “Logicism Revisited”, British Journal for the Philosophy of

Science, 28: 99–127, 1977. NAGEL, E.; NEWMAN, J.R. Gödel’s Proof, New York: New York University Press,

1958. PARIS, J.; HARRINGTON, L. “A Mathematical Incompleteness in Peano Arithmetic”, in Handbook of Mathematical Logic, J. Barwise (ed.), Amsterdam: North-Holland, pp. 1133–1142, 1977 [disponível em: https://www2.karlin.mff.cuni.cz/~krajicek/ph.pdf]. PARIS, J.; KIRBY, L. “Sn Collection Schema in Arithmetic”, in Logic Colloquium

’77, A. McIntyre et al. (eds.), Amsterdam: North-Holland, pp. 199–209, 1978. PARSONS, C. “On Number Choice Schema and its Relation to Induction”, in

Intuitionism and Proof Theory, Kino et al. (eds.), Amsterdam: North-Holland, pp. 459–473, 1970. PENROSE, R. The Emperor’s New Mind: Concerning Computers, Minds, and

the Laws of Physics, New York: Oxford University Press, 1989. PENROSE, R. Shadows of the Mind: A Search for the Missing Science of

Consciousness, New York: Oxford University Press, 1994. PENROSE, R. “Beyond the Doubting of a Shadow: A Reply to Commentaries of

Shadows of the Mind”, Psyche, Vol 2, 1995. PENROSE, R. “On understanding understanding”, International Studies in the

Philosophy of Science, 11: 7–20, 1997. PERELMAN, C. “L’Antinomie de M. Gödel”, Académie Royale de Belgique.

Bulletin de la Classe des Sciences (Series 5), 22: 730–36, 1936. PICCININI, G. “Alan Turing and the Mathematical Objection”, Minds and

Machines, 13: 23–48, 2003. POST, E. “Absolutely Unsolvable Problems and Relatively Unsolvable Propositions: Account of an Anticipation”, published in Davis 1965, 338–433, 1941. PRESBURGER, M. “Über die Vollständigkeit eines gewissen Systems der

Arithmetik ganzer Zahlen, in welchem die Addition als einzige Operation hervortritt”, Sprawozdanie z I Kongresu Matematyków Krajów Slowiańskich, (= Comptes-rendus du I Congrès Mathématiciens des Pays Slaves), Warsaw, pp. 92–101, 1929. English translation, 1991,“On the completeness of a certain system of arithmetic of whole numbers in which addition occurs as the only operation”, History and Philosophy of Logic, 12(2): 225–232. PUDLÁK, P. “On the Length of Proofs of Consistency”, Collegium Logicum,

Annals of the Kurt-Gödel-Society, 2: 65–86, 1996. PUDLÁK, P. “A Note on Applicability of the Incompleteness Theorem to Human

Mind”, Annals of Pure and Applied Logic, 96: 335–342, 1999. PUTNAM, H. “Minds and machines”, in Dimensions of Mind, S. Hook (ed.), New

York: New York University Press, 1960. Reprinted in H. Putnam, 1975, Mind, Language, and Reality. Philosophical Papers, Vol 2, Cambridge: Cambridge University Press, pp. 325–341. PUTNAM, H. “What is Mathematical Truth?”, Historia Mathematica, 2: 529–545,

1975. Reprinted in H. Putnam, 1975, Mathematics, Matter and Method. Philosophical Papers, Vol 1, Cambridge: Cambridge University Press, pp. 60–78. QUINE, W.V.; ULLIAN, J.S. The Web of Belief, 2nd ed., New York: Random

House, 1978. RAATIKAINEN, P. “On the Philosophical Relevance of Gödel’s Incompleteness

Theorems”, Revue Internationale de Philosophie, 59: 513–534, 2005. RAMSEY, F.P. “On a Problem of Formal Logic”, Proceedings of the London

Mathematical Society, series 2, 30: 264–286, 1930. RICKETTS, T. “Carnap’s Principle of Tolerance, Empiricism, and Conventionalism”, in Reading Putnam, P. Clark & B. Hale (eds.), Cambridge: Blackwell, pp. 176–200, 1995. RODRÍGUEZ-CONSUEGRA, F. “Russell, Gödel and Logicism”, in Philosophy of

Mathematics, J. Czermak (ed.), Vienna: Hölder-Pichler-Tempsky, pp. 233– 42, 1993. Reprinted in, 1998, Bertrand Russell: Critical Assessments, A. Irvine (ed.), vol. 2: Logic and mathematics, London: Routledge, pp. 320–29.

ROEPER, P. “Giving an Account of Provability within a Theory”, Philosophia

Mathematica, 11: 332–340, 2003. ROSSER, J.B. “Extensions of Some Theorems of Gödel and Church”, Journal of

Symbolic Logic, 1: 87–91, 1936. ROSSER, J.B. “Review: Kurt Grelling, Gibt es eine Godelsche Antinomie? [Grelling 1937/8]”, Journal of Symbolic Logic, 3(2): 86, 1938. SEARLE, J. “Roger Penrose, Kurt Gödel, and the Cytoskeletons”, in J. Searle:

Mystery of Consciousness, New York: New York Review of Books, pp. 55–93, 1997. SHAPIRO, S. “Incompleteness, Mechanism, and Optimism”, Bulletin of Symbolic

Logic, 4: 273–302, 1998. SHAPIRO, S. “Mechanism, Truth and Penrose’s New Argument”, Journal of

Philosophical Logic, 32(1): 19–42, 2003. SIMPSON, S.G. “Nonprovability of Certain Combinatorial Properties of Finite

Trees”, in Harvey Friedman’s Research on the Foundations of Mathematics, L. Harrington et al. (eds.), Studies in Logic and the Foundations of Mathematics, Amsterdam: North-Holland, pp. 87–117, 1985. SIMPSON, S.G. Subsystems of Second Order Arithmetic, Berlin: Springer,

1999. SKOLEM, T. “Über einige Satzfunktionen in der Arithmetik”, Skrifter utgitt av Det

Norske Videnskaps-Akademi i Oslo, I, no. 7, 1–28, 1930. Reprinted in T. Skolem, 1970, Selected Works in Logic, (J. Fenstad, editor), Oslo: Universitetsforlaget, pp. 281–306. SMORYŃSKI, C. “The Incompleteness Theorems”, in Handbook of Mathematical

Logic, J. Barwise (ed.), Amsterdam: North-Holland, pp. 821–865, 1977. SMORYŃSKI, C. “Fifty Years of Self-reference in Arithmetic”, Notre Dame Journal

of Formal Logic, 22(4): 357–374, 1981. SMORYŃSKI, C. “The Development of Self-reference: Löb’s Theorem”, in Perspectives on the History of Mathematical Logic, T. Drucker (ed.), Birkhauser, pp. 111–133, 1991. SMULLYAN, R. Gödel’s Incompleteness Theorems, Oxford: Oxford University

Press, 1992.

SOLOVAY, R.M. “A Model of Set Theory in which Every Set of Reals is Lebesgue

Measurable”, Annals of Mathematics, 92: 1–56, 1970. STERNFELD, R. “The Logistic Thesis”, in Studien zu Frege/Studies on Frege I,

M. Schirn (ed.), Stuttgart-Bad Cannstatt: Frommann-Holzboog, pp. 139– 160, 1976. TARSKI, A. A Decision Method for Elementary Algebra and Geometry,

manuscript. Santa Monica, CA: RAND Corp., 1948. Republished as A Decision Method for Elementary Algebra and Geometry, 2nd ed. Berkeley, CA: University of California Press, 1951. TARSKI, A.; MOSTOWSKI, A. & ROBINSON, R.M. Undecidable Theories, Amsterdam: North-Holland, 1953. TENNANT, N. “Carnap, Gödel, and the Analyticity of Arithmetic”, Philosophia

Mathematica, 16: 100–112, 2008. TURING, A.M. “On Computable Numbers, with an Application to the Entscheidungsproblem”, Proceedings of the London Mathematical Society, Series 2, 42: 230–265, 1936-7; correction, ibid., 43: 544–546. Republished in Davis 1965, 115–154. VAN HEIJENOORT, J. (ed.) From Frege to Gödel: A Source Book in Mathematical Logic, 1879–1931, Cambridge, MA: Harvard University Press, 1967. VISSER, A. “Can We Make the Second Incompleteness Theorem Coordinate

Free”, Journal on Logic and Computation, 21(4): 543–560, 2011. WOODIN, H. “Supercompact Cardinals, Sets of Reals, and Weakly Homogeneous

Trees”, Proceedings of the National Academy of Sciences, (U.S.A.), 85: 6587–91, 1988. WRIGHT, C. “About ‘The Philosophical Significance of Gödel’s Theorem’: Some

Issues”, in The Philosophy of Michael Dummett, B. McGuinness and G. Oliveri (eds.) Dordrecht: Kluwer, pp. 167–202, 1994. WRIGHT, C. “Intuitionists are not (Turing) Machines”, Philosophia Mathematica,

3: 86–102, 1995. ZACH, R. “Paper on the Incompleteness Theorems”, in Landmark Writings in

Western Mathematics, I. Grattan-Guinness (ed.), Amsterdam: Elsevier, pp. 917–25, [disponível em:

<http://people.ucalgary.ca/~rzach/static/godel1931.pdf>].

Complemento 1 - A Numeração

de Gödel*

Autoria: Panu Raatikainen Tradução: Guilherme A. Cardoso

Revisão: Sérgio R. N. Miranda

Um método central nas provas usuais do primeiro teorema da incompletude é a aritmetização da linguagem formal, ou numeração de Gödel: certos números naturais são atribuídos para termos, fórmulas e provas da teoria formal F. Há diferentes modos de realizar isso; uma abordagem padrão é esboçada aqui (para um método bem diferente de codificação, vide, por exemplo, BOOLOS; JEFFREY, 1989). Uma exigência essencial é que o método seja

*RAATIKAINEN, P. ”Gödel Numbering”, In: ZALTA, E. N. (ed.) The Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/goedel-incompleteness/sup1.html>. Acesso em: 20 jan. 2022.

The following is the translation of the supplement entry on on Gödel’s Incompleteness Theorems by P. Raatikainen in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/> goedel-incompleteness/sup1.html. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

efetivo, ou seja, uma rotina puramente mecânica.

O método procede em dois passos:

1. Números Símbolos

Para começar, a cada símbolo primitivo s da linguagem do sistema formal F em questão, um número natural #(s), chamado de número símbolo de s, é associado. Não importa como e em que ordem o procedimento é feito - isso é arbitrário -, mas, uma vez feito, ele é obviamente mantido fixo.

Por exemplo, no caso da linguagem padrão da aritmética, com os símbolos 0,′ , +, ×, =, (, ), ¬, →, ∀(para simplificar, vamos assumir que ¬, →e ∀são os únicos símbolos primitivos, e que ∧, ∨, ↔e ∃são definidos com a ajuda dos símbolos primitivos), podemos proceder, e.g., como se segue:

#(‘0’) = #(‘=’) = #(‘¬’) = #(‘′’) = #(‘(’) = #(‘∀’) = #(‘+’) = #(‘)’) = #(‘xi’) = 11 + i #(‘×’) = #(‘→’) =

2. Sequências Codificadoras

Algum modo de codificar sequências finitas de números por números simples é também fixado. Há indefinidamente muitos modos de fazer isso; uma abordagem comum (usada também pelo próprio Gödel) é baseada nos produtos de potências de números primos.

Lembre que um número primo é um número natural que é maior que 1 e pode ser dividido somente por 1 e pelo próprio número (todos os outros números maiores que 1 são chamados de “compostos”). Há infinitamente muitos números primos; o começo da sequência é 2, 3, 5, 7, 11, 13, 17 …

O Teorema Fundamental da Aritmética (ou o teorema da fatorização única em primos) afirma que qualquer número natural maior que 1 pode ser escrito como o produto único (até a ordenação dos fatores) de números primos.

Seja então p1 o primeiro número primo, p2 o segundo número primo, e

assim por diante. Em geral, pn é o n-ésimo número primo, e

p1, p2, . . . , pn

é a sequência dos primeiros n números primos em ordem crescente.

Dada uma sequência finita arbitrária de números positivos (0 causaria complicações) com comprimento de k + 1, (n0, n1, . . . , nk), ela pode ser univocamente condificada como um produto de potências de números primos p1, p2, . . . , pk+1 como se segue:

c = 2n0 × 3n1 × 5n2 × · · · × pnk

k+1

Por exemplo, a sequência ⟨3, 1, 2⟩é codificada como 23 × 31 × 52, ou seja, 8 × 3 × 25, que é igual a 600.

Combinando os dois passos:

Dados esses dois métodos, é possível codificar uma expressão arbitrária da linguagem por um número simples: primeiramente, substitua cada símbolo s por um número símbolo #(s). Desse modo, uma sequência de símbolos se torna uma sequência de números. Em segundo lugar, usando a codificação por potências de números primos acima, associe a cada sequência de números um único número simples como o seu código - o seu “número de Gödel”.

Por exemplo, considere a expressão simples: ‘0 + 0’. Como foi estipulado acima que os números símbolos dos símbolos ‘0’ e ‘=’ são 1 e 5, respectivamente, a sequência correspondente de números símbolos é ⟨1, 5, 1⟩. O código (ou seja, o número de Gödel) de ‘0 + 0’ é então:

21 × 35 × 51 = 2 × 243 × 5 = 2430

De modo geral, o número de Gödel de uma fórmula (sentença, derivação) A é denotado por ⌜A⌝. Por exemplo, ⌜0 = 0⌝refere, sob a codificação que fixamos,

a 2430.

Desse modo, podemos atribuir números de Gödel a fórmulas, sequências de fórmulas (desde que um método para distinguir quando uma fórmula termina e outra começa tenha sido adotado), e, mais notavelmente, a provas e derivações.

Podemos também ir na outra direção: é uma parte essencial do método que, se um número de código é dado (muitos números simplesmente não codificam qualquer coisa, mas pode-se decidir quais o fazem), é também possível decodificá-lo de uma maneira única, ou seja, reconstruir a expressão geral única (ou a derivação) que ele codifica.

Por exemplo, seja 18 o número de Gödel dado. A sua fatorização em primos, que é única (pelo teorema fundamental da aritmética; vide acima), pode ser determinada. Ela é:

21 × 32

Focando nas potências, vemos que ela representa a sequência ⟨1, 2⟩, e relembrando os números símbolos relevantes:

1 = #(‘0’)

2 = #(‘′’)

pode-se ver que a sequência codificada de símbolos é ⟨0,′ ⟩, ou seja, a expressão que é codificada por 18 é ‘0′’.

3. Definindo propriedades sintáticas e operações

É então possível desenvolver as noções centrais da sintaxe exata na forma aritmetizada, imitando as suas definições ordinárias, embora definições rigorosas tendam a se tornar um pouco complicadas. Ou seja, é possível definir, em uma linguagem artimética, propriedades como:

Const(x) x é (um número de Gödel de) uma constante.

V ar(x) x é (um número de Gödel de) uma variável.

Term(x) x é (um número de Gödel de) um termo.

Form(x) x é (um número de Gödel de) uma fórmula.

As seguinte operações sobre (números de Gödel de) fórmulas podem também ser facilmente definidas na linguagem da aritmética:

neg(x) a função aritmética que leva do número de Gödel de uma formula ao número de Gödel de sua negação:

neg(⌜A⌝) = (⌜¬A⌝);

impl(x, y) a função que mapeia os números de Gödel de um par de fórmulas no número de Gödel da implicação de tais fórmulas:

impl(⌜A⌝, ⌜B⌝) = ⌜A →B⌝;

Dado que y(z) é (um número de Gödel de) uma fórmula, as seguintes relações sintáticas podem ser também definidas na aritmética:

Free(x, y) x é variável livre [free] em y.

FreeFor(x, y, z) x é livre para [free for] y em z.

A seguinte operação sobre os números de Gödel tem um papel particularmente importante:

subst(x, y) = z é a operação que mapeia o par com o número de Gödel de um fórmula com um variável livre e o número de um numeral ao número de Gödel

de uma fórmula fechada que resulta na fórmula original quando o dado numeral é substituído pela variável livre:

subst(⌜A(x)⌝), ⌜n⌝) = ⌜A(n)⌝

Uma vez fixada a lógica de fundo, os seus axiomas e regras de inferência, o seguinte pode ser definido:

LogAx(x) x é o número de Gödel de um axioma lógico.

Regras de inferência podem também ser expressas na forma aritmetizada. Por exemplo, há uma fórmula aritmética M(x, y, z) que é verdadeira exatamente quando se tem em mãos uma aplicação de uma regra de inferência padrão “Modus Ponens”; ou seja, para algumas fórmulas A e B, x = ⌜A⌝, y = ⌜A →B⌝e z = ⌜B⌝.

Quando o sistema formal específico F em questão tenha sido fixado, as seguintes propriedades e relações podem também ser definidas:

AxiomF (x) x é o número de Gödel de um axioma não lógico de F. PrfF (x, y) x é o número de Gödel de uma derivação (em F) da fórmula com o número de Gödel y. ProvF (y) ∃xPrfF (x, y), ou seja, a fórmula (com o número de Gödel) y é demonstrável (derivável) em F.

Todas as propriedades e relações acima, exceto a última, demonstrabilidade, são decidíveis e podem ser, não só definidas, mas fortemente representadas em qualquer sistema suficientemente forte F.

Complemento 2 - O Lema da

Diagonalização*

Autoria: Panu Raatikainen Tradução: Guilherme A. Cardoso

Revisão: Sérgio R. N. Miranda

A prova do Lema da Diagonalização centra-se na operação de substituição (de um numeral por uma variável na fórmula): se uma fórmula com uma variável livre A(x) e um número n são dados, a operação de construir uma fórmula em que o numeral para n substitui a (livre ocorrênica da) variável x, ou seja, A(n), é puramente mecânica. Assim, ela é o análogo da operação aritmética que produz, dado o número de Gödel de uma fórmula (com uma

*RAATIKAINEN, P. ”The Diagonalization Lemma”, In: ZALTA, E. N. (ed.) The Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/goedel-incompleteness/sup2.html>. Acesso em: 20 jan. 2022.

The following is the translation of the supplement entry on Gödel’s Incompleteness Theorems by P. Raatikainen in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/> goedel-incompleteness/sup2.html. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

variável livre) ⌜A(x)⌝e um número n, o número de Gödel da fórmula em que o numeral n substitui a variável na fórmula original, ou seja, ⌜A(n)⌝. Esta última operação pode ser expressa na linguagem da aritmética. Note, em particular, que nada impede n de ser o próprio número de Gödel de A(x), ou seja, ⌜A(x)⌝ (contudo, no esquema de codificação usual n não pode ser ⌜A(n)⌝). Essa operação de substituição é aplicada aqui repetidamente.

Vamos nos referir à função de substituição aritmetizada com substn(⌜A(x)⌝, n) = ⌜A(n)⌝, e seja S(x, y, z) uma fórmula que fortemente representa essa operação, como uma relação, na linguagem da teoria F. Em outros termos, S é verdadeira de x, y e z se, e somente se:

x = ⌜A(x)⌝, y = n e z = ⌜A(n)⌝.

Novamente, nada impede-nos de considerar substn(⌜A(x)⌝, ⌜A(x)⌝), ou, analogamente, S(x, x, y).

Dada qualquer fórmula A(x), podemos agora construir outra fórmula ∃y[A(y) ∧S(x, x, y)] com uma variável x. Vamos abreviá-la com B(x).

Essa fórmula tem um número de Gödel, digamos, k = ⌜B(x)⌝. Ao substituirmos x em B(x) pelo numeral k que a denota, obtemos B(k); vamos chamar essa sentença de D. Olhando em retrospecto para a cadeia de definições, constatamos que:

D := B(k) := ∃y[A(y) ∧S(k, k, y)]

.

Se m = ⌜B(k)⌝, então substn(k, k) = m, e (assumindo que F contém uma quantidade suficiente de aritmética; F pode então provar que o resultado da função de substituição aritmetizada é único)

F ⊢∀y[S(k, k, y) ↔y = m]

Como k era o número de Gödel da fórmula B(x) e m é o número de Gödel da sentença que resulta quando k substitui x em B(x), ou seja, m = ⌜B(k)⌝, podemos escrever isso assim:

F ⊢∀y[S(k, k, y) ↔y = ⌜B(k)⌝]

Com um pouco de lógica, temos:

F ⊢D ↔∃y[A(y) ∧y = ⌜B(k)⌝], e disso

F ⊢D ↔A(⌜B(k⌝), i.e.,

F ⊢D ↔A(⌜D⌝).

E isso completa a prova. Para as relações do Lema de Diagonalização Gödeliano com o método de diagonalização de Cantor na Teoria dos Conjuntos, vide GAIFMAN, 2006.
