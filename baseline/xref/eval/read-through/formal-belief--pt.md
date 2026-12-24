# 通读单（pt）：formal-belief

- 条目：`pt-sif-ufpel-15540213__formal-belief`｜版次：**Spring 2016**｜译者：Matheus Rui
- 出版：Série Investigação Filosófica — Investigação Filosófica - Textos Selecionados de Epistemologia, 2021；pp. 428–481｜段数：373｜法：全篇逐段读，判 ok / query，问题入 issues TSV

### formal-belief#pt.p001
**文**：(IX) Representações Formais de Crença*

### formal-belief#pt.p002
**文**：Franz Huber Tradução: Matheus Rui Revisão: L. H. Marques Segundo

### formal-belief#pt.p003
**文**：A epistemologia é o estudo do conhecimento e da crença justificada. A crença é, portanto, central à epistemologia. Ela pode aparecer na forma qualitativa, quando Sophia acredita que Viena é a capital da Áustria, e na forma quantitativa, quando o grau de crença de Sophia de que Viena é a capital da Áustria é pelo menos o dobro de seu grau de crença de que amanhã fará sol em Viena. A epistemologia formal, em oposição à epistemologia mainstream (HENDRICKS, 2006), é a epistemologia feita de um modo formal, isto é, empregando ferramentas da lógica e da matemática. O objetivo deste verbete é proporcionar ao leitor um panorama geral das ferramentas formais disponíveis aos filósofos para a representação da crença. O foco particular será sobre a relação entre representações formais de

### formal-belief#pt.p004
**文**：* HUBER, F. Formal Representations of Belief. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Spring Edition. Stanford, CA: The Metaphysics Research Lab, 2016. Disponível em:https://plato.stanford.edu/archives/spr2016/entries/formal- belief/. Acesso em: 10 nov. 2021. The following is the translation of the entry on Formal Representations of Belief by Frazn Huber, in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at https://plato.stanford.edu/archives/spr2016/entries/ formal-belief/. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. The current version is located at https://plato.stanford.edu/entries/formal-belief/. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.

### formal-belief#pt.p005
**文**：crença qualitativa e representações formais de graus de crença quantitativos.

### formal-belief#pt.p006
**文**：1. Preliminares

### formal-belief#pt.p007
**文**：1.1. Epistemologia Formal vs. Epistemologia Mainstream

### formal-belief#pt.p008
**文**：Podemos formular várias perguntas sobre a crença e a relação entre crença e graus de crença. Muitas dessas questões podem ser formuladas e respondidas tanto informalmente quanto formalmente. Nenhuma delas pode ser formulada, ou respondida, de maneira exclusivamente informal, no sentido em que seria logicamente impossível formulá-las ou reponde-las formalmente – apesar de que, obviamente, às vezes seja impossível para nós. Pense no modo como você poderia chegar a um contraexemplo à afirmação de que algumas questões podem ser formuladas ou respondidas somente informalmente. Você listaria objetos e suas propriedades, e, talvez, a relação entre eles. Mas então você já possui um modelo formal da situação que está sendo trabalhada. Por outro lado, algumas questões epistemológicas podem ser respondidas somente de modo formal, como ilustrado por meio do exemplo a seguir, modelado por Sven Ove Hansson, em Hendricks e Simons (2005).

### formal-belief#pt.p009
**文**：Considere as duas propostas seguintes para uma conexão entre noções qualitativas de crença e noções quantitativas de graus de crença. De acordo com a primeira proposta, um agente deve acreditar em uma proposição se, e somente se, seu grau de crença de que a proposição é verdadeira for maior do que seu grau de crença de que a proposição é falsa (WEATHERSON, 2005). De acordo com a segunda proposta (conhecida como Tese Lockeana e discutida na seção 2.6) um agente deve acreditar em uma proposição se, e somente se, seu grau de crença nessa proposição for maior do que certo “limiar”. Podemos questionar, tanto formal quanto informalmente em que condições essas duas propostas são equivalentes. Entretanto, podemos responder essa questão somente de modo formal.

### formal-belief#pt.p010
**文**：Isso proporciona uma razão sobre porque devemos nos preocupar com as representações formais da crença e com a epistemologia formal em geral. Para diferentes razões sobre por que epistemologia formal é importante veja HÁJEK (2006).

### formal-belief#pt.p011
**文**：1.2. Os objetos da crença

### formal-belief#pt.p012
**文**：Antes de investigar a relação entre os vários tipos de crença e os graus de crença, temos de esclarecer sobre o correlato da relação de (graus de) crença. Aceita-se em geral que a crença é uma relação entre um agente doxástico, em um determinado momento, e um objeto de crença. O grau de crença é geralmente visto como uma relação entre um número, um agente doxástico em um determinado momento e um objeto de crença. Para os propósitos deste verbete iremos focar em agentes doxásticos ideais que não sofrem de limitações computacionais ou outras limitações físicas de agentes doxásticos comuns, tais como pessoas e programas computacionais. Tais agentes doxásticos ideais têm de decidir voluntariamente sobre o que acreditar (e sobre qual grau de precisão numérica); eles nunca esquecem qualquer uma de suas crenças (e seus graus); e sempre acreditam em todas as verdades lógicas e conceituais (em grau máximo). Podemos definir um agente como ideal somente no caso em que, qualquer ação que seja fisicamente possível seja uma ação possível para ele. Esses agentes devem fazer exatamente o que eles deveriam fazer caso pudessem, tal que o “pode” em “pudessem” expressa a possibilidade para o agente, não possibilidades metafísicas.

### formal-belief#pt.p013
**文**：É difícil afirmar o que são os objetos da crença. São sentenças, proposições expressas pelas sentenças, mundos possíveis (vide STALNAKER 2003) ou algo totalmente diferente? A perspectiva mais aceita é de que os objetos da crença são proposições, ou seja, conjuntos de mundos possíveis ou condições de verdade. Uma perspectiva mais refinada diz que os mundos possíveis, compreendidos por tais proposições, são centrados em um agente (doxástico ideal) em um determinado momento (vide NINAN, 2010). Na medida em que um mundo possível (não-centrado) especifica completamente o modo como o mundo pode ser, um mundo possível centrado adicionalmente especifica quem é quem em um mundo possível (não- centrado). No último caso, as proposições são geralmente chamadas de propriedades. Muitos epistemólogos se mantêm bem gerais e assumem somente a existência de um conjunto não-vazio W de possibilidades, de modo que exatamente um elemento de W corresponde ao mundo efetivo. Se as possibilidades em W são centradas, a suposição é de que há exatamente um elemento de W que corresponde ao nosso tempo corrente em nosso mundo efetivo. Lewis (1968) sustenta que esse elemento não apenas corresponde, mas é idêntico à fatia de tempo corrente em nosso mundo efetivo.

### formal-belief#pt.p014
**文**：As proposições centradas são necessárias para representar adequadamente crenças auto-localizadas como a crença de Sophia sobre ela viver em Viena, que

### formal-belief#pt.p015
**文**：pode ser bem diferente de sua crença de que Sophia vive em Viena (essas duas crenças diferem se Sophia não acredita que ela é Sophia). Crenças auto-localizadas possuem consequências epistemológicas importantes (ELGA, 2000; LEWIS, 2001; BOSTROM, 2007; MEACHAM, 2008; BRADLEY, 2012; TITELBAUM, 2013; HALPERN, 2015), e as proposições centradas, como muito bem argumentou Egan (2006), correspondem ao que os filósofos tradicionalmente chamaram de qualidades secundárias (LOCKE, 1975). Lewis (1979, p. 133) afirma que a diferença entre proposições centradas e não-centradas desempenha um pequeno papel no modo como as crenças e outras atitudes são formalmente representadas e postuladas para se comportarem de um modo racional podendo ser mantidas somente por restrições sincrônicas sobre crenças estáticas. Para restrições diacrônicas sobre a dinâmica da crença, essa alegação é falsa, pois o mundo efetivo centrado (nossa faixa de tempo corrente em um mundo efetivo não-centrado) está continuamente mudando com o passar do tempo. Aceitemos essas complicações e, suponhamos que, salvo indicações contrárias, a diferença entre possibilidades centradas e não- centradas e proposições não possui efeito no tópico em questão.

### formal-belief#pt.p016
**文**：1.3. A Estrutura dos Objetos da Crença

### formal-belief#pt.p017
**文**：As proposições possuem certa estrutura conjuntista. O conjunto de todas as possibilidades, W, é uma proposição. Além disso, se A e B são proposições, então são também proposições o complemento de A no que diz respeito à W, W \ A, e a intersecção de A e B, A ∩ B. Em outras palavras, um conjunto de proposições é um corpo ou álgebra (finitário) A sobre um conjunto não vazio W de possibilidades: um conjunto que contém W e é fechado sob complementação e intersecção finita. Algumas vezes o corpo A de proposições é assumido como fechado não somente sob intersecção finita, mas também contável. Isso significa que A1 ∩ …An ∩ … é uma proposição (um elemento de A), se cada elemento A1, …, An, … também for. Esse corpo A é chamado de σ−corpo. Finalmente, um corpo A é completo somente no caso de a intersecção ⋂B = ⋂A∈B A está em A, para cada subconjunto B de A.

### formal-belief#pt.p018
**文**：Se Sophia acredita hoje (com grau de 0,55) que amanhã fará sol em Viena, mas não acredita hoje (com grau de 0,55) que não é o caso que amanhã não fará sol em Viena, então proposições não podem ser o objeto da crença (ou graus de crença) de Sophia hoje. Que amanhã fará sol em Viena, e não é o caso que amanhã não fará sol em Viena, são a mesma proposição (se afirmadas pelo mesmo agente

### formal-belief#pt.p019
**文**：no mesmo momento). Foram apenas expressas por duas sentenças diferentes, embora logicamente equivalentes. (Alguns filósofos acreditam que proposições são muito grosseiras como objetos da crença, ao passo que as sentenças são muito refinadas. Eles tomam o objeto da crença como sendo proposições estruturadas. Em geral elas são consideradas como mais refinadas do que proposições ordinárias, mas nem tão refinadas quanto sentenças. Para uma perspectiva geral, veja o verbete sobre proposições estruturadas110 . Outros filósofos pensam que proposições ordinárias são adequadas, mas que deveriam ser vistas como conjuntos de possibilidades epistêmicas ou doxásticas, mais do que metafísicas ou lógicas).

### formal-belief#pt.p020
**文**：Em alguns casos sentenças da linguagem formal L são tomadas como os objetos da crença. Nesse caso, a estrutura conjuntista mencionada acima é traduzida nos seguintes requisitos: a sentença tautológica ⊤ é uma sentença da linguagem L, e sempre que α e β forem sentenças de L, também serão a negação de α, ¬α, assim como a conjunção de α e β, α ∧ β. Todavia, na medida em que é exigido que seja atribuído o mesmo grau de crença a sentenças logicamente equivalentes – e todas as abordagens consideradas aqui exigem isso – a diferença entre tomar os objetos da crença como sendo sentenças da linguagem formal L, e tomá-las como sendo proposições de um corpo finitário A, é meramente superficial. A razão é que cada linguagem L leva a um corpo finitário A sobre o conjunto de todos os modelos, ou valores de verdade clássicos, atribuídos à L, ModL: L é um conjunto de proposições sobre ModL que são expressas por sentenças em L. A, por sua vez, leva a um único σ−corpo, em outras palavras, o menor σ−corpo σ(A) que contém A (σ(A) é a intersecção de todos σ−corpos que contém A como um subconjunto). A também leva a um único corpo completo, ou seja, o menor corpo γ(A) completo que contém A (γ(A) é a intersecção de todos os corpos completos que contenham A como um subconjunto). No caso presente em que A é gerado por ModL, γ(A) é um superconjunto de ModL, ℘(ModL).

### formal-belief#pt.p021
**文**：σ(A) e, portanto, γ(A), conterá geralmente proposições que não são expressas por sentenças em L. Por exemplo, seja αi a sentença “Você deveria doar ao menos i dólares para a Society for Exact Philosophy (SEP)”, para cada número

### formal-belief#pt.p022
**文**：110 KING, J. C. Structured Propositions. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Disponível em: https://plato.stanford.edu/archives/sum2019/entries/propositions-structured/. Acesso em: 10 ago. 2021.

### formal-belief#pt.p023
**文**：natural i. Vamos supor que nossa linguagem L possua cada αi, e o que mais for necessário para ser uma linguagem (por exemplo, a negação de cada αi, ¬αi, assim como a conjunção de qualquer dois αi e αj, αi ∧ αj). L produz o seguinte corpo finitário A de proposições: A = {Modα ⊆ ModL : α ∈ L}, tal que Modα é um conjunto de modelos no qual α é verdadeiro. A, por sua vez, produz σ(A). σ(A) contém a proposição de que não há limite superior no número de dólares que você deveria doar à SEP, Mod(α1) ∩ … ∩ Mod(αn) ∩ …, embora não haja uma sentença em L que expresse tal proposição.

### formal-belief#pt.p024
**文**：Assim, se começarmos com uma linguagem L, obtemos automaticamente o corpo A produzido por L. Como nem sempre obtemos a linguagem L do corpo A, a estrutura semântica das proposições é mais geral do que a estrutura sintática das sentenças.

### formal-belief#pt.p025
**文**：2. Teoria da Probabilidade Subjetiva

### formal-belief#pt.p026
**文**：A teoria da probabilidade subjetiva é a melhor abordagem desenvolvida para dar conta dos graus de crença. Como consequência, há muito mais material a ser apresentado aqui do que no caso de outras abordagens. Esta seção está estruturada em seis subseções. Os tópicos dessas subseções também serão discutidos nas seções sobre a Teoria Dempster-Shafer, Teoria da Possibilidade, Teoria do Ranqueamento, Teoria da Revisão de Crença e Raciocínio não-monotônico. Todavia, como há menos literatura (filosófica) sobre essas últimas perspectivas, não haverá subseções separadas dedicadas a elas.

### formal-belief#pt.p027
**文**：2.1. A Estrutura Formal

### formal-belief#pt.p028
**文**：Sophia acredita com grau de 0,55 que amanhã fará sol em Viena. Os graus de crença são normalmente considerados como números reais em um intervalo [0,1], embora mais adiante consideraremos uma alternativa. Se o agente doxástico ideal está certo de que a proposição é verdadeira, seu grau de crença na proposição será 1. Se o agente doxástico ideal está certo de que a proposição é falsa, seu grau de crença na proposição será 0. Esses são casos extremos, porém. Geralmente não estamos certos de que uma proposição é verdadeira. E nem estamos certos de que uma proposição seja falsa. Isso não significa, no entanto, que sejamos agnósticos quanto à verdade da proposição sob consideração. A nossa crença de

### formal-belief#pt.p029
**文**：que a proposição é verdadeira pode ser muito mais forte do que a crença em sua falsidade. Os graus de crença quantificam essa força da crença.

### formal-belief#pt.p030
**文**：A teoria dominante para graus de crença é a teoria das probabilidades subjetivas (vide EASWARAN, 2011a, 2011b). Nessa perspectiva, os graus de crença simplesmente seguem as leis da probabilidade. Eis a definição padrão de Kolmogorov (1956). Seja A um corpo de proposições sobre o conjunto W de possibilidades. A função Pr: A → ℜ, que leva de A ao conjunto de números reais ℜ, é uma medida de probabilidade (finitamente aditiva e não-condicional) sobre A se, e somente se, para toda proposição A, B em A:

### formal-belief#pt.p031
**文**：1. Pr(A) ≥ 0 2. Pr(W) = 1 3. Pr(A ∪ B) = Pr(A) + Pr(B) se A ∩ B = ∅

### formal-belief#pt.p032
**文**：A tripla ⟨W, A, Pr⟩ é um espaço de probabilidade (finitamente aditivo). Suponha que A seja fechado sob intersecções contáveis (e assim um σ−corpo). Suponha que Pr satisfaça além disso, para toda proposição A1, …An, … em A,

### formal-belief#pt.p033
**文**：1. Pr(A1 ∪ … ∪ An ∪ …) = Pr(A1) + …Pr(An) + … se Ai ∩ Aj = ∅ sempre que i ≠ j.

### formal-belief#pt.p034
**文**：Assim, Pr é uma σ−medida de probabilidade ou uma medida de probabilidade aditivamente contável sobre A (Kolmogorov 1956, cap. 2, oferece realmente um definição diferente, embora equivalente; veja, por exemplo, HUBER, 2007a, sec. 4.1). Nesse caso, ⟨W, A, Pr⟩ é um σ−espaço de probabilidade um espaço de probabilidade aditivamente contável.

### formal-belief#pt.p035
**文**：A medida de probabilidade Pr sobre A é regular somente no caso de Pr(A) > 0 para todo conjunto não-vazio, ou proposição consistente A em A. Seja APr o conjunto de todas as proposições A em A com Pr(A) > 0. A medida de probabilidade condicional Pr( ⋅ | − ) : A × APr → ℜ sobre A (com base na medida de probabilidade não-condicional Pr sobre A) é definida para todos os pares de proposição A em A e B em APr, pela razão

### formal-belief#pt.p036
**文**：1. Pr(A|B) = Pr( A ∩ B) / Pr(B).

### formal-belief#pt.p037
**文**：(KOLMOGOROV 1956, cap. 1, §4). O domínio do segundo argumento em Pr( ⋅ | − ) é restrito à APr, uma vez que a razão Pr(A ∩ B)/Pr(B) não é definida se Pr(B) = 0. Note que Pr( ⋅ |B) é a medida de probabilidade sobre A, para toda proposição B em APr. Alguns autores tomam a medida de probabilidade condicional Pr(⋅,dado − ) : A × (A \ {∅}) → ℜ como primitiva, e definem a medida de probabilidade (não- condicional) em termos dela como Pr(A) = Pr(A, dado W) para todas as proposições A em A (ver HÁJEK, 2003). Assume-se geralmente que as probabilidades condicionais são medidas Popper-Rényi (POPPER, 1955; RÉNYI, 1955; RÉNYI, 1970; STALNAKER, 1970; SPOHN, 1986). Spohn (2012, p. 202) critica as medidas Popper-Rényi pela falta de uma dinâmica completa, uma característica já apontada por Harper (1976), e por sua falta de uma noção razoável de independência. Sustenta-se (HEINEMANN, 1997) que as probabilidades relativas não sofrem dessas duas consequências.

### formal-belief#pt.p038
**文**：2.2. Interpretações

### formal-belief#pt.p039
**文**：O que significa dizer que a probabilidade subjetiva de Sophia referente à proposição de que amanhã fará sol em Viena é igual a 0,55? Essa é uma questão difícil. Tratemos primeiro de uma questão diferente. Como medimos a probabilidade subjetiva de Sophia? Segundo uma vertente, a probabilidade subjetiva de Sophia em A é medida por sua razão de aposta em A, ou seja, o preço mais alto que ela estaria disposta a pagar por uma aposta que retorne R$1,00 se A for o caso e R$0,00 em qualquer outro caso. Em uma abordagem ligeiramente distinta, a probabilidade subjetiva de Sophia para A é medida por sua razão de aposta justa em A, isto é, o número r = b/(a + b) tal que ela considera a seguinte aposta como justa: R$a se A, e R$ − b em outro caso (a, b ≥ 0 com desigualdade em pelo menos um). Como poderíamos dizer: Sophia considera justo apostar b para a que A.

### formal-belief#pt.p040
**文**：Não é necessariamente irracional a Sophia estar disposta a apostar R$5,50 para ganhar R$4,50 que amanhã fará sol em Viena, e não estar disposta a apostar R$550.000,00 para R$450.000,00 que essa mesma proposição seja verdadeira. Isso revela uma suposição sobre a capacidade de medir graus de crença em termos de razões de aposta (justa): supõe-se que o agente doxástico ideal não possua aversão e nem inclinação ao risco. Jogadores em um cassino possuem inclinação ao risco: eles pagam mais para jogar em uma roleta do que o valor monetário justo de acordo com uma probabilidade subjetiva razoável (isso pode ser perfeitamente racional se o custo adicional é aquele que o jogador está disposto a gastar sobre

### formal-belief#pt.p041
**文**：a emoção que ele possui ao jogar a roleta). Por outro lado, Sophia possui aversão ao risco quando se recusa a apostar R$100.000,00 para R$900.000,00 que amanhã fará sol em Viena, ao mesmo tempo em que está disposta a apostar R$5,00 para R$5,00 que essa proposição é verdadeira. Isso pode ser perfeitamente racional: como uma filósofa moderadamente rica, ela pode perder seu padrão de vida com uma aposta dessas. Note que isso não nos ajuda a dizer que a razão de aposta justa de Sophia para A é aquele número r = b/(a + b) tal que ela considera a seguinte aposta como sendo justa: $1 − r = a/(a + b) se A, e $ − r = − b/(a + b) caso contrário (a, b ≥ 0 com desigualdade em pelo menos um). Assim como a aposta de R$1.000.000,00 pode ser muito alta para funcionar como medição, a aposta de R$1,00 pode ser muito baixa.

### formal-belief#pt.p042
**文**：Outra suposição é que a razão de aposta (justa) do agente para uma proposição é independente do valor de verdade dessa proposição. Obviamente, não podemos medir a probabilidade subjetiva de Sophia para a proposição de que ela será milionária até o fim de semana ao oferecer a ela uma aposta que pague R$1,00 se ela ficar milionária, e R$0,00 caso contrário. A probabilidade subjetiva de Sophia sobre tornar-se milionária até o fim da semana será relativamente baixa. No entanto, supondo que ela seja racional e que ser milionária é algo que ela deseja, sua razão de aposta para essa proposição será relativamente alta.

### formal-belief#pt.p043
**文**：Ramsey (1926) evita a primeira suposição ao fazer uso de utilidades ao invés de dinheiro. Ele evita a segunda suposição ao pressupor a existência de uma proposição “eticamente neutra” (uma proposição cuja verdade ou falsidade não altera a utilidade do agente), a qual o agente toma como sendo tão provável sua verdade como sua falsidade. Veja a seção 3.5 do verbete interpretações de probabilidade.111

### formal-belief#pt.p044
**文**：Retornemos à nossa questão sobre o que significa Sophia atribuir certa probabilidade subjetiva a uma determinada proposição. Uma coisa é Sophia estar disposta a apostar em determinada cotação ou considerar uma cotação particular como justa. Outra coisa é Sophia ter uma probabilidade subjetiva de 0,55 de que amanhã fará sol em Viena. As probabilidades subjetivas de Sophia são medidas

### formal-belief#pt.p045
**文**：111 HÁJEK, A. Interpretations of Probability. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Fall Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Disponível em: https://plato.stanford.edu/archives/fall2019/entries/probability- interpret/. Acesso em: 10 ago. 2021.

### formal-belief#pt.p046
**文**：por, mas não idênticas a, sua razão de aposta (justa). O último caso é operacionalmente definido e observável. No primeiro caso temos entidades teóricas não-observáveis que, segundo Eriksson e Hájek (2007), deveríamos tomar como primitivas.

### formal-belief#pt.p047
**文**：2.3. Justificações

### formal-belief#pt.p048
**文**：A teoria das probabilidades subjetivas não é uma descrição adequada dos estados doxásticos das pessoas (KAHNEMAN; SLOVIC; TVERSKY, 1982). Trata- se de uma teoria normativa que nos diz como os graus de crença de um agente doxástico ideal devem se comportar. A tese de que o grau de crença de um agente doxástico ideal deva obedecer ao cálculo de probabilidade é conhecida como probabilismo. Sendo assim, por que os graus de crença de um agente deveriam obedecer ao cálculo de probabilidade?

### formal-belief#pt.p049
**文**：O Argumento da Aposta Holandesa [Dutch Book Argument] proporciona uma resposta para tal questão. Confira O teorema de Cox (1946) e o teorema de representação da teoria da medição, presente em Krantz et al. (1971), os quais proporcionam outras duas respostas. Em sua leitura padrão, pragmática, o argumento da aposta holandesa inicia-se com uma conexão entre graus de crença e razões de aposta. A segunda premissa diz que é (pragmaticamente) defeituoso aceitar uma série de apostas que certamente garantem uma perda. Tal série de apostas é chamada de Aposta Holandesa (daí o nome “Argumento da Aposta Holandesa”). O terceiro ingrediente é o Teorema da Aposta Holandesa. A versão pragmática padrão diz que a razão de aposta de um agente obedece ao cálculo de probabilidade se, e somente se, o agente que possui tais razões de aposta não pode ser pego na Aposta Holandesa (isto é, apresenta uma série de apostas aceitáveis de acordo com as razões de aposta, mas suas combinações garantem a perda). Disso infere- se que é (doxasticamente) defeituoso possuir graus de crença que não obedeçam ao cálculo de probabilidade. Esse argumento seria válido somente se a conexão entre graus de crença e razão de aposta fossem idênticos (nesse caso não haveria diferença entre defeito doxástico e pragmático) – e já vimos que não é.

### formal-belief#pt.p050
**文**：Por essa razão existe um Argumento da Aposta Holandesa despragmatizado (ARMENDT, 1993; CHRISTENSEN, 1996; RAMSEY, 1926; SKYRMS, 1984). De uma conexão entre graus de crença e razões de apostas justas, e a suposição de que é (doxasticamente) defeituoso considerar uma Aposta Holandesa como sendo justa, infere-se que é (doxasticamente) defeituoso possuir graus de crença que

### formal-belief#pt.p051
**文**：violam o cálculo de probabilidade. A versão do teorema da Aposta Holandesa que permite essa inferência diz que a razão de aposta justa do agente obedece ao cálculo de probabilidade se, e somente se, o agente nunca considera uma Aposta Holandesa como justa. O Argumento da Aposta Holandesa despragmatizado é uma justificação mais promissora para o probabilismo. Veja, entretanto, Hájek (2005, 2008).

### formal-belief#pt.p052
**文**：Joyce (1998) tenta vindicar o probabilismo ao considerar a acurácia dos graus de crença. A ideia básica aqui é que uma função de graus de crença é (doxasticamente) defeituosa se existe uma função de grau de crença alternativa que seja mais acurada em cada mundo possível. A acurácia do grau de crença b(A) em uma proposição A, em um mundo w, é identificada como a distância entre b(A) e o valor de verdade de A em w, tal que 1 representa a verdade e 0 representa a falsidade. Por exemplo, quanto mais próximo de 1 for o grau de crença em uma proposição verdadeira, mais acurado ele é – e perfeitamente acurado se iguala a 1. A acurácia total da função de grau de crença b em um mundo w é então determinada pela acurácia do grau de crença individual b(A). Joyce consegue provar que, dado algumas condições sobre como medimos a distância ou “inacurácia”, a função de grau de crença obedece ao cálculo de probabilidade se, e somente se, não existe uma alternativa para função de grau de crença que seja mais acurada em cada mundo possível. A parte do “somente se” não é explicitamente mencionada em Joyce (1998), mas necessária para o argumento funcionar, e foi apresentada em Joyce (2009). Portanto, os graus de crença devem obedecer ao cálculo de probabilidade.

### formal-belief#pt.p053
**文**：A objeção que tem atraído mais atenção, conhecida como objeção de Bronfman, inicia-se notando que as condições de Joyce sobre as medidas de “inacurácia” não determinam uma única medida, mas todo um conjunto de medidas. Isso poderia fortalecer, mais do que enfraquecer, o argumento de Joyce, não fosse pelo fato de que tais medidas diferem em suas recomendações sobre qual função alternativa de graus de crença deveria ser substituída por uma função de graus de crença não-probabilística. Todas as medidas de “inacurácia” de Joyce concordam que um agente cuja função de graus de crença viole os axiomas da probabilidade deve adotar uma função de graus de crença probabilística que seja mais acurada em cada mundo possível. Tais medidas, no entanto, podem divergir em suas recomendações, como sobre qual medida de probabilidade particular o agente deve adotar. Na verdade, para cada mundo possível, seguir as recomendações de uma medida conduzirá o agente de um modo menos acurado do que alguma outra medida. Por que, então, um agente doxástico ideal deveria mover-se de sua função de grau de crença não-probabilística a uma medida probabilística? Outras objeções

### formal-belief#pt.p054
**文**：são articuladas em Maher (2002) e, mais recentemente, em Easwaran e Fitelson (2012). Consulte, no entanto, outras réplicas de Joyce (outras fontes na internet) e Peittigrew (2013). JOYCE (2009) responde a algumas dessas objeções. Leitgeb e Pettigrew (2010a, 2010b) apresentam condições que reduzem o conjunto de medidas de “inacurácia” às conhecidas regras de pontuação quadrática da forma λ(b(A) − w(A))2, tal que w(A) é 1 se A é verdadeira em w, e 0 caso contrário. Isso possibilita escapar da objeção de Bronfman.

### formal-belief#pt.p055
**文**：2.4. Regras de Atualização

### formal-belief#pt.p056
**文**：Já discutimos como medir e interpretar probabilidades subjetivas, e por que graus de crença devem ser probabilidades subjetivas. A maneira pela qual se atualizam as probabilidades subjetivas mediante a aquisição de nova informação é de particular interesse epistemológico. Ao passo que os axiomas 1-5 do cálculo de probabilidade são condições sincrônicas sobre a função de grau de crença do agente, as regras de atualização são condições diacrônicas que nos dizem como revisar nossas probabilidades subjetivas quando adquirimos novas informações de certo formato. Se a nova informação aparece na forma de certeza, o probabilismo é estendido pela

### formal-belief#pt.p057
**文**：Condicionalização estrita: Se a evidência aparece somente na forma de certezas (isto é, proposições nas quais você está certo), se Pr : A → ℜ é sua probabilidade subjetiva no tempo t, e se entre t e t’ você se torna certo de que A ∈ A e não há proposição logicamente mais forte, no sentido de que sua nova probabilidade subjetiva para A é 1 (e suas probabilidades subjetivas não são diretamente afetadas de qualquer outro modo, tal como por esquecimento, etc.), então sua probabilidade subjetiva no tempo t’ deve ser Pr( ⋅ |A).

### formal-belief#pt.p058
**文**：Assim, a condicionalização estrita diz que a nova probabilidade subjetiva do agente para a proposição B, depois de se tornar certo de A, deve igualar sua antiga probabilidade subjetiva para B condicional a A.

### formal-belief#pt.p059
**文**：Duas questões surgem. Primeiro, por que deveríamos atualizar nossa probabilidade subjetiva de acordo com a condicionalização estrita? Em segundo lugar, como deveríamos atualizar nossa probabilidade subjetiva quando a nova informação é de formato diferente, e não nos tornamos certos da proposição, mas meramente mudamos nossa probabilidade subjetiva para proposições diversas? Jeffrey (1983a) responde a segunda questão através do que hoje é conhecido como condicionalização de Jeffrey. As proposições das quais a probabilidade (não- condicional) muda como resultado de uma experiência evidencial, são chamadas de proposições evidenciais. Resumidamente, a condicionalização de Jeffrey diz que um agente doxástico ideal deve manter fixas as suas “crenças inferenciais”, isto é, a probabilidade de todas as hipóteses condicionais a qualquer proposição evidencial.

### formal-belief#pt.p060
**文**：Condicionalização de Jeffrey: Se a evidência aparece somente na forma de novos graus de crença para os elementos de uma partição, se Pr : A → ℜ é sua probabilidade subjetiva no tempo t, e se entre t e t’ sua probabilidade subjetiva em proposições Ai ∈ A, mutuamente exclusivas e conjuntamente exaustivas, são diretamente afetadas e mudam para pi ∈ [0, 1], com ∑ipi = 1, e a parte positiva de sua probabilidade subjetiva não é afetada em qualquer superconjunto da partição {Ai} (e suas probabilidades subjetivas não são diretamente afetadas de qualquer outro modo, tal como por esquecimento, etc.), então a sua probabilidade subjetiva no tempo t’ deve ser Pr( ⋅ ) = ∑iPr( ⋅ |Ai)pi.

### formal-belief#pt.p061
**文**：Assim, a condicionalização de Jeffrey diz que a nova probabilidade subjetiva do agente para B, após sua probabilidade subjetiva para os elementos Ai da partição mudarem para pi, deve igualar a soma ponderada de sua probabilidade subjetiva antiga em B condicional a Ai, tal que as ponderações são as novas probabilidades subjetivas pi para os elementos da partição.

### formal-belief#pt.p062
**文**：Uma resposta à primeira questão é o Argumento da Aposta Holandesa Lewis-Teller (LEWIS, 1999; TELLER, 1973). Sua extensão à condicionalização de Jeffrey é apresentada em ARMENDT (1980) e discutido em SKYRMS (1987). Para saber mais sobre coerência diacrônica, veja Skyrms (2006). Leitgeb e Pettigrew

### formal-belief#pt.p063
**文**：(2010b) apresentam um argumento da acurácia gradual para condicionalização estrita (vide GREAVES; WALLACE, 2006), assim como um argumento para uma condicionalização de Jeffrey alternativa (para uma perspectiva geral, veja o excelente verbete sobre os argumentos de utilidade epistêmica a favor do probabilismo112 ). Outros filósofos têm oferecido argumentos contra a condicionalização estrita (e de Jeffrey): van Fraassen (1989) sustenta que a racionalidade não requer a adoção de uma regra de atualização particular (vide HÁJEK, 1998; KVANVIG, 1994). Arntzenius (2003) utiliza, entre outras coisas, a natureza “mutável” das crenças auto-localizadas para argumentar contra a condicionalização estrita e contra o princípio de reflexão de van Fraassen (VAN FRAASSEN, 1995). Para uma discussão esclarecedora do princípio de reflexão e dos argumentos da Aposta Holandesa, confira Briggs (2009a). A segunda característica utilizada por Arntzenius (2003), chamada de “espalhamento”, não é especial para crenças auto-localizadas. Weisberg (2009) argumenta que a condicionalização de Jeffrey não pode lidar com o fenômeno que ele denomina enfraquecimento perceptual.

### formal-belief#pt.p064
**文**：2.5. Ignorância

### formal-belief#pt.p065
**文**：Na teoria da probabilidade subjetiva, a ignorância completa de um agente doxástico ideal sobre uma proposição particular A é modelada pela atribuição de uma probabilidade subjetiva de 0,5 à crença do agente em A tanto quanto ao seu complemento W \ A. De modo mais amplo, diz-se que um agente com probabilidade subjetiva Pr é ignorante com respeito a uma partição {A1, …, An} se, e somente se, Pr de Ai = 1/n. O princípio que requer que um agente doxástico ideal distribua igualmente sua probabilidade subjetiva dessa maneira sempre que, aproximadamente, o agente carece de evidência do tipo relevante, é conhecido como princípio da indiferença. A esse respeito, Leitgeb e Pettigrew (2010b) também apresentam uma condição que permite oferecer um argumento de acurácia gradual para o princípio da indiferença. Isso conduz a resultados contraditórios se a partição em questão

### formal-belief#pt.p066
**文**：112 PETTIGREW, R. Epistemic Utility Arguments for Probabilism. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Winter Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Disponível em: https://plato.stanford.edu/archives/ win2019/entries/epistemic-utility/. Acesso em: 11 nov. 2021.

### formal-belief#pt.p067
**文**：não for mantida fixa. Como exemplo, veja a discussão do Paradoxo de Bertrand, em Kneale (1949). Uma versão mais cuidadosa desse princípio, que também é aplicável se a partição contém elementos infinitamente contáveis, é o princípio da máxima entropia. Ele requer que o agente adote uma das medidas de probabilidade Pr como sua função de grau de crença sobre a (o σ−corpo gerado pela) partição contável {Ai} que maximiza a quantidade - ∑iPr(Ai)logPr(Ai). Esse último é conhecido como a entropia de Pr relativa à partição {Ai}. Confira Paris (1994).

### formal-belief#pt.p068
**文**：Suponha que Sophia tenha praticamente nenhum conhecimento como enóloga. Sua probabilidade subjetiva para a proposição de que Schilcher, um vinho austríaco, é um vinho branco pode razoavelmente ser de 0,5, do mesmo modo como poderia ser a sua probabilidade subjetiva de que Schilcher é um vinho tinto. Contraste isso com o seguinte caso. Sophia sabe com certeza que tal moeda particular é justa. Isto é, Sophia sabe com certeza que a chance objetiva de a moeda virar cara, assim como a chance objetiva de virar coroa, é igual a 0,5. A sua probabilidade subjetiva para a proposição de que sairá cara na próxima jogada poderia ser razoavelmente de 0,5. Embora a probabilidade subjetiva de Sophia seja diferente nesses dois cenários, há uma diferença epistemológica importante. No primeiro caso, a probabilidade subjetiva de 0,5 representa ignorância completa. No segundo caso, representa um conhecimento substancial sobre chances objetivas. O princípio que, grosso modo, diz que a probabilidade subjetiva prévia condicional a chances objetivas deve ser igual àquela das chances objetivas é chamado, por Lewis (1980), de princípio principal. Para uma discussão recente, consulte Briggs (2009b).

### formal-belief#pt.p069
**文**：Exemplos como esse sugerem que a teoria da probabilidade subjetiva não proporciona uma concepção normativa adequada dos estados doxásticos, pois não permite que alguém distinga entre ignorância e conhecimento sobre chances. As probabilidades com valor intervalar [interval-valued] (KYBURG; TENG, 2001; LEVI, 1980; VAN FRAASSEN, 1990; WALLEY, 1991) podem ser vistas como uma resposta a tal objeção sem abandonar o arcabouço probabilista. Se o agente doxástico ideal está certo sobre as chances objetivas, ele continuará normalmente atribuindo probabilidades precisas. No entanto, se um agente é ignorante sobre uma proposição A, ele não lhe atribuirá uma probabilidade subjetiva de 0,5 (ou qualquer outro valor preciso). Mas ele irá atribuir a A um intervalo inteiro [a, b] ⊆ [0, 1], tal que ele considera qualquer número em [a, b] como sendo uma probabilidade subjetiva legítima para A. O tamanho b − a do intervalo [a, b] reflete a sua ignorância sobre A, isto é, sobre a partição {A, W \ A}. (Como sugerido pela última observação, se [a, b] é o intervalo probabilístico para A, então [1 − b, 1 − a] é o intervalo probabilístico

### formal-belief#pt.p070
**文**：para W \ A.) Se Sophia é ignorante sobre vinhos, como anteriormente imaginamos que fosse, ela deveria atribuir o intervalo [0, 1] para a proposição de que Schilcher é um vinho branco. Se ela está certa de que a moeda que será lançada possui uma chance objetiva de 0,5 de dar cara como resultado, e ela adere ao princípio principal, [0,5, 0,5] deverá ser o intervalo que ela atribui à proposição de que a moeda sairá cara no próximo lançamento.

### formal-belief#pt.p071
**文**：As probabilidades com valores intervalares são representadas como conjuntos convexos de medidas de probabilidades (um conjunto de medidas de probabilidade é convexo somente no caso em que a mescla xPr1( ⋅ ) + (1 − x)Pr2( ⋅ ) de quaisquer duas medidas de probabilidade Pr1, Pr2 no conjunto estão também no conjunto, tal que x é um número real do intervalo unitário [0,1]). A atualização de um conjunto de medidas de probabilidade é feita através da atualização individual das medidas de probabilidade no conjunto. Weatherson (2007) generaliza esse modelo ao permitir que uma evidência exclua alguma medida de probabilidade de um conjunto original. A ideia é que alguém pode aprender não somente que diversos fatos se dão (em cada um dos casos, o sujeito condicionaliza as várias medidas de probabilidade de acordo com a evidência recebida), mas também que diversas relações evidenciais ou inferenciais se dão, que são representadas pelas probabilidades condicionais da hipótese condicional aos dados. Assim como a evidência factual é utilizada para excluir mundos, a evidência “inferencial” é utilizada para excluir medidas de probabilidade. Entre outras coisas, isso permite que Weatherson (2007) lide com uma forma do famoso problema da evidência antiga (GLYMOUR, 1980), que está relacionado ao problema da onisciência lógica (GARBER, 1983; JEFFREY, 1983b; NIINILUOTO, 1983).

### formal-belief#pt.p072
**文**：2.6. Crença Qualitativa

### formal-belief#pt.p073
**文**：Quando os epistemólogos dizem que conhecimento implica crença (ver verbete epistemologia113 ), eles utilizam uma noção qualitativa de crença que não admite graus (exceto em um sentido trivial de que há crença, descrença e suspensão

### formal-belief#pt.p074
**文**：113 STEUP, M.; NETA, R. Epistemology. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Fall Edition. Stanford, CA: The Metaphysics Research Lab, 2020. Disponível em: https://plato.stanford.edu/archives/fall2020/entries/epistemology/. Acesso em: 12 nov. 2021.

### formal-belief#pt.p075
**文**：do juízo). O mesmo vale para os filósofos da linguagem quando eles dizem que um falante normal, depois de refletir, sinceramente assere “A” somente se ele acredita que A (KRIPKE, 1979). Isso levanta a questão sobre se a noção de crença pode ser reduzida à noção de grau de crença. Uma tese simples, conhecida como Tese Lockiana, diz que alguém deveria acreditar em uma proposição A somente no caso em que o grau de crença em A for suficientemente alto (o “deveria” aqui possui um escopo amplo sobre “somente no caso”). A questão é saber o quão alto é esse limiar. Não gostaríamos de exigir que alguém somente acreditasse em proposições paras as quais atribuísse a probabilidade subjetiva 1 – especialmente se seguirmos Carnap (1962) e Jeffrey (2004) e exigirmos que toda probabilidade subjetiva seja regular (de outro modo, não teríamos permissão para acreditar em nada que não fosse tautologias). Queremos levar em conta nossa falibilidade, o fato de que nossas crenças geralmente se mostram falsas.

### formal-belief#pt.p076
**文**：Dado que graus de crença são representados como probabilidades subjetivas, isso significa que o limiar para a crença deve ser suficientemente alto, mas menor que 1. Em termos de probabilidade subjetiva, a tese lockiana diz que um agente doxástico ideal com probabilidade subjetiva Pr : A → ℜ acredita que A ∈ A somente no caso em que Pr(A) > 1 − ε, para algum ε ∈ (0, 1]. (ε é entendido como algum número menor do que 1/2, mas o argumento se segue para qualquer número positivo em um intervalo unitário). Isso, no entanto, conduz ao paradoxo da loteria (KYBURG, 1961; HEMPEL 1962). Um paradoxo diferente, que não depende de graus de crença, é o paradoxo do prefácio de Makinson (1965). Para todo limiar ε ∈ (0, 1] existe uma partição finita {A1, …, An} de A e uma probabilidade subjetiva razoável Pr : A → ℜ tal que Pr(Ai) > 1 − ε para todo i = 1, …, n, mas que Pr(A1 ∩ … ∩ An) < 1 − ε. Por exemplo, seja ε = 0,02; considere então uma loteria justa com 100 bilhetes e que exatamente um bilhete irá vencer. Assim, é razoável, para todo bilhete i = 1, …, 100, que se atribua uma probabilidade subjetiva de 1/100 à proposição de que o bilhete i será premiado. Assim acreditamos de cada bilhete individual que ele irá perder, porque Pr(W ∖ Ai) = .99 > 1 − 0,02. Mas sabemos com certeza que exatamente um bilhete irá vencer. Então Pr(A1 ∪ … ∪ An) = 1 > 1 − 0,02. Acreditamos, então, tanto que ao menos um bilhete irá vencer (A1 ∪ … ∪ An), quanto que cada bilhete individual não irá vencer (W ∖ Ai, …, W ∖ An). Juntas, tais crenças n + 1 formam um conjunto de crenças que é inconsistente no sentido em que a sua intersecção é vazia, ⋂{A1 ∪ … ∪ An, W ∖ Ai, …, W ∖ An} = ∅. Ora, a consistência (e o fechamento dedutivo, que está implícito na escolha das proposições, ao invés das sentenças, como objetos da crença) tem sido aceita

### formal-belief#pt.p077
**文**：como a exigência mínima sobre conjuntos de crença desde Hintikka (1961).

### formal-belief#pt.p078
**文**：O paradoxo da loteria tem levado muita gente a rejeitar a noção de crença qualitativa de modo geral (JEFFREY, 1970), enquanto outros foram conduzidos à ideia de que conjuntos de crenças não precisam ser dedutivamente fechados (FOLEY, 1992, 2009; HAWTHORNE, 2004). Já outros inverteram a análise e procuraram extrair um parâmetro de limiar ε dependente do contexto a partir do conjunto de crenças do agente (HAWTHORNE; BOVENS, 1999; HAWTHORNE, 2009). Outra perspectiva é aceitar o paradoxo da loteria e postular duas atitudes doxásticas frente às proposições – a saber, crenças e graus de crença – não redutíveis uma à outra. Frankish (2004, 2009) defende uma versão particular dessa perspectiva (adicionalmente, ele faz uma distinção entre a mente, onde consideramos crenças inconscientemente, e uma supermente, onde consideramos crenças conscientemente). Kroedel (2012) sugere evitar o paradoxo da loteria ao considerar a justificação como uma forma de permissibilidade: a alta probabilidade subjetiva de um agente para determinada proposição não é suficiente para que se acredite nessa proposição, é suficiente apenas para a permissibilidade de se acreditar em tal proposição. O paradoxo é evitado, pois ter permissão para acreditar em A e ter permissão para acreditar em B não implica que alguém tem permissão para acreditar na conjunção ou intersecção A ∩ B. Para mais discussões sobre a relação entre crença qualitativa e graus de crença probabilísticos veja Christensen (2004), Kaplan (1996) e Maher (2006). Para uma abordagem bem diferente que combina noções qualitativas da epistemologia tradicional com noções probabilísticas veja Moss (2013), que sustenta a tese de que propriedades da probabilidade subjetiva podem constituir conhecimento.

### formal-belief#pt.p079
**文**：Leitgeb (2013) propõe que um agente acredita em uma proposição B se e somente se há uma proposição C que implica logicamente B, tal que a probabilidade subjetiva do agente em C condicional a qualquer A consistente com C está acima de certo limiar não menor do que 1/2. Leitgeb (2014) relativiza essa questão de crença para uma questão ou partição. Isso torna mais fácil para o agente possuir crenças da qual ele não está certo, mas que possui consequências surpreendentes. Suponha que um agente acredite possuir mãos relativo à questão de ele possuir ou não mãos. Esse agente não pode perder sua crença de que possui mãos relativo à questão de possuir mãos, ou de meramente ter uma alucinação de possuir mãos, ou de não possuir mãos de algum outro modo. No entanto, esse agente pode facilmente perder a sua crença de que possui mãos relativamente à questão sobre ele ter mãos limpas, ter mãos sujas, ou de não ter mãos). A noção de crença em

### formal-belief#pt.p080
**文**：Leitgeb (2013) satisfaz os axiomas AGM da revisão de crença apresentado abaixo. No entanto, como Lin e Kelly (2012) mostraram, não há método de revisão de crença “sensato” que rastreie a condicionalização e safistaça os axiomas AGM. De acordo com Leitgeb (2013) e qualquer outra abordagem sensata que satisfaça os axiomas AGM, isso significa que aquilo que o agente acaba por acreditar quando primeiro condicionaliza suas probabilidades subjetivas de acordo com a evidência E e depois extrai suas crenças não irá em geral coincidir com aquilo ele acaba por acreditar quando primeiro extrai suas crenças de sua probabilidade subjetiva e em seguida as revisa de acordo com a evidência E. Para uma crítica diferente, consulte o trabalho de Staffel (2015).

### formal-belief#pt.p081
**文**：Lin e Kelly (2012) consideram um conjunto de proposições alternativas mutuamente exclusivas e conjuntamente exaustivas. Eles sugerem que um agente considera essa proposição alternativa como sendo mais plausível do que uma outra proposição alternativa se, e somente se, sua probabilidade subjetiva para a primeira for suficientemente mais alta do que sua probabilidade subjetiva para a segunda. De acordo com eles, o agente acredita em uma proposição se, e somente se, essa proposição é implicada pela disjunção das proposições alternativas mais plausíveis. O agente acredita na proposição depois de revisada pela evidência E se, e somente se, essa proposição é implicada pela disjunção das proposições alternativas mais plausíveis compatíveis com E. Esse método de revisão de crença viola os axiomas AGM, mas é sensato e rastreia a condicionalização: aquilo que o agente acaba acreditando, se ele primeiro condicionaliza sua probabilidade subjetiva de acordo com a evidência E e então extrai suas crenças, coincide com o que ele acaba acreditando se ele primeiro extrai suas crenças de suas probabilidades subjetivas e então as revisa de acordo com a evidência E.

### formal-belief#pt.p082
**文**：3. Outras concepções

### formal-belief#pt.p083
**文**：3.1 Teoria Dempster-Shafer

### formal-belief#pt.p084
**文**：A teoria das funções de crença Dempster-Shafer (DS) (DEMPSTER, 1968; SHAFER, 1976) rejeita a afirmação de que graus de crença possam ser medidos por um comportamento de aposta do agente epistêmico. Uma versão particular da teoria das funções de crença DS é o modelo de crença transmissível (SMETS;

### formal-belief#pt.p085
**文**：KENNES, 1994). Ele distingue entre dois níveis mentais: o nível credal, em que o sujeito considera e quantifica várias crenças, e o nível pignístico, em que ele utiliza tais crenças para tomar uma decisão. Sua tese dupla é que razões de apostas (justas) devem, de fato, obedecer ao cálculo de probabilidades, mas que os graus de crença, sendo diferentes de razões de apostas (justas), não precisam. É suficiente que eles satisfaçam o princípio DS mais fraco. A ideia é a de que, para qualquer pessoa que seja forçada a apostar no nível pignístico, os graus de crença para o nível credal são usados para calcular razões de apostas (justas) que satisfaçam os axiomas da probabilidade. Esses, por sua vez, são utilizados para calcular a utilidade esperada do agente para várias ações (BUCHAK, 2014; JOYCE, 1999; SAVAGE, 1972). No entanto, no nível credal, os graus de crença não precisam obedecer ao cálculo de probabilidades.

### formal-belief#pt.p086
**文**：Ao passo que as probabilidades subjetivas são aditivas (axioma 3), as funções de crença DS Bel : A → ℜ são apenas super-aditivas, isto é, para toda proposição A, B em A:

### formal-belief#pt.p087
**文**：1. Bel(A) + Bel(B) ≤ Bel(A ∪ B) se A ∩ B = ∅

### formal-belief#pt.p088
**文**：Em particular, o grau de crença do agente em A e seu grau de crença em W ∖ A não precisa somar 1.

### formal-belief#pt.p089
**文**：O que significa dizer que o grau de crença de Sophia de que amanhã fará sol em Viena é 0,55, caso o seu grau de crença seja representado pela função de crença DS Bel : A→ℜ? De acordo com uma interpretação (HAENNI; LEHMANN, 2003), o número Bel(A) representa a força com a qual A é sustentada pelo conhecimento, ou base de crença, do agente. Pode ser que essa base não sustente A, nem seu complemento W ∖ A. Relembremos a suposição de que Sophia dificilmente possui conhecimento enológico. Sob essa suposição, seu conhecimento, ou base de crença, não sustenta a proposição Tinto, que Schilcher é um vinho tinto, nem sustenta a proposição Branco, de que Schilcher é um vinho branco. Contudo, devido a um aspecto diferente de sua ignorância enológica (de que ela não sabe que existem vinhos rosé, que não são nem tintos nem brancos), Sophia pode ter certeza de que Schilcher é um vinho tinto ou branco. Assim, a função de crença DS Bel de Sophia será tal que Bel(Tinto) = Bel(Branco) = 0, enquanto Bel(Tinto ∪ Branco) = 1. Por outro lado, Sophia sabe com certeza que a moeda que irá lançar é justa. Assim, sua Bel será tal que Bel(Cara) = Bel(Coroa) = 0,5, assim como Bel(Cara ∪ Coroa) = 1. Logo, vemos que a teoria da função de crença DS pode

### formal-belief#pt.p090
**文**：distinguir entre incerteza e uma forma de ignorância. Na verdade,

### formal-belief#pt.p091
**文**：I({Ai}) = 1 − Bel(A1) − … − Bel(An) − …

### formal-belief#pt.p092
**文**：pode ser visto como a medida da ignorância do agente no que diz respeito a uma partição contável {Ai}. Ai pode, por exemplo, ser o valor de uma variável randômica tal como o preço de uma garrafa de Schilcher em Vienna em 8 de agosto de 2008.

### formal-belief#pt.p093
**文**：Figurativamente, a proposição A divide o conhecimento, ou base de crença, do agente em três partes mutuamente exclusivas e conjuntamente exaustivas: a parte que fala a favor de A, a parte que fala contra A (isto é, em favor de W \ A), e a parte que não fala nem a favor e nem contra A. Bel(A) quantifica a parte que sustenta A, Bel(W \ A) quantifica a parte que sustenta W \ A, e I({A, W \ A}) = 1 − Bel(A)–Bel(W \ A) quantifica a parte que não sustenta A nem W \ A. Formalmente, isso é explicitado em termos de uma função de massa (normalizada) sobre A, a função m : A → ℜ tal que, para toda proposição A em A:

### formal-belief#pt.p094
**文**：m(A) ≥ 0 m(Ø) = 0 (normalização), e ∑B ∊ A m(B) = 1

### formal-belief#pt.p095
**文**：A função de massa (normalizada) m : A → ℜ leva à função de crença DS Bel : A → ℜ ao definir para cada A em A,

### formal-belief#pt.p096
**文**：Bel(A) = ∑B ⊆ A, B ⊆ A m(B).

### formal-belief#pt.p097
**文**：A relação com as probabilidades subjetivas pode agora ser estabelecida como se segue. As probabilidades subjetivas exigem que o agente doxástico ideal divida seu conhecimento, ou base de crença, em duas partes mutuamente exclusivas e conjuntamente exaustivas: uma que fala a favor de A e uma que fala contra A. Ou seja, a parte neutra tem que ser distribuída entre as partes positivas e negativas. As probabilidades subjetivas podem assim serem vistas como funções de crença DS sem ignorância. Confira Pryor (manuscrito, outras Fontes da Internet) para um modelo de estados doxásticos que abrange a teoria da probabilidade e a teoria Dempster-Shafer como casos especiais.

### formal-belief#pt.p098
**文**：A função de crença DS Bel : A → ℜ leva a uma função de plausibilidade Dempster-Shafer P : A → ℜ, tal que para todo A em A,

### formal-belief#pt.p099
**文**：P(A) = 1 − Bel(W \ A).

### formal-belief#pt.p100
**文**：Os graus de plausibilidade quantificam aquela parte do conhecimento, ou base de crença, do agente que é compatível com A, isto é, a parte que sustenta A e a parte que não sustenta A nem W \ A. Em termos da função de massa (normalizada) m levando a Bel, isso significa que

### formal-belief#pt.p101
**文**：P(A) = ∑B ∩ A ≠ ∅, B ∈ A m(B)

### formal-belief#pt.p102
**文**：se, e somente se, Bel(A) e Bel(W \ A) somam menos do que 1, P(A) e P(W \ A) somam mais do que 1. Para uma visão geral veja Haenni (2009).

### formal-belief#pt.p103
**文**：A teoria da função de crença DS é mais geral do que a teoria da probabilidade subjetiva, no sentido em que a última requer que graus de crença sejam aditivos, enquanto a primeira requer apenas que eles sejam super-aditivos. Em outro sentido, contudo, o contrário é verdadeiro. O motivo é que a função de crença DS pode ser representada como um conjunto convexo de probabilidades (WALLEY, 1991). Como nem todo conjunto convexo de probabilidades pode ser representado como uma função de crença DS, conjuntos de probabilidades proporcionam a estrutura mais geral que nos deparamos até agora. Uma estrutura ainda mais geral é oferecida através da medida de plausibilidade de Halpern (HALPERN, 2003). Essas são funções Pl : A → ℜ tal que para todo A, B em A:

### formal-belief#pt.p104
**文**：Pl(Ø) = 0 Pl(W) = 1,

### formal-belief#pt.p105
**文**：e

### formal-belief#pt.p106
**文**：1. Pl(A) ≤ Pl(B) se A ⊆ B.

### formal-belief#pt.p107
**文**：De fato, esses são somente casos especiais de medidas de plausibilidade com valores reais. Embora seja um tanto incontroverso que a função de grau de crença de uma gente doxástico ideal deva obedecer ao cálculo de plausibilidade de Halpern, é questionável se seu princípio mínimo é tudo que há sobre a racionalidade

### formal-belief#pt.p108
**文**：de graus de crença. A epistemologia resultante é, em todo caso, bastante mirrada. Deve ser notado, entretanto, que Halpern não pretende que medidas de plausibilidade proporcionem uma epistemologia completa, mas apenas uma estrutura geral para estudar concepções mais específicas.

### formal-belief#pt.p109
**文**：3.2. Teoria da Possibilidade

### formal-belief#pt.p110
**文**：A Teoria da Possiblidade (DUBOIS; PRADE, 1988) é baseada em uma teoria de conjuntos difusa (ZADEH, 1978). De acordo com essa teoria, um elemento não precisa ou pertencer completamente a um dado conjunto ou definitivamente não pertencer; ele pode, ao invés, ser membro de um conjunto num certo grau. Por exemplo, Sophia pode pertencer ao conjunto de pessoas politicamente ativas com um grau de 0,88. Isso é representado por uma função de pertinência μA : W → [0, 1], tal que μA(w) é o grau de pertinência para o qual a pessoa w ∈ W pertence ao conjunto de pessoas politicamente ativas A.

### formal-belief#pt.p111
**文**：Além disso, o grau μW ∖ A(Sophia) ao qual Sophia pertence ao conjunto W ∖ A de pessoas que não são politicamente ativas é igual a 1 - μA(Sophia). Desse modo, se μM : W → [0, 1] é a função de pertinência para o conjunto de pessoas de espírito filosófico, então o grau de pertinência do qual Sophia pertence ao conjunto A ∪ M de pessoas politicamente ativas ou de espírito filosófico é dado por

### formal-belief#pt.p112
**文**：μA∪M(Sophia) = max {μA(Sophia), μM(Sophia)}.

### formal-belief#pt.p113
**文**：De modo similar, o grau de pertinência ao qual Sophia pertence ao conjunto A ∩ M, de pessoas politicamente ativas e de espírito filosófico, é dado por

### formal-belief#pt.p114
**文**：μA ∩ M(Sophia) = min {μA(Sophia), μM(Sophia)}.

### formal-belief#pt.p115
**文**：μA ∩ M é interpretado como o grau ao qual o enunciado vago “Sophia é politicamente ativa e uma pessoa de espírito filosófico” é verdadeiro (vide ÉGRÉ; BARBEROUSSE, 2014; RAFFMAN, 2014; WILLIAMSON, 1994.) Veja, também, o

### formal-belief#pt.p116
**文**：verbete sobre vagueza114 ; FIELD (no prelo) discute incerteza devido à vagueza em uma configuração probabilística). Graus de verdade pertencem à filosofia da linguagem. Eles não têm (ainda) nada a ver com graus de crença, que pertencem à epistemologia. Em particular, note que graus de verdade são usualmente considerados verofuncionais (o valor de verdade de um enunciado composto, como A ∧ B, é uma função dos valores de verdade de seus enunciados constituintes A, B; isto é, o valor de verdade de A e B determina o valor de verdade de A ∧ B). Por outro lado, graus de crença dificilmente seriam considerados verofuncionais. Por exemplo, probabilidades não são verofuncionais, pois a probabilidade de A ∩ B não é determinada pela probabilidade de A e a probabilidade de B. Ou seja, não há uma função f tal que, para todo espaço de probabilidade ⟨W, A, Pr⟩, e toda proposição A, B em A: Pr(A ∩ B) = f(Pr(A), Pr(B)).

### formal-belief#pt.p117
**文**：Suponha que alguém diga que Sophia é alta. O quão alto é uma pessoa alta? É alta uma pessoa com altura de 1,75m? Ou a pessoa tem que ter ao menos 1,78m para ser alta? Embora você saiba que Sophia seja alta, seu conhecimento é incompleto devido à vagueza do termo “alto”. Aqui a teoria da possibilidade lhe oferece a ferramenta de distribuição de possibilidade (normalizada), a função π : W → [0, 1] com π(w) = 1 para ao menos um w ∈ W. A motivação para a última exigência é que ao menos uma (de fato, exatamente) possibilidade seja a possibilidade efetiva, e ao menos que uma possibilidade deva ser maximamente possível. Tal distribuição de possibilidade π : W → [0, 1] sobre um conjunto de possibilidades W é estendida para a medida de possibilidade Π : A → ℜ sobre um corpo A em W, ao definir para cada A em A,

### formal-belief#pt.p118
**文**：Π(∅) = 0, Π(A) = sup{π(w) : w ∈ A}.

### formal-belief#pt.p119
**文**：Isso implica que a medida de possibilidade Π : A → ℜ é maximizante (e, portanto, sub-aditiva), isto é, para todo A, B ∈ A:

### formal-belief#pt.p120
**文**：1. Π(A ∪ B) = max{Π(A), Π(B)}.

### formal-belief#pt.p121
**文**：SORENSEN, R. Vagueness. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2018. Disponível em: https://plato.stanford.edu/archives/sum2018/entries/vagueness/. Acesso em: 12 nov. 2021.

### formal-belief#pt.p122
**文**：A ideia, grosso modo, é que uma proposição é pelo menos tão possível quanto cada uma das possibilidades que ela abrange, e não mais possível do que a possibilidade “mais possível”. Algumas vezes, contudo, não há a possibilidade mais possível (isto é, o supremo não é maximal). Por exemplo, esse é um caso em que os graus de possibilidade são ½, ¾, ⅞,...,,... Nesse caso, o grau de possibilidade para a proposição é o menor número que seja pelo menos tão grande quanto todos os graus de possibilidade de seus elementos. Em nosso exemplo é 1. (Como veremos abaixo, essa é a principal diferença formal entre medidas de possibilidade e funções de ranqueamento não condicionais).

### formal-belief#pt.p123
**文**：Podemos definir medidas de possibilidade sem recorrer a uma distribuição de possibilidade subjacente, como funções Π : A → ℜ tal que, para todo A, B ∈ A:

### formal-belief#pt.p124
**文**：Π (Ø) = 0, Π (W) = 1, e Π (A∪B) = max{ Π(A), Π(B)}.

### formal-belief#pt.p125
**文**：É importante notar, entretanto, que a última cláusula não é bem definida para disjunção ou união de infinitas proposições (nesse caso, alguém teria de utilizar a operação supremo sup- ao invés da operação maximal max-). A noção dupla de medida de necessidade N: A → ℜ é definida para todo A em A por

### formal-belief#pt.p126
**文**：N(A) = 1 − Π(W \ A).

### formal-belief#pt.p127
**文**：Isso implica que

### formal-belief#pt.p128
**文**：N(A ∩ B) = min {N(A), N(B)}.

### formal-belief#pt.p129
**文**：A última equação pode ser utilizada quando iniciamos com medidas de necessidade como primitivas. Definindo-as como funções N: A → ℜ tal que, para todo A, B ∈ A:

### formal-belief#pt.p130
**文**：N(Ø) = 0, N(W) = 1, N(A ∩ B) = min{ N(A), N(B)}.

### formal-belief#pt.p131
**文**：As medidas de possibilidade Π: A → ℜ são obtidas através da equação:

### formal-belief#pt.p132
**文**：Π(A) = 1 − N(W \ A).

### formal-belief#pt.p133
**文**：Embora o estado do agente doxástico na teoria da possibilidade seja completamente especificado por Π ou N, a atitude do agente epistêmico frente a uma proposição particular A é apenas conjuntamente especificada por Π(A) e N(A). O motivo é que, ao contrário da teoria da probabilidade, Π(W \ A) não é determinada por Π(A). Assim, graus de possibilidade (assim como graus de necessidade) também não são verofuncionais. O mesmo vale para as funções de crença DS e de plausibilidade.

### formal-belief#pt.p134
**文**：Em nosso exemplo, sendo WH o conjunto de valores de uma variável randômica H = A altura de Sophia em polegadas entre 0″ e 199″, então WH = {0, …, 199}. πH → [0, 1] é sua distribuição de possibilidade. Isso supostamente representa seu estado doxástico relativo à altura de Sophia, o qual contém o conhecimento de que ela é alta. Por exemplo, seu πH pode ser tal que πH(n) = 1 para qualquer número natural n ∈ [60, 72] ⊆ W. Nesse caso, seu grau de possibilidade para a proposição de que Sophia possui pelo menos 5′10″ [1,78m] é ΠH(H ≥ 70) = sup{πH(n) : n ≥ 70} = 1.

### formal-belief#pt.p135
**文**：A conexão com a teoria de conjuntos difusa é que a sua possibilidade de distribuição πH : WH → [0, 1], que está baseada no conhecimento de que Sophia é alta, pode ser interpretada como uma função de pertinência μT : WH → [0, 1] do conjunto de pessoas altas. Assim, a tese epistemológica da teoria da possibilidade é que seu grau de possibilidade para a proposição de que Sophia mede 5′10″ polegadas (1,78 m), dado o conhecimento vago e mesmo incompleto de que Sophia é alta, deve se igualar ao grau de pertencimento do qual pessoas com 5′10″ pertencem ao conjunto de pessoas altas. Em uma notação mais sugestiva,

### formal-belief#pt.p136
**文**：πH(H = n ∣ T) = μT(n).

### formal-belief#pt.p137
**文**：Façamos um resumo das abordagens com as quais temos lidado até o momento. A teoria da probabilidade subjetiva requer que graus de crença sejam aditivos. A probabilidade subjetiva de um agente doxástico ideal Pr : A → ℜ é tal que para qualquer A, B em A com A ∩ B = ∅:

### formal-belief#pt.p138
**文**：Pr(A) + Pr (B) = Pr(A ∪ B)

### formal-belief#pt.p139
**文**：A teoria das funções de crença DS requer que graus de crença sejam super-aditivos. A função de crença DS de uma gente doxástico ideal Bel : A → ℜ é tal que para qualquer A, B em A com A ∩ B = ∅:

### formal-belief#pt.p140
**文**：Bel(A) + Bel(B) ≤ Bel(A ∪ B)

### formal-belief#pt.p141
**文**：A teoria da possibilidade requer que graus de crença sejam maximizantes, e, assim, sub-aditivos. A medida de possibilidade de uma gente doxástico ideal Π : A → ℜ é tal que para qualquer A, B em A:

### formal-belief#pt.p142
**文**：Π(A) + Π(B) ≥ max{Π(A), Π(B)} = Π(A ∪ B)

### formal-belief#pt.p143
**文**：Todas essas funções são casos especiais de medidas de plausibilidade com valores reais Pl : A → ℜ, de todo que, para todo A, B em A:

### formal-belief#pt.p144
**文**：Pl(A) ≤ Pl(B) se A ⊆ B.

### formal-belief#pt.p145
**文**：Vimos que cada uma dessas concepções oferece um modelo adequado para alguma situação doxástica (as medidas de plausibilidade fazem isso trivialmente). Notamos também que a teoria da probabilidade subjetiva não gera imediatamente uma noção de crença qualitativa que seja consistente e dedutivamente fechada (a menos que a crença qualitativa seja identificada com uma probabilidade subjetiva de 1). No entanto, o mesmo vale para versões mais gerais da função de crença DS e medidas de plausibilidade. Além das concepções de Leitgeb (2013, 2014) e Lin e Kelly (2012) discutidas acima, deve ser notado que Roorda (1995) oferece uma definição de crença em termos de conjuntos de probabilidade. Como será mencionado na seção seguinte, existe uma noção de crença, na teoria da possibilidade, que é consistente e dedutivamente fechada em um sentido finito.

### formal-belief#pt.p146
**文**：Além disso, vimos argumentos a favor da tese de que os graus de crença devem obedecer aos axiomas da probabilidade. Smets (2002) tenta justificar a tese correspondente para as funções de crença DS. Tanto quanto sei, ninguém ainda publicou um argumento a favor da tese de que os graus de crença devem obedecer, respectivamente, medidas de plausibilidade ou possibilidade (no sentido de que toda e somente medidas de possibilidade e plausibilidade são funções racionais de grau de crença). No entanto, existe tal argumento para funções de ranqueamento, que são formalmente similares a medidas de possibilidade. As funções de ranqueamento

### formal-belief#pt.p147
**文**：também oferecem uma noção de crença que seja consistente e dedutivamente fechada (de fato, essa característica é o ponto de partida para o argumento de que estados doxásticos devem obedecer ao cálculo de ranqueamento). Esse será o tópico da próxima seção.

### formal-belief#pt.p148
**文**：3.3. Teoria do ranqueamento

### formal-belief#pt.p149
**文**：A teoria da probabilidade subjetiva, assim como a teoria das funções de crença DS, toma as proposições como o objeto da crença. A teoria da possibilidade faz isso somente indiretamente, embora as medidas de possibilidade sobre um corpo de proposições A possam ser também definidas sem o recurso a uma distribuição de possibilidade sobre o conjunto subjacente W de possibilidades.

### formal-belief#pt.p150
**文**：Uma possibilidade w em W é uma descrição completa e consistente relativa ao poder expressivo de W. W pode conter somente duas possibilidades: de acordo com w1 amanhã fará sol em Viena, de acordo com w2 isso não será o caso. No outro extremo do espectro, W pode compreender toda possibilidade metafísica, ou até mesmo todos os mundos logicamente possíveis (para ver mais sobre, ver o verbete mundos possíveis115 ).

### formal-belief#pt.p151
**文**：Em geral, não estamos certos sobre qual das possibilidades em W correspondem ao mundo efetivo. Caso contrário, essas possibilidades não seriam possibilidades genuínas para nós, e nossa função de grau de crença colapsaria em uma atribuição de valor de verdade. Todavia, dizer que não estamos certos sobre qual das possibilidades correspondem ao mundo efetivo não significa dizer que todas as possibilidades estão em pé de igualdade. Algumas delas são bastante afastadas, ao passo que outras parecem ser candidatas mais razoáveis à possibilidade efetiva.

### formal-belief#pt.p152
**文**：Isso dá origem a seguinte consideração. Podemos particionar o conjunto de possibilidades, isto é, formar conjuntos de possibilidades que sejam mutuamente exclusivos e conjuntamente exaustivos. Então podemos ordenar os blocos da partição de acordo com sua plausibilidade. O primeiro bloco dessa ordenação contém as possibilidades que consideramos ser as candidatas mais razoáveis à

### formal-belief#pt.p153
**文**：115 MENZEL, C. Possible Worlds. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Fall Edition. Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em:https://plato.stanford.edu/archives/fall2021/entries/possible-worlds/. Acesso em: 10 nov. 2021.

### formal-belief#pt.p154
**文**：possibilidade efetiva. O segundo bloco contém as possibilidades que consideramos ser a segunda candidata mais razoável. E por aí vai.

### formal-belief#pt.p155
**文**：Se você ainda estiver munido com a distribuição de possibilidades das seções anteriores, poderá usar o grau de possibilidade das várias possibilidades para obter tal partição ordenada. Note, porém, que uma partição ordenada – em contraste com a distribuição de possibilidade – não contém mais do que informações de ordem. Ao passo que a sua distribuição de possibilidade permite que você diga o quão possível é aquela sua possibilidade particular, uma partição ordenada somente permite que você diga que uma possibilidade w1 é mais plausível do que uma possibilidade w2. De fato, uma partição ordenada nem mesmo permite que você expresse que a diferença entre sua plausibilidade para w1 (digamos, que amanhã a temperatura em Viena estará entre 70ºF e 75ºF) e para w2 (digamos, que amanhã a temperatura em Viena estará entre 75ºF e 80ºF), seja menor do que a diferença entre sua plausibilidade para w2 e para o implausível w3 (digamos, que amanhã a temperatura em Viena estará entre 120ºF e 125ºF).

### formal-belief#pt.p156
**文**：Isso nos leva diretamente à teoria do ranqueamento (SPOHN, 1988, 1990, 2012), de dá um passo além. Mais do que meramente ordenar possibilidades em W, a função de ranqueamento pontual κ : W → N ∪ {∞} adicionalmente atribui números naturais de N ∪ {∞} para os blocos de possibilidades. Esses números representam o grau de descrença que você atribui às várias (ou aos vários blocos de) possibilidades em W. O resultado é uma partição numerada de W,

### formal-belief#pt.p157
**文**：κ − 1(0), κ − 1(1), κ − 1(2), …, κ − 1(n) = {w ∈ W : κ(w) = n}, …κ − 1(∞).

### formal-belief#pt.p158
**文**：O primeiro bloco κ-1(0) contém as possibilidades que não são desacreditadas (o que não significa que elas são acreditadas). O segundo bloco κ -1(1) é o conjunto de possibilidades que não são desacreditadas com grau 1. E assim por diante. É importante notar que, exceto para κ−1(0), o bloco κ−1(n) pode ser vazio, e pode não aparecer de todo na partição ordenada correspondente. Todavia, κ−1(0) não pode ser vazio. O motivo é que não se pode consistentemente desacreditar em tudo.

### formal-belief#pt.p159
**文**：Mais precisamente, a função κ : W → N ∪ {∞} de um conjunto de possibilidades W em um conjunto de números naturais estendidos por ∞, N ∪ {∞}, é uma função de ranqueamento pontual somente no caso de κ(w) = 0 para pelo menos um w em W, isto é, somente no caso em que κ − 1(0) ≠ ∅. A última exigência diz que você não deveria desacreditar de todas as possibilidades. Isso está justificado,

### formal-belief#pt.p160
**文**：pois você sabe com certeza que uma possibilidade é efetiva. Uma função de ranqueamento pontual κ : W → N ∪ {∞} sobre W leva a uma função de ranqueamento ᵱ: A → N ∪ {∞} sobre um corpo A de proposições sobre W, ao definir para cada A em A,

### formal-belief#pt.p161
**文**：ᵱ(A) = min {κ(w) : w ∈ A} ( = ∞ se A = ∅).

### formal-belief#pt.p162
**文**：Isso implica que funções de ranqueamento ᵱ: W → N ∪ {∞} são (finitamente) minimizantes (e, portanto, super-aditivas), isto é, para todo A, B em A,

### formal-belief#pt.p163
**文**：1. ᵱ(A ∪ B) = min {ᵱ(A), ᵱ(B)}.

### formal-belief#pt.p164
**文**：Como no caso da teoria da possibilidade, as funções de ranqueamento (finitamente minimizantes e não-condicionais) podem ser diretamente definidas sobre um corpo A de proposições em um conjunto de possibilidades W como funções ᵱ: A → N ∪ {∞} tal que para todo A, B em A:

### formal-belief#pt.p165
**文**：ᵱ(Ø) = ∞ ᵱ(W) = 0, e ᵱ(A ∪ B) = min {ᵱ(A), ᵱ(B)}.

### formal-belief#pt.p166
**文**：A tripla ⟨W, A, ᵱ⟩ é um espaço de ranqueamento (finitamente minimizante). Suponha que A seja fechado sob intersecções contáveis/completas (e assim, um σ − /γ−corpo). Suponha ainda que ᵱ satisfaça adicionalmente, para todo contável/ arbitrário B ⊆ A,

### formal-belief#pt.p167
**文**：ᵱ(∪B) = min {ᵱ(A) : A ∊ B}.

### formal-belief#pt.p168
**文**：Então ᵱ é uma função de ranqueamento completamente/contavelmente minimizante, e ⟨W, A, ᵱ⟩ é um σ−espaço de ranquamento, ou contável/γ−espaço de ranqueamento, ou um espaço de ranqueamento completamente minimizante. Finalmente, a função de ranqueamento ᵱ sobre A é regular somente no caso em que ᵱ(A) < ∞, para todo conjunto não-vazio ou proposição consistente A em A. Para saber mais, veja HUBER (2006), que discute sob quais condições as funções de ranqueamento sobre um corpo de proposições leva a funções de ranqueamento pontuais sobre um conjunto subjacente de possibilidades.

### formal-belief#pt.p169
**文**：Façamos uma pausa por um momento. Os parágrafos anteriores introduzem uma grande quantidade de terminologias para algo que parece adicionar pouco no que já vínhamos discutindo. Vamos atribuir às medidas de necessidade da teoria da possibilidade números naturais para as proposições ao invés de números reais no intervalo unitário, de modo que ∞ representa, ao invés de 1, a necessidade/ possibilidade máxima. Os axiomas para medidas de necessidade então se tornam

### formal-belief#pt.p170
**文**：N(Ø) = 0, N(W) = ∞ (ao invés de 1), N(A ∩ B) = min{N(A), N(B)}.

### formal-belief#pt.p171
**文**：Agora pense no ranque de uma proposição A como o grau de necessidade de sua negação W \ A, ᵱ(A) = N(W \ A). Visto desse modo, as funções de ranqueamento finitamente minimizantes são meras variáveis terminológicas de medidas de necessidade, para

### formal-belief#pt.p172
**文**：ᵱ(Ø) = N(W) = ∞ ᵱ(W) = N(Ø) = 0 ᵱ(A ∪ B) = N((W ⃥ A) ∩ (W ⃥ B))

### formal-belief#pt.p173
**文**：= min{N(W ⃥ A), N(W ⃥ B)} = min{ᵱ(A), ᵱ(B)}.

### formal-belief#pt.p174
**文**：Se aceitarmos as medidas de necessidade como primitivas ao invés de deixá-las serem produzidas por medidas de possibilidade, e se continuarmos seguindo a estratégia ranqueadora de adotar um escopo bem-ordenado, podemos, obviamente, também definir medidas de necessidade contáveis e completamente minimizantes. Claramente, o fato de as funções de ranqueamento (finitamente minimizantes e não-condicionais) e as medidas de necessidade serem formalmente parecidas não significa que as suas interpretações serão as mesmas.

### formal-belief#pt.p175
**文**：Isso será o caso, porém, quando compararmos as funções de ranqueamento com os graus de surpresa potencial de Shackle (SHACKLE, 1949, 1969). Esses graus de surpresa potencial foram introduzidos na filosofia principalmente por meio do trabalho de Isaac Levi (1967a, 1978). Sendo assim, o que nos justificaria dedicar uma seção inteira a funções de ranqueamento?

### formal-belief#pt.p176
**文**：A teoria de Shackle carece de uma noção de surpresa potencial condicional (SHACKLE, 1969, p. 79). O trabalho de Shackle parece pressupor uma noção de

### formal-belief#pt.p177
**文**：surpresa potencial condicional como primitiva em seu axioma 7. Esse axioma, além disso, depende de um conectivo que se comporta como uma conjunção, exceto por não ser comutativo e ser melhor interpretado como “A seguido por B”. O axioma 7, em sua versão mais forte da p. 83, parece dizer que o grau de surpresa potencial de “A seguido por B” é maior do que o grau de surpresa potencial de A e o grau de surpresa potencial de B dado A, isto é, ς(A seguido por B) = max {ς(A), ς(B ∣ A)}, onde ς é a medida de surpresa potencial. Spohn 2009, sec. 4.1, discute a batalha de Shackle com a noção de surpresa potencial condicional).

### formal-belief#pt.p178
**文**：Por outro lado, a teoria da possibilidade oferece duas noções de possibilidade condicional (DUBOIS; PRADE, 1988). A primeira noção de possibilidade condicional é obtida pela equação

### formal-belief#pt.p179
**文**：Π(A ∩ B) = min {Π(A), Π(B ∣ A)}.

### formal-belief#pt.p180
**文**：Ela é principalmente motivada pelo desejo de ter uma noção de possibilidade condicional que faça sentido ainda que a possibilidade não admita graus, sendo uma noção meramente comparativa. A segunda noção de possibilidade condicional é obtida pela equação

### formal-belief#pt.p181
**文**：Π(A ∩ B) = Π(A) ⋅ Π(B ∣ A).

### formal-belief#pt.p182
**文**：A inspiração para essa noção parece vir da teoria da probabilidade. Embora nenhuma dessas duas noções seja aquela que temos na teoria do ranqueamento, Spohn (2009), contando com Halpern (2003), mostra que para adotar a segunda noção de possibilidade condicional podemos tornar a teoria da probabilidade isomórfica a uma versão de valores reais da teoria do ranqueamento.

### formal-belief#pt.p183
**文**：Para a função de ranqueamento padrão, com uma imagem bem-ordenada, ranques condicionais são definidos como se segue. A função de ranqueamento condicional ᵰ(⋅ ∣ ⋅) : A × A → N ∪ {∞} sobre A (baseada na função de ranqueamento não-condicional ᵱ sobre A) é definida para todos os pares de proposições A, B em A com A ≠ ∅ por

### formal-belief#pt.p184
**文**：ᵱ(A ∣ B) = ᵱ(A ∩ B) – ᵱ(B),

### formal-belief#pt.p185
**文**：tal que ∞ − ∞ = 0. Estipular ᵱ(∅ ∣ B) para todo B em A, garante que ᵱ(⋅ ∣ B) : A → N ∪ {∞} seja uma função de ranqueamento para cada B em A. Seria também

### formal-belief#pt.p186
**文**：possível, é claro, tomar as funções de ranqueamento condicional ᵱ(⋅,dado ⋅) : A × A → N ∪ {∞} como primitivas, e definir as funções de ranqueamento (não-condicional) em termos delas, como ᵱ(A) = ᵱ(A, dado W) para todas proposições A em A.

### formal-belief#pt.p187
**文**：O número ᵱ(A) representa o grau de descrença do agente na proposição A. Se ᵱ(A) > 0, o agente desacredita de A com grau positivo. Assim, sob pena de inconsistência, ele não pode também desacreditar de W \ A com grau positivo. Em outras palavras, para cada proposição A em A, para pelo menos um A, W \ A deve ser atribuído ranque 0. Se ᵱ(A) = 0, o agente não desacredita de A com grau positivo. Isso não significa, entretanto, que ele acredita que A com grau positivo – o agente pode suspender o juízo e atribuir ranque 0 tanto para A quanto para W \ A. Assim, a crença em uma proposição é caracterizada pela descrença em sua negação.

### formal-belief#pt.p188
**文**：Para cada função de ranqueamento ᵱ: A → N ∪ {∞} podemos definir uma função de crença correspondente β: A → Z ∪ {∞} ∪ {− ∞} que atribui número positivo para as proposições que são acreditadas, números negativos para proposições que são desacreditadas e 0 para as proposições que o agente suspende o juízo:

### formal-belief#pt.p189
**文**：ᵯ(A) = ᵱ(W ⃥ A) – ᵱ(A)

### formal-belief#pt.p190
**文**：Cada função de ranqueamento ᵱ: A → N ∪ {∞} produz um conjunto de crenças

### formal-belief#pt.p191
**文**：B = {A ∊ A : ᵱ(W ⃥ A) > 0} = {A ∊ A : ᵱ(W ⃥ A) > ᵱ(A)} = {A ∊ A : ᵯ(A) > 0}

### formal-belief#pt.p192
**文**：B é o conjunto de todas as proposições que o agente acredita com algum grau positivo, ou de modo equivalente, os complementos que ele desacredita com grau positivo. O conjunto de crenças B produzido pela função de ranqueamento ᵱ é consistente e dedutivamente fechado (em um sentido finito). O mesmo vale para o conjunto de crenças produzido pela medida de possibilidade Π : A → ℜ,

### formal-belief#pt.p193
**文**：BΠ = {A ∊ A : Π(W ⃥ A) < 1} = {A ∊ A : N(A) > 0}.

### formal-belief#pt.p194
**文**：Se ᵱ é uma função de ranqueamento completamente/contavelmente minimizante, o conjunto de crenças B produzido por ᵱ é consistente e dedutivamente fechado no seguinte sentido contável/completo: ∩ C ≠ ∅ para cada C ⊆ B contável/

### formal-belief#pt.p195
**文**：arbitrário; e A ∈ B sempre que ∩C ⊆ A, para algum C ⊆ B contável/arbitrário e qualquer A ∈ A. Assim, a teoria do ranqueamento oferece uma conexão entre crença e graus de crença que é preservada quando passamos de casos finitos para casos infinitos contáveis ou incontáveis. Como apresentado pelo exemplo na seção 3.2, isso não vale para a teoria da possibilidade. (É claro, como indicado anteriormente, o teórico da possibilidade pode copiar a teoria do ranqueamento ao tomar medidas de necessidade como primitivas e adotando uma imagem bem-ordenada).

### formal-belief#pt.p196
**文**：Assim como para as probabilidades subjetivas, existem regras para atualização dos estados doxásticos de um agente representados pela função de ranqueamento. No caso em que nova informação surge na forma de certeza, a contraparte da condicionalização estrita da teoria do ranqueamento na teoria da probabilidade é a

### formal-belief#pt.p197
**文**：Condicionalização Simples: Se a evidência surge somente na forma de certeza, se ᵱ: A → N ∪ {∞} é a sua função de ranqueamento no tempo t, e se entre t e t′ você se torna certo de que A ∈ A e nenhuma proposição logicamente mais forte no sentido de que seu novo ranque para W \ A é ∞, mas nenhuma proposição é logicamente mais fraca (e seu ranque não é diretamente afetado de nenhum outro modo, tal como esquecimento, etc.), então sua função de ranqueamento no tempo t′ deve ser ᵱ(⋅ ∣ A).

### formal-belief#pt.p198
**文**：Se a nova informação apenas altera o seu ranque para várias proposições, a contraparte da condicionalização de Jeffrey da teoria do ranqueamento na teoria da probabilidade é a

### formal-belief#pt.p199
**文**：Condicionalização de Spohn: Se a evidência surge somente na forma de novos graus de descrença para os elementos de uma partição, se ᵱ: A → N ∪ {∞} é a sua função de ranqueamento no tempo t, e se entre t e t′ o seu ranque em proposições mutuamente exclusivas e conjuntamente exaustivas Ai ∈ A são diretamente afetadas e mudam para ni ∈ N ∪ {∞} com mini ni =

### formal-belief#pt.p200
**文**：0, e a parte finita de sua função de ranqueamento não se altera em qualquer superconjunto da partição {Ai} (e seu ranque não é diretamente afetado de nenhum outro modo, tal como esquecimento, etc.), então a sua função de ranqueamento no tempo t′ deve ser ᵱ′( ⋅ ) = mini{ᵱ( ⋅ ∣ Ai) + ni}.

### formal-belief#pt.p201
**文**：Como o leitor já deve ter notado, ao substituirmos 0 por 1, ∞ por 0, min por ∑, ∑ por Π, e > por <, um enunciado verdadeiro sobre probabilidades quase sempre se torna um enunciado verdadeiro sobre funções de ranqueamento (há poucas exceções para essa transformação. SPOHN 1994 menciona uma). Para uma comparação da teoria da probabilidade e da teoria do ranqueamento veja SPOHN (2009, seção 3).

### formal-belief#pt.p202
**文**：Três queixas sobre a condicionalização de Jeffrey recaem sobre a condicionalização de Spohn. Primeiro, a condicionalização de Jeffrey não é comutativa (LEVI, 1976b). O mesmo vale para a condicionalização de Spohn. Em segundo lugar, quaisquer duas medidas de probabilidade regulares podem ser relacionadas umas com as outras via condicionalização de Jeffrey (sendo a partição evidencial um conjunto unitário {w} contendo as possibilidades w em W). O mesmo é o caso para quaisquer duas funções de ranqueamento regulares e a condicionalização de Spohn. Portanto, como segue a queixa, tais regras são vazias enquanto restrições normativas. Em terceiro lugar, Weisberg (2015) argumenta que a condicionalização de Spohn também não pode lidar com o enfraquecimento perceptual.

### formal-belief#pt.p203
**文**：A primeira queixa falha, pois, tanto a condicionalização de Jeffrey quanto a de Spohn são orientadas pelo resultado – mais do que pela evidência: os parâmetros pi e ni caracterizam o grau de (des)crença resultante em Ei, mais do que o montante pelo qual a evidência recebida entre t e t′ impulsiona ou diminui o grau de (des)crença em Ei. Assim, esses parâmetros dependem de ambos os estados doxásticos prévios Pr e ᵱ, respectivamente, e da evidência recebida entre t e t′. A evidência que primeiro move E de p para p′, e em seguida para p″, não é um rearranjo da evidência que primeiro move E de p para p″, e em seguida para p′. Field (1978) apresenta uma regra de atualização probabilística que é orientada à evidência no sentido de caracterizar a evidência enquanto tterizar a evidência enquanto qual, independente do estado doxástico prévio. Shenoy (1991) apresenta uma regra de atualização ranqueadora que é orientada à evidência nesse sentido. Essas duas regras de atualização são comutativas.

### formal-belief#pt.p204
**文**：A segunda queixa falha, pois confunde input e output: A condicionalização de Jeffrey não elimina qualquer input evidencial do formato apropriado, assim como não elimina qualquer estado epistêmico prévio que ainda não tenha sido eliminado pelo cálculo de probabilidades. O mesmo vale para a condicionalização de Spohn e para o cálculo de ranqueamento. O que não significa que tais regras sejam vazias enquanto restrições normativas. Muito pelo contrário, para cada estado doxástico prévio admissível, e para cada input evidencial admissível, há somente um estado doxástico posterior não regulado pela condicionalização de Jeffrey (Spohn). Huber (2014) defende a condicionalização de Jeffrey e Spohn contra as acusações de Weisberg.

### formal-belief#pt.p205
**文**：Um motivo pelo qual o grau de crença de um agente doxástico ideal deve obedecer ao cálculo de probabilidade é que, de outro modo, ele estará vulnerável a uma Aposta Holandesa (versão padrão) ou a uma avaliação inconsistente da equidade das apostas (versão despragmatizada). Por motivos similares, ele deveria atualizar suas probabilidades subjetivas de acordo com a condicionalização estrita, ou de Jeffrey, dependendo do formato da nova informação. Por que graus de descrença deveriam obedecer aos cálculos de ranqueamento? E por que um agente doxástico ideal deveria atualizar suas funções de ranqueamento de acordo com a condicionalização simples, ou de Spohn?

### formal-belief#pt.p206
**文**：A resposta para tais perguntas exige um pouco de terminologia. Para um agente doxástico ideal, o seu grau de consolidação [entrenchment] relativo a uma proposição A é o número de fontes de informação “independentes e minimamente confiáveis” afirmando que A levaria o agente a abandonar sua descrença em A. Se o agente inicialmente não desacredita que A, o seu grau de consolidação para A é 0. Se nenhum número finito de fontes de informação é capaz de fazer o agente abandonar a sua descrença em A, o seu grau de consolidação em A é ∞. Suponha que queiramos determinar o grau de consolidação de Sophia para a proposição de que Viena é a capital da Áustria. Isso pode ser feito levando-a, digamos, à Stephansplatz, um lugar popular no antigo centro de Viena e contando o número de pessoas que passa por ela e diz a ela que Viena é a Capital da Áustria. O seu grau de consolidação para a proposição de que Viena é a capital da Áustria se igualará a n precisamente se ela parar de desacreditar que Viena é a capital da Áustria depois de n pessoas terem passado por ela e terem dito que Viena é a capital da Áustria. A relação entre esse grau de consolidação operacionalmente definido e graus teóricos de descrença é similar à relação entre razões de apostas e graus de crença: sob condições adequadas (quando as fontes de informação são independentes e são minimamente confiáveis), o primeiro pode ser usado para

### formal-belief#pt.p207
**文**：medir o segundo. Entretanto, na maioria das vezes, as condições não são adequadas. Na seção 2.2, o primitivismo parecia ser a única opção plausível. No presente caso, o “andamento hipotético” (ERIKSSON; HÁJEK, 2007) é mais promissor: o grau de descrença do agente é o número de fontes de informação dizendo o que a levaria abandonar sua descrença qualitativa em A, se as fontes forem independentes e minimamente confináveis.

### formal-belief#pt.p208
**文**：Estamos agora em posição de dizer por que razão os graus de descrença deveriam obedecer ao cálculo de ranqueamento. Deveriam pois o conjunto de crenças do agente é, e sempre será, consistente e dedutivamente fechado, em um sentido finito/contável/completo, somente no caso em que sua função de consolidação for uma função de ranqueamento minimizante finita/contável/completa e, dependendo do formato da evidência, o agente a atualizar de acordo com a condicionalização simples ou de Spohn (HUBER, 2007b). Esse teorema pode ser utilizado para estabelecer a tese de que as crenças de um agente doxástico ideal devem obedecer às regras sincrônicas e às diacrônicas do cálculo de ranqueamento. Isso pode ser utilizado para oferecer uma justificação meios-fim para essa tese no espírito do consequencialismo epistêmico (PERCIVAL, 2002; STALNAKER, 2002). A ideia é que obedecer a restrições normativas do cálculo de ranqueamento é um meio (necessário e suficiente) para se obter o fim de ser “eternamente consistente e dedutivamente fechado”. O último fim, por sua vez, é um meio (necessário, mas insuficiente) para atingir o fim de sempre ter crenças verdadeiras, e tanto mais quanto possível. Brössel, Eder & Huber (2013) discutem a importância desse resultado bem como seu comportamento bayesiano, a “vindicação não-pragmática do probabilismo” de Joyce (1998; 2009), discutida anteriormente, trata da epistemologia meios-fins em geral.

### formal-belief#pt.p209
**文**：Disso se segue que a noção anterior de ranqueamento condicional é a única noção boa para as funções de ranqueamento padrão com um domínio bem- ordenado: a condicionalização simples e de Spohn dependem da noção de ranques condicionais, e o teorema não se sustenta se substituirmos essa noção por alguma outra. Além disso, uma razão para adotar as funções de ranqueamento padrão com domínio bem-ordenado é que a noção de graus de consolidação faz sentido somente para números naturais (ou ordinais), pois é preciso contar as fontes de informação independentes e minimamente confiáveis. A aparente pequena diferença entre teoria da possibilidade e teoria do ranqueamento, desse modo, se torna crucial.

### formal-belief#pt.p210
**文**：Com a possível exceção da tomada de decisão (vide GIANG; SHENOY, 2000), parece que tudo o que podemos fazer com funções de ranqueamento também

### formal-belief#pt.p211
**文**：podemos fazer com as medidas de probabilidade. A teoria do ranqueamento também possui uma noção de crença qualitativa que é vital se queremos nos manter em sintonia com a epistemologia tradicional. Isso abre espaço para teorias de ranque da revisão de crenças e do raciocínio não monotônico, que serão tópico das próximas duas seções.

### formal-belief#pt.p212
**文**：3.4. Teoria da Revisão de Crenças

### formal-belief#pt.p213
**文**：Passamos de graus de crença a crença e encontramos a teoria do ranqueamento para providenciar uma conexão entre essas duas noções. Embora alguns filósofos (por exemplo, Jeffrey, 1970) sustentem a perspectiva de que os graus de crença são mais básicos do as que crenças, outros adotam a perspectiva oposta. A perspectiva oposta é geralmente adotada na epistemologia tradicional, que está principalmente preocupada com a noção de conhecimento e sua definição tripartite como crença verdadeira justificada. A crença, nesse sentido, aparece em três “graus”: O agente doxástico ideal acredita em A, ou acredita em W \ A, e assim, desacredita A, ou não acredita nem em A nem em W \ A, e assim, suspende o juízo no que diz respeito à A. Os agentes doxásticos comuns, às vezes, acreditam em ambos A e W \ A, embora presumamos que eles não deveriam fazer isso; ignoremos por isso esse caso.

### formal-belief#pt.p214
**文**：De acordo com essa perspectiva, o estado do agente doxástico é caracterizado pelo conjunto de proposições em que ele acredita, seu conjunto de crenças. Exige- se desse conjunto de crenças que seja consistente e dedutivamente fechado (HINTIKKA, 1961). Veja o verbete sobre lógica epistêmica116 . Aqui, um conjunto de crenças é geralmente representado como um conjunto de sentenças de uma linguagem L, e não como um conjunto de proposições. A questão levantada pela teoria da revisão de crenças (ALCHOURRÓN; GÄRDENFORS; MAKINSON, 1985; GÄRDENFORS, 1988; GÄRDENFORS; ROTT, 1995) é como um agente doxástico ideal deveria revisar seu conjunto de crenças B ⊆ L depois que adquire nova

### formal-belief#pt.p215
**文**：116 RENDSVIG, R.; SYMONS, J. Epistemic Logic. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: https://plato.stanford.edu/archives/sum2021/entries/logic- epistemic/. Acesso em: 10 nov. 2021.

### formal-belief#pt.p216
**文**：informação na forma da sentença α ∈ L. Se α é consistente com B, no sentido de que ¬α não é derivável de B, o agente deveria simplesmente adicionar α a B e fechar esse conjunto sob consequência lógica (clássica). Nesse caso, seu novo conjunto de crenças, isto é, seu conjunto antigo de crenças B revisado pela nova informação α, B * α, é o conjunto de consequências lógicas de B ∪ {α}, B * α = Cn(B ∪ α) = {β ∈ L : B ∪ {α} ⊢ β}.

### formal-belief#pt.p217
**文**：A coisa se torna interessante quando a nova informação α contradiz o conjunto de crenças B. A ideia básica aqui é que o novo conjunto de crenças do agente B * α deveria conter a nova informação α e todas aquelas crenças antigas de B quanto for permitido pela exigência de que o novo conjunto de crenças seja consistente e dedutivamente fechado. Para colocar isso mais precisamente, vamos introduzir a noção de contração. Contrair um enunciado α de um conjunto de crenças B é abandonar a crença de que α é verdadeira, mantendo as crenças restantes de B ao mesmo tempo em que se garante a consistência e o fechamento dedutivo. Sendo B ÷ α o novo conjunto de crenças do agente depois dele contrair α de seu antigo conjunto de crenças B, o postulado de A(lchourrón) G(ärdenfors) M(akinson) para a contração ÷ pode ser apresentado da seguinte maneira. (Note que tanto * quanto ÷ são funções de ℘(L) × L em ℘L.)

### formal-belief#pt.p218
**文**：Para todo conjunto de sentenças B ⊆ L e qualquer sentença α, β ∈ L:

### formal-belief#pt.p219
**文**：(÷1) Se B = Cn(B), então B ÷ ᵯ = Cn(B ÷ ᵯ) [Fechamento dedutivo] (÷2) B ÷ ᵯ ⊆ B [Inclusão] (÷3) Se ᵯ ∉ Cn(B), então B ÷ ᵯ = B [Vacuidade] (÷4) Se ᵯ ∉ Cn(Ø), então ᵯ ∉ Cn(B ÷ ᵯ)

### formal-belief#pt.p220
**文**：[Sucesso] (÷5) Se Cn({ᵯ}) = Cn({ᵯ }), então B ÷ ᵯ = B ÷ ᵯ [Preservação] (÷6) Se B = Cn(B), então B ⊆ Cn((B ÷ ᵯ) ∪ {ᵯ}) [Recuperação] (÷7) Se B = Cn(B), então (B ÷ ᵯ) ∩ (B ÷ ᵯ) ⊆ B ÷ (ᵯ ∧ ᵯ) (÷8) Se B = Cn(B), e ᵯ ∉ B ÷ (ᵯ ∧ ᵯ), então B ÷ (ᵯ ∧ ᵯ) ⊆ B ÷ ᵯ

### formal-belief#pt.p221
**文**：(÷ 1) diz que a contração de α a partir de B, B ÷ α, deve ser fechada dedutivamente, se B for dedutivamente fechado. (÷ 2) diz que a contração não deve dar origem a novas crenças que não foram previamente sustentadas. (÷ 3) diz que um agente

### formal-belief#pt.p222
**文**：doxástico ideal não deve alterar suas crenças antigas quando abandona uma sentença que acredita não ter iniciado com ela. (÷ 4) diz que, a menos que α seja uma tautologia, o agente deveria de fato abandonar a sua crença de que α é verdadeira caso ele tenha contraído α. (÷ 5) diz que a formulação particular da sentença que o agente abandona não deveria importar; em outras palavras, o objeto da crença deveria de fato ser uma proposição ao invés de uma sentença. (÷ 6) diz que o agente deveria recuperar suas crenças antigas caso ele tenha primeiramente contraído α e posteriormente adicionado α novamente, contanto que B seja dedutivamente fechado. De acordo com (÷ 7), o agente não deveria abandonar mais crenças quando contraído por α ∧ β do que abandonaria se contraído por α isoladamente ou por β isoladamente. Finalmente, (÷ 8) exige que o agente não abandone mais crenças do que o necessário: se o agente já abandonou α quando contraído por α ∧ β, ele não deveria abandonar mais quando contraído por α do que ele abandona quando contraído por α ∧ β. Rott (2001) discute muitos outros desses princípios e variações acima.

### formal-belief#pt.p223
**文**：Dada a noção de contração, podemos agora estabelecer o novo conjunto de crenças do agente, isto é, como deveria parecer o seu conjunto antigo de crenças B revisado pela nova informação α, B * α. Primeiramente, o agente deve se tornar B consistente com α. Isto é, primeiro o agente deveria contrair B por ¬α. Ele então deveria simplesmente adicionar α e fechá-lo sob consequência lógica (clássica). Isso nos proporciona o novo conjunto de crenças do agente B * α, seu antigo conjunto de crenças B revisado por α. A fórmula descrita é conhecida como identidade de Levi:

### formal-belief#pt.p224
**文**：B * α = Cn((B ÷ ¬α) ∪ {α})

### formal-belief#pt.p225
**文**：Definida desse modo, a Revisão * satisfaz uma lista correspondente de propriedades. Para cada conjunto de sentenças B ⊆ L e qualquer sentença α, β ∈ L (tal que a sentença contraditória ⊥ pode ser definida como a negação de uma sentença tautológica ⊤, ou seja, ¬⊤):

### formal-belief#pt.p226
**文**：(∗1) B ∗ ᵯ = Cn(B ∗ ᵯ) (∗2) ᵯ ∈ B ∗ ᵯ (∗3) Se ¬ᵯ ∉ Cn(B), então B ∗ ᵯ = Cn(B ∪ {ᵯ}) (∗4) Se ¬ᵯ ∉ Cn(Ø), então ⏊ ∉ B ∗ ᵯ (∗5) Se Cn({ᵯ}) = Cn({ᵯ}), então B ∗ ᵯ = B ∗ ᵯ

### formal-belief#pt.p227
**文**：(∗6) Se B = Cn(B), então (B ∗ ᵯ) ∩ B = B ÷ ¬ᵯ (∗7) Se B = Cn(B), então B ∗ (ᵯ ∧ ᵯ) ⊆ Cn(B ∗ ᵯ ∪ {ᵯ}) (∗8) Se B = Cn(B), e ¬ᵯ ∉ B ∗ ᵯ, então Cn(B ∗ ᵯ ∪ {ᵯ}) ⊆ B ∗ (ᵯ ∧ ᵯ) Na teoria da revisão de crenças padrão, o novo conjunto de crenças é sempre dedutivamente fechado, como exigido por * 1. Esse requisito pode ser derrubado utilizando-se bases de crença ao invés de conjunto de crenças (HANSSON, 1999). Na teoria da revisão de crenças padrão, a nova informação é sempre parte do novo conjunto de crenças, como exigido por * 2. A revisão de crenças não- priorizada relaxa essa exigência (HANSSON, 1999). A ideia é que o agente doxástico ideal possa considerar a nova informação como sendo muito implausível para ser adicionada e decida rejeitá-la; ou ele pode adicionar somente a parte suficientemente plausível da nova informação; ou ele pode adicionar a nova informação e então checar a consistência, o que faria com que ele abandonasse parte, ou o todo, da nova informação novamente, pois suas crenças antigas tornaram-se mais consolidadas.

### formal-belief#pt.p228
**文**：A noção de consolidação proporciona uma conexão com os graus de crença. Para decidir qual parte de seu conjunto de crenças ele deseja abandonar, a teoria da revisão de crenças equipa o agente doxástico ideal com uma ordem da consolidação. Tecnicamente, essa é uma relação ≼ sobre L (i.e., ≼ ⊆ L) tal que para todo α, β, γ em L:

### formal-belief#pt.p229
**文**：(≼1) Se ᵯ ≼ ᵯ e ᵯ ≼ ᵯ, então ᵯ ≼ ᵯ [Transitividade] (≼2) Se ᵯ ├ ᵯ, então ᵯ ≼ ᵯ [Dominância] (≼3) ᵯ ≼ ᵯ ∧ ᵯ ou ᵯ ≼ ᵯ ∧ ᵯ [Conjuntividade] (≼4) Se ⏊ ∉ Cn(B), então [ᵯ ∉ B se e somente se para todo ᵯ em L: ᵯ ≼ ᵯ] [Minimalidade] (≼5) Se para todo ᵯ em L: ᵯ ≼ ᵯ, então ᵯ ∈ Cn(Ø) [Maximalidade]

### formal-belief#pt.p230
**文**：B é um conjunto fixo de crenças de fundo. Dado uma ordem de consolidação ≼ sobre L e sendo α ⪱ β somente no caso em que α ≼ β e β ⋠ α, podemos definir o operador de revisão * do seguinte modo:

### formal-belief#pt.p231
**文**：B ∗ ᵯ = {ᵯ ∈ B : ¬ᵯ ⪱ ᵯ} ∪ {ᵯ}

### formal-belief#pt.p232
**文**：Assim poderíamos provar o seguinte teorema da representação:

### formal-belief#pt.p233
**文**：Teorema 1. Seja L uma linguagem, seja B ⊆ L um conjunto de sentenças e seja α ∈ L uma sentença. Cada ordem de consolidação ≼ sobre L leva ao operador de revisão * sobre L, satisfazendo-se (*1)- (*8) pela definição

### formal-belief#pt.p234
**文**：B * α = {β∈B : ¬α ⪱ β} ∪ {α}. Para cada operador de revisão * sobre L satisfazendo (*1)-(*8), há uma ordem de consolidação ≼ sobre L que produz * exatamente dessa maneira.

### formal-belief#pt.p235
**文**：Grove (1988) prova um teorema de representação análogo para sistemas de semântica de esferas que generaliza a semântica de contrafactuais de Lewis (1973). Segerberg (1995) formulou a abordagem AGM no pano de fundo da lógica doxástica dinâmica. Lindström e Rabinowicz (1999) estendem isso para a revisão de crença reiterada.

### formal-belief#pt.p236
**文**：É justo afirmar, no entanto, que os teóricos da revisão de crenças distinguem entre graus de crença e consolidação. A consolidação, segundo eles, caracteriza a falta de vontade do agente em abandonar uma crença qualitativa particular, o que pode ser diferente de seu grau de crença para a respectiva sentença ou proposição. Embora tal distinção possa ferir a navalha de Occam ao introduzir um nível doxásticos adicional, ela corresponde ao paralelismo de Spohn (Spohn 2009, sec. 3) entre probabilidades subjetivas e funções de ranqueamento, tal como a posição de Stalnaker em sua obra (1996, seção 3). Weisberg (2011, seção 7) oferece uma distinção similar.

### formal-belief#pt.p237
**文**：Se o estado do agente doxástico é representado pela função de ranqueamento regular ᵱ (em um corpo de proposições sobre o conjunto de modelos ModL para uma linguagem L, como explicado na seção 1.3), a ordem ≼ᵱ, que é definida para todo α, β em L por

### formal-belief#pt.p238
**文**：α ≼ᵱ β se e somente se ᵱ(Mod(¬α)) ≤ ᵱ(Mod(¬β))

### formal-belief#pt.p239
**文**：é uma ordem de consolidação para B = {α ∈ L : ᵱ(Mod(¬α)) > 0}. Assim, a teoria do ranqueamento cobre a teoria da revisão de crença AGM como um caso especial (Rott 2009a define, entre outras coisas, ordens de consolidação e funções de ranqueamento para crenças assim como para descrenças e não-crenças). É

### formal-belief#pt.p240
**文**：importante ver como a teoria do ranqueamento vai além da teoria da revisão de crenças AGM. Nessa última, o estado doxástico anterior do agente é caracterizado pelo conjunto de crenças B juntamente com uma ordem de consolidação. Se o agente recebe uma nova informação na forma da proposição A, a ordem de consolidação é utilizada para transformar o conjunto antigo de crença em um novo conjunto, em outras palavras, B * A. O estado doxástico posterior do agente é, assim, caracterizado somente pelo conjunto de crenças. A própria ordem de consolidação não é atualizada. Portanto, a teoria da revisão de crenças AGM não pode lidar com mudanças reiteradas de crença. Na medida em que a revisão de crença não é simplesmente um processo de um passo, a teoria da revisão de crenças AGM não é uma teoria da revisão de crenças como um todo. (A situação análoga, em termos de probabilidades subjetivas, seria caracterizar o estado doxástico prévio do agente pelo conjunto de proposições juntamente com uma medida de probabilidade subjetiva e usar essa medida para atualizar o conjunto de proposições sem mesmo atualizar a própria medida de probabilidade).

### formal-belief#pt.p241
**文**：Na teoria do ranqueamento, o estado doxástico prévio do agente é caracterizado pela função de ranqueamento ᵱ (em um corpo sobre ModL). Essa função determina o conjunto B de crenças prévias do agente, e, assim, não há necessidade de especificar B em adição a ᵱ. Se o agente recebe uma nova informação na forma de uma proposição A, como a teoria da revisão de crenças AGM tem feito, existem infinitos modos de atualizar sua função de ranqueamento de modo que todos dariam origem ao mesmo novo conjunto de crença B * A. Seja n um número positivo arbitrário em N ∪ {∞}. Então a condicionalização de Spohn sobre a partição {A, W \ A} com n > 0, assim como o novo ranque para W \ A (e consequentemente, 0 como o novo ranque para A), ᵱn′(W \ A) = n, determina a nova função de ranqueamento ᵱn′ que leva ao conjunto de crença Bn′. Temos, para quaisquer dois números positivos m, n em N ∪ {∞} : Bm′ = Bn′ = B * A, tal que esse último é o conjunto de crenças descrito nos dois parágrafos anteriores.

### formal-belief#pt.p242
**文**：A condicionalização simples é um caso especial da condicionalização de Spohn com ∞ como novo ranque para W \ A. A nova função de ranqueamento obtida desse modo é ᵱ′∞ = ᵱ(⋅ ∣ A), e o conjunto de crenças que ele produz é o mesmo B * A de antes. No entanto, uma vez que o agente doxástico ideal atribui ranque ∞ para W \ A, ele talvez nunca mais se livre de A novamente (no sentido de que a única informação que o permitiria abandonar a sua crença em A seria tornar-se certo de que A é falsa, i.e., atribuindo ranque ∞ a A; isso, por sua vez, faria seu estado doxástico colapsar no sentido de torná-lo um ranqueamento tipo

### formal-belief#pt.p243
**文**：tábula rasa, que é agnóstico em relação a todas as proposições consistentes, de modo que atribuiria ranque 0 para todas elas). Assim como no probabilismo, você está preso a A uma vez que atribui a ela probabilidade 1, e, consequentemente, fica basicamente preso a A uma vez que atribui à sua negação o ranque ∞. Como vimos, a teoria da revisão de crenças AGM é sempre compatível com a atualização desse modo. Essa é uma maneira de ver por que ela não pode lidar com a revisão de crença reiterada. Para eliminar tal comportamento alguém teria que impor outras restrições às ordens de consolidação. Nayak (1994), Boutilier (1996), Darwiche & Pearl (1997) e outros fazem isso ao postular restrições compatíveis, mas que não implicam a teoria do ranqueamento (vide ROTT 2009b) que providencia uma excelente visão ampla de abordagens qualitativas e comparativas para revisão de crenças reiterada, estendendo a abordagem AGM). Hild e Spohn (2008) argumentam que de fato seria preciso percorrer todo o caminho das funções de ranqueamento para lidar adequadamente com a revisão de crenças reiterada. Stalnaker (2009) discute criticamente tais abordagens e argumenta que é preciso distinguir entre tipos diferentes de informação, incluindo metainformação sobre as próprias crenças do agente e sobre seus planos de revisão, tanto quanto sobre as fontes de sua informação. Para ver mais sobre a teoria da revisão de crenças AGM, revisões reiteradas de crenças e funções de ranqueamento veja HUBER (2013a, 2013b). Para uma discussão sobre a teoria da revisão de crenças na configuração da teoria da possibilidade, veja DUBOIS e PRADE (2009).

### formal-belief#pt.p244
**文**：3.5. Raciocínio Não-monotônico

### formal-belief#pt.p245
**文**：Voltemo-nos finalmente ao raciocínio não-monotônico (para mais informações veja o verbete sobre lógica não-monotônica117 ). Uma premissa β implica classicamente a conclusão γ, β ⊢ γ, somente no caso em que γ é verdadeira em cada modelo, ou atribuição de valor de verdade, em que β é verdadeira. A relação clássica de consequência ⊢ (compreendida como a relação entre duas sentenças e não como

### formal-belief#pt.p246
**文**：117 STRASSER, C.; ANTONELLI, G. A. Non-monotonic Logic. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Disponível em: https://plato.stanford.edu/archives/sum2019/entries/ logic-nonmonotonic/. Acesso em: 10 nov. 2021.

### formal-belief#pt.p247
**文**：a relação entre um conjunto de sentenças, as premissas, e uma sentença, a conclusão) é não-ampliativa, no sentido de que a conclusão de um argumento clássico válido não transmite informação que vai além das informações contidas nas premissas.

### formal-belief#pt.p248
**文**：⊢ possui a seguinte propriedade de monotonicidade. Para qualquer sentença α, β, γ em L:

### formal-belief#pt.p249
**文**：Se α ⊢ γ, então α ∧ β ⊢ γ.

### formal-belief#pt.p250
**文**：Isto é, se γ segue-se de α, então γ segue-se de qualquer sentença α ∧ β que seja pelo menos tão forte logicamente quanto α. O raciocínio cotidiano, no entanto, é geralmente ampliativo. Quando Sophia vê o termômetro em 85º Fahrenheit ela infere que não está tão frio para jantar no jardim. Se Sophia adicionalmente vê que o termômetro está em cima do forno, onde ela está cozinhando sua massa, ela não irá mais inferir isso. O raciocínio não-monotônico é o estudo das relações de consequências razoáveis que violam a monotonicidade (GABBAY, 1985; KRAUS; LEHMANN; MAGIDOR, 1990; MAKINSON, 1989, 1994).

### formal-belief#pt.p251
**文**：Para um conjunto fixo de crenças de fundo B, o operador de revisão * dos parágrafos anteriores dá origem a relações de consequências não-monotônicas |~ como se segue (MAKINSON; GÄRDENFORS, 1991):

### formal-belief#pt.p252
**文**：ᵯ |~ ᵯ se e somente se ᵯ ∈ B ∗ ᵯ

### formal-belief#pt.p253
**文**：As relações de consequência não-monotônica em uma linguagem L satisfazem supostamente os seguintes princípios de Kraus & Lehmann & Magidor (1990).

### formal-belief#pt.p254
**文**：(KLM1) ᵯ ⊢ ᵯ [Reflexividade] (KLM2) Se ᵯ ⊢ ᵯ ↔ ᵯ e ᵯ |~ ᵯ, então ᵯ |~ ᵯ [Equivalência lógica do lado esquerdo] (KLM3) Se ᵯ⊢ ᵯ → ᵯ e ᵯ |~ ᵯ, então ᵯ |~ ᵯ [Enfraquecimento do lado direito] (KLM4) Se ᵯ ∧ ᵯ |~ ᵯ e ᵯ |~ ᵯ, então ᵯ |~ ᵯ [Corte] (KLM5) Se ᵯ |~ ᵯ e ᵯ |~ ᵯ, então ᵯ ∧ ᵯ |~ ᵯ [Monotonicidade cuidadosa] (KLM6) Se ᵯ |~ ᵯ e ᵯ |~ ᵯ, então ᵯ ∨ ᵯ |~ ᵯ [Ou]

### formal-belief#pt.p255
**文**：A interpretação padrão da relação de consequência não-monotônica |~ é “Se..., normalmente...”. A normalidade entre mundos é explicitada em termos de modelos preferenciais ⟨S, l, ≼⟩ para L, onde S é o conjunto de estados, e l : S → ModL é a função que atribui, para cada estado s em S, seu mundo l(s) em ModL. A relação de anormalidade ≼ é uma ordem estritamente parcial sobre ModL que satisfaz uma certa condição de suavidade. Para os nossos propósitos, basta notar que a ordem entre mundos que é produzida por uma função de ranqueamento pontual é uma relação de anormalidade. Dado um modelo preferencial ⟨S, l, ≼⟩, podemos definir uma relação de consequência não-monotônica |~ do seguinte modo. Seja ᵯ’ o conjunto de estados nos quais ᵯ é verdadeira, i.e., ᵯ’ = {s ∈ S : l(s) ⊨ ᵯ}, e definamos

### formal-belief#pt.p256
**文**：ᵯ |~ ᵯ se e somente se para todo s ∈ ᵯ’: (se para todo t ∈ ᵯ’: t ⋠ s, então l(s)⊨ᵯ).

### formal-belief#pt.p257
**文**：Ou seja, ᵯ |~ ᵯ vale somente no caso em que β é verdadeiro no menos anormal entre os mundos-α. Assim podemos provar o seguinte teorema da representação:

### formal-belief#pt.p258
**文**：Teorema 2. Seja L uma linguagem, seja B ⊆ L um conjunto de sentenças, e seja α ⊆ L uma sentença. Cada modelo preferencial ⟨S, l, ≼⟩ para L produz uma relação de consequência não-monotônica |~ sobre L satisfazendo KLM1-6 definindo: ᵯ |~ ᵯ se e somente se para todo s ∈ ᵯ’, se para todo t ∈ ᵯ’ : t ⋠ s então l(s) ⊨ β. Para cada relação de consequência não-montônica |~ sobre L satisfazendo KLM1-6, existe um modelo preferencial ⟨S, l, ≼ ⟩ para L que produz |~ exatamente dessa maneira.

### formal-belief#pt.p259
**文**：Enquanto a relação de consequência clássica preserva a verdade em todos os mundos logicamente possíveis, as relações de consequências não-monotônicas preservam a verdade em todos os mundos menos anormais. Para ver uma semântica diferente em termos de redes de inibição, veja Leitgeb (2004). Makinson (2009) contém uma excelente apresentação das ideias subjacentes ao raciocínio não- monotônico e sua relação com os graus de crença.

### formal-belief#pt.p260
**文**：Referências

### formal-belief#pt.p261
**文**：ALCHOURRÓN, C. E.; GÄRDENFORS, P.; MAKINSON, D. On the Logic of Theory

### formal-belief#pt.p262
**文**：Change: Partial Meet Contraction and Revision Functions. Journal of Symbolic Logic, v. 50, p. 510-530, 1985. ARMENDT, B. Is There a Dutch Book Argument for Probability Kinematics? Philosophy

### formal-belief#pt.p263
**文**：of Science, v. 47, p. 583-588, 1980. ARMENDT, B. Dutch Book, Additivity, and Utility Theory. Philosophical Topics, v.

### formal-belief#pt.p264
**文**：21, p. 1-20, 1993. ARNTZENIUS, F. Some Problems for Conditionalization and Reflection. Journal of

### formal-belief#pt.p265
**文**：Philosophy, v. 100, p. 356-371, 2003. BOSTROM, N. Sleeping Beauty and Self-Location: a Hybrid Model. Synthese, v.

### formal-belief#pt.p266
**文**：157, p. 59-78, 2007. BOUTILIER, B. Iterated Revision and Minimal Change of Conditional Beliefs. Journal

### formal-belief#pt.p267
**文**：of Philosophical Logic, v. 25, p. 263-305, 1996. BRADLEY, D. Four Problems about Self-Locating Belief. Philosophical Review, v.

### formal-belief#pt.p268
**文**：121, p. 149-177, 2012. BRÖSSEL, P.; ANNA-MARIA, E.; FRANZ, H. Evidential Support and Instrumental

### formal-belief#pt.p269
**文**：Rationality. Philosophy and Phenomenological Research, v. 87, p. 279- 300, 2013. BRIGGS, R. Distorted Reflection. Philosophical Review, v. 118, p. 59-85, 2009a. BRIGGS, R. The Big Bad Bug Bites Anti-Realists About Chance. Synthese, 167:

### formal-belief#pt.p270
**文**：81–92. 2009b), BUCHAK, L. Risk and Rationality. Oxford: Oxford University Press, 2014. CARNAP, R. Logical Foundations of Probability. 2. ed. Chicago: University of

### formal-belief#pt.p271
**文**：Chicago Press, 1962. CHRISTENSEN, D. Dutch-Book Arguments Depragmatized: Epistemic Consistency

### formal-belief#pt.p272
**文**：for Partial Believers. Journal of Philosophy, v. 93, p. 450-479, 1996. CHRISTENSEN, D. Putting Logic in Its Place. Formal Constraints on Rational

### formal-belief#pt.p273
**文**：Belief. Oxford: Oxford University Press, 2004. COX, R. T. Probability, Frequency, and Reasonable Expectation. American Journal

### formal-belief#pt.p274
**文**：of Physics, v. 14, p. 1-13, 1946. DARWICHE, A.; PEARL, J. On the Logic of Iterated Belief Revision. Artificial

### formal-belief#pt.p275
**文**：Intelligence, v. 89, p. 1-29, 1997. DEMPSTER, A. P. A Generalization of Bayesian Inference. Journal of the Royal

### formal-belief#pt.p276
**文**：Statistical Society (Series B, Methodological), v. 30, p. 205-247, 1968.

### formal-belief#pt.p277
**文**：DUBOIS, D.; PRADE, H. Possibility Theory, An Approach to Computerized

### formal-belief#pt.p278
**文**：Processing of Uncertainty. New York: Plenum, 1988. DUBOIS, D.; PRADE, H. Accepted Beliefs, Revision, and Bipolarity in the Possibilistic

### formal-belief#pt.p279
**文**：Framework. In: HUBER, F.; SCHMIDT-PETRI, C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. EASWARAN, K. Bayesianism I: Introduction and Arguments in Favor. Philosophy

### formal-belief#pt.p280
**文**：Compass, v. 6, p. 312-320, 2011a. EASWARAN, K. Bayesianism II: Beliticisms and Applications. Philosophy Compass,

### formal-belief#pt.p281
**文**：v. 6, p. 321-332, 2011b. EASWARAN, K.; FITELSON, B. An Evidentialist Worry About Joyce’s Argument for

### formal-belief#pt.p282
**文**：Probabilism. Dialectica, v. 66, p. 425-433, 2012. EGAN, A. Secondary Qualities and Self-Location. Philosophy and Phenomenological

### formal-belief#pt.p283
**文**：Research, v. 72, p. 97-119, 2006. ÉGRÉ, P.; BARBEROUSSE, A. Borel on the Heap. Erkenntnis, v. 79, p. 1043-1079. ELGA, A. Self-Locating Belief and the Sleeping Beauty Problem. Analysis, v. 60,

### formal-belief#pt.p284
**文**：p. 143-147, 2000. ERIKSSON, L.; HÁJEK, A. What Are Degrees of Belief? Studia Logica, v. 86, p.

### formal-belief#pt.p285
**文**：183-213, 2007. FIELD, H. A Note on Jeffrey Conditionalization. Philosophy of Science, v. 45, p.

### formal-belief#pt.p286
**文**：361-367, 1978. FIELD, H. Vagueness, Partial Belief, and Logic. In: OSTERTAG, G. (ed.). Meanings

### formal-belief#pt.p287
**文**：and Other Things: Essays on Stephen Schiffer. Oxford: Oxford University Press, 2016. FOLEY, R. The Epistemology of Belief and the Epistemology of Degrees of Belief.

### formal-belief#pt.p288
**文**：American Philosophical Quarterly, v. 29, p. 111-121, 1992. FOLEY, R. Belief, Degrees of Belief, and the Lockean Thesis. In: HUBER, F.;

### formal-belief#pt.p289
**文**：SCHMIDT-PETRI, S. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. FRANKISH, K. Mind and Supermind. Cambridge: Cambridge University Press, 2004. FRANKISH, K. Partial Belief and Flat-Out Belief. In: HUBER, F.; SCHMIDT-PETRI,

### formal-belief#pt.p290
**文**：C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. GABBAY, D. M. Theoretical Foundations for Non-Monotonic Reasoning in Expert

### formal-belief#pt.p291
**文**：Systems. In: APT, K. R. (ed.). Logics and Models of Concurrent Systems, NATO ASI Series 13. Berlin: Springer, 1985, p. 439-457. GARBER, D. Old Evidence and Logical Omniscience in Bayesian Confirmation

### formal-belief#pt.p292
**文**：Theory. In: EARMAN, J. (ed.). Testing Scientific Theories (Minnesota Studies in the Philosophy of Science: v. 10). Minneapolis: University of

### formal-belief#pt.p293
**文**：Minnesota Press, 1983, p. 99-131. GÄRDENFORS, P. Knowledge in Flux, Modeling the Dynamics of Epistemic

### formal-belief#pt.p294
**文**：States. Cambridge: MIT Press, 1988. GÄRDENFORS, P.; ROTT, H. Belief Revision. In: GABBAY, D. M.; HOGGER, C. J.;

### formal-belief#pt.p295
**文**：ROBINSON, J. A. (ed.). Epistemic and Temporal Reasoning (Handbook of Logic in Artificial Intelligence and Logic Programming: v. 4). Oxford: Clarendon Press, 35-132. 1995 GIANG, P. H.; PRAKASH P. S. A Qualitative Linear Utility Theory for Spohn’s Theory

### formal-belief#pt.p296
**文**：of Epistemic Beliefs. In: BOUTILIER, C.; GOLDSZMIDT, M. (ed.). Uncertainty in Artificial Intelligence. v. 16. San Francisco: Morgan Kaufmann, 2000, p. 220-229. GLYMOUR, C. Theory and Evidence. Princeton: Princeton University Press. 1980) GREAVES, H.; DAVID, W. Justifying Conditionalization: Conditionalization Maximizes

### formal-belief#pt.p297
**文**：Expected Epistemic Utility. Mind, v. 115, p. 607-632, 2006. GROVE, A. Two Modellings for Theory Change. Journal of Philosophical Logic,

### formal-belief#pt.p298
**文**：v. 17, p. 157-170, 1988. HAENNI, R. Non-Additive Degrees of Belief. In: HUBER, & C. Schmidt-Petri (eds).

### formal-belief#pt.p299
**文**：Degrees of Belief. Dordrecht: Springer, 2009. HAENNI, R.; NORBERT, L. Probabilistic Argumentation Systems: A New Perspective

### formal-belief#pt.p300
**文**：on Dempster-Shafer Theory. International Journal of Intelligent Systems, v. 18, p. 93-106, 2003. HÁJEK, A. Agnosticism Meets Bayesianism. Analysis, v. 58, p. 199-206, 1998. HÁJEK, A. What Conditional Probability Could Not Be. Synthese, v. 137, p. 273-323, 2003. HÁJEK, A. Scotching Dutch Books? Philosophical Perspectives, v. 19, p. 139-151, 2005. HÁJEK, A. Interview on Formal Philosophy. In: HENDRICKS, V. F.; SYMONS, J.

### formal-belief#pt.p301
**文**：(ed.). Masses of Formal Philosophy. Copenhagen: Automatic Press, 2006. HÁJEK, A. Arguments for – or against – Probabilism? British Journal for the

### formal-belief#pt.p302
**文**：Philosophy of Science, v. 59, p. 793-819, 2008 HALPERN, J. Y. Reasoning about Uncertainty. Cambridge: MIT Press, 2003. HALPERN, J. Y. The Role of the Protocol in Anthropic Reasoning. Ergo, v. 2, p. 195-

### formal-belief#pt.p303
**文**：206, 2015. HARPER, W. L. Ramsey Test Conditionals and Iterated Belief Change. In: HARPER,

### formal-belief#pt.p304
**文**：W. L.; HOOKER, C. A. (ed.). Foundations of Probability Theory, Statistical Inference, and Statistical Theories of Science. v. 1. Dordrecht: D. Reidel, 1976, p. 117-135.

### formal-belief#pt.p305
**文**：HANSSON, S. O. A Survey of Non-Prioritized Belief Revision. Erkenntnis, v. 50, p.

### formal-belief#pt.p306
**文**：413-427, 1999. HANSSON, S. O. Interview on Formal Epistemology. In: HENDRICKS, V. F.; SYMONS,

### formal-belief#pt.p307
**文**：J. (ed.). Formal Philosophy. Copenhagen: Automatic Press, 2005. HAWTHORNE, J. The Lockean Thesis and the Logic of Belief. In: HUBER, F.;

### formal-belief#pt.p308
**文**：SCHMIDT-PETRI, C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. HAWTHORNE, J.; BOVENS, L. The Preface, the Lottery, and the Logic of Belief.

### formal-belief#pt.p309
**文**：Mind, v. 108, p. 241-264, 1999. HAWTHORNE, J. Knowledge and Lotteries. Oxford: Oxford University Press, 2004. HEMPEL, C. G. Deductive-Nomological vs. Statistical Explanation. In: FEIGL, H.;

### formal-belief#pt.p310
**文**：MAXWELL, G. (ed.). Scientific Explanation, Space and Time (Minnesota Studies in the Philosophy of Science: volume 3). Minneapolis: University of Minnesota Press, 1962, p. 98-169. HENDRICKS, V. F. Mainstream and Formal Epistemology. New York: Cambridge

### formal-belief#pt.p311
**文**：University Press, 2006. HILD, M.; SPOHN, W. The Measurement of Ranks and the Laws of Iterated Contraction.

### formal-belief#pt.p312
**文**：Artificial Intelligence, v. 172, p. 1195-1218, 2008. HINTIKKA, J. Knowledge and Belief, An Introduction to the Logic of the Two

### formal-belief#pt.p313
**文**：Notions. Ithaca: Cornell University Press, 1961. HUBER, F. Ranking Functions and Rankings on Languages. Artificial Intelligence,

### formal-belief#pt.p314
**文**：v. 170, p. 462-471, 2006. HUBER, F. The Consistency Argument for Ranking Functions. Studia Logica, v.

### formal-belief#pt.p315
**文**：86, p. 299-329, 2007b. HUBER, F. Belief and Degrees of Belief. In: HUBER, F.; SCHMIDT-PETRI, (eds.),

### formal-belief#pt.p316
**文**：Degrees of Belief. Dordrecht: Springer, 2009, p. 1-33. HUBER, F. Belief Revision I: The AGM Theory. Philosophy Compass, v. 8, p. 604-

### formal-belief#pt.p317
**文**：612, 2013a. HUBER, F. Belief Revision II: Ranking Theory. Philosophy Compass, v. 8, p. 613-

### formal-belief#pt.p318
**文**：621, 2013b. HUBER, F. For True Conditionalizers Weisberg’s Paradox is a False Alarm. Symposion,

### formal-belief#pt.p319
**文**：v. 1, p. 111-119, 2014. JEFFREY, R. C. Dracula Meets Wolfman: Acceptance vs. Partial Belief. In: SWAIN,

### formal-belief#pt.p320
**文**：M. (ed.). Induction, Acceptance, and Rational Belief. Dordrecht: D. Reidel, 1970, p. 157-185.

### formal-belief#pt.p321
**文**：JEFFREY, R. C. The Logic of Decision. 2. ed. Chicago: University of Chicago

### formal-belief#pt.p322
**文**：Press, 1983a. JEFFREY, R. C. Bayesianism with a Human Face. In: EARMAN, J. (ed.). Testing

### formal-belief#pt.p323
**文**：Scientific Theories (Minnesota Studies in the Philosophy of Science: volume 10). Minneapolis: University of Minnesota Press, 1983b, p. 133-156. JEFFREY, R. C. Subjective Probability. The Real Thing. Cambridge: Cambridge

### formal-belief#pt.p324
**文**：University Press, 2004. JOYCE, J. M. A Nonpragmatic Vindication of Probabilism. Philosophy of Science,

### formal-belief#pt.p325
**文**：v. 65, p. 575-603, 1998. JOYCE, J. M. The Foundations of Causal Decision Theory. Cambridge: Cambridge

### formal-belief#pt.p326
**文**：University Press, 1999. JOYCE, J. M. Accuracy and Coherence: Prospects for an Alethic Epistemology of

### formal-belief#pt.p327
**文**：Partial Belief. In: HUBER, F.; SCHMIDT-PETRI, C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. KAHNEMAN, D.; SLOVIC, P.; TVERSKY, A. (ed.). Judgment Under Uncertainty:

### formal-belief#pt.p328
**文**：Heuristics and Biases. Cambridge: Cambridge University Press, 1982. KAPLAN, M. Decision Theory as Philosophy. Cambridge: Cambridge University

### formal-belief#pt.p329
**文**：Press, 1996. KNEALE, W. C. Probability and Induction. Oxford: Clarendon Press, 1949. KOLMOGOROV, A. N. Foundations of the Theory of Probability. 2. ed. New York:

### formal-belief#pt.p330
**文**：Chelsea Publishing Company, 1956. KRANTZ, D. H.; LUCE, D. R.; SUPPES, P.; TVERSKY, A. Foundations of

### formal-belief#pt.p331
**文**：Measurement. v. 1. New York: Academic Press, 1971. KRAUS, S.; LEHMANN, D.; MAGIDOR, M. Nonmonotonic Reasoning, Preferential

### formal-belief#pt.p332
**文**：Models, and Cumulative Logics. Artificial Intelligence, v. 40, p. 167-207, 1990. KRIPKE, S. A Puzzle About Belief. In: MARGALIT, A. (ed.). Meaning and Use.

### formal-belief#pt.p333
**文**：Dordrecht: D. Reidel, 1979, p. 239-283. KROEDEL, T. The Lottery Paradox, Epistemic Justification and Permissibility.

### formal-belief#pt.p334
**文**：Analysis, v. 52, p. 57-60, 2012. KVANVIG, J. L. A Belitique of van Fraassen’s Voluntaristic Epistemology,” Synthese,

### formal-belief#pt.p335
**文**：v. 98, p. 325-348, 1994. KYBURG, H. E. Jr. Probability and the Logic of Rational Belief. Middletown:

### formal-belief#pt.p336
**文**：Wesleyan University Press, 1961. KYBURG, H. E. Jr.; TENG, C. M. Uncertain Inference. Cambridge: Cambridge

### formal-belief#pt.p337
**文**：University Press, 2001.

### formal-belief#pt.p338
**文**：LEITGEB, H. Inference on the Low Level: An Investigation into Deduction,

### formal-belief#pt.p339
**文**：Nonmonotonic Reasoning, and the Philosophy of Cognition. Dordrecht: Kluwer, 2004. LEITGEB, H. Reducing Belief Simpliciter to Degrees of Belief. Annals of Pure and

### formal-belief#pt.p340
**文**：Applied Logic, v. 164, p. 1338-1389, 2013. LEITGEB, H. The Stability Thoery of Belief. Philosophical Review, v. 123, p. 131-

### formal-belief#pt.p341
**文**：171, 2014. LEITGEB, H.; PETTIGREW, R. An Objective Justification of Bayesianism I: Measuring

### formal-belief#pt.p342
**文**：Inaccuracy. Philosophy of Science, v. 77, p. 201-235, 2010a. LEITGEB, H.; PETTIGREW, R. An Objective Justification of Bayesianism II: The

### formal-belief#pt.p343
**文**：Consequences of Minimizing Inaccuracy. Philosophy of Science, v. 77, p. 236-272, 2010b. LEVI, I. Gambling With Truth. An Essay on Induction and the Aims of Science.

### formal-belief#pt.p344
**文**：New York: Knopf, 1967a. LEVI, I. Probability Kinematics. British Journal for the Philosophy of Science, v.

### formal-belief#pt.p345
**文**：18, p. 197-209, 1967b. LEVI, I. Dissonance and Consistency according to Shackle and Shafer. PSA:

### formal-belief#pt.p346
**文**：Proceedings of the Biennial Meeting of the Philosophy of Science Association, v. 2, p. 466-477, 1978. LEVI, I. The Enterprise of Knowledge. Cambridge: MIT Press, 1980. LEWIS, D. K. Counterfactuals. Oxford: Blackwell, 1973. LEWIS, D. K. Attitudes De Dicto and De Se. The Philosophical Review, v. 88, p.

### formal-belief#pt.p347
**文**：513-543, 1979. LEWIS, D. K. A Subjectivist’s Guide to Objective Chance. In: JEFFREY, R. C. (ed.).

### formal-belief#pt.p348
**文**：Studies in Inductive Logic and Probability, v. II. Berkeley: University of Berkeley Press, 1980, p. 263-293. LEWIS, D. K. On the Plurality of Worlds. Oxford: Blackwell, 1986. LEWIS, D. K. Why Conditionalize? In: LEWIS, D. Papers in Metaphysics and

### formal-belief#pt.p349
**文**：Epistemology. Cambridge: Cambridge University Press, 1999, p. 403-407. LEWIS, D. K. Sleeping Beauty: Reply to Elga. Analysis, v. 61, p. 171-176, 2001. LIN, H.; KELLY, K. T. Propositional Reasoning that Tracks Probabilistic Reasoning.

### formal-belief#pt.p350
**文**：Journal of Philosophical Logic, v. 41, p. 957-981, 2012. LINDSTRÖM, S.; RABINOWICZ, W. DDL Unlimited: Dynamic Doxastic Logic for

### formal-belief#pt.p351
**文**：Introspective Agents. Erkenntnis, v. 50, p. 353-385, 1999. LOCKE, J. An Essay Concerning Human Understanding. Oxford: Clarendon

### formal-belief#pt.p352
**文**：Press, 1690/1975.

### formal-belief#pt.p353
**文**：MAHER, P. Joyce’s Argument for Probabilism. Philosophy of Science, v. 69, p. 73-

### formal-belief#pt.p354
**文**：81, 2002. MAHER, P. Review of David Christensen, Putting Logic in Its Place. Formal Constraints

### formal-belief#pt.p355
**文**：on Rational Belief. Notre Dame Journal of Formal Logic, v. 47, p. 133- 149, 2006. MAKINSON, D. The Paradox of the Preface. Analysis, v. 25, p. 205-207, 1965. MAKINSON, D. General Theory of Cumulative Inference. In: REINFRANK, M.;

### formal-belief#pt.p356
**文**：KLEER, J. de; GINSBERG, M. L; SANDEWALL, E. (ed.). Non-Monotonic Reasoning (Lecture Notes in Artificial Intelligence: Volume 346). Berlin: Springer, 1989, p. 1-18. MAKINSON, D. General Patterns in Nonmonotonic Reasoning. In: GABBAY, D. M.;

### formal-belief#pt.p357
**文**：HOGGER, C. J.; ROBINSON, J. A. (ed.). Nonmonotonic Reasoning and Uncertain Reasoning (Handbook of Logic in Artificial Intelligence and Logic Programming: Volume 3). Oxford: Clarendon Press, 1994, p. 35-110. MAKINSON, D. Levels of Belief in Nonmonotonic Reasoning. In: HUBER, F.;

### formal-belief#pt.p358
**文**：SCHMIDT-PETRI, C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009. MAKINSON, D.; GÄRDENFORS, P. Relations between the Logic of Theory Change

### formal-belief#pt.p359
**文**：and Nonmonotonic Logic. In: FUHRMANN, A.; MORREAU, M. (ed.). The Logic of Theory Change. Berlin: Springer, 1991, p. 185-205. MEACHAM, C. Sleeping Beauty and the Dynamics of De Se Belief. Philosophical

### formal-belief#pt.p360
**文**：Studies, v. 138, p. 245-269, 2008. MEACHAM, C.; WEISBERG, J. Representation Theorems and the Foundations of

### formal-belief#pt.p361
**文**：Decision Theory. Australasian Journal of Philosophy, v. 89, p. 641-663, 2011. MOSS, S. Epistemology Formalized. Philosophical Review, 122: 1–43. 2013) NAYAK, A. C. Iterated Belief Change Based on Epistemic Entrenchment. Erkenntnis,

### formal-belief#pt.p362
**文**：v. 41, p. 353-390, 1994. NIINILUOTO, I. Novel Facts and Bayesianism. British Journal for the Philosophy

### formal-belief#pt.p363
**文**：of Science, v. 34, p. 375-379, 1983. NINAN, D. De Se Attitudes: Ascription and Communication. Philosophy Compass,

### formal-belief#pt.p364
**文**：v. 5, p. 551-567, 2010. PARIS, J. B. The Uncertain Reasoner’s Companion — A Mathematical Perspective

### formal-belief#pt.p365
**文**：(Cambridge Tracts in Theoretical Computer Science: Volume 39). Cambridge: Cambridge University Press, 1994. PERCIVAL, P. Epistemic Consequentialism. Supplement to the Proceedings of

### formal-belief#pt.p366
**文**：the Aristotelian Society, v. 76, p. 121-151, 2002.

### formal-belief#pt.p367
**文**：PETTIGREW, R. Accuracy and Evidence. Dialectica, v. 67, p. 579-596, 2013. POPPER, K. R. Two Autonomous Axiom Systems for the Calculus of Probabilities.

### formal-belief#pt.p368
**文**：British Journal for the Philosophy of Science, v. 6, 51–57. 1955 RAFFMAN, D. Unruly Words. A Study of Vague Language. Oxford: Oxford

### formal-belief#pt.p369
**文**：University Press, 2014. RAMSEY, F. P. Truth and Probability. 1926. In: RAMSEY, F. P. The Foundations of

### formal-belief#pt.p370
**文**：Mathematics and Other Logical Essay. New York: Harcourt, Brace and Company, 1931, p. 156-198. RÉNYI, A. On a New Axiomatic System for Probability. Acta Mathematica Academiae

### formal-belief#pt.p371
**文**：Scientiarum Hungaricae, v. 6,285–335. 1955 RÉNYI, A. Foundations of Probability. San Francisco: Holden-Day, 1970. ROTT, H. Change, Choice, and Inference, A Study of Belief Revision and

### formal-belief#pt.p372
**文**：Nonmonotonic Reasoning. Oxford: Oxford University Press, 2001. ROTT, H. Degrees All the Way Down: Beliefs, Non-Beliefs, Disbeliefs. In: Huber, F.;

### formal-belief#pt.p373
**文**：SCHMIDT-PETRI, C. (ed.). Degrees of Belief. Dordrecht: Springer, 2009a.


---

## 通读判定（2026-12-24，agent:pt2-b）

- 段数：373（对齐 0 行）
- 结论：**query**
- 明细：`eval/issues/pt-sif-ufpel-15540213__formal-belief.tsv`（36 条：structure 2、typo 21、person 3、citation 3、translation 3、residue 1、punctuation 2、omission 1）
- 实质发现：正文三节（1–3.5）完整；段数高于英文正文 167，系页断句、脚注外置与公式拆行。最重：①AGM/KLM 公式中 α/β/γ/φ/ψ 全被抽成「ᵯ」（p219–p258），公式不可判读；②参考文献表止于 Rott 2009a，Rott 2009b–Zadeh 约 26 条全缺；③8 处脚注按页底插入正文切断句子，注 114 与标记相隔 5 段；另排秩函数 ϱ 作「ᵱ/ᵰ」、集合差作「W ⃥ A」。英文本致谢与 Related Entries 等附录未收（SIF 惯例）。
