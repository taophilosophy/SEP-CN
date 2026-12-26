<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-17420157__curry-paradox", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "curry-paradox", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Paradoxo de Curry

(V) Paradoxo de Curry1

Título Original: Curry’s Paradox Autores: Lionel Shapiro e Jc Beall Tradução: Pedro Almeida Brandão

Revisão: Kherian Gracher

O “Paradoxo de Curry”, como o termo é utilizado por filósofos hoje, refere-se a uma vari- edade de paradoxos de autorreferência ou circularidade que traçam sua linhagem moderna a Curry (1942b) e Löb (1955).2 A característica comum desses chamados “paradoxos de Curry” é a maneira como eles exploram uma noção de implicação, implicação lógica ou con- sequência 3, seja na forma de um conectivo, seja na forma de um predicado. O paradoxo de Curry surge em vários domínios diferentes. Como o Paradoxo de Russell, ele pode assumir a forma de um paradoxo da teoria de conjuntos ou da teoria de propriedades. Mas também pode assumir a forma de um paradoxo semântico, intimamente relacionado ao Paradoxo do Mentiroso. O Paradoxo de Curry difere tanto do Paradoxo de Russell quanto do Paradoxo do Mentiroso pelo fato de não envolver essencialmente a noção de negação. Versões comuns

1SHAPIRO, Lionel; BEALL, Jc, “Curry’s Paradox”, In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Phi- losophy (Winter 2021 Edition). Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: https: //plato.stanford.edu/archives/win2021/entries/curry-paradox/. A seguir está a tradução da entrada sobre o Paradoxo de Curry de Lionel Shapiro e Jc Beall na Stanford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em <https://plato>. stanford.edu/archives/win2021/entries/curry-paradox/. Esta versão traduzida pode diferir da versão atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está localizada em <https://plato.stanford.edu/entries/curry-paradox/>. Agradecemos ao Prof. Dr. Edward N. Zalta pela permissão para traduzir e publicar esta entrada. 2O termo “Paradoxo de Curry” parece ter origem em Fitch 1952; outras formulações iniciais influentes incluem Moh 1954, Geach 1955 e Prior 1955. Estas serão discutidas na seção 2. Precursores do Paradoxo de Curry também são encontrados no trabalho de lógicos escolásticos tardios e medievais; para referências e discussão, ver Ashworth 1974: 125, Read 2001 e Hanke 2013. 3Implication, entailment, or consequence, no original. (N. do T.)

baseadas na teoria da verdade envolvem uma sentença que diz de si mesma que, se esta é verdadeira, então uma afirmação arbitrariamente escolhida é verdadeira ou - para usar um exemplo mais sinistro - diz de si mesma que, se esta é verdadeira, então toda falsidade é verdadeira. O paradoxo se dá uma vez que a existência de tal sentença parece implicar a verdade da afirmação arbitrariamente escolhida, ou - no exemplo mais sinistro - de toda falsidade. Neste verbete, mostramos como os vários paradoxos de Curry podem ser constru- ídos, examinamos o espaço de soluções disponíveis e explicamos algumas maneiras pelas quais o paradoxo de Curry é significativo e apresenta desafios característicos.

1. Introdução: Duas Formas do Paradoxo

1.1 Um Argumento Informal

Suponha que seu amigo lhe diga: “Se o que estou dizendo com esta sentença é ver- dade, então o tempo é infinito”. Acontece que existe um argumento curto e aparentemente convincente para a seguinte conclusão:

(P) A mera existência da afirmação de seu amigo implica (ou tem como consequência) que o tempo é infinito.

Muitos consideram que (P) é inaceitável 4 (e, nesse sentido, paradoxal), mesmo que o tempo realmente seja infinito. Ou, se isso não for ruim o suficiente, considere outra ver- são, desta vez envolvendo uma afirmação sabidamente falsa. Suponha que seu amigo diga, em vez disso: “Se o que estou dizendo com esta sentença é verdade, então todos os nú- meros são primos”. Agora, mutatis mutandis, o mesmo argumento curto e aparentemente convincente leva a (Q):

(Q) A mera existência da afirmação de seu amigo implica (ou tem como consequência) que todos os números são primos.

Eis aqui o argumento para (P). Seja 𝑘a sentença autorreferente que seu amigo pronun- ciou, um pouco simplificada de forma que fique: “Se 𝑘é verdadeira, então o tempo é infinito”. À luz do que 𝑘diz, sabemos o seguinte:

(1) Sob a suposição de que 𝑘é verdadeira, segue-se que se 𝑘é verdadeira então o tempo é infinito.

Mas, claro, também temos:

4Beyond belief no original. A escolha por “inacreditável” em português poderia trazer ambiguidades. (N. do T.)

(2) Sob a suposição de que 𝑘é verdadeira, segue-se que 𝑘é verdadeira. Sob a suposição de que 𝑘é verdadeira, portanto, derivamos uma condicional junto com seu antecedente. Usando modus ponens dentro do escopo da suposição, agora derivamos o consequente da condicional sob essa mesma suposição:

(3) Sob a suposição de que 𝑘é verdadeira, é o caso que o tempo é infinito. A regra da prova condicional agora nos permite afirmar uma condicional com nossa suposição como antecedente:

(4) Se 𝑘é verdadeiro, então o tempo é infinito. Mas, já que (4) é apenas 𝑘ela mesma, temos então: (5) 𝑘é verdadeira. Finalmente, juntando (4) e (5) pelo modus ponens, obtemos: (6) O tempo é infinito. Parece que estabelecemos que o tempo é infinito sem usar suposições além da exis- tência da sentença autorreferente 𝑘, junto com os princípios aparentemente óbvios sobre verdade que nos levaram a (1) e também de (4) a (5). O mesmo vale para (Q), uma vez que poderíamos ter usado a mesma forma de argumento para chegar à conclusão falsa de que todos os números são primos.

1.2 Uma Restrição às Teorias

Um desafio imposto pelo Paradoxo de Curry é identificar o que dá errado no argumento informal anterior para (P), (Q) ou algo semelhante. Mas, a começar pela apresentação ini- cial de Curry em Curry 1942b (consulte o documento suplementar Curry sobre o Paradoxo de Curry), a discussão sobre o Paradoxo de Curry geralmente teve um foco diferente. Ela centrou-se em vários sistemas formais — mais frequentemente teorias de conjuntos ou teo- rias da verdade. Nesse contexto, o que gera o paradoxo é uma prova de que o sistema possui uma característica particular. Tipicamente, a característica em questão é a trivialidade. Uma teoria é dita trivial, ou absolutamente inconsistente, quando valida toda e qualquer afirmação 5 expressável na linguagem da teoria.6

Um argumento que estabelece que uma teoria formal particular é trivial representará um problema se uma das seguintes condições for o caso: (i) desejamos usar a teoria formal em

5Affirms every claim, no original. (N. do T.) 6O artigo de Curry é intitulado “A Inconsistência de Certas Lógicas Formais”7 (1942b). Por “inconsistência”, ele se refere à inconsistência absoluta, ou seja, trivialidade.

nossas investigações, como usamos teoria de conjuntos ao fazer matemática, ou (ii) deseja- mos usar a teoria formal para modelar características da linguagem ou do pensamento, em particular as afirmações às quais alguns falantes ou pensantes8 estão comprometidos. De ambas as formas, a trivialidade da teoria alvo mostraria que ela é inadequada para o seu propósito pretendido. Então, esse é um segundo desafio imposto pelo paradoxo de Curry.

Para explicar o sentido em que o paradoxo de Curry impõe restrições a teorias, pre- cisamos dizer o que é uma sentença de Curry. Informalmente, uma sentença de Curry é uma sentença que é equivalente, à luz de alguma teoria, a uma condicional com ela mesma como antecedente. Por exemplo, pode-se pensar no argumento da seção 1.1 como recor- rendo a uma teoria informal da verdade. Assim, a sentença “𝑘é verdadeira” serve como uma sentença de Curry para essa teoria. Isso porque, dado o que nossa teoria informal nos diz sobre o que está envolvido na verdade de 𝑘, “𝑘é verdadeira” deve ser equivalente a “Se 𝑘é verdadeira, então o tempo é infinito” (já que essa condicional é 𝑘ela mesma).

Nas seções seguintes, a notação ⊢𝒯𝛼é usada para dizer que a teoria 𝒯contém a sentença 𝛼, e Γ ⊢𝒯𝛼é usado para dizer que 𝛼segue das premissas coletadas em Γ de acordo com 𝒯(ou seja, de acordo com ⊢𝒯, a relação de consequência de 𝒯).9 Exceto na seção 4.2.1, no entanto, onde estaremos preocupados apenas com afirmações sobre o que segue de acordo com a teoria a partir de uma única premissa, isto é, afirmações expressas por sentenças da forma 𝛾⊢𝒯𝛼. (O contexto deixará claro onde tal sentença está sendo usada e onde está apenas sendo mencionada.)

Duas sentenças (na linguagem da teoria 𝒯) serão chamadas de intersubstituíveis de acordo com 𝒯desde que a verdade de qualquer afirmação da forma Γ ⊢𝒯𝛼não seja afetada pela substituição de uma pela outra em 𝛼ou em qualquer uma das sentenças de Γ. Finalmente, assumimos que a linguagem contém um conectivo →que serve, em algum sentido adequado, como uma condicional. Para os propósitos da definição seguinte, não colocamos nenhum requisito específico sobre o comportamento desta condicional. Agora podemos definir a noção de uma sentença de Curry para um par sentença-teoria.

8Thinkers, no original. Embora o termo “pensadores” seja mais comum, “pensantes” expressa melhor a ideia de aquele que é capaz de pensar. (N. do T.) 9Tipicamente, a relação de consequência de uma teoria será uma relação de fechamento10, no sentido de que Γ ⊢𝒯𝛼se e somente se 𝛼está entre as sentenças em 𝐶𝑛(Γ), onde 𝐶𝑛é uma operação de fechamento. Ver entrada sobre lógica proposicional algébrica. No entanto, Ripley (2015b) mostra que as relações de conse- quência de muitas das teorias que resultam em respostas “livres de contração” ao paradoxo de Curry (ver seção 4.2.1) não são relações de fechamento.

Definição 1 (Sentença de Curry): Seja 𝜋uma sentença da linguagem de 𝒯. Uma sen- tença de Curry para 𝜋e 𝒯é qualquer sentença 𝜅tal que 𝜅e 𝜅→𝜋são intersubstituíveis de acordo com 𝒯.11

As várias versões do paradoxo de Curry surgem da existência de argumentos em favor da seguinte afirmação muito geral. (Esses argumentos, que se baseiam em suposições sobre a condicional →, serão discutidos em detalhes na seção 3).

Afirmação Problemática12: Para toda teoria 𝒯e qualquer sentença 𝜋na linguagem de 𝒯, se existe uma sentença de Curry para 𝜋e 𝒯, então ⊢𝒯𝜋.

Um argumento que parece estabelecer a Afirmação Problemática será considerado pa- radoxal desde que também haja razões convincentes para acreditar que essa afirmação é falsa. Um contraexemplo para a Afirmação Problemática seria qualquer teoria 𝒯e sentença 𝜋tais que existe uma sentença de Curry para 𝜋e 𝒯, mas não é o caso que ⊢𝒯𝜋.

Como observado acima, o paradoxo de Curry é frequentemente entendido como um de- safio à existência de teorias não triviais. Dada a Afirmação Problemática, uma teoria será trivial sempre que uma sentença de Curry puder ser formulada para qualquer sentença na linguagem da teoria. De fato, a trivialidade segue de uma condição mais fraca, que a defini- ção a seguir torna explícita.

Definição 2 (Teoria Curry-Completa): Uma teoria 𝒯é Curry-completa se, para cada sentença 𝜋na linguagem de 𝒯, existe algum 𝜋′ tal que (i) existe uma sentença de Curry para 𝜋′ e 𝒯e (ii) se ⊢𝒯𝜋′ então ⊢𝒯𝜋.

Enquanto uma instância de 𝜋′ satisfazendo a condição (ii) seria 𝜋ela mesma, outra instância seria uma sentença “explosiva” ⊥que está contida em uma teoria apenas se toda

11O termo “sentença de Curry” é por vezes usado em um sentido mais restrito, a saber, para uma sentença que diz de si mesma (apenas) que se esta é verdadeira, então 𝑝(ou, alternativamente, um absurdo) é verdadeiro (por exemplo, Beall 2009: 33; Zardini 2011: 503). Algumas discussões (por exemplo, Restall 1994: vii; Humberstone 2006) delimitam a noção relevante usando um bicondicional em vez de intersubstituibilidade, ou seja, como qualquer 𝜅tal que ⊢𝒯𝜅↔(𝜅→𝜋). A desvantagem aqui é que o comportamento de →está atrelado ao de ↔, embora eles desempenhem papéis muito diferentes na geração de paradoxos. Note que a mera existência de uma sentença de Curry para um par teoria-sentença não constitui um paradoxo, nem é uma objeção à teoria em questão. Por exemplo, 𝜋→𝜋será uma sentença de Curry para 𝜋→𝜋e a teoria que consiste nos teoremas da lógica clássica, já que 𝜋→𝜋será intersubstituível com (𝜋→𝜋) →(𝜋→𝜋). Os autores agradecem a Lorenzo Rossi por levantar esta questão. 12Troubling Claim, no original. (N. do T.)

sentença estiver contida na teoria.13

A Afirmação Problemática agora tem uma consequência imediata: uma teoria Curry- completa deve conter toda sentença em sua linguagem.

Corolário Problemático14: Toda teoria Curry-completa é trivial. Novamente, qualquer argumento que pareça estabelecer o Corolário Problemático será considerado paradoxal desde que haja razões convincentes para acreditar que existem teo- rias não triviais (de fato, verdadeiras) que são Curry-completas.

1.3 Visão Geral

No restante deste verbete, o Paradoxo de Curry será entendido como impondo uma restrição paradoxal às teorias, a saber, aquela enunciada pelo Corolário Problemático acima. Apresentar uma versão do Paradoxo de Curry, entendido dessa forma, envolve fazer duas coisas:

• argumentar que 𝒯é Curry-completa, para alguma teoria alvo 𝒯aparentemente não trivial, e

• fornecer um argumento para a Afirmação Problemática.15

As seções 2 e 3 discutem essas duas tarefas nessa ordem. Por enquanto, a ideia bá- sica pode ser transmitida usando o exemplo da sentença autorreferencial 𝑘: “Se 𝑘é ver- dadeira, então o tempo é infinito”. Primeiramente, dado nosso entendimento de verdade, reconhecemos que a sentença “𝑘é verdadeira” é intersubstituível com “Se 𝑘é verdadeira, então o tempo é infinito”. Em segundo lugar, o argumento informal da seção 1.1 deriva uma conclusão paradoxal a partir desta equivalência. Leitores interessados principalmente nos princípios lógicos envolvidos nesse argumento e em argumentos relacionados, bem como nas opções para resistir a tais argumentos, podem desejar passar para a seção 3.

13Se assumimos que a relação ⊢𝒯é transitiva, a condição (ii) pode ser substituída pela condição de que 𝜋′ ⊢𝒯 𝜋. No entanto, uma das respostas ao paradoxo de Curry consideradas abaixo rejeita a transitividade. 14Troubling Corollary, no original. (N. do T.) 15A seção 6 levará em consideração uma família de paradoxos um pouco mais ampla.

2. Construindo Sentenças de Curry

Na forma pela qual é comumente apresentado hoje, o paradoxo de Curry afeta teorias da verdade “ingênuas” (aquelas que apresentam um predicado de verdade “transparente”) e te- orias de conjuntos “ingênuas” (aquelas que apresentam abstração de conjuntos irrestrita16). Esta seção explicará como cada tipo de teoria pode dar origem a sentenças de Curry. Come- çamos, no entanto, com uma versão que diz respeito a teorias de propriedades, uma versão que se assemelha mais de perto à formulação de Curry. (O documento suplementar Curry sobre o Paradoxo de Curry caracteriza brevemente os alvos das versões do paradoxo do próprio Curry.)

Uma teoria de propriedades apresenta abstração de propriedades irrestrita, desde que para qualquer condição que possa ser expressa na linguagem da teoria, exista uma proprie- dade que (de acordo com a teoria) é exemplificada precisamente pelas coisas que satisfazem essa condição. Considere uma teoria 𝒯𝒫formulada em uma linguagem com um dispositivo de abstração de propriedades [𝑥∶𝜙𝑥] e uma relação de exemplificação 𝜖. Por exemplo, se 𝜙(𝑡) afirma que o objeto que o termo 𝑡representa é triangular, então 𝑡𝜖[𝑥∶𝜙𝑥] afirma que esse objeto exemplifica a propriedade da triangularidade. Então, dado a abstração de propriedades irrestrita, deveríamos ter o seguinte princípio.

(Propriedade): Para cada sentença aberta 𝜙com uma variável livre e cada termo 𝑡, as sentenças 𝑡𝜖[𝑥∶𝜙𝑥] e 𝜙𝑡são intersubstituíveis de acordo com 𝒯𝒫.

Efetivamente, Curry (1942b) esboça dois “métodos de construção” de sentenças de Curry usando sua contraparte da (Propriedade). Ele diz que o primeiro é “baseado no pa- radoxo de Russell”, enquanto o segundo é “baseado no paradoxo de Epimenides”. Embora ambos os métodos sejam baseados na teoria de propriedades, o primeiro método produz um precursor das versões conjuntistas do paradoxo de Curry, enquanto o segundo gera um precursor das versões em teoria da verdade.

2.1 O Primeiro Método e Sentenças de Curry Conjuntistas

A versão do paradoxo de Russell a qual o primeiro método de Curry se assemelha é aquela que diz respeito à exemplificação de propriedades. Seu tema é a propriedade de ser

16Irrestricted set abstraction, no original. (N. do T.)

tal que falha-se em exemplificar a si mesmo17. Obtemos uma sentença de Curry em teoria de propriedades considerando, ao invés, a propriedade de ser tal que exemplifica-se a si mesmo apenas se o tempo for infinito.18 Digamos que introduzimos o nome ℎpara essa propriedade, estipulando ℎ=def [𝑥∶𝑥𝜖𝑥→𝜋], onde a sentença 𝜋afirma que o tempo é infinito. Aplicando o princípio (Propriedade) à sentença ℎ𝜖ℎ, obtemos:

(ℎ𝜖ℎ) e (ℎ𝜖ℎ→𝜋) são intersubstituíveis de acordo com 𝒯𝒫. Em outras palavras, ℎ𝜖ℎé uma sentença de Curry para 𝜋e 𝒯𝒫. O primeiro método de Curry subsequentemente deu origem a sentenças de Curry con- juntistas. Uma teoria de conjuntos apresenta abstração de conjuntos irrestrita desde que para qualquer condição expressável na linguagem da teoria, exista um conjunto que (de acordo com a teoria) contém todas e somente as coisas que satisfazem essa condição. Seja 𝒯𝒮nossa teoria de conjuntos, formulada em uma linguagem que expressa abstração de con- juntos utilizando {𝑥∶𝜙𝑥} e a relação de pertencimento utilizando ∈. Então, a contraparte da (Propriedade) é:

(Conjunto): Para cada sentença aberta 𝜙com uma variável livre e cada termo 𝑡, as sentenças 𝑡∈{𝑥∶𝜙𝑥} e 𝜙𝑡são intersubstituíveis de acordo com 𝒯𝒮.

Para obter uma sentença de Curry conjuntista, considere o conjunto consistindo de qual- quer coisa que seja membro de si mesma apenas se o tempo for infinito. Chamemos de 𝑐 este conjunto, estipulando 𝑐=def [𝑥∶𝑥∈𝑥→𝜋]. Aplicando o princípio (Conjunto) à sentença 𝑐∈𝑐, obtemos:

(𝑐∈𝑐) e (𝑐∈𝑐→𝜋) são intersubstituíveis de cordo com 𝒯𝒮 Em outras palavras, 𝑐∈𝑐é uma sentença de Curry para 𝜋e 𝒯𝒮 A versão conjuntista do Paradoxo de Curry foi introduzida por Fitch em 195219 e também é apresentada em Moh 1954 e Prior 1955.

2.2 O Segundo Método e Sentenças de Curry em Teoria da Verdade

Apesar de seu comentário sobre o “paradoxo de Epimênides”, uma forma do paradoxo do Mentiroso, o segundo método de Curry é uma variante de um paradoxo semântico rela-

17Being such that one fails to exemplify oneself, no original. (N. do T.) 18A letra ℎé escolhida para corresponder ao ℌque Curry 1942b usa para denotar essa propriedade; o mesmo vale para 𝑢abaixo. 19Fitch considera o paradoxo em suas versões tanto em teoria de propriedades quanto em teorias de conjuntos (Fitch 1952: 89).

cionado: o paradoxo de Grelling.20 Em sua forma original, o paradoxo de Grelling considera uma propriedade possuída por muitas palavras, a saber, a propriedade que uma palavra tem quando ela falha em exemplificar a propriedade que representa (Grelling & Nelson 1908). Por exemplo, a palavra “ofensividade” possui essa propriedade: ela falha em exemplificar a propriedade que representa, já que não é ofensiva (ver entrada sobre paradoxos e lógica contemporânea). Curry considera, em vez disso, a propriedade que uma palavra tem uma vez que que ela exemplifica a propriedade que representa apenas se o tempo for infinito. Agora suponha que nossa teoria introduza um nome 𝑢para essa propriedade. Curry então mostra como construir uma sentença que (informalmente) diz que o nome 𝑢exemplifica a propriedade que representa. Ele mostra que essa sentença servirá como uma sentença de Curry para uma teoria de propriedades e a denotação de nomes.21

Embora este método de obter uma sentença de Curry seja baseado em uma caracterís- tica semântica das expressões, ele ainda se baseia em abstração de propriedades. Não obs- tante, este pode ser visto como precursor de uma versão inteiramente semântica. (Em vez de considerar a propriedade introduzida acima, poder-se-ia considerar o predicado “aplica-se a si mesmo apenas se o tempo é infinito”.) Dessa forma, como Geach (1955) e Löb (1955) fo- ram os primeiros a mostrar, sentenças de Curry podem ser obtidas usando apenas princípios semânticos, sem recorrer à abstração de propriedades. A abordagem deles corresponde ao argumento informal, na seção 1.1, envolvendo a sentença autorreferencial 𝑘que diz: “Se 𝑘 é verdadeira, então o tempo é infinito”.

Para este propósito, seja 𝒯𝒯uma teoria da verdade onde 𝑇é o predicado de verdade. Assuma o princípio da “transparência”:

(Verdade): Para cada sentença 𝛼, as sentenças 𝑇(𝛼) e 𝛼são intersubstituíveis de acordo com 𝒯𝒯.

Para obter uma sentença de Curry usando este princípio, suponha que exista uma sen- tença 𝜉que seja 𝑇⟨𝜉⟩→𝜋.22 Então segue imediatamente de (Verdade) que:

𝑇⟨𝜉⟩e 𝑇⟨𝜉⟩→𝜋são intersubstituíveis de acordo com 𝒯𝒯.

20Isso é mencionado na resenha contemporânea de Church (Church 1942). 21Estritamente falando, em sua apresentação, os “nomes” são numerais que denotam números, não proprieda- des; as propriedades são então códigos numéricos dados. 22Geach, na verdade, utiliza uma diagonalização baseada em uma teoria da sintaxe para obter a autorreferên- cia necessária. Ele adiciona que “poderíamos em vez disso usar os conhecidos dispositivos Gödelianos” para simular autorreferência usando diagonalização baseada em uma teoria da aritmética. Ver o verbete sobre os teoremas de incompletude de Gödel.

Em outras palavras, 𝑇⟨𝜉⟩é uma sentença de Curry para 𝜋e 𝒯𝒯. Geach observa que o paradoxo semântico que resulta de uma sentença como 𝑇⟨𝜉⟩ se assemelha “ao Paradoxo de Curry em teoria de conjuntos”. Löb, que não menciona o trabalho de Curry, atribui o paradoxo a uma observação de um revisor sobre a prova do que agora é conhecido como teorema de Löb, concernente à provabilidade23 (ver o verbete sobre os teoremas de incompletude de Gödel). O revisor, que agora sabemos ter sido Leon Henkin (Halbach & Visser 2014: 257), sugeriu que o método usado por Löb em sua prova “leva a uma nova derivação de paradoxos em linguagem natural”, a saber, o argumento informal da seção 1.1 acima.24

3. Derivando o Paradoxo

Suponha que usamos um dos métodos acima para mostrar, para alguma teoria da ver- dade, conjuntos ou propriedades, que a teoria é Curry-completa (por virtude de, digamos, conter uma sentença de Curry para cada sentença da linguagem, ou para uma sentença explosiva). Para concluir que a teoria em questão é trivial, basta agora fornecer um argu- mento para a Afirmação Problemática. Esta afirmação diz que para cada teoria 𝒯, se há uma sentença de Curry para 𝜋e 𝒯, então ⊢𝒯𝜋. Tal argumento fará uso das suposições sobre o comportamento lógico do condicional →mencionado na Definição 1. Assumindo que a Afirmação Problemática deve ser resistida, isso impõe, consequentemente, restrições ao comportamento deste condicional.

3.1 O Lema do Paradoxo de Curry

Para começar, aqui está um resultado limitativo muito geral, uma variante próxima do Lema que aparece em Curry 1942b.25

Lema do Paradoxo de Curry: Suponha que a teoria 𝒯e a sentença 𝜋sejam tais que (i) existe uma sentença de Curry para 𝜋e 𝒯, (ii) todas as instâncias da regra de identidade

23Provability, no original. (N. do T.) 24Sobre a relação entre o Paradoxo de Curry e o teorema de Löb, ver van Benthem (1978), que comenta sobre o “estranho antiparalelo entre a prova de Gödel, na qual um conhecido paradoxo semântico inspirou um resultado formal em termos de provabilidade, em vez de verdade, e a prova de Löb, onde um paradoxo semântico ... foi extraído de um resultado formal sobre provabilidade” (1978: 59). 25Não deve ser confundido com um resultado em teoria da prova conhecido como Lema de Curry, seguindo Anderson & Belnap (1975: 136).

(Id) 𝛼⊢𝒯𝛼são válidas, e (iii) o condicional →satisfaz ambos os seguintes princípios:

(MP) Se ⊢𝒯𝛼→𝛽e ⊢𝒯𝛼então ⊢𝒯𝛽 (Cont) Se 𝛼⊢𝒯𝛼→𝛽então ⊢𝒯𝛼→𝛽 Então ⊢𝒯𝜋. Aqui MP é uma versão do modus ponens, e Cont é um princípio de contração: duas ocorrências da sentença 𝛼são “contraídas” em uma. (Em breve encontraremos princípios relacionados que são mais comumente referidos como contração.[14]) O Lema do Paradoxo de Curry implica que qualquer teoria Curry-completa deve violar um ou mais princípios dentre Id, MP ou Cont sob pena de trivialidade.

Para provar o Lema, mostra-se que Id, MP e Cont, juntamente com a “Curry-intersubstitutividade” de 𝑘e 𝑘→𝜋, são suficientes para estabelecer ⊢𝒯𝜋. A derivação a seguir se assemelha ao argumento informal da seção 1.1. Esse argumento também incluiu um subargumento para o princípio Cont, que será examinado abaixo.

1. 𝑘⊢𝒯𝑘 Id

2. 𝑘⊢𝒯𝑘→𝜋 1 Curry-intersubstitutividade

3. ⊢𝒯𝑘→𝜋 2 Cont

4. ⊢𝒯𝑘 3 Curry-intersubstitutividade

5. ⊢𝒯𝜋 3, 4 MP

A seção 4 discutirá maneiras pelas quais cada um dos dois princípios relativos a → assumidos no Lema do Paradoxo de Curry poderia ser justificado ou rejeitado.

3.1.1 Premissas Alternativas

Existem contrapartes do Lema do Paradoxo de Curry que invocam conjuntos alternativos de princípios lógicos (ver, por exemplo, Rogerson & Restall 2004 e Bimbó 2006). Provavel- mente a versão mais comum substitui as regras Id e Cont pelas leis correspondentes:

(IdL) ⊢𝒯𝛼→𝛼 (ContL) ⊢𝒯(𝛼→(𝛼→𝛽)) →(𝛼→𝛽) A derivação agora procede da seguinte forma:

1. ⊢𝒯𝑘→𝑘 IdL

2. ⊢𝒯𝑘→(𝑘→𝜋) 1 Curry-intersubstitutividade

3. ⊢𝒯(𝑘→(𝑘→𝜋)) →(𝑘→𝜋) 2 ContL

4. ⊢𝒯𝑘→𝜋 2, 3 MP

5. ⊢𝒯𝑘 4 Curry-intersubstitutividade

6. ⊢𝒯𝜋4, 5 MP

Uma segunda contraparte comum do Lema do Paradoxo de Curry é devida a Meyer, Routley e Dunn (1979).26 Ela utiliza dois princípios relativos à conjunção: a forma de lei do modus ponens e a idempotência da conjunção.

(MPL) ⊢𝒯((𝛼→𝛽) ∧𝛼) →𝛽 (Idem∧) As sentenças 𝛼e 𝛼∧𝛼são intersubstituíveis de acordo com 𝑇 Desta vez, a derivação procede da seguinte forma:

1. ⊢𝒯((𝑘→𝜋) ∧𝑘) →𝜋 MPL

2. ⊢𝒯(𝑘∧𝑘) →𝜋 1 Curry-intersubstitutividade

3. ⊢𝒯𝑘→𝜋 2 Idem∧

4. ⊢𝒯𝑘 4 Curry-intersubstitutividade

5. ⊢𝒯𝜋 3, 4 MP

Formulando o Lema do Paradoxo de Curry usando Cont, em vez de ContL ou MPL, facilitará chamar atenção (na próxima seção) para diferenças significativas dentro da classe de respostas que rejeitam ambos os últimos princípios.27

26Também está intimamente relacionado ao método usado na prova original de Löb do teorema de Löb (1955). 27Uma terceira contraparte do Lema do Paradoxo de Curry substitui Cont por uma regra que, à luz da Lei de Peirce ⊢𝒯((𝛼→𝛽) →𝛼)) →𝛼, poderia ser chamada de Regra de Peirce: (RP) Se 𝛼→𝛽⊢𝒯𝛼, então ⊢𝒯𝛼. A prova do Lema é, então, estruturalmente análoga àquela da seção 3.1. Aqui também, poderia-se em vez disso usar IdL e a Lei de Peirce. Cf. Bunder 1986, Rogerson & Restall 2004. Ao contrário dos princípios usados até agora, a Lei de Peirce e a Regra de Peirce falham na lógica intuicionista.

4. Respostas ao Paradoxo de Curry

As respostas ao paradoxo de Curry podem ser divididas em duas classes, baseadas em se aceitam ou não o Corolário Problemático, que diz que todas as teorias Curry-completas são triviais.

• Respostas de Curry-incompletude28 aceitam o Corolário Problemático. No entanto, elas negam que as teorias-alvo (de propriedades, conjuntos ou verdade) sejam Curry-completas. Respostas de Curry-incompletude podem adotar a lógica clássica (e geralmente o fazem).

• Respostas de Curry-completude29 rejeitam o Corolário Problemático; elas insistem que podem existir teorias Curry-completas não triviais. Qualquer teoria desse tipo deve violar um ou mais dos princípios lógicos assumidos no Lema do Paradoxo de Curry. Uma vez que a lógica clássica valida esses princípios, essas respostas invocam uma lógica não clássica.30

Também existe a opção de defender uma resposta de Curry-incompletude para parado- xos de Curry surgindo em um domínio, digamos, teoria de conjuntos, enquanto se defende uma resposta de Curry-completude para paradoxos de Curry em outro domínio, por exemplo, teoria de propriedades (e.g., Field 2008; Beall 2009).

4.1 Respostas de Curry-Incompletude

A teoria hierárquica de Tarski, a teoria revisionista da verdade (Gupta & Belnap 1993) e as abordagens contextualistas (Burge 1979, Simmons 1993, e Glanzberg 2001, 2004) são exemplos de teorias da verdade tradicionais que fornecem respostas ao paradoxo de Curry baseadas na Curry-incompletude. Todas essas teorias restringem o princípio da transparên- cia “ingênuo” (Verdade). Para uma visão geral, ver verbete sobre o Paradoxo do Mentiroso. No contexto da teoria de conjuntos, as respostas de Curry-incompletude incluem as teorias dos tipos russellianas31 e diversas teorias que restringem o princípio “ingênuo” de abstração de conjuntos (Conjunto). Ver verbete sobre o Paradoxo de Russell e teorias de conjuntos

28Curry-incompleteness responses, no original. (N. do T.) 29Curry-completeness responses, no original. (N. do T.) 30No entanto, uma vez que uma resposta rejeita o suficiente princípios lógicos padrão envolvendo →, pode ser indeterminado se esta conta como uma resposta de Curry-completude ou de Curry-incompletude. Isso por- que o conectivo →que aparece na definição de uma sentença de Curry (Definição 1) foi estipulado como um condicional. 31Russellian type theories, no original. (N. do T.)

axiomáticas alternativas.

Em geral, as considerações pertinentes para avaliar a maioria das respostas de Curry- incompletude não parecem ser específicas ao Paradoxo de Curry, mas se aplicam igual- mente ao paradoxo do Mentiroso (no domínio da teoria da verdade) e ao paradoxo de Russell (nos domínios da teoria de conjuntos e teoria de propriedades).32 Por essa razão, o restante desta entrada se concentrará nas respostas de Curry-completude, embora a seção 6.3 re- torne brevemente à distinção no contexto dos chamados Paradoxos de Curry-validade.33

4.2 Respostas de Curry-completude

As respostas de Curry-completude ao paradoxo de Curry sustentam que existem teorias que são Curry-completas, porém não triviais; tais teorias devem violar um ou mais dos prin- cípios lógicos assumidos no Lema do Paradoxo de Curry. Uma vez que a regra Id em geral não foi posta em questão (mas ver French 2016 e Nicolai & Rossi, a ser publicado), isto significou negar que que o condicional →de uma teoria Curry-completa não trivial satisfaça ambos MP e Cont. Consequentemente, as respostas foram divididas em duas categorias:

(I) A estratégia mais comum tem sido aceitar que o condicional de tal teoria obedece a MP, mas negar que obedece a Cont. Como Cont é um princípio de contração, tais respostas podem ser chamadas de livres de contração34. Esta estratégia foi primeiramente proposta por Moh (1954), que é citado com aprovação por Geach (1955) e Prior (1955).

(II) Uma segunda e muito mais recente estratégia consiste em aceitar que o condicional de uma teoria obedece a Cont, mas negar que obedece a MP (às vezes chamado de regra de “desprendimento”). Tais respostas podem ser chamadas de livres de desprendimento35.

32As justificativas dadas para negar que uma teoria-alvo 𝒯seja Curry-completa são tipicamente paralelas às jus- tificativas para negar que existe uma sentença 𝜆tal que esta e sua negação ¬𝜆são intersubstituíveis de acordo com 𝒯. E os respectivos movimentos terão ramificações filosóficas paralelas. Uma exceção pode ser a res- posta inicial ao Paradoxo de Curry por Fitch (1952, 1969). Fitch apresenta várias possíveis restrições às regras de inferência de um sistema de dedução natural que são motivadas especificamente pelo Paradoxo de Curry. Como seu efeito é garantir violações de (Propriedade) e (Conjunto), estas são respostas de Curry-incompletude. Em particular, os sistemas de Fitch permitem uma derivação de ⊢𝒯𝒫ℎ𝜖ℎ→𝜋. No entanto, baseado em características globais dessa derivação, ambas as “restrição especial” e “restrição à não-recorrência” de Fitch bloqueariam a sua extensão a uma derivação de ⊢𝒯𝒫ℎ𝜖ℎ. Para uma discussão útil, ver Anderson 1975 e Rogerson 2007. 33Validity Curry paradoxes, no original. (N. do T.) 34Contraction-free, no original. (N. do T.) 35Detachment-free, no original. (N. do T.)

Esta estratégia é defendida, de diferentes maneiras, por Ripley (2013) e Beall (2015).

Cada categoria de respostas de Curry-completude pode, por sua vez, ser subdividida em função da maneira pela qual bloqueia as pretendidas derivações de Cont e MP.

4.2.1 Respostas livres de contração

O princípio Cont, rejeitado pelas respostas livres de contração segue de dois princípios padrões. Tratam-se de a) provas condicionais de premissa única e b) uma versão um pouco mais geral do modus ponens, envolvendo no máximo uma premissa 𝛾:

(MP’) Se 𝛾⊢𝒯𝛼→𝛽e 𝛾⊢𝒯𝛼, então 𝛾⊢𝒯𝛽 (PC) Se 𝛼⊢𝒯𝛽então ⊢𝒯𝛼→𝛽

1. 𝛼⊢𝒯𝛼→𝛽

2. 𝛼⊢𝒯𝛼 Id

3. 𝛼⊢𝒯𝛽 1, 2 MP’

4. ⊢𝒯𝛼→𝛽 3 PC

As respostas livres de contração, portanto, devem rejeitar um ou outro desses dois prin- cípios para o condicional de uma teoria Curry-completa não trivial. Consequentemente, duas subcategorias de teóricos na categoria (I) podem ser identificadas:

(Ia) Uma resposta livre de contração forte36 nega que →obedece a MP’ (por exemplo, Mares & Paoli 2014; Slaney 1990; Weir 2015; Zardini 2011).

(Ib) Uma resposta livre de contração fraca37 aceita que →obedece a MP’, mas nega que obedece a PC (por exemplo, Field 2008; Beall 2009; Nolan 2016).

A razão pela qual as respostas livres de contração na categoria (Ib) são consideradas “fracas” é que, como os passos 1–3 mostram, elas aceitam o princípio de contração segundo o qual se 𝛼⊢𝒯𝛼→𝛽, então 𝛼⊢𝒯𝛽.

Proponentes das respostas livres de contração fortes sustentam que MP’ não expressa adequadamente a forma relevante do modus ponens. Eles geralmente apresentam sua pró- pria versão dessa regra em um framework “subestrutural”, especificamente um que nos per- mite distinguir entre o que se segue de uma premissa considerada uma vez e o que se segue

36Strongly contraction-free response, no original. (N. do T.) 37Weakly contraction-free response, no original. (N. do T.)

da mesma premissa considerada duas vezes. (Ver verbete sobre lógicas subestruturais). Consequentemente, MP’ precisa ser substituído por:

(MP”) Se 𝛾⊢𝒯𝛼→𝛽e 𝛾⊢𝒯𝛼, então 𝛾, 𝛾⊢𝒯𝛽 E a regra da “contração estrutural” precisa ser rejeitada: (sCont) Se Γ, 𝛾, 𝛾⊢𝒯𝛽, então Γ, 𝛾⊢𝒯𝛽 É porque rejeitam a contração estrutural que as respostas livres de contração fortes podem afirmar que preservam modus ponens apesar de rejeitar MP’. (Ver Shapiro 2011, Zardini 2013, e Ripley 2015a).

Respostas livres de contração fortes também precisam bloquear uma derivação de MP’ usando um par de princípios envolvendo conjunção:

(MP’∧) Se 𝛾⊢𝒯𝛼→𝛽e 𝛿⊢𝒯𝛼, então 𝛾∧𝛿⊢𝒯𝛽 (Idem∧) As sentenças 𝛼e 𝛼∧𝛼são intersubstituíveis de acordo com 𝑇

1. 𝛾⊢𝒯𝛼→𝛽

2. 𝛾⊢𝒯𝛼

3. 𝛾∧𝛾⊢𝒯𝛽 1, 2 MP’∧

4. 𝛾⊢𝒯𝛽 3 Idem∧

Evitar essa derivação de MP’ exige negar que exista uma conjunção ∧que obedeça tanto a MP’∧quanto a Idem∧. Segundo muitos proponentes de respostas livres de contração fortes (por exemplo, Mares & Paoli 2014; Zardini 2011), um tipo de conjunção — o tipo “multiplicativo” ou “de fusão” — obedece a MP’∧, mas não a Idem∧, enquanto outro tipo — o tipo “aditivo” — obedece a Idem∧, mas não a MP’∧(ver verbete sobre lógica linear, bem como Ripley 2015a). Se o framework subestrutural discutido acima for utilizado, a falha de 38 MP’∧se dá pelo fato de que, para a conjunção aditiva, 𝛾, 𝛿⊢𝒯𝛽não é equivalente a 𝛾∧𝛿⊢𝒯𝛽.

Quanto às respostas livres de contração fracas, a falha de PC foi por vezes motivada usando a “semântica de mundos” do tipo que implica uma distinção entre mundos logica- mente possíveis e impossíveis (por exemplo, Beall 2009; Nolan 2016). Para refutar PC, precisamos da verdade de 𝛼⊢𝒯𝛽e da falsidade de ⊢𝒯𝛼→𝛽. Nas abordagens de

38The failure of, no original. (N. do T.)

“mundos” alvo, ⊢𝒯é definido como preservação de verdade sobre um subconjunto próprio de mundos (em um modelo), a saber, os “mundos possíveis” do modelo. Portanto, 𝛼⊢𝒯𝛽 ser verdadeiro significa não haver nenhum mundo possível (em nenhum modelo) no qual 𝛼 é verdadeiro e 𝛽não o é. Por sua vez, para refutar ⊢𝒯𝛼→𝛽precisamos de um mundo possível no qual 𝛼→𝛽não seja verdadeiro. Como isso acontece? Porque os conectivos são definidos de uma forma que leva em conta todos os (tipos de) mundos no modelo (pos- síveis e, se houver, impossíveis), há uma opção para 𝛼→𝛽não ser verdadeiro39 em um mundo possível em virtude de 𝛼ser verdadeiro e 𝛽não o ser em um mundo impossível. E é justamente isso que acontece nas abordagens alvo. (A maneira exata de definir as con- dições de veradade-em-um-mundo e falsidade-em-um-mundo para o conectivo depende da exata abordagem de “mundos” em questão).

4.2.2 Respostas livres de desprendimento

Respostas livres de desprendimento devem bloquear uma derivação direta de MP ba- seada em um princípio de transitividade juntamente com a recíproca da prova condicional de premissa única:

(Trans) Se 𝛼⊢𝒯𝛽e ⊢𝒯𝛼, então ⊢𝒯𝛽 (RPC)40 Se ⊢𝒯𝛼→𝛽, então 𝛼⊢𝒯𝛽

1. ⊢𝒯𝛼→𝛽

2. ⊢𝒯𝛼

3. 𝛼⊢𝒯𝛽 1 RPC

4. ⊢𝒯𝛽 2, 3 Trans

Existem duas subcategorias de teóricos na categoria (II): (IIa) Uma resposta livre de desprendimento forte41 nega que →obedece a RPC (Go- odship 1996; Beall 2015).

39Being untrue, no original. (N. do T.) 40Recíproca da prova condicional. (N. do T.) 41Strongly detachment-free response, no original. (N. do T.)

(IIb) Uma resposta livre de desprendimento fraca42 aceita que →obedece a RPC, mas rejeita Trans (Ripley 2013).

A razão pela qual as respostas livres de desprendimento na categoria (IIb) são consi- deradas “fracas” é que RPC, que essas respostas aceitam, pode ser visto como um tipo de princípio de desprendimento43 para o condicional.

Uma estratégia para responder à alegação de que as respostas livres de desprendi- mento são contra-intuitivas tem sido apelar para uma conexão entre consequência e nossa aceitação e rejeição de sentenças. De acordo com essa conexão, sempre que é o caso que 𝛼⊢𝒯𝛽, isso significa (ou pelo menos implica) que é incoerente, à luz da teoria 𝒯, aceitar 𝛼enquanto se rejeita 𝛽(ver Restall 2005). Agora suponha que, à luz de uma teoria 𝒯, é incoerente rejeitar 𝛼e também é incoerente aceitar 𝛼enquanto se rejeita 𝛽. Então, Ripley (2013) argumenta, não há nada de incoerente, segundo os critérios da teoria, em rejeitar 𝛽, desde que também não se aceite 𝛼. Há, portanto, espaço para abandonar Trans e ado- tar uma resposta livre de desprendimento fraca ao paradoxo de Curry. A defesa de Beall da abordagem livre de desprendimento forte baseia-se em considerações relacionadas. Ele argumenta, em suma, que um princípio mais fraco que RPC pode desempenhar o papel re- levante na restrição de combinações de aceitação e rejeição de sentenças, incluindo 𝛼, 𝛽e 𝛼→𝛽.

4.2.3 Aplicação ao Argumento Informal

As abordagens para o Paradoxo de Curry acima distinguidas apontam falhas em dife- rentes inferências e subconclusões do argumento paradoxal informal na seção 1.1. Uma resposta livre de contração forte corresponde ao bloqueio do passo (3) desse argumento, uma vez que rejeita MP’. Uma resposta livre de contração fraca, em vez disso, bloqueia o passo (4), já que rejeita PC. Nenhum tipo de resposta livre de desprendimento aceitará o raciocínio no passo (3). Como aceitam Cont, as respostas livres de desprendimento nos permitem derivar a conclusão de (4), da qual as respostas livres de desprendimento fracas permitem ainda derivar a conclusão de (3) por meio de RPC. Contudo, ambas as resposta livre de desprendimento encontram falhas no movimento final, por meio de MP, até (6).

42Weakly detachment-free response, no original. (N. do T.) 43Detachment principle, no original. (N. do T.)

5. A Significância do Paradoxo de Curry

Nesta seção, explicamos algumas lições distintivas que podem ser aprendidas ao consi- derar o Paradoxo de Curry. Para discussões sobre os tipos de significância que as versões do Paradoxo de Curry compartilham com paradoxos relacionados, consulte os verbetes so- bre o Paradoxo de Russell e o Paradoxo do Mentiroso.

5.1 Frustrando Esperanças por Soluções de Paradoxos de Negação

Começando com Church (1942), Moh (1954), Geach (1955), Löb (1955) e Prior (1955), discussões sobre o Paradoxo de Curry tem enfatizado o fato de que ele difere do Paradoxo de Russell e do Paradoxo do Mentiroso, no que ele não “envolve essencialmente negação” (Anderson 1975: 128).44 Uma razão pela qual o status “livre de negação” do paradoxo de Curry é importante é que isso torna o paradoxo resistente a algumas resoluções que poderiam ser adequadas para tais “paradoxos de negação”.

Geach argumenta que o paradoxo de Curry representa um problema para qualquer pro- ponente de uma teoria da verdade ingênua ou uma teoria de conjuntos ingênua que, diante de paradoxos de negação,

...poderia esperar evitar [esses paradoxos] usando um sistema lógico no qual ‘𝑝se e somente se não-𝑝’ fosse um teorema para algumas interpretações de ‘𝑝’ sem que pudéssemos inferir daí qualquer sentença arbitrária... (Geach 1955: 71)

O problema, diz ele, é que o Paradoxo de Curry “não pode ser resolvido apenas adotando um sistema que contém um tipo estranho de negação”. Em vez disso, “se queremos manter a visão ingênua de verdade ou a visão ingênua de classes, então devemos modificar as regras de inferência elementares relacionadas a ‘se”’(1955: 72). O ponto de vista de Geach

44Contrapartes do Lema do Paradoxo de Curry podem ser formuladas utilizando princípios envolvendo negação. Por exemplo, ¬𝛼⊢𝒯𝛼→𝛽junto à clássica regra reductio

Se ¬𝛼⊢𝒯𝛼, então ⊢𝒯𝛼

resultam na Regra de Peirce da nota [27]. (É claro que, em uma linguagem cujo único “condicional” 𝛼→𝛽 é o condicional material ¬𝛼∨𝛽, a versão correspondente do Paradoxo de Curry envolverá negação. Nesse contexto, o Paradoxo de Curry apresenta um desafio menos distintivo.

sobre a significância do paradoxo de Curry é ecoada por Meyer, Routley e Dunn (1979: 127). Eles concluem que o Paradoxo de Curry frustra aqueles que “tinham esperança de que enfraquecer os princípios clássicos de negação” resolveria o Paradoxo de Russell.45

Em resumo, o ponto é que existem lógicas não-clássicas com princípios de negação fra- cos que resolvem o Paradoxo de Russell e o Paradoxo do Mentiroso, mas que permanecem vulneráveis ao Paradoxo de Curry. Estas são lógicas com as seguintes características:

(a) Elas podem servir como base para uma teoria não-trivial segundo a qual alguma sentença é intersubstituível com sua própria negação.

(b) Elas não podem servir como base para uma teoria não-trivial que seja Curry-completa. Apesar de não estar claro quais lógicas Geach tinha em mente, existem de fato lógi- cas não-clássicas que atendem a essas duas condições. Teorias baseadas nessas lógicas permanecem, consequentemente, vulneráveis ao paradoxo de Curry.

5.1.1 Soluções Paraconsistentes Frustradas

Meyer, Routley e Dunn (1979) chamam atenção para uma classe de lógicas que satis- fazem as condições (a) e (b). Elas estão entre as lógicas paraconsistentes, que são lógicas segundo as quais uma sentença juntamente com sua negação não implicará qualquer sen- tença arbitrária. Lógicas paraconsistentes podem ser usadas para obter teorias que resol- vem os paradoxos de Russell e do Mentiroso, ao abraçar a inconsistência da negação sem sucumbir à trivialidade.

De acordo com uma tal teoria 𝒯, sentenças 𝜆e ¬𝜆podem ser intersubstituíveis, desde que tenhamos tanto ⊢𝒯𝜆quanto ⊢𝒯¬𝜆. Tais teorias são “glutty”, no sentido de que afirmam alguma sentença junto com sua negação (ver verbete sobre dialeteísmo). No en- tanto, várias lógicas paraconsistentes proeminentes não podem servir como base para teo- rias Curry-completas, sob pena de trivialidade. Diz-se por vezes que tais lógicas falham em ser “Curry paraconsistentes” (Slaney 1989).47

45Assim como Geach, eles acrescentam que o Paradoxo de Curry mostra que “as propriedades de implicação... bastam para acabar com a gente”46. (Por “implicação”, eles querem dizer um condicional; ver nota [50].) 47Meyer et al. (1979) citam as lógicas de relevância 𝐸e 𝑅; o mesmo é verdade para a lógica de relevância livre de contração 𝑅𝑊𝑋(Slaney 1989). Respostas glutty ao paradoxo que admitem teorias Curry-completas incluem Priest 2006, Beall 2009 e Beall 2015.

5.1.2 Soluções Paracompletas Frustradas

Muitas das lógicas não-clássicas que foram propostas para fundamentar respostas ao Paradoxo de Russell e ao Paradoxo do Mentiroso são lógicas paracompletas, lógicas que rejeitam a lei do terceiro excluído. Essas lógicas possibilitam teorias “gappy”. Em particular, onde 𝜆e ¬𝜆são intersubstituíveis de acordo com uma tal teoria 𝒯, não será o caso que ⊢𝒯𝜆∨¬𝜆. Algumas dessas lógicas paracompletas também atendem às condições (a) e (b).

Um exemplo é a lógica Ł3, baseada nas tabelas de verdade trivalorada de Łukasiewicz (ver, por exemplo, Priest 2008). Uma vez que satisfaz a condição (a), Ł3 oferece uma pos- sível resposta ao Paradoxo de Russell e ao Paradoxo do Mentiroso — em particular, uma resposta “gappy”. No entanto, considere o condicional iterado 𝛼→(𝛼→𝛽), que abrevi- amos como 𝛼⇒𝛽. Suponha que uma sentença de Curry para 𝜋e uma teoria 𝒯baseada em Ł3 seja redefinida como sendo48 qualquer sentença 𝜅intersubstituível com 𝜅⇒𝜋. En- tão 𝒯cumprirá todas as condições do Lema do Paradoxo de Curry, como foi inicialmente notado por Moh (1954). Portanto, desde que haja um 𝜅intersubstituível com 𝜅⇒𝜋de acordo com 𝒯, então ⊢𝒯𝜋. Consequentemente, Ł3 não servirá como fundamento de uma resposta ao Paradoxo de Curry.49

Resumindo: o Paradoxo de Curry continua sendo um obstáculo para certas abordagens que, em outros casos, serviram como caminhos viáveis para a resolução de paradoxos se- mânticos por meio de teorias “glutty” ou “gappy”. Como resultado, a necessidade de evitar o Paradoxo de Curry desempenhou papel significativo no desenvolvimento de lógicas não- clássicas (por exemplo, Priest 2006; Field 2008).

5.2 Em Direção à uma Estrutura Geral de Paradoxo

O status “livre de negação” do Paradoxo de Curry é importante por uma segunda razão. Prior faz a seguinte importante observação:

48Redefined to be any sentence 𝜅, no original. (N. do T.) 49Ver também Restall 1993. Geach cita o artigo de Moh, mas há poucas razões para pensar que ele tinha 3 em mente como uma lógica com a qual se “poderia ... esperar” evitar o Paradoxo do Mentiroso, mas que permanece vulnerável ao Paradoxo de Curry. Isso porque as sentenças de Curry em relação ao condicional primitivo →, que falha em satisfazer Cont, não representam problema para uma teoria baseada em 3. Respostas gappy para o paradoxo que admitem teorias Curry-completas não-triviais incluem Kripke 1975, White 1979 e Field 2008.

Podemos ... dizer não apenas que o Paradoxo de Curry não envolve negação, mas que até mesmo o Paradoxo de Russell pressupõe apenas as propriedades da negação que esta compartilha com a implicação. (Prior 1955: 180)50

O que ele tem em mente é que o Paradoxo de Russell e o Paradoxo de Curry podem ser entendidos como resultando da mesma estrutura geral, que pode ser instanciada tanto usando negação quanto usando uma condicional.51

A estrutura geral pode ser explicitada definindo um tipo de conectivo unário que engen- dra52 o Paradoxo de Curry e mostrando como esse tipo é exemplificado tanto pela negação quanto por um conectivo unário definido em termos de uma condicional.

Definição 3: (Conectivo de Curry) Seja 𝜋uma sentença na linguagem da teoria 𝒯. O conectivo unário ⊙é um conectivo de Curry para 𝜋e 𝒯se satisfaz dois princípios:

(P1) Se ⊢𝒯𝛼e ⊢𝒯⊙𝛼, então ⊢𝒯𝜋. (P2) Se 𝛼⊢𝒯⊙𝛼, então ⊢𝒯⊙𝛼 Lema do Paradoxo de Curry Generalizado: Suponha que 𝒯seja tal que Id é válido e que, para algum par de sentenças 𝜋e 𝜇, (i) 𝜇e ⊙𝜇são intersubstituíveis de acordo com 𝒯 e (ii) ⊙é um conectivo de Curry para 𝜋e 𝒯. Nesse caso, ⊢𝒯𝜋.53

Prova:

1. 𝜇⊢𝒯𝜇 Id

2. 𝜇⊢𝒯⊙𝜇 1 Curry-intersubstitutividade

50Ver também Curry & Feys 1958: 259. Por “implicação”, Prior quer dizer uma condicional. Alguns anos antes, Quine havia notado que o uso de “condicional” no lugar de “implicação” está ”encorajadoramente em ascensão” (1953: 451). 51O fato de que o Paradoxo de Curry chama atenção para essa estrutura geral pode ser o que Curry et al. (1972) tinham em mente quando se referem ao Paradoxo de Curry como “o paradoxo de Russell generalizado”. No entanto, o ponto deles é provavelmente diferente, ou seja, que o Paradoxo de Russell se torna um caso especial do paradoxo de Curry (em sua forma conjuntista ou em teoria de propriedades), desde que ¬𝛼seja definido como 𝛼→⊥, como é possível nas lógicas intuicionista e clássica. 52Gives rise to, no original. (N. do T.) 53O mesmo resultado é obtido se o requerimento de que ⊙seja um conectivo de Curry for substituído pelo requerimento de que seja um conectivo de Curry’, definido substituindo P2 por: (P2’) Se ⊙𝛼⊢𝒯𝛼, então ⊢𝒯𝛼. (Ver nota 16.) Para o que são, de fato, várias outras maneiras de generalizar o Lema do Paradoxo de Curry, ver Bimbó 2006 e Humberstone 2006.

3. ⊢𝒯⊙𝜇 2 P2

4. ⊢𝒯𝜇 3 Curry-intersubstitutividade

5. ⊢𝒯𝜋 3, 4 P1

O Lema do Paradoxo de Curry Generalizado pode agora ser instanciado de duas ma- neiras diferentes, de forma a produzir ou o Paradoxo de Curry, ou um paradoxo de negação.

• Para obter o Paradoxo de Curry, seja o conectivo unário ⊙tal que ⊙𝛼seja 𝛼→𝜋 e seja 𝜇uma sentença intersubstituível com 𝜇→𝜋de acordo com 𝒯. Então P1 equivale à instância de MP usada em nossa derivação do Lema do Paradoxo de Curry, enquanto P2 não é nada além de nossa regra Cont.

(MP) Se ⊢𝒯𝛼→𝛽e ⊢𝒯𝛼então ⊢𝒯𝛽 (Cont) Se 𝛼⊢𝒯𝛼→𝛽então ⊢𝒯𝛼→𝛽 • Para obter um paradoxo de negação, deixe que ⊙𝛼seja ¬𝛼e seja 𝜇uma sentença intersubstituível com ¬𝜇de acordo com 𝒯.54 Então P1 equivale a uma instância de ex contradictione quodlibet (ou “explosão”), enquanto P2 é um princípio reductio.

(ECQ) Se ⊢𝒯𝛼e ⊢𝒯¬𝛼então ⊢𝒯𝛽 (Red) Se 𝛼⊢𝒯¬𝛼então ⊢𝒯¬𝛼 O ponto de Prior é que as características da negação que são relevantes para o Pa- radoxo de Russell ou para o Paradoxo do Mentiroso são esgotadas pelo seu status como um conectivo de Curry. Isso deixa claro por que esses paradoxos não dependem de pro- priedades55 da negação, como a lei do terceiro excluído ou a eliminação da dupla negação, que não se mantêm56 em teorias não-clássicas onde a negação permanece um conectivo de Curry (por exemplo, em teorias intuicionistas, onde ECQ e Red ambos se mantêm).57

54No caso do Paradoxo de Russell na teoria de conjuntos, 𝜇pode ser {𝑥∶𝑥∉𝑥} ∈{𝑥∶𝑥∉𝑥}. No caso do Paradoxo do Mentiroso, 𝜇pode ser 𝑇⟨𝜆⟩, onde 𝜆é ¬𝑇⟨𝜆⟩. 55Features of negation, no original. (N. do T.) 56Fail to hold, no original. (N. do T.) 57Ver também Curry & Feys 1958: 259. Eles acrescentam: “Se insiste-se em considerar [⊙𝛼, definido como 𝛼→𝜋] como uma espécie de negação, então essa negação é uma negação mi- nimal”. Como notado abaixo, isso é, estritamente falando, incorreto. A explicação é que a prova de Curry da afirmação correspondente, em Curry 1952, assume que o condicional é caracterizado usando uma extensão do cálculo de sequentes em Curry 1950: 32–33, que inclui a regra de troca estrutural58. Isso é o que garante que 𝛼⊢(𝛼→𝜋) →𝜋, ou seja, 𝛼⊢𝒯⊙⊙𝛼.

Além disso, um conectivo de Curry não precisa ser muito parecido com uma negação. Ele pode falhar até mesmo em ser uma negação minimal (ver verbete sobre negação), já que não precisa obedecer à lei da dupla introdução:

(DI) 𝛼⊢𝒯⊙⊙𝛼. Por exemplo, suponha que ⊙𝛼seja 𝛼→𝜋. Então, para que ⊙obedeça à DI, teria que ser o caso que 𝛼⊢𝒯(𝛼→𝜋) →𝜋. Esse princípio é violado por várias teorias não- clássicas para as quais ⊙, quando definido desta maneira, qualifica-se como um conectivo de Curry.59

Resumindo: o Paradoxo de Curry aponta para uma estrutura geral instanciada por uma ampla gama de paradoxos. Esta estrutura ela mesma não envolve negação, mas também é exibida por paradoxos que (ao contrário do Paradoxo de Curry) envolvem essencialmente a negação, como o Paradoxo de Russell e o Paradoxo do Mentiroso.

A questão de saber quais paradoxos exibem uma estrutura comum torna-se importante à luz do “princípio de solução uniforme”, influentemente defendido por Priest (1994). Segundo este princípio, paradoxos que pertencem ao “mesmo tipo” devem receber o “mesmo tipo de solução”. Suponha que delimitamos um tipo de paradoxo da seguinte forma:

Definição 4: (Paradoxo de Curry Generalizado) Temos um Paradoxo de Curry em to- dos os casos onde as hipóteses anunciadas no Lema do Paradoxo de Curry Generalizado aparentam ser o caso.60

Assumindo que alguém aceita o princípio de solução uniforme, a questão se torna saber o que conta como propor uma solução uniforme para todos os paradoxos de Curry generali- zados. Em particular, é suficiente mostrar, para cada instância do tipo assim delimitado, que o que parece ser um conectivo de Curry na verdade não o é? Pareceria que isso deveria ser suficiente. Não é claro por que “uniformidade” deveria adicionalmente exigir que todos os aparentes conectivos de Curry não se qualifiquem como tais em virtude de violarem a mesma condição. Por exemplo, suponha que a negação e nosso conectivo unário definido usando →ambos aparentam satisfazer o princípio generalizado P2; no primeiro caso, por- que ¬ parece obedecer a Red e, no último caso, porque →parece obedecer a Cont. A menos que essas duas aparências compartilhem uma fonte comum (por exemplo, uma re- corrência implícita à contração estrutural, como sustentado por Zardini 2011), não há nada

59Estas incluem as lógicas de relevância 𝑇e 𝐸de Anderson & Belnap 1975, e muitas das lógicas exploradas em Brady 2006. 60Appear to hold, no original.

objetavelmente não uniforme em aceitar uma em seu valor nominal enquanto se descarta a outra como enganosa. (Para discussão sobre a questão filosófica aqui, aplicada a uma classe diferente de paradoxos, ver diálogo em Smith 2000 e Priest 2000).

Se este é o caso, o desiderato de que os paradoxos de Curry generalizados sejam re- solvidos de forma uniforme não precisa discriminar entre as diferentes soluções logicamente revisionárias que têm sido perseguidas. Estas incluem as seguintes três opções:

• Pode-se sustentar que é apenas o princípio P1 que falha quando ⊙𝛼é instanciado como ¬𝛼(para obter um paradoxo de negação), enquanto é P2 sozinho que falha quando ⊙𝛼é instanciado como 𝛼→𝜋(para obter um Paradoxo de Curry). Nessa abordagem, ECQ e Cont falham, enquanto Red e MP se mantêm. (Priest 1994, 2006).

• Pode-se sustentar que apenas P2 falha para ambas as instanciações de ⊙. Nessa abordagem, Red e Cont falham, enquanto ECQ e MP se mantêm (Field 2008; Zardini 2011).

• Pode-se sustentar que apenas P1 falha para ambas as instanciações de ⊙. Nessa abordagem, ECQ e MP falham, enquanto Red e Cont se mantêm (Beall 2015; Ripley 2013).

Assim, por exemplo, a própria abordagem de Priest seria considerada como resolvendo uniformemente o Paradoxo de Curry e o Paradoxo do Mentiroso como exemplos do paradoxo de Curry generalizado. Isso seria o caso apesar do fato de Priest avaliar as sentenças do Mentiroso como tanto verdadeiras quanto falsas, enquanto ele rejeita a afirmação de que as sentenças de Curry são verdadeiras.

Em todo caso, o Paradoxo de Curry apresenta desafios em conexão com a questão de que tipo de uniformidade deveria ser exigida das soluções para vários paradoxos (ver também Zardini 2015). Priest chama atenção para um tipo de paradoxo mais restrito do que os paradoxos de Curry generalizados, um tipo cujas instâncias incluem os paradoxos de negação mas excluem o Paradoxo de Curry. Este tipo é identificado pelo “Inclosure Schema” de Priest (2002); ver verbete sobre autorreferência. Uma disputa em andamento trata da questão de se poderia haver uma versão do Paradoxo de Curry que se qualifique como um “ inclosure paradox”, mas que resista à solução dialeteísta uniforme de Priest para tais paradoxos (ver diálogo em Beall 2014b, Weber et al. 2014, e Beall 2014a, bem como Pleitz 2015).

6. Curry-validade

Na última década (até a data desta versão do verbete), testemunhou-se um aumento significativo da atenção dada aos paradoxos de Curry, e talvez especialmente aos chama- dos Paradoxos de Curry-validade ou v-Curry (Whittle 2004; Shapiro 2011; Beall & Murzi 2013).61 V-Curry envolve sentenças de Curry que especificamente invocam a relação de consequência ou “validade” de uma teoria, através da utilização seja de uma condicional, seja de um predicado que pretende expressar a relação ⊢𝒯na linguagem da própria teoria 𝒯.

6.1 Forma de Conectivo

Para uma forma do paradoxo de v-Curry, seja o condicional mencionado na definição de uma sentença de Curry (Definição 1) um conectivo de consequência ⇒. Uma sentença com ⇒como seu operador principal deve ser interpretada da seguinte maneira: “Que 𝑝implica (de acordo com 𝒯) que 𝑞”. Agora, imediatamente obtemos versões do Paradoxo de Curry em teoria de propriedades, teoria de conjuntos ou teoria da verdade, desde que ⇒atenda às condições MP e Cont do Lema do Paradoxo de Curry.

O que torna esta instância do Lema do Paradoxo de Curry particularmente problemática é que ela apresenta um obstáculo para uma resposta comum ao Paradoxo de Curry, a saber, a resposta livre de contração fraca discutida na seção 4.2.1. Essa resposta dependia da rejeição da regra CP da prova condicional de premissa única, uma direção do “teorema de dedução” de premissa única. Mas esta é uma regra que parece difícil de resistir para um conectivo de consequência (Shapiro 2011; Weber 2014; Zardini 2013). Se 𝛽é uma consequência de 𝛼de acordo com a relação de consequência da teoria 𝒯, onde esta teoria tem ⇒como seu próprio conectivo de consequência, então 𝒯deve certamente conter a afirmação de consequência 𝛼⇒𝛽. Da mesma forma, esta variedade de Paradoxo de Curry apresenta um obstáculo para respostas livres de desprendimento, que requerem a rejeição da regra MP. Se uma teoria com seu próprio conectivo de consequência contém tanto 𝛼quanto a condicional de consequência 𝛼⇒𝛽, então ela deve certamente conter 𝛽

61Trabalhos mais recentes incluem Bacon 2015, Barrio et al. a ser publicado, Cook 2014, Field 2017, Mares & Paoli 2014, Meadows 2014, Murzi 2014, Murzi & Rossi a ser publicado, Murzi & Shapiro 2015, Nicolai & Rossi 2017, Rosenblatt 2017, Tajer & Pailos 2017, Priest 2015, Shapiro 2013 & 2015, Wansing & Priest 2015, Weber 2014, Zardini 2013 & 2014.

também. Ou, pelo menos, é o que parece. Certamente, o proponente de uma resposta livre de desprendimento fraca argumentará que MP para ⇒ilicitamente incorpora 62 transitividade (ver seção 4.2.2). Ainda assim, o que parece inescapável é a recíproca de PC: a regra RPC, que é a outra direção do teorema de dedução de premissa única. Se uma teoria contém o condicional de consequência 𝛼⇒𝛽, então certamente 𝛽segue de 𝛼de acordo com a teoria. Isso ainda excluiria uma resposta livre de desprendimento forte.

6.2 Forma de Predicado

Uma segunda forma do paradoxo de v-Curry surge para uma teoria 𝒯𝑉, cujo objeto inclui a relação de consequência de premissa única ⊢𝒯𝑉, que se verifica, de acordo com essa mesma teoria, entre sentenças em sua linguagem.63

Seja essa relação expressa pelo predicado 𝑉𝑎𝑙(𝑥, 𝑦), e suponha ainda que existe uma sentença 𝜒que seja ou 𝑉𝑎𝑙(⟨𝜒⟩, ⟨𝜋⟩), ou ao menos intersubstituível com esta de acordo com 𝒯𝑉. Uma forma do paradoxo de v-Curry emprega dois princípios que governam 𝑉𝑎𝑙, que chamamos de “desprendimento de validade”64 e “prova de validade”, seguindo Beall & Murzi (2013).

(DV) Se 𝛾⊢𝒯𝑉𝑉𝑎𝑙(⟨𝛼⟩, ⟨𝛽⟩) e 𝛾⊢𝒯𝑉𝛼então 𝛾⊢𝒯𝑉𝛽 (PV) Se 𝛼⊢𝒯𝑉𝛽então ⊢𝒯𝑉Val(⟨𝛼⟩, ⟨𝛽⟩) Usando estes princípios, obtemos o seguinte breve argumento para ⊢𝒯𝑉𝜋.

1. 𝜒⊢𝒯𝑉𝜒 Id

2. 𝜒⊢𝒯𝑉𝑉𝑎𝑙(⟨𝜒⟩, ⟨𝜋⟩) Curry-intersubstitutividade

3. 𝜒⊢𝒯𝑉𝜋 1, 2 DV

62Build in transitivity, no original. (N. do T.) 63A forma de predicado de v-Curry é discutida em detalhes por Beall & Murzi (2013); é mencionada por Whittle (2004) e Shapiro (2011). As formas de conectivo e de predicado são equivalentes desde que 𝑉𝑎𝑙(⟨𝛼⟩, ⟨𝛽⟩) e 𝛼⇒𝛽sejam intersubstituíveis de acordo com 𝒯𝑉. Consequentemente, embora a forma de predicado seja um paradoxo semântico (no sentido de que concerne a uma característica das expressões que depende de sua interpretação), ela pode ser obtida construindo uma sentença de Curry 𝜅em teoria de propriedades −ou conjuntos −intersubstituível, de acordo com 𝒯𝑉, com 𝜅⇒𝜋e garantindo que a última sentença seja, por sua vez, intersubstituível com 𝑉𝑎𝑙(⟨𝜅⟩, ⟨𝜋⟩). 64Validity detachment, no original. (N. do T.)

4. ⊢𝒯𝑉𝑉𝑎𝑙(⟨𝜒⟩, ⟨𝜋⟩) 3 PV

5. ⊢𝒯𝑉𝜒 4 Curry-intersubstitutividade

6. ⊢𝒯𝑉𝜋 4, 5 DV

Quando aplicada a esta forma de predicado de v-Curry, uma resposta livre de contração fraca resistiria à “contração” dada do passo 2 ao passo 4, rejeitando a regra PV, e uma resposta livre de desprendimento rejeitaria DV, mesmo na forma “sem premissas”65 usada no passo 6. Novamente, no entanto, ambos PV e DV “sem premissas” parecem inescapáveis à luz da interpretação pretendida do predicado 𝑉𝑎𝑙(Beall & Murzi 2013; Murzi 2014; Murzi & Shapiro 2015; Priest 2015; Zardini 2014).66 Finalmente, mesmo que DV seja rejeitado como envolvendo ilicitamente a transitividade, o que parece inescapável é a recíproca de PV. Se assim for, isso excluiria pelo menos uma resposta livre de desprendimento forte.

Uma versão possivelmente mais poderosa do argumento v-Curry67 é apresentada por Shapiro (2013) e Field (2017: 7). Esse argumento pode tomar tanto a forma de conectivo quanto a de predicado, mas não depende de PC ou PV. Aqui apresentamos a forma predi- cativa usando 𝑉𝑎𝑙. Como anteriormente, derivamos primeiro que 𝜒⊢𝒯𝑉𝜋através de DV. À luz do significado de 𝑉𝑎𝑙, a conclusão de que 𝜒⊢𝒯𝑉𝜋mostra que 𝑉𝑎𝑙(⟨𝜒⟩, ⟨𝜋⟩) é verdadeiro, ou seja, que 𝜒é verdadeiro. Mas se 𝜒é verdadeiro e 𝜒⊢𝒯𝑉𝜋, então pareceria que 𝜋deve ser também verdadeiro. Dado que respostas livres de desprendimento fracas (não-transitivas) a v-Curry permitem a derivação de 𝜒⊢𝒯𝑉𝜋, esse argumento também apresenta uma objeção a tais respostas.

6.3 Significância

Se, de fato, os paradoxos v-Curry não são suscetíveis a respostas livres de contração fracas ou respostas livres de desprendimento fortes, então (assumindo que a regra Id é man- tida) o espaço para respostas Curry-completas fica restrito a respostas livres de contração fortes e respostas livres de desprendimento fracas. As primeiras respostas, como explicado na seção 4.2.1, são tipicamente apresentadas reformulando o modus ponens (ou desprendi- mento para o predicado de validade) em um sistema de dedução subestrutural e rejeitando

65Zero-premise form, no original. (N. do T.) 66O status de regras como PV e DV é um tópico controverso: ver Field 2017. 67v-Curry reasoning, no original. (N. do T.)

a regra de contração estrutural sCont. As últimas, como explicado na seção 4.2.2, rejeitam o princípio estrutural da transitividade. Por essa razão, paradoxos v-Curry são por vezes con- siderados como motivando relações de consequências subestruturais (por exemplo, Barrio et al. a ser publicado; Beall & Murzi 2013; Ripley 2015a; Shapiro 2011, 2015).68

O debate vívido e abrangente sobre os paradoxos de v-Curry teve como resultado um progresso genuíno em nosso entendimento dos paradoxos de Curry. Ao final, o que ficou claro é que, embora os paradoxos v-Curry possam convidar diferentes resoluções em rela- ção aos paradoxos não-v-Curry, eles permanecem no mesmo molde dos paradoxos de Curry generalizados. Em particular, no modelo geral da seção 5.2, pode-se tomar ⊙como expres- sando consequência (seja como um predicado, seja como conectivo) à luz da relação ⊢𝒯 ela mesma. Isso é o cerne de v-Curry. Na medida em que existem (muitas) diferentes rela- ções de consequência (formais) definíveis em nossa linguagem (por exemplo, consequência lógica em virtude do vocabulário lógico, consequência epistêmica em virtude do vocabulário lógico-e-epistêmico, e assim por diante), existem, portanto, muitos diferentes paradoxos de v-Curry que podem surgir. Ainda assim, o espaço de soluções para estes paradoxos é o espaço de soluções para os paradoxos de Curry generalizados discutidos neste verbete.

No entanto, restam pelo menos duas razões pelas quais os paradoxos de v-Curry mere- cem atenção separada. Primeiramente, como mencionado anteriormente, duas categorias de soluções Curry-completas −as opções livres de contração fracas e livres de despren- dimento fortes −se mostraram especialmente problemáticas no caso dos paradoxos de v-Curry. Em segundo lugar, suponha que alguém trate de um Paradoxo de Curry ordinário (em teoria de propriedades, teoria de conjuntos ou semântico) de maneira Curry-completa. Ainda podem haver motivos para tratar o correspondente paradoxo de v-Curry (conectivo ou predicado) de maneira incompleta, talvez em virtude de olhar para a relação de consequên- cia de uma teoria como estando essencialmente além do alcance de qualquer conectivo ou predicado na linguagem da teoria (ver, por exemplo, Myhill 1975; Whittle 2004). Assim, uma solução “não-uniforme” aos paradoxos de Curry ordinários e suas contrapartes v-Curry pode

68De fato, Nicolai & Rossi (a ser publicado) argumentam que os paradoxos de v-Curry motivam respostas se- gundo as quais um terceiro princípio estrutural, a saber, o princípio da reflexividade 𝜙⊢𝒯𝑉𝜙codificado por Id, pode falhar em casos onde 𝜙contém um predicado expressando a relação ⊢𝒯𝑉.

−mais uma vez −ser uma não-uniformidade motivada.6970

7. Apêndice: Curry sobre o Paradoxo de Curry

7.1 Os Sistemas Alvo de Curry

Quando Curry (1942b) introduziu o paradoxo para demonstrar a inconsistência de “cer- tos sistemas de lógica formal”, os sistemas que ele tinha em mente eram teorias de aplicação funcional, especificamente o cálculo lambda não tipado de Church e a própria lógica combi- natória de Curry (Church 1932; Curry 1930; Seldin 2006). Além de variáveis, a sintaxe de ambos os sistemas consiste apenas em termos que denotam entidades (por exemplo, nú- meros, propriedades e proposições). Uma operação binária sobre termos forma um termo que representa o resultado da aplicação de uma entidade à outra. Por exemplo, aplicar a propriedade ser par ao número dois resulta em uma proposição verdadeira.

A hipótese fundamental de Curry é que os sistemas alvo são “combinatoriamente com- pletos”. Isso significa que “qualquer função que possamos definir intuitivamente por meio de uma variável pode ser formalmente representada como uma entidade do sistema” através do uso de um termo denotativo (Curry & Feys 1958: 5). Por exemplo, existe uma função que, aplicada a alguma entidade 𝑥, produz como resultado a aplicação de 𝑥a si mesmo.72

No cálculo lambda, essa função é formalmente representada pela expressão 𝜆𝑥.𝑥𝑥. O princípio da completude combinatória é a contraparte de Curry do princípio de abstração de propriedades (Propriedade) mencionado na seção 2 do verbete principal.

7.2 A Resposta de Curry

Curry considerava seu paradoxo como uma restrição a uma teoria de aplicação funcional adequada. Ele insistiu que a lição errada seria abandonar a abstração de propriedades irrestrita que permite à teoria conter expressões como a que corresponde à ℎna seção 2.1. Informalmente falando, este termo denota a função que, quando aplicada a um dado

69May be a motivated non-uniformity, no original. (N. do T.) 70A não uniformidade considerada no início da seção 4 se tratava de fornecer diferentes respostas para os para- doxos de Curry ordinários surgidos em diferentes domínios (como teoria de propriedades e teoria de conjuntos). A não uniformidade considerada na seção 5.2 se tratava de diferentes conectivos falhando em se qualificar71

como conectivos de Curry por diferentes razões. 72Yields the result of, no original. (N. do T.)

argumento 𝑥, produz como resultado a aplicação da função implicação à autoaplicação de 𝑥junto a uma proposição arbitrária 𝑝.

A presença desses termos paradoxais é uma vantagem, pois permite que os paradoxos sejam representados no sistema onde é possível analisá-los. (Curry 1942a: 56n14a)

Curry também criticou as tentativas de resolver o paradoxo por meio da adoção de uma lógica não-clássica para o condicional. Ele afirmou que as lógicas disponíveis para desem- penhar esse papel eram ou ad hoc ou falhavam em ser “adequadas para a matemática” (Curry & Feys 1958: 261).

Para entender a lição que Curry extraiu de seu paradoxo, deve-se ter em mente que sua formulação não envolve sentenças de Curry, mas sim termos de Curry. No lugar da sentença ℎ𝜖ℎda seção 2.1, ele emprega um termo que denota o resultado da aplicação de uma certa função a si mesma. Segundo ele, o termo em questão é uma expressão denotativa significativa73, mas falha em “denotar uma proposição” (Curry 1942a: 62). No entanto, os princípios lógicos usados para derivar o paradoxo são ditos ser princípios que se aplicam apenas a proposições.

A abordagem de Curry não está disponível como resposta às versões do paradoxo consi- deradas no verbete principal. Isso ocorre porque, como agora é padrão, expressões como ℎ 𝜖ℎ, 𝑐∈𝑐e 𝑇⟨𝜉⟩são tratadas como sentenças, e não como nomes que denotam entidades. Apesar disso, uma contraparte de sua abordagem sustenta que essas sentenças, embora significativas, falham em expressar proposições. Diversos comentários de Kripke (1975; es- pecialmente pp. 699–700) sugerem que essa é uma maneira de entender sua resposta ao paradoxo em teoria da verdade. Para uma defesa mais recente dessa abordagem, que é um exemplo do que a seção 4 chama de abordagem de Curry-incompletude, ver Goldstein 2000.

7.3 A Dívida Professada de Curry para com Carnap

Curry observa que “a ideia central” de sua derivação do paradoxo foi “sugerida por al- gum trabalho de R. Carnap” (Curry 1942b). Ele cita Carnap 1934, a parte relevante da qual

73Meaningful denoting expression, no original. (N. do T.)

aparece na tradução como §60a-d da edição expandida em inglês da Sintaxe Lógica da Lin- guagem74 de Carnap (1937). Essa observação é intrigante, já que a discussão de Carnap não contém nada que se assemelhe à prova de Curry de seu resultado central, a saber, o Lema do qual o Lema do Paradoxo de Curry da seção 3.1 é uma variante. A discussão de Carnap se concentra sobre o paradoxo de propriedades de Russell e no paradoxo semân- tico de Grelling, as mesmas duas fontes em que Curry se apoia para obter suas sentenças paradoxais (ver seção 2).

No entanto, Curry também direciona o leitor para Hilbert & Bernays 1939 para um “re- sumo” do trabalho de Carnap que inspirou seu resultado central. Essa referência sugere que ele pode ter tido em mente o precursor do lema diagonal generalizado citado por Carnap em §60c de Sintaxe Lógica da Linguagem (e apresentado em §35). Carnap escreve em §60c:

É possível construir, para toda e cada ... propriedade formulável em 𝑆, uma sentença de 𝑆, 𝔖1, tal que 𝔖1 atribui essa propriedade ... a si mesma.

Se esta é a afirmação que Curry tinha em mente, a “ideia central” seria a aplicabilidade geral do resultado do ponto fixo de Gödel para qualquer propriedade definível, e não apenas para propriedade de não ser provável. Isso pode ter sugerido a Curry a possibilidade de um paradoxo que envolve implicação em vez de negação. (Ver os verbetes sobre paradoxos e lógica contemporânea e os teoremas de incompletude de Gödel.)

Referências Bibliográficas

Alan Ross Anderson. Fitch on consistency. In Alan Ross Anderson, Ruth Barcan Marcus,

and R. M. Martin, editors, The Logical Enterprise, pages 123–141. Yale University Press, New Haven, CT, 1975. Alan Ross Anderson and Jr. Belnap, Nuel D. Entailment: the Logic of Relevance and Neces-

sity, volume 1. Princeton University Press, Princeton, NJ, 1975. Alan Ross Anderson, Ruth Barcan Marcus, and R. M. Martin, editors. The Logical Enterprise.

Yale University Press, New Haven, CT, 1975. E. J. Ashworth. Language and Logic in the Post-Medieval Period. Reidel, Dordrecht, 1974. Andrew Bacon. Paradoxes of logical equivalence and identity. Topoi, 34(1):89–98, 2015. doi:

10.1007/s11245-013-9193-8.

74Carnap, R., Logical Syntax of Language; 1937.

Eduardo Barrio, Lucas Rosenblatt, and Diego Tajer. Capturing naive validity in the cut-free

approach. Synthese, forthcoming. doi: 10.1007/s11229-016-1199-5. first online 1 Sep- tember 2016. Jc Beall. Spandrels of Truth. Oxford University Press, Oxford, 2009. doi: 10.1093/acprof:

oso/9780199268733.001.0001. Jc Beall. End of inclosure. Mind, 123(491):829–849, 2014a. doi: 10.1093/mind/fzu075. Jc Beall. Finding tolerance without gluts. Mind, 123(491):791–811, 2014b. doi: 10.1093/

mind/fzu081. Jc Beall. Free of detachment: Logic, rationality, and gluts. Noûs, 49(2):410–423, 2015. doi:

10.1111/nous.12029. Jc Beall and Julien Murzi. Two flavors of curry’s paradox. Journal of Philosophy, 110(3):

143–165, 2013. doi: 10.5840/jphil2013110336. Katalin Bimbó. Curry-type paradoxes. Logique & Analyse, 49(195):227–240, 2006. Ross Brady. Universal Logic. CSLI Publications, Stanford, CA, 2006. M. W. Bunder. Tautologies that, with an unrestricted comprehension axiom, lead to inconsis-

tency or triviality. Journal of Non-Classical Logic, 3(2):5–12, 1986. Tyler Burge. Semantical paradox. Journal of Philosophy, 76(4):169–198, 1979. doi: 10.

2307/2025724. Rudolf Carnap. Die antinomien und die unvollständigkeit der mathematik. Monatshefte für

Mathematik, 41:263–84, 1934. Rudolf Carnap. The Logical Syntax of Language. K. Paul Trench, London, 1937. Alonzo Church. A set of postulates for the foundation of logic. Annals of Mathematics, 33(2):

346–366, 1932. doi: 10.2307/1968337. Alonzo Church. Review: The inconsistency of certain formal logics by haskell b. curry. Journal

of Symbolic Logic, 7(4):170–71, 1942. doi: 10.2307/2268117. Roy T. Cook. There is no paradox of logical validity! Logica Universalis, 8(3–4):447–467,

2014. doi: 10.1007/s11787-014-0094-4. Haskell B. Curry. Grundlagen der kombinatorischen logik (teile i & ii). American Journal of

Mathematics, 52:509–536, 789–834, 1930. Haskell B. Curry. The combinatory foundations of mathematical logic. Journal of Symbolic

Logic, 7(2):49–64, 1942a. doi: 10.2307/2266302. Haskell B. Curry. The inconsistency of certain formal logics. Journal of Symbolic Logic, 7(3):

115–117, 1942b. doi: 10.2307/2269292.

Haskell B. Curry. A Theory of Formal Deducibility. Number 6 in Notre Dame Mathematical

Lectures. University of Notre Dame Press, Notre Dame, IN, 1950. [Curry 1950 available online]. Haskell B. Curry. On the definition of negation by a fixed proposition in inferential calculus.

Journal of Symbolic Logic, 17(2):98–104, 1952. doi: 10.2307/2266240. Haskell B. Curry and Robert Feys. Combinatory Logic, volume 1. North-Holland, Amsterdam,

1958. Haskell B. Curry, J. Roger Hindley, and Jonathan P. Seldin. Combinatory Logic, volume 2 of

Studies in Logic and the Foundations of Mathematics. North-Holland, Amsterdam, 1972. Hartry Field. Saving Truth from Paradox. Oxford University Press, Oxford, 2008. doi: 10.

1093/acprof:oso/9780199230747.001.0001. Hartry Field. Disarming a paradox of validity. Notre Dame Journal of Formal Logic, 58(1):

1–19, 2017. doi: 10.1215/00294527-3699865. Frederic B. Fitch. Symbolic Logic: An Introduction. Ronald Press Company, New York, 1952. Frederic B. Fitch. A method for avoiding the curry paradox. In Nicholas Rescher, editor,

Essays in Honor of Carl. G. Hempel, pages 255–265. Reidel, Dordrecht, 1969. Rohan French. Structural reflexivity and the paradoxes of self-reference. Ergo, 3(5):113–131,

2016. doi: 10.3998/ergo.12405314.0003.005. P. T. Geach. On insolubilia. Analysis, 15(3):71–72, 1955. doi: 10.1093/analys/15.3.71. Michael Glanzberg. The liar in context. Philosophical Studies, 103(3):217–251, 2001. doi:

10.1023/A:1010314719817. Michael Glanzberg. A contextual-hierarchical approach to truth and the liar paradox. Journal

of Philosophical Logic, 33(1):27–88, 2004. doi: 10.1023/B:LOGI.0000019227.09236.f5. Laurence Goldstein. A unified solution to some paradoxes. Proceedings of the Aristotelian

Society, 100(1):53–74, 2000. doi: 10.1111/j.0066-7372.2003.00003.x. Laura Goodship. On dialethism. Australasian Journal of Philosophy, 74(1):153–161, 1996.

doi: 10.1080/00048409612347131. Kurt Grelling and Leonard Nelson. Bemerkungen zu den paradoxien von russell und burali-

forti. Abhandlungen der Fries’schen Schule, 2:301–334, 1908. Anil Gupta and Nuel Belnap. The Revision Theory of Truth. MIT Press, Cambridge, MA,

1993. Volker Halbach and Albert Visser. The henkin sentence. In Maria Manzano, Ildikó Sain, and

Enrique Alonso, editors, The Life and Work of Leon Henkin, Studies in Universal Logic,

pages 249–264. Springer International, Cham, 2014. doi: 10.1007/978-3-319-09719-0\ _17. Miroslav Hanke. Implied-meaning analysis of the currian conditional. History and Philosophy

of Logic, 34(4):367–380, 2013. doi: 10.1080/01445340.2013.812832. David Hilbert and Paul Bernays. Grundlagen der Mathematik, volume II. Springer, Berlin,

1939. Lloyd Humberstone. Variations on a theme of curry. Notre Dame Journal of Formal Logic, 47

(1):101–131, 2006. doi: 10.1305/ndjfl/1143468315. Saul A. Kripke. Outline of a theory of truth. Journal of Philosophy, 72(19):690–716, 1975.

doi: 10.2307/2024634. M. H. Löb. Solution of a problem of leon henkin. Journal of Symbolic Logic, 20(2):115–118,

1955. doi: 10.2307/2266895. Edwin Mares and Francesco Paoli. Logical consequence and the paradoxes. Journal of

Philosophical Logic, 43(2–3):439–469, 2014. doi: 10.1007/s10992-013-9268-4. Toby Meadows. Fixed points for consequence relations. Logique & Analyse, 57(227):333–

357, 2014. Robert K. Meyer, Richard Routley, and J. Michael Dunn. Curry’s paradox. Analysis, 39(3):

124–128, 1979. doi: 10.1093/analys/39.3.124. Julien Murzi. The inexpressibility of validity. Analysis, 74(1):65–81, 2014. doi: 10.1093/

analys/ant096. Julien Murzi and Lorenzo Rossi. Naïve validity. Synthese, forthcoming. doi: 10.1007/

s11229-017-1541-6. first online 27 September 2017. Julien Murzi and Lionel Shapiro. Validity and truth-preservation. In Theodora Achourioti, Henri

Galinon, José Martínez-Fernández, and Kentaro Fujimoto, editors, Unifying the Philosophy of Truth. Springer, Dordrecht, 2015. doi: 10.1007/978-94-017-9673-6\_22. John Myhill. Levels of implication. In Alan Ross Anderson, Ruth Barcan Marcus, and R. M.

Martin, editors, The Logical Enterprise, pages 179–185. Yale University Press, New Ha- ven, CT, 1975. Carlo Nicolai and Lorenzo Rossi. Principles for object-linguistic consequence: from logical to

irreflexive. Journal of Philosophical Logic, forthcoming. doi: 10.1007/s10992-017-9438-x. first online 20 June 2017. Daniel Nolan. Conditionals and curry. Philosophical Studies, 173(10):2629–2649, 2016. doi:

10.1007/s11098-016-0666-7.

Martin Pleitz. Curry’s paradox and the inclosure scheme. In Pavel Arazim and Michal Dančák,

editors, Logica Yearbook 2014. College Publications, London, 2015. Graham Priest. The structure of the paradoxes of self-reference. Mind, 103(409):25–34,

1994. doi: 10.1093/mind/103.409.25. Graham Priest. On the principle of uniform solution: A reply to smith. Mind, 109(433):123–

126, 2000. doi: 10.1093/mind/109.433.123. Graham Priest. Beyond the Limits of Thought. Oxford University Press, Oxford, 2002. doi:

10.1093/acprof:oso/9780199254057.001.0001. Graham Priest. In Contradiction. Oxford University Press, Oxford, 2006. doi: 10.1093/acprof:

oso/9780199263301.001.0001. Expanded edition (first published 1987). Graham Priest. An Introduction to Non-Classical Logic: From If to Is. Cambridge University

Press, Cambridge, second edition, 2008. doi: 10.1017/CBO9780511801174. Graham Priest. Fusion and confusion. Topoi, 34(1):55–61, 2015. doi: 10.1007/ s11245-013-9175-x. A. N. Prior. Curry’s paradox and 3-valued logic. Australasian Journal of Philosophy, 33(3):

177–82, 1955. doi: 10.1080/00048405585200201. W. V. O. Quine. Mr. strawson on logical theory. Mind, 62(248):433–451, 1953. doi: 10.1093/

mind/LXII.248.433. Stephen Read. Self-reference and validity revisited. In Mikko Yrjönsuuri, editor, Medieval

Formal Logic, pages 183–196. Kluwer Academic Publishers, Dordrecht, 2001. doi: 10. 1007/978-94-015-9713-5_7. Greg Restall. How to be really contraction free. Studia Logica, 52(3):381–91, 1993. doi:

10.1007/BF01057653. Greg Restall. On Logics Without Contraction. PhD thesis, The University of Queensland,

1994. Restall 1994 available online. Greg Restall. Multiple conclusions. In Petr Hájek, Luis Valdés-Villanueva, and Dag Wes-

terståhl, editors, Logic, Methodology and the Philosophy of Science: Proceedings of the Twelfth International Congress, pages 189–205. College Publications, London, 2005. Res- tall 2005 available online. David Ripley. Paradoxes and failures of cut. Australasian Journal of Philosophy, 91:139–164,

2013. doi: 10.1080/00048402.2011.630010. David Ripley. Comparing substructural theories of truth. Ergo, 2(13):299–328, 2015a. doi:

10.3998/ergo.12405314.0002.013.

David Ripley. Contraction and closure. Thought, 4(2):131–138, 2015b. doi: 10.1002/tht3.166. Susan Rogerson. Natural deduction and curry’s paradox. Journal of Philosophical Logic, 36

(2):155–179, 2007. doi: 10.1007/s10992-006-9032-0. Susan Rogerson and Greg Restall. Routes to triviality. Journal of Philosophical Logic, 33(4):

421–436, 2004. doi: 10.1023/B:LOGI.0000036853.44128.8f. Lucas Rosenblatt. Naive validity, internalization, and substructural approaches to paradox.

Ergo, 4(4):93–120, 2017. doi: 10.3998/ergo.12405314.0004.004. Jonathan P. Seldin. The logic of curry and church. In Dov M. Gabbay and John Woods,

editors, Handbook of the History of Logic, Volume 5: Logic from Russell to Church, pages 819–873. Elsevier, Amsterdam, 2006. Lionel Shapiro. Deflating logical consequence. The Philosophical Quarterly, 61(243):320–42,

2011. doi: 10.1111/j.1467-9213.2010.678.x. Lionel Shapiro. Validity curry strengthened. Thought, 2:100–107, 2013. doi: 10.1002/tht3.80. Lionel Shapiro. Naive structure, contraction and paradox. Topoi, 34(1):75–87, 2015. doi:

10.1007/s11245-014-9235-x. Moh Shaw-Kwei. Logical paradoxes for many-valued systems. Journal of Symbolic Logic,

19(1):37–40, 1954. doi: 10.2307/2267648. Keith Simmons. Universality and the Liar: An Essay on Truth and the Diagonal Argument.

Cambridge University Press, Cambridge, 1993. John Slaney. Rwx in not curry paraconsistent. In Graham Priest, Richard Routley, and

Jean Norman, editors, Paraconsistent Logic: Essays on the Inconsistent, pages 472–480. Philosophia, Munich, 1989. John Slaney. A general logic. Australasian Journal of Philosophy, 68(1):74–88, 1990. doi:

10.1080/00048409012340183. Nicholas J. J. Smith. The principle of uniform solution (of the paradoxes of self-reference).

Mind, 109(433):117–122, 2000. doi: 10.1093/mind/109.433.117. Diego Tajer and Federico Pailos. Validity in a dialetheist framework. Logique & Analyse, 60

(238):191–202, 2017. Johan van Benthem. Four paradoxes. Journal of Philosophical Logic, 7(1):49–72, 1978. doi:

10.1007/BF00245920. Heinrich Wansing and Graham Priest. External curries. Journal of Philosophical Logic, 44

(4):453–471, 2015. doi: 10.1007/s10992-014-9336-4. Zach Weber. Naïve validity. The Philosophical Quarterly, 64(254):99–114, 2014. doi: 10.

1093/pq/pqt016. Zach Weber, David Ripley, Graham Priest, Dominic Hyde, and Mark Colyvan. Tolerating

gluts. Mind, 123(491):813–828, 2014. doi: 10.1093/mind/fzu057. Alan Weir. A robust non-transitive logic. Topoi, 34(1):99–107, 2015. doi: 10.1007/ s11245-013-9176-9. Richard B. White. The consistency of the axiom of comprehension in the infinite-valued

predicate logic of łukasiewicz. Journal of Philosophical Logic, 8(1):509–534, 1979. doi: 10.1007/BF00258447. Bruno Whittle. Dialetheism, logical consequence and hierarchy. Analysis, 64:318–26, 2004.

doi: 10.1093/analys/64.4.318. Elia Zardini. Truth without contra(di)ction. Review of Symbolic Logic, 4(4):498–535, 2011.

doi: 10.1017/S1755020311000177. Elia Zardini. Naive modus ponens. Journal of Philosophical Logic, 42(4):575–593, 2013. doi:

10.1007/s10992-012-9239-1. Elia Zardini. Naive truth and naive logical properties. Review of Symbolic Logic, 7(2):351–

384, 2014. doi: 10.1017/S1755020314000045. Elia Zardini. Getting one for two, or the contractors’ bad deal. towards a unified solution to the

semantic paradoxes. In Theodora Achourioti, Henri Galinon, José Martínez-Fernández, and Kentaro Fujimoto, editors, Unifying the Philosophy of Truth. Springer, Dordrecht, 2015. doi: 10.1007/978-94-017-9673-6_23.
