<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-17420071__fitch-paradox", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "fitch-paradox", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Paradoxo da Cognoscibilidade de Fitch

(I) Paradoxo da Cognoscibilidade de Fitch1

Título Original: Fitch’s Paradox of Knowability

Autores: Berit Brogaard e Joe Salerno

Tradução: Alan R. Antezana Revisão: Daniel Alves da Silva Lopes Diniz

O paradoxo da cognoscibilidade de Fitch (também conhecido como o paradoxo da cog- noscibilidade ou paradoxo Church–Fitch) concerne qualquer teoria comprometida com a tese de que todas as verdades podem ser conhecidas. Exemplos históricos de tais teorias incluem possivelmente o antirrealismo semântico de Michael Dummett (a tese de que toda verdade é verificável); o construtivismo matemático (a tese de que a verdade de uma fórmula matemá- tica depende dos construtos mentais que matemáticos usam para demonstrar esta fórmula); o realismo interno de Hilary Putnam (a tese de que a verdade é aquilo em que acreditaríamos em circunstâncias epistêmicas ideais); a teoria pragmática da verdade de Charles Sanders Peirce (de que a verdade é aquilo com que concordaríamos no limite da investigação); o po- sitivismo lógico (a visão de que significado é dado por condições de verificação); o idealismo transcendental de Kant (isto é, que todo o conhecimento é conhecimento de aparências); e o idealismo de George Berkeley (isto é, ser é ser perceptível).

O conceito em vigor da noção de “cognoscibilidade” permanece difícil de definir, mas deve estar entre identificar, de forma não-informativa, a verdade com o que Deus saberia,

1BROGAARD, Berit; SALERNO, Joe, “Fitch’s Paradox of Knowability”, In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy (Fall 2019 Edition). Stanford, CA: The Metaphysics Research Lab, 2019. Disponível em: <https://plato.stanford.edu/archives/fall2019/entries/fitch-paradox/>. A seguir está a tradução da entrada sobre o Paradoxo da Cognoscibilidade de Fitch de Berit Brogaard e Joe Salerno na Stanford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em <https://plato.stanford.edu/archives/fall2019/entries/fitch-paradox/>. Esta versão traduzida pode diferir da versão atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está localizada em <https://plato.stanford.edu/entries/fitch-paradox/>. Agradecemos ao Prof. Dr. Edward N. Zalta pela permissão para traduzir e publicar esta entrada.

e ingenuamente identificar a verdade com o que humanos atualmente sabem. Identificar a verdade com o que Deus sabe não melhora a inteligibilidade do conceito; e identificá-la com o que humanos atualmente sabem falha em apreciar a objetividade e o potencial de desco- brimento da verdade. O caminho do meio, que podemos chamar de antirrealismo moderado, pode ser situado logicamente em algum lugar próximo ao princípio da cognoscibilidade:

∀𝑝(𝑝→3𝐾𝑝), (Princípio K)

que diz formalmente que, para todas as proposições 𝑝, se 𝑝, então é possível saber que 𝑝.

O grande problema para o meio-termo é o paradoxo de Fitch. Ele é a prova que mostra (em uma lógica modal normal acrescida de um operador de cognoscibilidade) que, se “todas as verdades podem ser conhecidas”, então “todas as verdades são conhecidas”.

∀𝑝(𝑝→3𝐾𝑝) ⊢∀𝑝(𝑝→𝐾𝑝) (Paradoxo K)

Desse modo, a prova realiza a parte interessante do trabalho de fazer o antirrealismo mode- rado colapsar em idealismo ingênuo.

Qual é o paradoxo? Timothy Williamson (2000b) afirma que o paradoxo da cognosci- bilidade não é um paradoxo, mas um “vexame”—um vexame para várias formas de antir- realismo que negligenciaram por tanto tempo um contraexemplo simples. Ele nota que é “uma afronta” a várias teorias filosóficas, mas não ao senso comum. Outros discordam. O paradoxo não é que a prova de Fitch é uma ameaça imediata ao meio-termo, mas sim que a prova de Fitch, empregando recursos modais e epistêmicos mínimos, faz o meio-termo colapsar na visão ingênua. O paradoxo, como articulado em Kvanvig (2006) e Brogaard & Salerno (2008), é que o antirrealismo moderado não parece ser exprimível como uma tese distinta, logicamente mais fraca que o idealismo ingênuo. Isso é interessante e problemático independentemente da atitude de alguém, favorável ou contrária ao antirrealismo moderado.

1. Breve Histórico

A literatura sobre o paradoxo da cognoscibilidade emerge em resposta a uma prova publicada pela primeira vez por Frederic Fitch em seu artigo de 1963 intitulado “A Logical Analysis of Some Value Concepts” (“uma análise lógica de alguns conceitos de valor”). O Teorema 5, como assim foi chamado, ameaça colapsar diversas diferenças modais e epis-

têmicas. Seja ignorância a falha em conhecer alguma verdade. Então o Teorema 5 colapsa um comprometimento com a ignorância contingente em comprometimento com a ignorân- cia necessária. Isso porque mostra que a existência de verdades de fato desconhecidas acarreta a existência de verdades necessariamente desconhecidas. Formalmente,

∃𝑝(𝑝∧¬𝐾𝑝) ⊢∃𝑝(𝑝∧¬3𝐾𝑝). (Teorema 5)

A conversa do Teorema 5 é trivial (uma vez que verdade implica possibilidade), então Fitch dedica a maior parte do tempo a apagar quaisquer diferenças lógicas entre a existência de ignorância contingente e a existência de incognoscibilidade necessária.

É todavia a contrapositiva do Teorema 5 que é geralmente referida como o paradoxo:

∀𝑝(𝑝→3𝐾𝑝) ⊢∀𝑝(𝑝→𝐾𝑝). (Paradoxo K)

Ela nos diz que, se qualquer verdade pode ser conhecida, então segue-se que toda verdade é, de fato, conhecida.

A primeira versão da prova foi transmitida a Fitch por um parecerista anônimo em 1945. Em 2005, nós descobrimos que Alonzo Church foi esse parecerista (Salerno 2009b). Seus relatórios foram publicados em sua totalidade em Church (2009). Fitch aparentemente não considerou o resultado como paradoxal. Ele publicou a prova em 1963 para evitar um tipo de “falácia condicional” que ameaçava o seu desejo bem informado de uma análise de valor. A análise diz, a grosso modo, que 𝑥tem valor para 𝑠somente se há uma verdade 𝑝tal que, se 𝑠soubesse que 𝑝, então 𝑠desejaria 𝑥. A existência de verdades incognoscíveis explica, em última instância, por que ele restringe as variáveis proposicionais a proposições cognoscíveis. É porque uma verdade incognoscível permite um antecedente impossível no contrafactual de Fitch, e então trivializa a análise. Uma vez que a teoria do valor de Fitch não é o contexto em que o paradoxo é amplamente discutido, não o discutiremos mais aqui.

Redescoberto em Hart e McGinn (1976) e Hart (1979), o resultado foi tomado como uma refutação do verificacionismo, a postura de que todas as asserções com significado (e, portanto, todas as verdades) são verificáveis. Afinal, se alguém aceita o princípio da cognos- cibilidade ∀𝑝(𝑝→3𝐾𝑝), também está comprometido com a asserção absurda de que todas as verdades são conhecidas. Mackie (1980) e Routley (1981), entre outros daquele período, apontam dificuldades com essa posição geral, mas, em última instância, aceitam que o resultado de Fitch é uma refutação da posição de que todas as verdades são cognos-

cíveis, e que várias formas de verificacionismo são ameaçadas por motivos relacionados. Desde o início da década de oitenta, todavia, tem havido um esforço considerável para ana- lisar a prova como uma prova paradoxal. Por que, afinal, uma teoria epistêmica da verdade colapsaria o conhecimento possível no conhecimento atual? Intuitivamente, que a verdade deva ser entendida em termos das capacidades epistêmicas de agentes não oniscientes é uma posição ao menos coerente—uma posição distinta de, e mais plausível que, a tese de que todas as verdades são conhecidas. Além do mais, tem-se estranhado que formas sofis- ticadas da teoria epistêmica da verdade sejam vítimas de uma dedução tão breve. Logo, a prova de Church–Fitch veio a se tornar conhecida como o paradoxo da cognoscibilidade.

2. O Paradoxo da Cognoscibilidade

O raciocínio de Fitch envolve quantificação sobre sentenças. Nossas variáveis proposi- cionais 𝑝e 𝑞terão sentenças declarativas como substitutas. Seja 𝐾o operador epistêmico “é sabido por alguém em algum instante que”. Seja 3 o operador modal “é possível que”.

Suponha que o princípio da cognoscibilidade (KP)—que todas as verdades são cognos- cíveis por alguém em algum momento:

∀𝑝(𝑝→3𝐾𝑝). (KP)

E suponha que, coletivamente, não somos oniscientes, e que há uma verdade que não é conhecida.

∃𝑝(𝑝∧¬𝐾𝑝). (NonO)

Se essa asserção existencial é verdadeira, então uma instância dela também é:

𝑝∧¬𝐾𝑝. (1)

Agora considere a instância de KP substituindo a variável 𝑝em KP pela linha 1:

(𝑝∧¬𝐾𝑝) →3𝐾(𝑝∧¬𝐾𝑝). (2)

Segue de forma trivial que é possível saber a conjunção expressa na linha 1:

3𝐾(𝑝∧¬𝐾𝑝) (3)

Todavia, pode ser mostrado de forma independente que é impossível conhecer essa conjun- ção. Portanto, a linha 3 é falsa.

O resultado independente pressupõe dois princípios epistêmicos muito modestos: pri- meiramente, conhecer uma conjunção implica conhecer cada um dos conjuntos; em segundo lugar, conhecimento implica verdade. Respectivamente,

𝐾(𝑝∧𝑞) ⊢𝐾𝑝∧𝐾𝑞 (A)

𝐾𝑝⊢𝑝 (B)

São também pressupostos dois modestos princípios modais: primeiro, que todos os teore- mas são necessários; segundo, que necessariamente ¬𝑝implica que 𝑝é impossível. Res- pectivamente,

Se ⊢𝑝, então ⊢2𝑝. (C)

Se 2¬𝑝, então ¬3𝑝. (D)

Considere o resultado independente:

𝐾(𝑝∧¬𝐾𝑝) hipótese [para redução ao absurdo] (4)

𝐾𝑝∧𝐾¬𝐾𝑝 de 4, por (A) (5)

𝐾𝑝∧¬𝐾𝑝 de 5, aplicando (B) à direita (6)

¬𝐾(𝑝∧¬𝐾𝑝) de 4–6, por redução ao absurdo, descarregando a assunção 4 (7)

2¬𝐾(𝑝∧¬𝐾𝑝) de 7, por (C) (8)

¬3𝐾(𝑝∧¬𝐾𝑝) de 8, por (D) (9)

A linha 9 contradiz a linha 3, então uma contradição é consequência de (KP) e (NonO). A adepta da posição de que todas as verdades são cognoscíveis deve negar que somos não- oniscientes:

¬∃𝑝(𝑝∧¬𝐾𝑝). (10)

E segue-se disso que todas as verdades são conhecidas:

∀𝑝(𝑝→¬𝐾𝑝). (11)

A aliada da visão de que todas as verdades são cognoscíveis (por alguém em algum mo- mento) é forçada a admitir, de modo absurdo, que toda verdade é conhecida (por alguém em algum momento).

3. Revisões Lógicas

Nesta seção, inspecionamos a viabilidade de admitir o raciocínio de Fitch como inválido. Estaria o raciocínio epistêmico de Fitch em ordem? A lógica da cognoscibilidade é a lógica clássica? Ou mais diretamente: o princípio da cognoscibilidade carrega em si considerações especiais que justifiquem a revisão da lógica clássica? Se sim, essa revisão lógica invalida o raciocínio de Fitch? Se o raciocínio é inválido, existem paradoxos próximos que ameaçam o princípio da cognoscibilidade sem violar os padrões lógicos de maior relevância?

3.1 Revisão Epistêmica

O problema com o raciocínio de Fitch não é com nenhuma das inferências epistêmi- cas A ou B. Embora algumas pessoas tenham argumentado que conhecer uma conjunção não implica conhecer cada um dos argumentos da conjunção (Nozick 1981), Williamson (1993) e Jago (2010) mostraram que versões do paradoxo não demandam a suposição desta distributividade. E perguntas sobre a factividade de 𝐾podem ser neutralizadas de forma rápida, uma vez que paradoxos relacionados emergem substituindo o operador factivo “É sabido que” por um operador não-factivo, tal como “Acredita-se racionalmente que” (Mackie 1980:92; Edgington 1985:558–559; Tennant 1997:252–259; Wright 2000:357).

Aparecem em vários artigos discussões profundas e interessantes sobre operadores epistêmicos e/ou análogos temporais no contexto do paradoxo de Fitch. Burgess (2009) considera análogos temporais. Van Benthem (2004; 2009), van Ditmarsh et al. (2012), Berto et al. (em fase de publicação) e Holliday (2018) exploram o problema em estruturas epistê- micas dinâmicas. Palczewski (2007), Kelp and Pritchard (2009), Chase et al. (2018), e Hey- len (no prelo) consideram noções não-factivas de conhecimento e cognoscibilidade. Linsky (2009), Paseau (2008), Jago (2010), Carrara et al. (2011), e Rosenblatt (2014) debatem a viabilidade de conhecimento sobre tipos.

3.2 Revisão Intuicionista

Williamson (1982) argumenta que a prova de Fitch não é uma refutação do antirrealismo, mas um motivo para que a antirrealista aceite a lógica intuicionista. A lógica intuicionista não valida a eliminação da dupla negação, graças a uma leitura verificacionista (ou construtivista) da negação e da quantificação existencial:

¬¬𝑝⊢𝑝,

nem a seguinte regra de troca de quantificadores:

¬∀𝑥𝑃[𝑥] ⊢∃𝑥¬𝑃[𝑥].

Sem a eliminação da dupla negação, não é possível derivar a conclusão de Fitch de que “todas as verdades são conhecidas” (linha 11) de “não há uma verdade que é incognoscível” (linha 10). Considere a linha 10,

¬∃𝑝(𝑝∧¬𝐾𝑝).

Disso podemos derivar de forma intuicionista

∀𝑝¬(𝑝∧¬𝐾𝑝).

Note, todavia, que, sem a eliminação da dupla negação,

¬(𝑝∧¬𝐾𝑝)

não acarreta

𝑝→𝐾𝑝.

Suponha

¬(𝑝∧¬𝐾𝑝),

e suponha 𝑝para a introdução de um condicional. E suponha ¬𝐾𝑝, por redução ao absurdo. Nós podemos fazer a conjunção de 𝑝com ¬𝐾𝑝para obter

𝑝∧¬𝐾𝑝.

Isso contradiz a nossa primeira hipótese. Então, por redução, ¬¬𝐾𝑝. Sem a eliminação da dupla negação, não podemos concluir 𝐾𝑝, e, dessa forma, não podemos introduzir o condicional

𝑝→𝐾𝑝.

A intuicionista, todavia, está comprometida, pela introdução do condicional, com

𝑝→¬¬𝐾𝑝.

Existe algum debate sobre se esta consequência é suficientemente problemática, mas a antirrealista intuicionista se consola com o fato de que não está comprometida com a asser- ção absurda de que todas as verdades são conhecidas. Aparecem em Murzi (2010; 2012), Murzi et al. (2009), e Zardini (2015) discussões muito interessantes sobre as esperanças e os sonhos do antirrealismo intuicionista neste contexto.

3.3 Problemas para a Revisão Intuicionista

Uma vez que o raciocínio de Fitch é intuicionisticamente válido por meio da linha 10, a an- tirrealista intuicionista deve aceitar que nenhuma verdade é desconhecida: ¬∃𝑝(𝑝→𝐾𝑝). Isso pode ser prejudicial o bastante, porque a antirrealista parece não poder dar credência ao truísmo de que nós não somos oniscientes (nem individualmente, nem coletivamente). Williamson responde que a antirrealista intuicionista pode expressar naturalmente a nossa não-onisciência como “nem todas as verdades são conhecidas”:

¬∀𝑝(𝑝→𝐾𝑝). (12)

Esta asserção é classicamente, mas não intuicionisticamente, equivalente à tese de não- onisciência:

∃𝑝(𝑝∧¬𝐾𝑝).

Isso ocorre porque, na lógica intuicionista, a regra de troca de quantificadores, ¬∀𝑥𝑃[𝑥] ⊢ ∃𝑥¬𝑃[𝑥], não é válida de forma irrestrita. É relevante destacar que a expressão de não- onisciência na linha 12, ¬∀𝑝(𝑝→𝐾𝑝), é inconsistente somente de forma clássica (e não de forma intuicionista) com a linha 10, ¬∃𝑝(𝑝∧¬𝐾𝑝). Então a intuicionista antirrealista pode dar expressão consistentemente ao truísmo de que nós não somos oniscientes (com a linha 12), ao passo em que aceita a consequência intuicionista derivada na linha 10. Com

efeito, a antirrealista admite tanto que nenhuma verdade é desconhecida, quanto que nem todas as verdades são conhecidas. A satisfatibilidade dessa asserção em termos intuicio- nistas é demonstrada por Williamson (1988, 1992).

3.4 A indecidibilidade do Paradoxo da Cognoscibilidade

Um problema mais profundo pode persistir para a intuicionista antirrealista. O paradoxo de Fitch se situa na suposição de que existem verdades desconhecidas. Mas considere a suposição intuicionisticamente mais fraca de que existem asserções não decididas, isto é, que alguma 𝑝, tal que 𝑝é desconhecida e ¬𝑝é desconhecida. Formalmente,

∃𝑝(¬𝐾𝑝∧¬𝐾¬𝑝). (Und)

Se (Und) é verdadeiro, então também é verdadeira uma instância sua:

¬𝐾𝑝∧¬𝐾¬𝑝. (i)

E note que a conclusão intuicionisticamente aceitável na linha 10, ¬∃𝑝(𝑝∧¬𝐾𝑝), é intui- cionisticamente equivalente à asserção universal:

∀𝑝(¬𝐾𝑝→¬𝑝). (ii)

Derivando ¬𝐾𝑝→¬𝑝e ¬𝐾¬𝑝→¬¬𝑝de (ii), e aplicando os dois operandos da conjunção (i), respectivamente, nos dá a contradição ¬𝑝∧¬¬𝑝. A antirrealista intuicionista é forçada a admitir que não há constatações não decididas:

¬∃𝑝(¬𝐾𝑝∧¬𝐾¬𝑝). (iii)

O argumento acima é dado por Percival (1990:185). Uma vez que é intuicionisticamente aceitável, ele tem a intenção de mostrar que a antirrealista intuicionista ainda está em apuros.

Em resposta, a antirrealista pode novamente utilizar a estratégia de Williamson para revisar a lógica e reconstruir uma expressão do truísmo epistêmico. Aceite apenas as con- sequências intuicionistas de KP (neste caso, de que não há asserções não decididas), e dê expressão ao truísmo sobre indecidibilidade ao afirmar que nem todas as asserções são

decididas:

¬∀𝑝(𝐾𝑝∨𝐾¬𝑝). (iv)

A reinterpretação da intuição de indecidibilidade na linha (iv) nos dá uma asserção que é clas- sicamente, mas não intuicionisticamente, equivalente a (Und). E, dessa forma, é somente classicamente, e não intuicionisticamente, inconsistente com a inferência na linha (iii).

Paradoxos correlatos sobre a indecidibilidade da cognoscibilidade são discutidos em Wright (1987: 311), Williamson (1988: 426) e Brogaard e Salerno (2002: 146–148). Os paradoxos da indecidibilidade dão à antirrealista motivos adicionais para revisar a lógica clássica em favor da lógica intuicionista. Acompanhados de uma reinterpretação de nossas modestas intuições epistêmicas, o espaço lógico para o antirrealismo é retomado.

O que tudo isso sugere é que o antirrealismo intuicionista é coerente. Mas essa abor- dagem tem a motivação correta? Seria ad hoc a revisão da lógica clássica, ou a engenhosa reinterpretação de nossas intuições epistêmicas?

O suposto direito da antirrealista de abrir mão da lógica clássica em favor da lógica in- tuicionista tem sido defendido de forma independente. O argumento remonta a Dummett (1976, e alhures). Interpretações mais recentes do argumento antirrealista pela revisão ló- gica aparecem em Wright (1992: Chp. 2), Tennant (1997: Chp. 7), e Salerno (2000). Os detalhes sobre, e o sucesso ou fracasso dos argumentos pela revisão lógica são assunto para outro momento. Por enquanto, é suficiente indicar que a ameaça do paradoxo de Fitch não é a única motivação para a antirrealista favorecer uma lógica não-clássica.

E a reinterpretação de nossas intuições epistêmicas? Seria ela bem justificada? De acordo com Kvanvig (1995), ela não é. Por que pensaríamos que os tratamentos intuicio- nistas da não onisciência e da indecidibilidade são melhores do que os nossos tratamentos iniciais do senso comum? E como a antirrealista deve explicar a aparente trivialidade desses tratamentos do senso comum? Essas questões não foram respondidas.

Além disso, algumas das consequências intuicionistas de KP são por vezes considera- das suficientemente ruins. Ainda que “não há verdades incognoscíveis” ou “não há asser- ções indecidíveis” sejam intuicionisticamente toleráveis, o seguinte não parece ser o mesmo: “se 𝑝é desconhecida, então ¬𝑝”. Formalmente, ¬𝐾𝑝→¬𝑝. Esta asserção segue-se in- tuicionisticamente de 𝑝→¬¬𝐾𝑝, que nós já estabelecemos como uma consequência intuicionista de KP. Mas ¬𝐾𝑝→¬𝑝parece ser falsa no discurso empírico. Por que o fato de que ninguém nunca saberá que 𝑝ser suficiente para a falsidade de 𝑝? Veja Percival (1990) e Williamson (1988) para discussões adicionais sobre esse problema, e sobre proble-

mas relacionados, em torno da aplicação do antirrealismo intuicionista ao discurso empírico. DeVidi e Solomon (2001) discordam. Eles argumentam que as consequências intuicionistas não são inaceitáveis para alguém interessado em uma teoria epistêmica da verdade. De fato, elas são centrais para uma teoria epistêmica da verdade.

Por estes motivos, um apelo à lógica intuicionista por si próprio é geralmente encarado como insatisfatório em lidar com o paradoxo da cognoscibilidade. Exceções incluem Bermü- dez (2009), Dummett (2009), Rasmussen (2009) e Maffezioli, Naibo & Negri (2013).

3.5 Revisão Paraconsistente

Outro desafio à lógica do paradoxo de Fitch é mencionado em Routley (1981) e defen- dido por Beall (2000): a ideia de que a lógica correta da cognoscibilidade é paraconsistente. Em uma lógica paraconsistente, contradições não trivializam a teoria, porque elas não “ex- plodem”. Isto é, em uma lógica paraconsistente, a inferência de 𝑝∧¬𝑝para uma conclusão arbitrária 𝑟não é válida. Desta forma, algumas contradições são permitidas e consideradas possíveis.

Beall afirma que (1) a prova de Fitch assume a suposição de que, para todas as sen- tenças 𝑝, a contradição 𝐾𝑝∧¬𝐾𝑝é impossível e que (2) temos evidência independente para pensar que 𝐾𝑝∧¬𝐾𝑝, para algum 𝑝. A evidência independente jaz no paradoxo do agente cognoscente (que não deve ser confundido com o paradoxo da cognoscibilidade). A versão relevante do paradoxo do agente cognoscente pode ser demonstrada ao considerar a seguinte sentença autorreferencial:

𝑘é desconhecida. (k)

Assuma pelo argumento que 𝑘é conhecida. Então, assumindo que conhecimento implique verdade, 𝑘é verdadeira; mas 𝑘afirma que 𝑘é desconhecida. Então 𝑘é desconhecida. Consequentemente, 𝑘tanto é conhecida quanto desconhecida. Mas, desse modo, a nossa suposição (de que 𝑘é conhecida) é falsa, e de maneira demonstrável. E, dado que uma falsidade demonstrada é sabidamente falsa, segue que é conhecido que 𝑘é desconhecida. Isso é afirmar que é conhecido que 𝑘. Mas já mostramos que, se é conhecido que 𝑘, então 𝑘 é tanto conhecida quanto desconhecida. Então está demonstrado que 𝑘é tanto conhecida quanto desconhecida. É demonstravelmente o caso que a descrição completa do nosso conhecimento inclui tanto 𝐾𝑘quanto ¬𝐾𝑘. Esse é o paradoxo do agente cognoscente.

Beall sugere que o paradoxo nos dá alguma evidência independente para pensar que 𝐾𝑝∧¬𝐾𝑝, para algum 𝑝, tal que a descrição completa do conhecimento humano tem a propriedade interessante de ser inconsistente. Com uma lógica paraconsistente, poder-se- ia aceitá-lo sem incorrer em trivialidade. E dessa forma é sugerido que se tome o caminho da paraconsistência e se aceite 𝐾𝑝∧¬𝐾𝑝como uma consequência real do princípio da cognoscibilidade. Beall conclui afirmando que o raciocínio de Fitch, sem uma devida resposta ao agente cognoscente, é ineficaz contra o princípio da cognoscibilidade, uma vez que o raciocínio de Fitch supostamente depende da suposição de que, para todo 𝑝, é impossível que 𝐾𝑝∧¬𝐾𝑝.

Note que a nossa apresentação do raciocínio de Fitch não faz menção explícita à su- posição de que 𝐾𝑝∧¬𝐾𝑝é impossível. Então aqui tentamos indicar exatamente onde o raciocínio de Fitch falha na abordagem acima. Afirma-se na linha 9 (na primeira seção deste verbete) que 𝐾(𝑝∧¬𝐾𝑝) é impossível. É claro que 𝐾(𝑝∧¬𝐾𝑝) implica a contradi- ção 𝐾𝑝∧¬𝐾𝑝. Dessa forma, se o raciocínio é que 𝐾(𝑝∧¬𝐾𝑝) é impossível porque contradições são impossíveis, então Beall estaria atacando diretamente o argumento aqui apresentado. Note, todavia, que há uma diferença sutil no argumento, que segue da se- guinte forma. 𝐾(𝑝∧¬𝐾𝑝) implica a contradição 𝐾𝑝∧¬𝐾𝑝. Então, por redução ao absurdo, 𝐾(𝑝∧¬𝐾𝑝) é falso. Por necessitação, segue que 𝐾(𝑝∧¬𝐾𝑝) é necessari- amente falso. A depender da lógica paraconsistente, a paraconsistentista pode objetar ao uso de reductio, ou pode objetar a outras inferências. A afirmação de que 𝐾(𝑝∧¬𝐾𝑝) é impossível (na linha 9) é inferida dessa afirmação de que 𝐾(𝑝∧¬𝐾𝑝) é necessariamente falsa. Isso pode preocupar a paraconsistentista. Pela ótica de alguém convivendo com con- tradições, pode não se seguir que uma asserção inconsistente é impossível mesmo que seja necessariamente falsa. Afinal, nessa abordagem uma asserção necessariamente falsa pode ser tanto verdadeira quanto falsa em algum mundo, caso em que a asserção é tanto necessariamente falsa quanto possível. Se isto estiver correto, então a inferência de 2¬𝑝 para ¬3𝑝tem contraexemplos e não pode ser empregada para inferir ¬3𝐾(𝑝∧¬𝐾𝑝) de 2¬𝐾(𝑝∧¬𝐾𝑝).

Os insights de Beall dependem de uma série de coisas: (1) a força da evidência indepen- dente para contradições epistêmicas verdadeiras; (2) a adequação das resoluções propostas ao paradoxo do agente cognoscente, (3) a dúvida sobre se o raciocínio de Fitch é ineficaz sem uma solução ao agente cognoscente, e (4) uma interpretação para 2 e 3 que invalida a inferência relevante (de 2¬𝑝para ¬3𝑝) enquanto permanece fiel ao papel desempenhado

por 3 no princípio da cognoscibilidade. Nós deixamos esses problemas para um debate pos- terior; mas compare a Wansing (2002), onde uma lógica modal construtiva paraconsistente com uma negação forte é proposta para bloquear o paradoxo.

Desenvolvimentos mais recentes da abordagem paraconsistentes aparecem em Beall (2009) e Priest (2009).

4. Restrições Semânticas

O restante das propostas são estratégias de restrição. Elas reinterpretam KP restrin- gindo o seu quantificador universal. Na prática, as estratégias de restrição invalidam o ra- ciocínio de Fitch ao proibir as instâncias de KP que levam ao paradoxo. Nesta seção, nós examinamos as razões semânticas para restringir o quantificador universal em KP.

4.1 Situações e Operações Rígidas

Edgington (1985) oferece um diagnóstico situacional do paradoxo de Fitch. Ela afirma que o problema jaz no fracasso em distinguir entre “saber em uma situação que 𝑝” e “saber que 𝑝é o caso em uma situação”. No último caso, a situação é (ao menos parcialmente) aquela sobre a qual é o conhecimento. No caso anterior, a situação é aquela em que o conhecimento é entretido. Por exemplo, eu poderia saber na minha situação atual que eu estaria sofrendo em uma situação contrafactual onde meu dente é arrancado. Notavelmente, a situação em que o conhecimento é entretido pode ser diferente da situação que é tema do conhecimento. Em uma situação em que meu dente não é arrancado, eu posso saber coisas que são sobre uma situação em que meu dente é puxado.

O que são situações? O exemplo acima parece sugerir que situações são mundos. Si- tuações, todavia, podem ser menos completas que mundos; isto é, elas não precisam ter valores de verdade fixados para asserções que são irrelevantes para o contexto. Considere um exemplo por Linstöm: eu posso saber em uma dada situação perceptual 𝑠que João (um dos participantes de um jogo de cartas) tem a melhor mão e que nenhum dos outros participantes sabe disso. Neste caso, meu conhecimento é de uma situação 𝑠∗, o jogo de cartas, mas meu conhecimento é adquirido em uma diferente situação 𝑠, minha situação per- ceptual. A situação 𝑠∗não somente é determinada, mas a informação relevante é limitada pelo contexto do jogo de cartas. E 𝑠é fixada e limitada pelo contexto da situação percep- tual. Edgington prefere falar de situações em vez de mundos, porque o conhecimento de

situações não-atuais, diferentemente do conhecimento de mundos não-atuais, não requer conhecimento com uma quantidade infinita de detalhes.

Explicitando a distinção da teoria da situação entre “saber em” e “saber sobre”, nós po- demos reinterpretar o princípio da cognoscibilidade: para cada asserção 𝑝e situação 𝑠, se 𝑝 é verdadeiro em 𝑠então existe uma situação 𝑠∗em que é sabido que 𝑝é verdadeiro em 𝑠. Edgington requer da cognoscibilidade uma tese menos geral: se 𝑝é verdadeiro em uma situação atual 𝑠, então existe uma situação possível 𝑠∗em que é sabido que 𝑝é verdadeiro em 𝑠. Chame isto de E-cognoscibilidade ou EKP:

𝐴𝑝→3𝐾𝐴𝑝, (EKP)

onde 𝐴é o operador de atualidade que pode ser lido como “em alguma situação atual”, e 3 é o operador de possibilidade que pode ser lido como “em alguma situação possível”.

Como vemos, EKP restringe o princípio da cognoscibilidade para verdades atuais, di- zendo que 𝑝é atualmente verdadeiro somente se existe uma situação possível em que é sabido que 𝑝é atualmente verdadeiro.

A sugestão importante é esta. Assim como pode existir conhecimento atual do que é contrafactualmente o caso, pode haver conhecimento contrafactual do que é atualmente o caso. De fato, em vista da prova de Fitch, EKP requer a existência de conhecimento não- atual. Vejamos por quê.

Verdades atuais da forma 𝑝∧¬𝐾𝑝teriam de ser E-cognoscíveis, mas 𝑝∧¬𝐾𝑝não pode ser atualmente conhecido como sendo atualmente o caso. O raciocínio aqui é análogo ao raciocínio de Fitch.

A lição é esta. Visto que, para algum 𝑝, 𝑝∧¬𝐾𝑝é atualmente o caso, E-cognoscibilidade nos compromete a um conhecimento possível de que 𝑝∧¬𝐾𝑝é possivelmente o caso. Uma vez que esse conhecimento não pode ser atual, a E-cognoscibilidade requer conhecimento não atual do que é atualmente o caso. E-cognoscibilidade então nega a seguinte suposição: dada uma asserção 𝑝, se é conhecido que 𝑝em 𝑠, então em 𝑠é sabido que 𝑝. Pela análise de Edgington, é exatamente essa suposição implícita que descarrilha o raciocínio de Fitch. O paradoxo é bloqueado sem ela.

4.2 Problemas para as Situações

Uma vez que o operador de atualidade designa rigidamente as situações, os valores de verdade das asserções da forma 𝐴𝑝não vão variar entre as situações possíveis. “𝐴𝑝” im- plica “em toda situação 𝐴𝑝”. Logo, como Edgington sabe, se 𝐴𝑝então é necessário que 𝐴𝑝. Isso por si mesmo impõe um problema a EKP. A crítica é que a abordagem de Edgington não é suficientemente geral. Qualquer um que endossaria o princípio da cognoscibilidade provavelmente pensaria que ele vale para todas as verdades, e não apenas as verdades necessárias que envolvem o operador de atualidade. EKP parece ser uma tese muito limi- tada que falha na especificação de uma restrição epistêmica sobre a verdade contingente (Williamson 1987a).

Outras críticas emergem quando tentamos afirmar algo informativo sobre o que constitui conhecimento não atual sobre o que atualmente é o caso. Se existe um tal conhecimento não-atual, existe pensamento não atual sobre uma situação atual. Então o pensador não atual de alguma forma tem o conceito de uma situação atual. Mas como é possível para um pensador não atual ter um conceito que é especificamente sobre situações neste mundo atual? Não será suficiente para a pensadora expressar o pensamento “atualmente 𝑝”, uma vez que “atualmente” vai designar rigidamente somente situações em seu próprio mundo. Além disso, uma vez que não existe nenhum elo causal entre o mundo atual 𝑤1 e o mundo não atual relevante 𝑤2, não é claro como um pensamento não atual em 𝑤2 pode ser unica- mente sobre 𝑤1 (Williamson, 1987a: 257-258). Logo, não é claro como pode haver conhe- cimento não atual sobre o que é atualmente o caso.

É claro que o conhecimento atual sobre o não-atual não é melhor em especificar mundos. O problema especial para a pensadora não atual é que o conteúdo do seu pensamento deve ser precisamente o conteúdo que apreendemos quando consideramos a verdade de 𝐴𝑝. Estando no mundo atual, somos capazes de especificar esse mundo de forma a distingui-lo de todos os outros. Quando consideramos a verdade de 𝐴𝑝, nosso contexto fixa o conteúdo de 𝐴especificamente. Então se realmente é 𝐴𝑝que é cognoscível pelo agente cognoscente não atual, então deve ser 𝐴𝑝aquilo que ele apreende—isto é, deve ser o mesmo conceito que nós apreendemos. Como isso é possível é precisamente o problema.

Críticas adicionais, e relacionadas à proposta de Edgington, podem ser encontradas em Wright (1987), Williamson (1987b,2000) e Percival (1991). Desenvolvimentos formais desta proposta, incluindo pontos que tratam de algumas dessas preocupações aparecem em Rabinowicz e Segerberg (1994), Lindström (1997), Rückert (2003), Edgington (2010),

Fara (2010), Proietti e Sandu (2010), e Schlöder (no prelo).

4.3 Falácias Modais e Asserções Não-rígidas

Kvanvig (1995) acusa Fitch de uma falácia modal. A falácia é uma substituição ilícita em um contexto modal. Considere uma falácia modal familiar. Para todas as pessoas 𝑥, existe um mundo possível em que 𝑥não é o inventor das lentes bifocais. Mesmo Benjamin Franklin, o verdadeiro inventor das bifocais, pode não as ter inventado. Logo, existe um mundo possível em que o inventor das bifocais não é o inventor das bifocais. Nós represen- tamos o argumento de maneira formal. Permita que nossos quantificadores quantifiquem sobre pessoas, e seja “𝑖” o designador não-rígido de “o inventor das bifocais”. Considere o argumento:

∀𝑥3¬(𝑥= 𝑖)

Logo,

3¬(𝑖= 𝑖)

Embora qualquer um possa não ter sido o inventor das lentes bifocais, disso não se segue (e de fato é falso) que é possível que o inventor das bifocais não seja idêntico ao inventor das bifocais. Afinal, é necessário que o inventor das bifocais seja o inventor das bifocais.

A lição é que nós não podemos substituir de forma irrestrita em contextos modais. Subs- tituir em contextos modais, nós podemos dizer, é permitido somente se os termos substituido- res são designadores rígidos. No caso do resultado de Fitch, nossos termos são sentenças. O princípio da cognoscibilidade, ∀𝑝(𝑝→3𝐾𝑝), aparentemente nos permite substituir 𝑝 por qualquer sentença. Note, todavia, que nosso quantificador tem um escopo amplo so- bre 3. Nós esperaríamos que as lições da lógica modal quantificada sejam válidas em lógica modal quantificada proposicional. Se é assim, então nós não podemos substituir 𝑝 por qualquer outra asserção que não seja um designador rígido.

Segundo o diagnóstico de Kvanvig, o problema com a linha argumentativa de Fitch é que, quando ele substituiu 𝑝por 𝑝∧¬𝐾𝑝em KP (na linha 2 do resultado), ele não parou para determinar se 𝑝∧¬𝐾𝑝era uma asserção rígida. Kvanvig mantém que 𝑝∧¬𝐾𝑝não é rígido. Então o resultado de Fitch é falacioso devido a uma substituição ilícita em contexto modal. Nós podemos, todavia, reinterpretar 𝑝∧¬𝐾𝑝como rígido. Quando o fazemos, o paradoxo se evapora.

Kranvig propõe que expressões quantificadas são não-rígidas. O motivo que ele dá é que quantificadores designam diferentes objetos em diferentes mundos possíveis. “Todos no curso de lógica de João devem fazer a prova final” é sobre diferentes estudantes em diferentes mundos possíveis. Se Susie tivesse feito o curso, a expressão seria sobre ela, mas ela decidiu não fazer o curso, então atualmente não é sobre ela. 𝐾𝑝é uma abreviação para “é sabido por alguém em algum tempo que 𝑝”. Então, 𝐾𝑝é implicitamente quantifi- cado. Implicitamente lê-se ∃𝑥∃𝑡(𝐾𝑥𝑝𝑡), que afirma que existe um ser 𝑥em um tempo 𝑡 tal que 𝑥sabe que 𝑝no tempo 𝑡. Da mesma forma, nessa abordagem, a expressão quan- tificada que 𝐾𝑝abrevia é não-rígida. ∃𝑥∃𝑡(𝐾𝑥𝑝𝑡) é sobre diferentes seres e instantes em diferentes contextos modais. Por exemplo, a expressão ∃𝑥∃𝑡(𝐾𝑥𝑝𝑡) é sobre coisas e instantes atuais. Mas no contexto modal (por exemplo, 3∃𝑥∃𝑡(𝐾𝑥𝑝𝑡)), a expressão é sobre seres e instantes possíveis. Ela diz “existe um mundo possível em que existe um ser 𝑥 e um instante 𝑡tal que 𝑥sabe que 𝑝no instante 𝑡”.

Agora considere a instância relevante da tese de não onisciência de Fitch: 𝑝∧¬𝐾𝑝. De forma não abreviada, isso seria lido como 𝑝∧¬∃𝑥∃𝑡(𝐾𝑥𝑝𝑡), que diz que 𝑝é verdadeiro, mas ninguém nunca sabe que 𝑝. A expressão quantificada é, nesta visão, um designador não-rígido. Enunciada no mundo atual, é sobre seres e instantes atuais. Entretanto, assim é argumentado, dentro do escopo de um operador de possibilidade, a designação varia entre ser sobre seres e instantes possíveis. Quando Fitch substituiu 𝑝pela verdadeira conjunção (𝑝∧¬∃𝑥∃𝑡(𝐾𝑥𝑝𝑡)) no princípio da cognoscibilidade, ele substituiu 𝑝por um designador não-rígido, alterando assim a referência da conjunção e cometendo uma falácia modal.

De forma alternativa, sugere Kvanvig, nós podemos caracterizar 𝐾𝑝rigidamente de forma a dizer “existe um ser atual 𝑥e um instante atual 𝑡tal que é sabido por 𝑥no ins- tante 𝑡que 𝑝”. Uma vez que esta expressão designa rigidamente (isto é, faz referência ao mundo atual independentemente do contexto modal em que ela aparece), ela pode substi- tuir 𝑝no princípio da cognoscibilidade. A conjunção reinterpretada não muda a sua desig- nação quando subsumida sob o escopo de 3. Além disso, nesta leitura da conjunção, o paradoxo se dissolve. É possível saber que a conjunção reinterpretada é verdadeira. Não há contradição em supor que exista algum ser possível em algum instante possível que sabe que 𝑝é uma proposição verdadeira mas nunca sabida por um ser atual em um instante atual. O paradoxo se dissolve.

Discussões adicionais sobre falácias modais e asserções não-rígidas podem ser encon- tradas em Brogaard e Salerno (2008) e Kennedy (2014).

4.4 Problemas para a Não-rigidez

Williamson (2000b) defende a linha de argumentação de Fitch contra a acusação de Kvanvig. Ele sugere que Kvanvig não está justificado em pensar que a conjunção de Fitch 𝑝∧¬∃𝑥∃𝑡(𝐾𝑥𝑝𝑡) não designa rigidamente. A razão que Williamson dá é a seguinte. Uma expressão é não-rígida se, quando proferida em um contexto fixo, ela varia sua referência conforme as circunstâncias em que é avaliada. Mas Kvanving não dá uma razão convin- cente para pensar que a conjunção de Fitch, como proferida em um contexto fixado, varia sua referência dessa forma. No máximo, Kvanvig mostrou que a conjunção varia sua refe- rência quando o contexto sofre variação, uma vez que seu argumento é que uma sentença quantificada, quando proferida em mundos diferentes, será sobre objetos distintos. Pensar que isso é suficiente para não-rigidez, Williamson argumenta, é confundir não-rigidez com indexicalidade. Por exemplo, “eu estou cansado” é sobre mim mesmo, e continua sendo so- bre mim mesmo quando eu avalio o seu valor de verdade em circunstâncias contrafactuais. A sentença pode ter sido falsa. Tivesse eu dormido o suficiente, eu não estaria cansado. Enunciado em um contexto fixo, “eu” designa rigidamente, ainda que seja um indexical. Isso é assim ainda que, tivesse sido proferido em um contexto diferente por outrem, teria sido sobre alguém que não eu. De forma análoga, ainda que expressões quantificacionais sejam indexicais, não se segue que elas sejam não-rígidas. Deste modo, ainda que a conjunção de Fitch seja uma expressão indexical, não nos foi dada uma razão para considerá-la não- rígida. Se isso estiver correto, então nós não temos motivos para pensar que Fitch cometeu a falácia modal em questão.

Kvanvig (2006) responde e desenvolve outros temas interessantes no Paradoxo da Cog- noscibilidade, que é a única monografia até a presente data dedicada ao tópico.

5. Restrições Sintáticas

As estratégias de restrição supramencionadas envolviam motivos semânticos para limi- tar a quantificação universal. Nesses casos, KP estava restrito à luz de considerações sobre situações, mundos possíveis ou designação rígida. Outro tipo de estratégia de restrição é sintática. Ela limita o escopo da quantificação universal àquelas fórmulas que têm uma certa forma lógica ou se localizam em uma certa relação de demonstrabilidade. De forma mais geral,

𝑝→3𝐾𝑝, onde 𝑝tem a propriedade lógica 𝐹.

𝐹então deveria ser uma propriedade lógica que restringe o quantificador conforme algum conjunto de princípios.

5.1 Asserções Cartesianas

Tennant (1997) foca na propriedade de ser cartesiana: uma asserção 𝑝é cartesiana se, e somente se, 𝐾𝑝não é demonstravelmente inconsistente. De acordo com a definição, ele restringe o princípio da cognoscibilidade às asserções cartesianas. Chame isso de princípio restrito da cognoscibilidade (T-cognoscibilidade), ou TKP:

𝑝→3𝐾𝑝, onde 𝑝é cartesiano. (TKP)

Note que o princípio da T-cognoscibilidade é livre dos paradoxos que nós discutimos. É livre do paradoxo de Fitch e do paradoxo de indecidibilidade correlato, uma vez que ambos os resultados substituem a variável em 𝑝→3𝐾𝑝pela problemática conjunção de Fitch, 𝑝∧ ¬𝐾𝑝, nos dando (𝑝∧¬𝐾𝑝) →3𝐾(𝑝∧¬𝐾𝑝). Isto é, eles requerem que 𝑝∧¬𝐾𝑝seja cognoscível caso verdadeira (linha 2 do resultado de Fitch). Mas 𝑝∧¬𝐾𝑝não é cartesiana, já que 𝐾(𝑝∧¬𝐾𝑝) é demonstravelmente inconsistente (acarretando a contradição na linha 6 do resultado de Fitch). Com efeito, TKP oferece uma das restrições mais tolerantes necessárias para proibir a substituição incômoda. Isso porque proíbe somente a substituição daquelas asserções que são logicamente impossíveis de saber.

5.2 Asserções Básicas

Dummett (2001) concorda que o erro da teórica da cognoscibilidade jaz em fornecer um princípio da cognoscibilidade abrangente, ao invés de restrito. E ele concorda que a restrição deveria ser sintática. Dummett restringe o princípio da cognoscibilidade a asserções

“básicas” e caracteriza a verdade indutivamente a partir daí. Para Dummett,

𝑝sse 3𝐾𝑝, onde 𝑝é básico.

𝑝e 𝑞sse 𝑝∧𝑞;

𝑝ou 𝑞sse 𝑝∨𝑞;

Se 𝑝então 𝑞sse 𝑝→𝑞;

Não é o caso que 𝑝sse ¬𝑝;

𝐹[Algo] sse ∃𝑥𝐹[𝑥];

𝐹[Tudo] sse ∀𝑥𝐹[𝑥].

onde a constante lógica no lado direito de cada cláusula bicondicional é compreendida como sujeita às leis das lógicas intuicionistas.

O princípio da cognoscibilidade de Dummett ou DKP, como o de Tennant, não é ame- açado pelos paradoxos da cognoscibilidade, e pelo mesmo motivo. Ele restringe a classe de asserções que são sujeitas à cognoscibilidade. No caso de Dummett, a conjunção pro- blemática de Fitch, 𝑝∧¬𝐾𝑝, sendo composta, e assim não básica, não pode substituir a variável em 𝑝→3𝐾𝑝. O paradoxo é, assim, evitado.

5.3 Problemas para as Restrições Sintáticas

Os méritos relativos dessas duas restrições são sopesados por Tennant (2002). A res- trição de Tennant é a menos exigente entre as duas, uma vez que ela barra somente a substituição daquelas asserções que são logicamente incognoscíveis; e, dessa forma, so- mente aquelas asserções que são responsáveis pelos paradoxos. A restrição de Dummett, em comparação, barra não somente a restrição dessas proposições, mas também a subs- tituição de proposições logicamente complexas que são claramente cognoscíveis. Tennant também indica que, se o princípio da cognoscibilidade é a motivação antirrealista primária para revisar a lógica clássica, então restringir aquele princípio a asserções básicas pode erodir argumentos contra um tratamento clássico de asserções complexas.

As principais objeções às estratégias restritivas classificam-se em dois campos. No primeiro campo, encontramos a acusação de que uma dada restrição sintática ao princípio da cognoscibilidade não é justificada por um princípio. No segundo campo surgem formulações de paradoxos à la Fitch que não são evitados por essas restrições sintáticas sobre a verdade

cognoscível.

Do primeiro campo, Hand e Kvanvig (1999) argumentam que TKP não foi restrito de uma maneira coerente com os princípios—e não foi dado nenhum bom motivo, além da ameaça de paradoxo, para restringir o princípio às asserções cartesianas. Uma asserção análoga foi feita com relação à DKP de Dummett. Tennant (2001b) responde a Hand e Kvanvig com uma discussão geral sobre a admissibilidade das restrições na prática de análise conceitual e clarificação filosófica. Ao traçar analogias entre sua própria restrição e outras que são claramente admissíveis, ele defende que a restrição cartesiana não é ad hoc. Ele também indica que TKP, e não o KP irrestrito, serve como o tema de disputa mais interessante entre a realista semântica e a antirrealista. A realista acredita que é possível que a verdade seja incognoscível em princípio. O argumento de Fitch, na melhor das hipóteses, mostra-nos que há incognoscibilidade estrutural, isto é, incognoscibilidade que é uma função somente de considerações lógicas. Mas ainda existe uma forma mais substancial de incognoscibilidade, por exemplo, a incognoscibilidade que é uma função da transcendência de reconhecimento do conteúdo não-lógico? Uma realista que recrimina a natureza ad hoc de TKP (ou DKP) falha em se engajar com a teórica da cognoscibilidade no cerne do debate sobre realismo.

Outras reclamações de que a estratégia de restrição de Tennant não é justificada por um conjunto de princípios aparecem em DeVidi & Kenyon (2003), e Hand (2003). Hand oferece uma forma de restringir a cognoscibilidade conforme princípios.

Essas preocupações podem ser dispensadas ao notar versões do paradoxo que não vi- olam as restrições propostas ao princípio da cognoscibilidade. Williamson (2000a) considera o seguinte paradoxo. Seja 𝑝a sentença decidível “existe um fragmento de cerâmica romana naquele lugar”. Seja 𝑛tal que designa rigidamente o número de livros atualmente sobre a minha mesa agora. Seja 𝐸o predicado “é par”. Williamson constrói a conjunção

𝑝∧(𝐾𝑝→𝐸𝑛),

que consideramos uma sentença cartesiana. Sabê-la aparentemente não implica uma con- tradição. Se ele está certo, nós podemos aplicá-la a TKP, resultando em

(𝑝∧(𝐾𝑝→𝐸𝑛)) →3𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)) (1.)

Adicionalmente, se 𝑝é verdadeiro e 𝐾𝑝é falso, então a conjunção de Williamson é verda-

deira. Deste modo,

(𝑝∧¬𝐾𝑝) →(𝑝∧(𝐾𝑝→𝐸𝑛)) (2.)

As linhas (1) e (2) acarretam

(𝑝∧¬𝐾𝑝) →3𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)) (3.)

Aceitando os modestos recursos epistêmicos encontrados na linha de argumentação de Fitch, pode-se provar o seguinte teorema:

𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)) →𝐸𝑛. (4.)

Eis o porquê. Uma conjunção só é conhecida se suas conjuntas são conhecidas. Dessa forma, se 𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)), então 𝐾𝑝. E somente verdades podem ser conhecidas. Então, se 𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)), então (𝐾𝑝→𝐸𝑛). É claro, 𝐾𝑝e 𝐾𝑝→𝐸𝑛de forma conjunta acarretam 𝐸𝑛. Então o teorema 4 é válido, se os recursos epistêmicos de Fitch são válidos. Agora, 4 é um teorema e, desse modo, é verdadeiro em todos os mundos possíveis. Deste modo, seu consequente é possível se o seu antecedente é possível:

3𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)) →3𝐸𝑛. (5.)

Das linhas (3) e (5) podemos derivar

(𝑝∧¬𝐾𝑝) →3𝐸𝑛. (6.)

Uma vez que 𝑛designa rigidamente, não é contingente se 𝑛é par. Segue da linha (6) que

(𝑝∧¬𝐾𝑝) →𝐸𝑛. (7.)

Um argumento análogo substituindo “par” por “ímpar” nos dá

(𝑝∧¬𝐾𝑝) →¬𝐸𝑛. (8.)

Mas então nós temos uma contradição sobre TKP e a conjunção de Fitch, 𝑝∧¬𝐾𝑝. O resultado envolve as substituições de 𝑝por 𝑝∧(𝐾𝑝→𝐸𝑛) e 𝑝∧(𝐾𝑝→¬𝐸𝑛) em TKP, mas Williamson argumenta que nenhuma viola a restrição cartesiana. Retornamos

ao paradoxo.

Tennant (2001a) discorda da asserção de Williamson de que 𝑝∧(𝐾𝑝→𝐸𝑛) é car- tesiana. No caso em que 𝑛é ímpar, 𝐸𝑛expressa uma falsidade necessária (por exemplo, “13 é par”). Mas então a linha 4 nos diz que 𝐾(𝑝∧(𝐾𝑝→𝐸𝑛)) implica algo que é necessariamente falso. E se a falsidade de “13 é par” é uma questão de necessidade ló- gica, então 𝑝∧(𝐾𝑝→𝐸𝑛) não pode ser consistentemente conhecido, e logo não é cartesiana. Logo, quando 𝑛é ímpar, a primeira parte da prova de Williamson (envolvendo o predicado “é ímpar”) viola, na verdade, a restrição cartesiana. Em contraste, a conjunção de Williamson é cartesiana quando 𝐸𝑛é verdadeira. Mas, analogamente, se a verdade de 𝐸𝑛 é uma questão de necessidade lógica, então 𝑝∧(𝐾𝑝→¬𝐸𝑛) não pode ser consistente- mente conhecida e, portanto, não é cartesiana. Logo, quando 𝑛é par, a segunda parte da prova de Williamson (envolvendo o predicado “é ímpar”) viola a restrição cartesiana. De todo modo, Tennant argumenta, Williamson não mostrou que TKP é um tratamento inadequado do paradoxo de Fitch.

O debate continua em Williamson (2009) e Tennant (2010).

Brogaard & Salerno (2002) desenvolvem outros paradoxos à la Fitch contra as estraté- gias restritivas. Note que o princípio de cognoscibilidade de Dummett é um bicondicional: 𝑝↔3𝐾𝑝, onde 𝑝é básico. Tennant (2002) concorda que o princípio da cognoscibilidade deveria preservar a natureza factiva de 3𝐾. Então Brogaard & Salerno começam com o princípio da cognoscibilidade mais forte a seguir:

𝑝↔3𝐾𝑝, onde 𝑝satisfaz a condição sintática relevante. (SKP)

Além disso, afora uma discussão mais aprofundada da lógica de 𝐾, não é implausível que a teórica intuicionista da cognoscibilidade deseje validar o princípio 𝐾𝐾:

2(𝐾𝑝→𝐾𝐾𝑝). (KK)

O princípio diz que, necessariamente, se 𝑝é conhecido, então é conhecido que 𝑝é co- nhecido. Um outro recurso é utilizado, qual seja, o princípio de fechamento que diz que o antecedente de um condicional necessário é possível somente se o consequente é possível.

Se estes comprometimentos nos são concedidos, é possível derivar o resultado de Fitch

sem violar a restrição cartesiana de Tennant:

1. 𝑝∧¬𝐾𝑝 Hipótese (conjunção de Fitch) 2. 𝐾𝑝→𝐾𝐾𝑝 de KK 3. 𝑝→3𝐾𝑝 de SKP (esquerda para direita) 4. 3𝐾𝑝 de 1 e 3 5. 3𝐾𝐾𝑝 de 4 e 2, por fechamento 6. 3𝐾𝐾𝑝→𝐾𝑝 de SKP (direita para esquerda) 7. 𝐾𝑝 de 5 e 6 8. 𝐾𝑝∧¬𝐾𝑝 de 1 e 7

SKP é aplicado nas linhas 3 e 6 a 𝑝e 𝐾𝑝, respectivamente. E estes substituendos não violam a restrição cartesiana. Nem 𝐾𝑝, nem 𝐾𝐾𝑝são auto-contraditórios. Todavia, a antirrealista é forçada, de maneira absurda, a admitir que nenhuma verdade é desconhecida.

Pode-se argumentar que esse resultado ameaça também o princípio da cognoscibilidade restrita de Dummett. Mas isso depende de se aplicamos o princípio apenas às asserções básicas. 𝑝é básica, mas a caracterização de Dummett da verdade subdetermina o status de 𝐾𝑝. Talvez ela seja básica, uma vez que 𝐾𝑝não é verofuncionalmente complexa. Todavia, o problema não pode ser resolvido sem uma discussão sobre 𝐾.

Brogaard & Salerno demonstram outros paradoxos contra as estratégias de restrição. Esses resultados adicionais não pressupõem um comprometimento com o princípio 𝐾𝐾. Eles dependem, em última análise, da interpretação de 3 da teórica da cognoscibilidade. Quando 3 é uma possibilidade metafísica, ou governada por uma lógica ao menos tão forte quanto 𝑆4, o princípio da cognoscibilidade forte (devidamente restrito, e tomado como uma tese necessária) implica que não há verdades desconhecidas. Quando 3 é possibilidade epistêmica, e o princípio da cognoscibilidade é encarado como uma tese necessária que é conhecida, o princípio da cognoscibilidade implica que, necessariamente, não há asserções indecididas. Diferentemente dos paradoxos da indecidibilidade de Wright (1987), Williamson (1988) e Percival (1990), o raciocínio de Brogaard e Salerno não viola a restrição cartesiana de Tennant. Uma resposta a Brogaard e Salerno aparece em Rosenkranz (2004). Discus- sões adicionais sobre a restrição cartesiana podem ser encontradas em Broogard & Salerno (2006, 2008). Tennant (2009) é uma defesa e um desenvolvimento adicionais da estratégia cartesiana. Uma defesa da estratégia da restrição pode ser encontrada em Fischer (2013).

Muito do que foi escrito sobre o paradoxo da cognoscibilidade aparece na forma de ten-

tativas de expressar a forma relevante do antirrealismo sem o paradoxo. Propostas incluem Chalmers (2012), Dummett (2009), Edgington (2010), Fara (2010), Hand (2009,2010), Jen- kins (2005), Kelp & Pritchard (2009), Linsky (2009), Hudson (2009), Restall (2009), Tennant (2009), Alexander (2013), Dean & Kurokawa (2010), Proietti (2016).

Chalmers (2002, 2012: chap. 2), por exemplo, defende a ideia que, dada suficiente informação qualitativa sobre o mundo, nós poderíamos em princípio saber o valor de verdade de qualquer asserção. Mais especificamente, a sua tese do escrutínio diz que, se 𝐷é uma descrição qualitativa completa do mundo, então, para todo 𝑇, é conhecido a priori que 𝐷 implica (materialmente) 𝑇. Notoriamente, o paradoxo da cognoscibilidade não ameaça a asserção de que conjunções de Fitch verdadeiras são deriváveis a priori de uma descrição completa do mundo.

Dummett vê ∀𝑝(𝑝→¬¬𝐾𝑝) como a melhor expressão da sua forma de antirrealismo e aceita as suas consequências intuicionistas de braços abertos. Edgington defende seu princípio da cognoscibilidade (a saber, se atualmente 𝑝, então é possível saber que atual- mente 𝑝) ao argumentar por algum tipo de cognoscibilidade transmundana—especificamente naqueles casos em que o conhecedor meramente possível compartilha o histórico causal re- levante com o mundo atual. Hand defende o antirrealismo ao indicar a distinção entre tipos de verificações e seus tokens de performances, e argumenta que a existência de um tipo de verificação não implica que ela seja performável. A lição aqui é que a antirrealista deve pensar sobre a verdade não tanto em termos da performabilidade de procedimentos de ve- rificação, e mais em termos da existência de tipos de verificação. E Linsky arregimenta os princípios epistêmicos e o raciocínio com uma teoria dos tipos. O debate acerca da me- lhor caracterização de um antirrealismo semântico irá muito além do escopo deste verbete. Quanto à prova da cognoscibilidade em si, segue não havendo consenso sobre se ela está errada, e onde estaria errada.

Discussões de nicho sobre o paradoxo que não cabem em nenhuma dessas seções incluem o novo paradoxo da felicidade em Salerno (2018); o argumento de Kvanvig (2010) de que o paradoxo ameaça o cristianismo em si, dada a sua doutrina da encarnação de Cristo; e o argumento de Cresto (2017) de que o princípio da cognoscibilidade levanta dúvidas sobre o princípio da reflexão como um requerimento da racionalidade.

Referências Bibliográficas

S. Alexander. An axiomatic version of fitch’s paradox. Synthese, 190:2015–2020, 2013. J. C. Beall. Fitch’s proof, verificationism, and the knower paradox. Australasian Journal of

Philosophy, 78:241–247, 2000. J. C. Beall. Knowability and possible epistemic oddities. In Proceedings of the conference or

edited volume edited by Salerno (2009), pages 105–125. Unknown, 2009. J. Bermüdez. Truth, indefinite extensibility, and fitch’s paradox. In Proceedings of the confe-

rence or edited volume edited by Salerno (2009), pages 76–90. Unknown, 2009. F. Berto and P. Hawke. Knowability relative to information. Mind, 2018. doi: 10.1093/mind/

fzy045. First online, 25 October 2018. B. Brogaard. Knowability and a modal closure principle. American Philosophical Quarterly,

43:261–270, 2006. B. Brogaard. Knowability, possibility and paradox. In V. Hendricks and D. Pritchard (eds.),

New Waves in Epistemology. Palgrave Macmillan, New York, 2008. B. Brogaard. On keeping blue swans and unknowable facts at bay: a case study on fitch’s

paradox. In Salerno (ed.) 2009, pages 241–251, 2009. B. Brogaard and J. Salerno. Clues to the paradoxes of knowability: Reply to dummett and

tennant. Analysis, 62:143–150, 2002. O. Bueno. Fitch’s paradox and the philosophy of mathematics. In Proceedings of the confe-

rence or edited volume edited by Salerno (2009), pages 252–280. 2009. J. Burgess. Can truth out? In Edited Volume, pages 147–162. Salerno, 2009. D. J. Chalmers. Actuality and knowability. Analysis, 71(3):411–419, 2011. D. J. Chalmers. Constructing the World. Oxford University Press, Oxford, 2012. David J. Chalmers. Does conceivability entail possibility? In Gendler, T. and Hawthorne, J.

(eds.), Conceivability and Possibility. Oxford University Press, Oxford, 2002. J. Chase and P. Rush. Factivity, consistency and knowability. Synthese, 195:899–918, 2018. A. Church. Referee reports on fitch’s ‘a definition of value’. In Proceedings of Salerno (ed.)

2009, pages 13–20. Saleno (2009), 2009. A. Costa-Leite. Fusions of modal logics and fitch’s paradox. Croatian Journal of Philosophy,

6:281–290, 2006. C. Cozzo. What we can learn from the paradox of knowability. Topoi, 13:71–78, 1994. E. Cresto. Lost in translation: Unknowable propositions in probabilistic frameworks.

Synthese, 194:3955–3977, 2017. W. Dean and H. Kurokawa. From the knowability paradox to the existence of proofs. Synthese, 176:177–225, 2010. D. DeVidi and T. Kenyon. Analogues of knowability. Australasian Journal of Philosophy, 81

(4):481–495, 2003. D. DeVidi and G. Solomon. Knowability and intuitionistic logic. Philosophia, 28:319–334,

2001. M. Dummett. Truth. Proceedings of the Aristotelian Society, 59:141–162, 1959. M. Dummett. The philosophical basis of intuitionistic logic. In H. Rose and J. Shepherdson.

Amsterdam: North Holland, 1975. M. Fara. Knowability and the capacity to know. Synthese, 173:53–73, 2010. M. Fischer. Some remarks on restricting the knowability principle. Synthese, 190:63–88,

2013. F. Fitch. A logical analysis of some value concepts. The Journal of Symbolic Logic, 28:

135–142, 1963a. F. Fitch. A logical analysis of some value concepts. The Journal of Symbolic Logic, pages

21–28, 1963b. M. Hand. Knowability and epistemic truth. Australasian Journal of Philosophy, 81(2):216–

228, 2003. M. Hand. Performance and paradox. Salerno (ed.) 2009, pages 283–301, 2009. M. Hand. Antirealism and universal knowability. Synthese, 173:25–39, 2010. M. Hand and J. Kvanvig. Tennant on knowability. Australasian Journal of Philosophy, 77:

422–428, 1999. W. D. Hart. The epistemology of abstract objects: Access and inference. Proceedings of the

Aristotelian Society, 53:153–165, 1979. W. D. Hart. Invincible ignorance. Salerno (ed.) 2009, pages 283–301, 2009. W. D. Hart and C. McGinn. Knowledge and necessity. Journal of Philosophical Logic, 5:

205–208, 1976. J. Heylen. Factive knowability and the problem of possible omniscience. Philosophical Stu-

dies. W. Holliday. Knowledge, time, and paradox: Introducing sequential epistemic logic. In H. van

Ditmarsch and G. Sandu (eds.), Jaakko Hintikka on Knowledge and Game-Theoretical Semantics, pages 363–394. Springer, Berlin, 2018.

R. Hudson. Faint-hearted anti-realism and knowability. Philosophia, 37:511, 2009. M. Jago. Closure on knowability. Analysis, 70:648–659, 2010. C. Jenkins. Realism and independence. American Philosophical Quarterly, 42:199–209,

2005. C. Jenkins. The mystery of the disappearing diamond. Salerno (ed.) 2009, pages 302–319,

2009. C. Kelp and D. Pritchard. Two deflationary approaches to fitch-style reasoning. Salerno (ed.)

2009, pages 324–338, 2009. N. Kennedy. Defending the possibility of knowledge. Journal of Philosophical Logic, 43:

579–601, 2014. J. Kvanvig. The knowability paradox and the prospects for anti-realism. Noûs, 29:481–499,

1995. J. Kvanvig. The Knowability Paradox. Oxford University Press, Oxford, 2006. J. Kvanvig. Restriction strategies for knowability: Some lessons in false hope. In Salerno

(ed.) 2009, pages 205–222. 2009. J. Kvanvig. The incarnation and the knowability paradox. Synthese, 173:89–105, 2010. S. Lindström. Situations, truth and knowability: A situation-theoretic analysis of a paradox

of fitch. In E. Ejerthed and S. Lindström, editors, Logic, Action and Cognition: Essays in Philosophical Logic, pages 183–210. Kluwer Academic Publishers, Dordrecht, 1997. B. Linsky. Logical types in arguments about knowability and belief. Salerno (ed.) 2009, pages

163–179, 2009. J. L. Mackie. Truth and knowability. Analysis, 40:90–92, 1980. P. Maffezioli, A. Naibo, and S. Negri. The church-fitch knowability paradox in the light of

structural proof theory. Synthese, 190:2677–2716, 2013. J. Melia. Anti-realism untouched. Mind, 100:341–342, 1991. J. Murzi. Knowability and bivalence: intuitionistic solutions to the paradox of knowability.

Philosophical Analysis, 149:269–281, 2010. J. Murzi. Manifestability and epistemic truth. Topoi, 31:17–26, 2012. R. Palczewski. Distributed knowability and fitch’s paradox. Studia Logica, 86:455–478, 2007. A. Paseau. Fitch’s argument and typing knowledge. Notre Dame Journal of Formal Logic,

49:153–176, 2008. P. Percival. Fitch and intuitionistic knowability. Analysis, 50:182–187, 1990. P. Percival. Knowability, actuality and the metaphysics of context-dependence. Australasian

Journal of Philosophy, 69:82–97, 1991. G. Priest. Beyond the limits of knowledge. Salerno (ed.) 2009, pages 93–104, 2009. C. Proietti. The fitch-church paradox and first order modal logic. Erkenntnis, 81:87–104,

2016. C. Proietti and G. Sandu. Fitch’s paradox and ceteris paribus modalities. Synthese, 173:

75–87, 2010. W. Rabinowicz and K. Segerberg. Actual truth, possible knowledge. Topoi, 13:101–115,

1994. S. Rasmussen. The paradox of knowability and the mapping objection. Salerno (ed.) 2009,

pages 53–75, 2009. S. Rasmussen and J. Ravnkilde. Realism and logic. Synthese, 52:379–437, 1982. G. Restall. Not every truth can be known (at least, not all at once). Salerno (ed.) 2009, pages

339–354, 2009. L. Rosenblatt. The knowability argument and the syntactic type-theoretic approach. Theoria,

80:201–221, 2014. S. Rosenkranz. Fitch back in action again? Analysis, 64(1):67–71, 2004. R. Routley. Necessary limits to knowledge: Unknowable truths. In Essays in Scientific Phi-

losophy. Dedicated to Paul Weingartner, pages 93–115. Come-Verlag, Bad Reichenhall, 1981. H. Rückert. A Solution to Fitch’s Paradox of Knowability. Kluwer Academic Publishers, 2003. J. Salerno. Revising the logic of logical revision. Philosophical Studies, 99:211–227, 2000. J. Salerno, editor. New Essays on the Knowability Paradox. Oxford University Press, 2009a. J. Salerno. Knowability noir: 1945–1963. In Salerno (ed.) 2009, pages 29–48. 2009b. W. K. San. Knowability and a new paradox of happiness. In H. van Ditmarsch and G. Sandu

(eds.), Jaakko Hintikka on Knowledge and Game-Theoretical Semantics, pages 457–474. Springer, 2018. J. Schlöder. Counterfactual knowability revisited. Synthese, 198(2):1123–1137, 2014. A. Stephenson. Kant, the paradox of knowability, and the meaning of ‘experience’. Philo-

sophers’ Imprint, 15(27):available online, 2015. N. Tennant. The Taming of the True. Oxford University Press, 1997. N. Tennant. Is every truth knowable? reply to williamson. Ratio, XIV:263–280, 2001a. N. Tennant. Is every truth knowable? reply to hand and kvanvig. Australasian Journal of

Philosophy, 79:107–113, 2001b.

N. Tennant. Victor vanquished. Analysis, 62:135–142, 2002. N. Tennant. Revamping the restriction strategy. In Salerno (ed.) 2009, pages 223–238. 2009. N. Tennant. Williamson’s woes. Synthese, 173:9–23, 2010. J. van Benthem. What one may come to know. Analysis, 64(2):95–105, 2004. J. van Benthem. Actions that make us know. In Proceedings of the conference or edited

volume edited by Salerno (2009), pages 129–146. Unknown, 2009. H. van Ditmarsch, W. van der Hoek, and P. Iliev. Everything is knowable—how to get to know

whether a proposition is true. Theoria, 78:93–114, 2012. H. Wansing. Diamonds are a philosopher’s best friend: The knowability paradox and modal

epistemic relevance logic. Journal of Philosophical Logic, 31(6):591–612, 2002. T. Williamson. Intuitionism disproved? Analysis, 42:203–207, 1982. T. Williamson. On the paradox of knowability. Mind, 1987.
