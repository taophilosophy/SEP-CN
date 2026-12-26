<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701043__bayes-theorem", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "bayes-theorem", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Teorema de Bayes

Teorema de Bayes*

Autoria: James Joyce Tradução: Débora de Oliveira Silva & Sérgio R. N. Miranda

Revisão: Guilherme A Cardoso

O Teorema de Bayes é uma fórmula matemática simples utilizada para o cálculo de probabilidades condicionais. Esse teorema tem grande destaque nas abordagens subjetivistas ou Bayesianas da epistemologia, estatística e lógica indutiva. Os subjetivistas, que sustentam que a crença racional é regida pelas leis da probabilidade, apoiam-se fortemente nas probabilidades condicionais em suas teorias da evidência e modelos de aprendizagem empírica. O Teorema de Bayes é central nessas abordagens por simplificar o cálculo de probabilidades condicionais e esclarecer significativamente as características da posição subjetivista. De fato, o insight central do Teorema — de que uma hipótese é confirmada por qualquer conjunto de dados que a torne provável — é a base de

*JOYCE, J. “Bayes’ Theorem”, In: ZALTA, E. N. (ed.) Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/bayes-theorem/>. Acesso em: 05 jan. 2022.

The following is the translation of the entry on Bayes’ Theorem by James Joyce in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/bayes-theorem/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

toda metodologia subjetivista.

1. Probabilidades Condicionais e Teorema de Bayes

A probabilidade de uma hipótese H condicionada a um conjunto de dados E é a razão entre a probabilidade incondicional da conjunção da hipótese com os dados e a probabilidade incondicional dos dados.

(1.1) Definição:

A probabilidade de H condicionada a E é definida como PE(H) = P(H&E)/P(E), contanto que ambos os termos dessa razão existam e P(E) > 0.54

Para ilustrar, suponha que João Ninguém é um cidadão norte-americano (escolhido aleatoriamente) vivo em 1 de janeiro de 2000. Segundo o Centro de Controle de Doenças dos Estados Unidos, dentre os 275 milhões de norte-americanos vivos naquela data, aproximadamente 2, 4 milhões morreram no decorrer do próprio ano de 2000. Já dentre os aproximadamente 16, 6 milhões de idosos (indivíduos com 75 anos ou mais), cerca de 1, 36 milhões foram a óbito. A probabilidade incondicional da hipótese de que João Ninguém morreu durante o ano 2000, H, é dada pela taxa de mortalidade da população total P(H) = 2, 4M/275M = 0, 00873. Para descobrir a probabilidade da morte de João Ninguém condicionada à informação E de que ele era idoso, dividimos a probabilidade de que ele era um idoso que morreu, ou seja, P(H&E) = 1, 36M/275M = 0, 00495, pela probabilidade de que ele era idoso, ou seja, P(E) = 16, 6M/275M = 0, 06036. Assim, a probabilidade da morte de João Ninguém dado que ele era uma pessoa idosa é PE(H) = P(H&E)/P(E) = 0, 00495/0, 06036 = 0, 082. Repare como o tamanho da população total ficou de fora dessa última equação, de modo que PE(H) é simplesmente a proporção dos idosos que morreram. Alguém poderia

54Mesmo que se possa tratar as probabilidades condicionais como básicas e até dar sentido a elas quando o evento condicionante tem probabilidade zero, manteremos aqui a definição padrão. Sempre que PE aparece, assume-se que a probabilidade de E é positiva. Para uma discussão e referências úteis sobre as probabilidades condicionais generalizadas, videRENYI, 1955; HARPER, 1976; SPHON, 1986; HAMMOND, 1994; MCGEE, 1994; JOYCE 1999, p. 201-213.

contrastar essa quantidade, que dá a taxa de mortalidade entre os idosos, com a probabilidade “inversa” de E condicionada a H, ou seja, PH(E) = P(H&E)/P(H) = 0, 00495/0, 00873 = 0, 57, que consiste na proporção de mortes na população total que ocorreram entre os idosos.

Estas são algumas consequências diretas de (1.1):

• Probabilidade: PE é uma função de probabilidade;55

• Consequência Lógica: Se E acarreta H, então PE(H) = 1; • Preservação de Certeza: Se P(H) = 1, então PE(H) = 1; • Combinação : P(H) = P(E)PE(H) + P(∼E)P∼E(H).56

O fato mais importante sobre as probabilidades condicionais é sem dúvida o Teorema de Bayes, cuja importância foi primeiramente compreendida pelo clérigo britânico Thomas Bayes em sua obra-prima publicada postumamente intitulada An Essay Toward Solving Problem in the Doctrine of Chances (BAYES, 1764). O Teorema de Bayes relaciona a probabilidade “direta” de uma hipótese condicionada a um conjunto de dados, PE(H), com a probabilidade “inversa” dos dados condicionada à hipótese, PH(E).

(1.2) Teorema de Bayes:

PE(H) = [P(H)/P(E)]PH(E).

Por conta de uma infeliz escolha de terminologia (agora inevitável), os estatísticos se referem à probabilidade inversa PH(E) como a likelihood de H

55PE deve ser uma função real, limitada entre 0 e 1, que satisfaz: Normalização:PE(T) = 1, em que T é uma verdade lógica qualquer; Aditividade Contável: PE(X) = ∑

iPE(Xi) quando {X1, X2, X3...} é qualquer conjunto de pares de proposições incompatíveis cujas disjunções formam X. 56De modo geral, se {E1, E2, E3...} é uma partição contável de proposições de evidência, a combinação acarreta que P(H) = ∑

iP(Ei)PEi(H). Pode-se considerar Ei como um conjunto de resultados de algum experimento que são mutuamente exclusivos e coletivamente exaustivos. A combinação então diz que a probabilidade incondicionada de H é a expectativa da probabilidade de H condicionada aos resultados do experimento.

dado E. 57 Ela exprime o grau com que a hipótese prevê os dados a partir da informação de fundo codificada na probabilidade P.

No exemplo previamente discutido, a condição de que João Ninguém morreu durante o ano de 2000 é um forte previsor da sua condição de idoso. De fato, a equação PH(E) = 0, 57 nos informa que 57% do total de mortes daquele ano ocorreram entre os idosos. O teorema de Bayes permite-nos usar essa informação para calcular a probabilidade “direta” da morte de João Ninguém dado que ele era idoso. O cálculo é feito multiplicando-se o “termo previsor” PH(E) pela divisão entre o número total de mortes na população e o número de idosos (P(H)/P(E) = 2, 4M/16, 6M = 0, 144). O resultado é o esperado: PE(H) = 0, 57 x 0, 144 = 0, 082.

Embora seja uma trivialidade matemática, o Teorema de Bayes é de grande valia no cálculo de probabilidades condicionais, pois as probabilidades inversas são tipicamente mais fáceis de serem determinadas e menos subjetivas do que as probabilidades diretas. Aqueles que têm opiniões diferentes sobre as probabilidades incondicionais de E e H frequentemente discordam acerca do valor de E como um indicador de H. Todavia, eles podem concordar sobre o grau com que a hipótese prevê os dados caso conheçam algum dos seguintes fatos intersubjetivamente disponíveis: (a) a probabilidade objetiva de E dado H, (b) a frequência com que eventos como E ocorrerão se H for verdadeira ou (c) o fato de que H acarreta logicamente E. Os cientistas comumente elaboram os experimentos para que as likelihoods possam ser conhecidas em alguma dessas maneiras “objetivas”. Assim, o Teorema de Bayes garante que qualquer disputa sobre o significado dos resultados experimentais possa remontar aos desacordos “subjetivos” acerca das probabilidades incondicionais de H e E.

Quando tanto PH(E) como P∼H(E) são conhecidas, quem realiza um experimento sequer precisa saber da probabilidade de E para determinar o valor de PE(H) ao usar o Teorema de Bayes.

57N.T.: A tradução de dicionário de “likelihood” é “probabilidade”, mas, obviamente, a frase “a likelihood de H dado E” não diz respeito à probabilidade de H dado E, mas sim à inversa: E dado H. Alguns optam por traduzir “likelihood” por “verossimilhança”, mas decidimos manter a expressão do original em inglês. Ambas as opções são comuns.

(1.3) Teorema de Bayes (2ª forma):58

PE(H) = P(H)PH(E)/[P(H)PH(E) + P(∼H)P∼H(E)]

Sob essa forma, o Teorema de Bayes é particularmente útil para inferirmos as causas a partir dos seus efeitos, uma vez que é razoavelmente fácil distinguir a probabilidade de um efeito dada a presença ou a ausência de uma suposta causa. Por exemplo, os médicos costumam rastrear doenças com incidência conhecida usando testes de diagnóstico com sensitividade e especificidade reconhecidas. A sensitividade do teste, i.e., sua taxa de “verdadeiro positivo”, é a fração das vezes em que os pacientes com a doença testam positivo. A especificidade do teste, i.e., sua taxa de “verdadeiro negativo”, é a proporção com que os pacientes saudáveis testam negativo. Se H for o evento em que um dado paciente tem a doença e E for o evento em que o paciente testa positivo para a doença, então a sensitividade e a especificidade do teste são dadas, respectivamente, pelas likelihoods PH(E) e P∼H(∼E), e a incidência inicial da doença na população é P(H). Dados esses inputs sobre os efeitos da doença no resultado do teste, pode-se usar (1.3) para determinar a probabilidade da doença dado um teste positivo. Para uma ilustração mais detalhada desse processo, vide Exemplo 1 do complemento deste capítulo.

2. Formas Especiais do Teorema de Bayes

O Teorema de Bayes pode ser expresso nas mais variadas formas que são úteis para diferentes propósitos. Uma dessas versões emprega o que Rudolf Carnap chamou de quociente de relevância ou razão de probabilidade [Probability Ratio (PR)] (CARNAP, 1962, p. 466). Trata-se do fator PR(H, E) = PE(H)/P(H) pelo qual a probabilidade incondicional de H deve ser multiplicada para se obter a probabilidade de H condicionada a E. O Teorema de Bayes equivale então a um princípio simples de simetria para razões de probabilidade.

58Se H1, H2, H3, ..., Hné uma partição na qual cada uma das probabilidades inversas PHi(E) é conhecida, então pode-se expressar a probabilidade direta como PE(Hi) = P(Hi)PHi(E)/[∑

jP(Hj)PHj(E)].

(1.4) Regra da Razão de Probabilidade [Probability Ratio(PR)]:

PR(H, E) = PR(E, H)

O termo da direita fornece uma medida do grau com que H prevê E. Se considerarmos que P(E) expressa a previsibilidade inicial de E dada a informação de fundo codificada em P e que PH(E) expressa a previsibilidade de E quando H é adicionada a essa informação de fundo, então PR(E, H) registra o grau com que o conhecimento de H torna E mais ou menos previsível com relação à base inicial: PR(E, H) = 0 significa que H prevê categoricamente que ∼E; PR(E, H) = 1 significa que adicionar H não altera em nada a previsão da base inicial; PR(E, H) = 1/P(E) significa que H prevê categoricamente que E. Uma vez que P(E) = PT(E), no qual T é uma verdade lógica qualquer, podemos considerar que (1.4) nos diz o seguinte:

A probabilidade de uma hipótese condicionada a um conjunto de dados é igual à probabilidade incondicional da hipótese multiplicada pelo grau com que a hipótese supera uma tautologia como um previsor dos dados.

No exemplo do João Ninguém, PR(H, E) é obtida pela comparação entre a previsibilidade da condição de idoso dado que João Ninguém morreu em 2000 e a previsibilidade dessa mesma condição quando não é fornecida qualquer informação sobre a mortalidade do indivíduo. Ao dividirmos o primeiro “termo previsor” pelo segundo obtemos PR(H, E) = PH(E)/P(E) = 0, 57/0, 06036 = 9, 44. Assim, como um previsor da condição de idoso em 2000, saber que João Ninguém morreu é mais de nove vezes melhor do que não saber se ele viveu ou morreu.

Outra forma útil do Teorema de Bayes é a Regra de Chances [Odds]. No jargão dos apostadores, a “chance” de uma hipótese é a sua probabilidade dividida pela probabilidade da sua negação: O(H) = P(H)/P(∼H). Por exemplo, uma corrida de cavalo cujas chances de ganhar uma corrida em particular sejam de 7 para 5 tem 7/12 de chances de ganho e 5/12 de chances de perda. Algo que ajuda a entender a diferença entre chances e probabilidades é pensar nas probabilidades como frações da distância entre a probabilidade de uma contradição e a de uma tautologia, de modo que P(H) = p significa que H

é p vezes tão provável de ser verdadeiro quanto uma tautologia. Por outro lado, escrever O(H) = [P(H) −P(F)]/[P(T) −P(H)] (em que F é alguma contradição lógica e T uma tautologia) deixa claro que O(H) expressa essa mesma quantidade como a razão entre o montante com que a probabilidade de H excede a de uma contradição e o montante com que a probabilidade de H é excedida pela probabilidade de uma tautologia. Desse modo, a diferença entre “falar de probabilidades” e a “falar de chances” corresponde à diferença entre dizer que “estamos a dois terços de distância do destino” e “já percorrremos o dobro do que ainda resta para chegarmos ao destino”.

O análogo da razão de probabilidade é a razão de chances [Odds Ratio (OR)] OR(H, E) = OE(H)/O(H), o fator pelo qual a chance incondicional de H deve ser multiplicada para se obter a chance de H condicionada a E. O Teorema de Bayes então equivale ao seguinte fato acerca da razão de chances:

(1.5) Regra da razão de chances [Odds Ratio (OR)]:

OR(H, E) = PH(E)/P∼H(E)

Repare a similaridade entre as regras (1.4) e (1.5). Mesmo que cada uma empregue um modo diferente para expressar probabilidades, cada uma mostra como a sua expressão para a probabilidade de H condicionada a E pode ser obtida pela multiplicação da sua expressão para a probabilidade incondicional de H por um fator que envolve probabilidades inversas.

A quantidade LR(H, E) = PH(E)/P∼H(E) que aparece em (1.5) é a razão de likelihood [Likelihood Ratio (LR)] de H dado E. Em cenários de teste como o descrito no Exemplo 1, a razão de likelihood é a taxa de verdadeiro positivo dividida pela taxa de falso positivo: LR = sensitividade/(1 −especificidade). Assim como no caso da razão de probabilidade, podemos construir a razão de likelihood como uma medida do grau com que H prevê E. Ao invés de compararmos a probabilidade de E dado H com a probabilidade incondicional de E, iremos compará-la com a probabilidade de E condicionada a ∼H. LR(H, E) é, portanto, o grau com que a hipótese supera a sua negação como uma previsora dos dados. Mais uma vez, o Teorema de Bayes nos diz como fatorar as probabilidades condicionais em probabilidades incondicionais e medidas de poder de previsão.

A chance de uma hipótese condicionada a um conjunto de dados é igual à chance incondicional da hipótese multiplicada pelo grau com que essa hipótese supera a sua negação como uma previsora dos dados.

No exemplo de João Ninguém, LR(H, E) é obtida pela comparação entre a previsibilidade da condição de idoso dado que João Ninguém morreu em 2000 e a previsibilidade dessa mesma condição dado que viveu durante todo aquele ano. Ao dividirmos o primeiro “termo previsor” pelo segundo obtemos LR(H, E) = PH(E)/P∼H(E) = 0, 57/0, 056 = 10, 12. Assim, como um previsor da condição de idoso no ano de 2000, saber que João Ninguém morreu é mais de dez vezes melhor do que saber que viveu.

As similaridades entre as versões da “razão de probabilidade” e da “razão de chances” do Teorema de Bayes podem ser ainda mais desenvolvidas se expressarmos a probabilidade de H como um múltiplo da probabilidade de alguma outra hipótese H∗usando a função da probabilidade relativa B(H, H∗) = P(H)/P(H∗). Que fique claro que B generaliza tanto P quanto O, pois P(H) = B(H, T) e O(H) = B(H, ∼H). Pela comparação dos valores condicionais e incondicionais de B obtemos o Fator de Bayes:

BR(H, H∗; E) = BE(H, H∗)/B(H, H∗)

= [PE(H)/PE(H∗)]/[P(H)/P(H∗)]

Também podemos generalizar a razão de likelihood ao definirmos LR(H, H∗; E) = PH(E)/PH∗(E). Essa fórmula compara a previsibilidade de E com base em H com a previsibilidade de E com base em H∗. Podemos usar essas duas quantidades para formular uma forma ainda mais geral do Teorema de Bayes.

(1.6) Teorema de Bayes (Forma Geral):

BR(H, H∗; E) = LR(H, H∗; E).

A mensagem contida em (1.6) é a seguinte:

As razões de probabilidade para duas hipóteses condicionadas a um conjunto de dados é igual à razão das probabilidades incondicionais dessas hipóteses multiplicadas pelo grau com que a primeira hipótese supera a segunda como uma previsora dos dados.

As diversas versões do Teorema de Bayes diferem apenas no que diz respeito às funções usadas para expressar as probabilidades incondicionais (P(H), O(H), B(H)) e ao termo de likelihood usado para representar o poder de previsão (PR(E, H), LR(H, E), LR(H, H∗, E)). Contudo, em cada caso a mensagem subjacente é a mesma:

probabilidade condicional = probabilidade incondicional x poder de previsão

(1.2)-(1.6) são formas multiplicativas do Teorema de Bayes que fazem uso da divisão para comparar as disparidades entre as probabilidades incondicionais e condicionais. Às vezes essas comparações são melhor expressas aditivamente ao substituirmos as razões por diferenças. A tabela a seguir contém o análogo aditivo de cada medida de razão.

Tabela 1

Razão Diferença Razão de Probabilidade: Diferença de Probabilidade: PR(H, E) = PE(H)/P(H) PD(H, E) = PE(H) −P(H) Razão de Chances (Odds): Diferença de Chances(Odds): OR(H, E) = OE(H)/O(H) OD(H, E) = OE(H) −O(H) Fator de Bayes: Diferença de Bayes: BR(H, H∗; E) = BE(H, H∗)/B(H, H∗) BD(H, H∗; E) = BE(H, H∗) −B(H, H∗)

Podemos usar o teorema de Bayes para obter os análogos aditivos de (1.4)-(1.6), que são exibidos na tabela a seguir juntamente com suas contrapartes multiplicativas.

Tabela 2

Razão Diferença (1.4) PR(H, E) = PR(E, H) = PH(E)/P(E) PD(H, E) = P(H)[PR(E, H) −1] (1.5) OR(H, E) = LR(H, E) = PH(E)/P∼H(E) OD(H, E) = O(H)[OR(H, E) −1] (1.6) BR(H, H∗; E) = LR(H, H∗; E) = PH(E)/PH∗(E) BD(H, H∗; E) = B(H, H∗)[BR(H, H∗; E) −1]

Repare como cada medida aditiva é obtida multiplicando-se a probabilidade incondicional de H, expressa na escala relevante, P, O ou B, pela medida multiplicativa associada subtraída por 1.

Os resultados dessa seção são úteis para quem utiliza o cálculo de probabilidades, mas eles têm uma importância especial para as abordagens subjetivistas ou “Bayesianas” da estatítica, epistemologia e inferência indutiva.59. Os subjetivistas apoiam-se fortemente nas probabilidades condicionais em sua teoria do apoio evidencial e na sua explicação da aprendizagem empírica. Dado que o Teorema de Bayes é o fato mais importante sobre as probabilidades condicionais, não é de modo algum surpreendente que ele receba grande destaque na metodologia subjetivista.

3. O Papel do Teorema de Bayes nas Explicações Subjetivistas da Evidência

Os subjetivistas mantêm que as crenças têm graus variados de força e que as crenças graduadas de um sujeito idealmente racional podem ser representadas por uma função de probabilidade subjetiva P. Para cada hipótese H sobre a qual o sujeito forma uma opinião, P(H) mede o seu nível de confiança (ou “grau de crença”) na verdade de H.60 As crenças condicionais são representadas por probabilidades condicionais, de modo que PE(H) mede a confiança do sujeito em

59Para uma excelente discussão geral do subjetivismo, vide o verbete Interpretations of Probability [https://plato.stanford.edu/archives/win2021/entries/probability-interpret/] na SEP 60Quando as opiniões do sujeito sobre H não são suficientemente definidas para serem mensuradas por um único número, seu estado de crença é representado por uma família de funções de probabilidade. Para discussões úteis sobre estados indeterminados de crença, vide LEVI, 1985; JEFFREY, 1987; KAPLAN, 1996, p. 23-31.

H dada a suposição de que E é um fato.61

Uma das características mais influentes do programa subjetivista é a sua explicação do apoio evidencial. As ideias que norteiam a Teoria Bayesiana da Confirmação são as seguintes:

• Relatividade Confirmacional: As relações de evidência devem ser relativizadas aos indivíduos e seus graus de crença; • Proporcionalismo de Evidência:62 Um crente racional regulará a sua confiança em uma hipótese H por sua evidência total para H, de modo que sua probabilidade subjetiva para H reflita o saldo geral das suas razões a favor ou contra a verdade de H; • Confirmação incremental:63 Um conjunto de dados fornece evidência incremental para H na medida em que o condicionamento a esses dados aumenta a probabilidade de H.

O primeiro princípio diz que os enunciados sobre relações de evidência sempre farão referência implícita aos sujeitos e seus graus de crença, de modo que, e.g., o enunciado “E é evidência para H” deveria ser realmente lido como “E é evidência para H relativamente à informação codificada na probabilidade subjetiva P”.

Segundo o proporcionalismo de evidência, o nível de confiança de um sujeito em H deveria variar diretamente com a força da sua evidência a favor da

61Pode-se ter uma probabilidade subjetiva determinada para H condicionada a E mesmo quando não se tem probabilidades determinadas para H & E e E. A evidência estatística frequentemente justifica atribuições de probabilidade condicional sem fornecer qualquer informação sobre as probabilidades incondicionais subjacentes. Por exemplo, estudos cuidadosos de tabelas atuariais podem convencer-me de que as minhas chances de viver além dos oitenta anos dado que eu tenha um ataque cardíaco severo aos cinquenta estão entre 0, 04 e 0, 02, mas a mesma tabela não me dá qualquer informação sobre as chances de que eu vá sofrer um ataque cardíaco severo aos cinquenta e, portanto, sobre as minhas chances incondicionais de viver até os oitenta. 62Tomei esse termo emprestado de Alvin Goldman, que argumenta contra tal perspectiva (GOLDMAN, 1986, p. 89-93). Embora nem todos os Bayesianos aceitem o proporcionalismo de evidência, a explicação da evidência incremental como uma mudança na probabilidade subjetiva só faz realmente sentido se supomos que o nível de confiança do sujeito em uma proposição varia diretamente com a força da sua evidência para a verdade dessa proposição. 63A distinção entre evidência total e incremental é essencialmente a mesma que a distinção de Carnap entre “confirmação como firmeza” e “confirmação como aumento de firmeza” (CARNAP, 1962, novo prefácio. Compare MAHER, 1996, p. 162).

verdade de H. Da mesma maneira, seu nível de confiança em H condicionada a E deveria variar diretamente com a força da sua evidência a favor da verdade de H quando essa evidência é aumentada pela suposição de E. É difícil precisar o que constitui a evidência de um sujeito64 e explicar como suas crenças deveriam ser “proporcionais” a essa evidência. Contudo, a ideia de que a evidência incremental é refletida em disparidades entre as probabilidades condicionais e incondicionais só faz sentido se as diferenças na probabilidade subjetiva espelharem as diferenças na evidência total.

Uma unidade de dados fornece ao sujeito evidência incremental a favor ou contra uma hipótese na medida em que o recebimento dos dados aumenta ou diminui sua evidência total para a verdade da hipótese. Quando as probabilidades mensuram a evidência total, o incremento da evidência que E fornece a H é uma questão de disparidade entre PE(H) e P(H). Já quando as chances são usadas é uma questão de disparidade entre OE(H) e O(H). Confira o Exemplo 2 do complemento deste capítulo, que ilustra a diferença entre a evidência incremental e a total e explica a “falácia de taxa base”, que pode surgir quando elas não são distinguidas adequadamente.

64Em uma concepção puramente subjetivista, a evidência total de um sujeito para uma hipótese é derivada das suas próprias perspectivas “subjetivas” sobre as plausibilidades intrínsecas das proposições e da informação que ele adquire via aprendizagem. O sujeito inicia com uma probabilidade subjetiva P0 que abrange seus julgamentos “prévios” sobre as plausibilidades das proposições (ou, mais acuradamente, seus preconceitos epistêmicos iniciais). Subsequentemente, ele revisa essas probabilidades à luz da experiência, incorporando assim novas informações em seu sistema doxástico. Suas probabilidades subjetivas a qualquer momento são então o resultado do aumento das suas opiniões “prévias” sobre as plausibilidades intuitivas das proposições com a informação adquirida via aprendizagem. Embora alguns subjetivistas falem como se cada pessoa iniciasse sua vida epistêmica com um tipo de prévias primitivas que registrariam o estado das suas opiniões antes que qualquer informação empírica viesse à tona, esse é um modo enganoso de colocar as coisas. Falar de probabilidades “prévias” e “posteriores” só faz sentido com relação a uma sequência futura específica de experiências de aprendizagem. A “prévia” não é nada mais do que a função de probabilidade que reflete as crenças do sujeito, independentemente de como foram alcançadas, antes do início da aprendizagem. Como Elliot Sober coloca, “a probabilidade prévia é propriamente chamada assim não porque é a priori (e não é), mas porque ela vigora antes que novas evidências sejam levadas em consideração”. (SOBER, 2002, p. 24). Alguns probabilistas, menos inclinados a abordagens subjetivas, adotam concepções menos permissivas de evidência. Por exemplo, vide WILLIAMSON, 2000, p. 184-208 e MAHER, 1996.

Será útil distinguir dois conceitos relacionados com a evidência total:

• A evidência líquida a favor de H é o grau com que a evidência total do sujeito a favor de H excede a sua evidência total a favor de ∼H. • O saldo da evidência total de H sobre H∗é o grau com que a evidência total do sujeito a favor de H excede a sua evidência total a favor de H∗.

O conteúdo preciso dessas noções dependerá de como a evidência total é entendida e mensurada, além de como as disparidades na evidência total são caracterizadas. Por exemplo, se a evidência total é dada em termos de probabilidades e as disparidades são tratadas como razões, então a evidência líquida para H é P(H)/P(∼H). Já se a evidência total é expressada em termos de chances e as diferenças são usadas para expressar disparidades, então a evidência líquida para H será O(H) −O(∼H). Para uma lista completa das possibilidades, vide Tabela 3 (no complemento deste capítulo).

Como essas observações deixam claro, pode-se interpretar O(H) como uma medida da evidência líquida ou uma medida da evidência total. Para ver a diferença, imagine que 750 bolas vermelhas e 250 bolas pretas foram retiradas ao acaso (e depois repostas por outras) de uma urna que continha 10.000 bolas vermelhas e pretas. Assumindo que essa é a nossa única evidência sobre o conteúdo da urna, torna-se razoável estabelecer que P(Vermelha) = 0, 75 e P(∼Vermelha) = 0, 25. Em uma leitura da probabilidade como evidência total, essas atribuições de valor refletem o fato de que temos muitas evidências a favor da cor Vermelha (nomeadamente, que 750 das 1000 bolas retiradas eram vermelhas) e o fato de que também temos algumas evidências contra isso (nomeadamente, que 250 das bolas retiradas eram pretas). A evidência líquida para a cor Vermelha é então a disparidade entre a nossa evidência total para a cor Vermelha e a nossa evidência total contra a cor Vermelha. Isso pode ser expresso de maneira multiplicativa se dissermos que vimos a cor vermelha sendo retirada três vezes mais do que a cor preta, o que é simplesmente dizer que O(Vermelha) = 3. Alternativamente, podemos usar O(Vermelha) como uma medida da evidência total se tomarmos nossa evidência total para a cor Vermelha como a razão entre as bolas retiradas das cores vermelha e preta ao invés do número total de retiradas da cor vermelha, além da nossa evidência para a cor

~Vermelha como sendo a razão entre as bolas pretas e vermelhas ao invés do número total de retiradas da cor preta. Embora a decisão acerca de se usar O como uma medida da evidência total ou líquida faça pouca diferença para as questões sobre o montante absoluto da evidência total para uma hipótese (uma vez que O(H) é uma função crescente de P(H)), essa decisão pode fazer uma grande diferença quando se está considerando as mudanças incrementais na evidência total que são provocadas pelo condicionamento a novas informações.

Os filósofos interessados em caracterizar padrões corretos de raciocínio indutivo e em fornecer “reconstruções racionais” da metodologia científica tenderam a se concentrar na evidência incremental como sendo crucial para os seus empreendimentos. Quando os cientistas (ou pessoas comuns) dizem que E suporta ou confirma H, o que eles geralmente estão querendo dizer é que saber da verdade de E aumentará o montante da evidência total para a verdade de H. Uma vez que os subjetivistas caracterizam a evidência total em termos de probabilidades subjetivas ou chances, eles analisam a evidência incremental em termos das mudanças nessas quantidades. Nessas perspectivas, a maneira mais simples de caracterizar a força da evidência incremental é fazer comparações ordinais das probabilidades condicionais e incondicionais ou das chances.

(2.1) Um Tratamento Comparativo da Evidência incremental:

Relativamente a uma função de probabilidade subjetiva P,

– E confirma incrementalmente (infirma, é irrelevante para) H se e

somente se PE(H) é maior que (menor que, igual a) P(H); – H recebe um incremento maior (ou decréscimo menor) de suporte

evidencial de E do que de E∗se e somente se PE(H) excede PE∗(H).

Essas equivalências ainda valem mesmo quando as probabilidades são substituídas por chances. Assim, essa parte da teoria subjetivista da evidência não depende de como a evidência total é mensurada.

O Teorema de Bayes ajuda a esclarecer o conteúdo de (2.1) ao tornar claro que o status de E como evidência incremental para H aumenta na medida em que H prevê E. Essa observação constitui a base para as seguintes conclusões sobre a confirmação incremental (que valem enquanto 1 > P(H), P(E) > 0):

(2.1a) Se E confirma incrementalmente H, então H confirma incrementalmente

E. (2.1b) Se E confirma incrementalmente H, então E infirma incrementalmente ∼

H. (2.1c) Se H implica E, então E confirma incrementalmente H. (2.1d) Se PH(E) = PH(E∗), então H recebe mais apoio incremental de E do

que de E∗se e somente se E é incondicionalmente menos provável do que E∗. (2.1e) Princípio Fraco de likelihood: Efornece evidência incremental para H

se e somente se PH(E) > P∼H(E). De modo geral, se PH(E) > PH∗(E) e P∼H(∼E) ≥P∼H∗(∼E), então E fornece mais evidência incremental para H do que a H∗.

(2.1a) nos diz que a confirmação incremental é uma questão de reforço mútuo: um sujeito que vê E como evidência para H investe mais confiança na possibilidade de que ambas as proposições sejam verdadeiras do que em qualquer outra possibilidade em que apenas uma delas é verdadeira.

(2.1b) diz que a evidência relevante tem de ser capaz de discriminar entre a verdade e a falsidade da hipótese sob teste.

(2.1c) fornece uma razão subjetivista para o modelo hipótetico dedutivo de confirmação. Segundo esse modelo, as hipóteses são confirmadas de modo incremental por qualquer evidência que elas acarretem. Embora os subjetivistas rejeitem a ideia de que as relações de evidência possam ser caracterizadas de uma maneira independente da crença — a confirmação Bayesiana é sempre relativizada ao sujeito e às suas probabilidades subjetivas —, eles tentam preservar a ideia básica do modelo H-D ressaltando que as hipóteses são apoiadas incrementalmente pelas evidências que elas acarretam para qualquer pessoa que já não tenha se decidido sobre a hipótese ou a evidência. Mais precisamente, se H acarreta E, então PE(H) = P(H)/P(E), que excede P(H) sempre que 1 > P(E), P(H) > 0. Isso explica por que os cientistas frequentemente elaboram experimentos que se encaixam no paradigma H-D. Mesmo quando as relações de evidência são relativizadas às probabilidades subjetivas, os experimentos em que a hipótese sob teste implica os dados serão considerados como evidencialmente

relevantes por qualquer pessoa que ainda não tenha se decidido sobre a hipótese ou os dados. O grau de confirmação incremental vai variar entre os sujeitos a depender dos níveis anteriores de confiança que depositam em H e E, mas todos concordarão que os dados apoiam incrementalmente a hipótese em algum grau, pelo menos.

Os subjetivistas recorrem a (2.1d) para explicar por que os cientistas tão frequentemente consideram que as evidências improváveis ou surpreendentes têm mais potencial confirmatório do que as evidências previamente conhecidas. Embora não seja geralmente verdadeiro que as evidências improváveis tenham mais potencial de confirmação, é verdade que o poder de confirmação incremental de E relativamente a H varia inversamente à probabilidade incondicionada de E quando o valor da probabilidade inversa PH(E) permanece fixo. Se H acarreta tanto E quanto E∗, então o Teorema de Bayes acarreta que o menos provável dentre os dois apoiará H mais fortemente. Por exemplo, mesmo se ataques cardíacos forem invariavelmente acompanhados por fortes dores no peito e falta de ar, o primeiro sintoma é uma evidência muito melhor para um ataque cardíaco do que o segundo, pois fortes dores no peito são muito menos comuns do que falta de ar.

(2.1e) registra uma mensagem central do Teorema de Bayes para as teorias da confirmação. Diremos que H é uniformamente melhor do que H∗

como um previsor do valor de verdade de E quando (a) H prevê E mais fortemente do que H∗e (b) ∼H prevê ∼E mais fortemente do que ∼H∗. Segundo o princípio fraco de likelihood, as hipóteses que são, uniformemente, melhores previsoras dos dados são mais bem apoiadas por esses dados. Por exemplo, o fato de que Joãozinho é cristão é uma evidência melhor para pensarmos que seus pais são cristãos ao invés de que são hindus, pois (a) uma proporção muito maior de pais cristãos têm filhos cristãos em comparação com os pais hindus e (b) uma proporção muito maior de pais que não são cristãos têm filhos não cristãos em comparação com os pais que não são hindus.

O Teorema de Bayes também pode ser usado como base para o desenvolvimento e avaliação de medidas quantitativas de apoio evidencial. Os resultados listados na Tabela 2 acarretam que todas as quatro funções PR, OR, PD e OD concordam entre si no que diz respeito à questão mais simples da

confirmação: E fornece evidência incremental para H?

(2.2) Corolário.

Cada uma das formulações que se seguem são equivalentes à asserção de que E fornece evidência incremental a favor de H: PR(H, E) > 1, OR(H, E) > 1, PD(H, E) > 0 e OD(H, E) > 0.

Assim, todas as quadro medidas concordam com a explicação comparativa de evidência incremental presente em (2.1).

Por conta de todo esse acordo não deveria ser surpreendente que PR(H, E), OR(H, E) e PD(H, E) tenham sido propostas como medidas do grau de apoio incremental que E fornece a H.65 Apesar de OD(H, E) não ter sido sugerida para esse propósito, iremos considerá-la por razões de simetria. Alguns autores sustentam que alguma dessas funções em particular é a única medida correta da evidência incremental; já outros pensam que é melhor utilizar uma variedade de medidas que registram diferentes relações de evidência. Embora aqui não seja o lugar para discutir tais problemas, podemos recorrer ao Teorema de Bayes para entender o que essas diversas funções mensuram e também para caracterizar as relações formais entre elas.

Todas as quatro medidas concordam nas suas conclusões sobre o montante comparativo de evidência incremental que diferentes unidades de dados fornecem a uma hipótese fixa. Em particular, as funções concordam ordinariamente acerca dos seguintes conceitos derivados da evidência incremental:

65Para um levantamento completo da literatura nessa área com comentários penetrantes, vide FITELSON, 2001, capítulos 1 e 2. Outras funções têm sido propostas como medidas de apoio da evidência, tais como P(H&E) −P(H)P(E) (vide CARNAP, 1962, p. 360), PH(E) −P∼H(E) (vide NOZICK, 1981, p. 252) e PH(E)−P(E) (vide HALINA, 1988), além de PE(H)−P∼E(H) (vide JOYCE, 1999; CHRISTENSEN, 1999). Como Fitelson mostra, nenhuma dessas medidas satisfaz a segunda cláusula de (2.1), o que significa que nenhuma delas capta a noção de evidência incremental que buscamos.

• O incremento efetivo de evidência66 que E fornece a H é o montante com que a evidência incremental que E fornece a H excede a evidência incremental que ∼E fornece a H. • O diferencial na evidência incremental que E e E∗fornecem a H é o montante com que a evidência incremental que E fornece a H excede a evidência incremental que E∗fornece a H.

A evidência efetiva é uma questão do grau que a evidência total de um sujeito para H depende da sua opinião sobre E. Quando PE(H) e P∼E(H) (ou OE(H) e O∼E(H)) diferem muito, a crença do sujeito em E afeta demasiadamente sua crença em H: do seu ponto de vista, muita coisa depende do valor de verdade de E quando consideramos as questões sobre o valor de verdade de H. Um grande diferencial na evidência incremental entre E e E∗nos diz que o conhecimento de E aumenta a evidência total do sujeito para H em uma quantidade muito maior do que o conhecimento de E∗o faz. Os leitores podem consultar a Tabela 4 (no complemento deste capítulo) para verem as medidas quantitativas de evidência efetiva e diferencial.

A segunda claúsula de (2.1) afirma que E fornece mais evidência incremental para H do que E∗somente quando a probabilidade de H condicionada a E excede a probabilidade de H condicionada a E∗. Agora trata-se de um passo simples mostrar que todas as quatro medidas de apoio incremental concordam ordinariamente quanto a questões de evidência efetiva e diferenciais na evidência incremental.

(2.3) Corolário:

Os aspectos seguintes são equivalentes para todo H, E∗e E com probabilidade positiva:

– E fornece mais evidência incremental para H do que E∗

– PR(H, E) > PR(H, E∗) – OR(H, E) > OR(H, E∗)

66Embora o termo “evidência efetiva” não seja padrão, a ideia de que a disparidade entre PE(H) e P∼E(H) registra uma relação de evidência importante é defendida em (JOYCE, 1999, p. 203-213) e (CHRISTENSEN, 1999). Ambos os autores argumentam que essa medida auxilia os Bayesianos a contornarem o chamado problema da “velha evidência” descrito em (GLYMOUR, 1980).

– PD(H, E) > PD(H, E∗) – OD(H, E) > OD(H, E∗)

As quatro medidas de apoio incremental podem discordar quanto ao grau comparativo com que cada unidade particular dos dados confirma duas hipóteses distintas. Os Exemplos 3, 4 e 5 (no complemento deste capítulo) mostram as várias maneiras pelas quais isso pode acontecer.

Em última análise, todas as diferenças entre as medidas têm a ver com (a) se a evidência total a favor de uma hipótese deveria ser mensurada em termos de probabilidades ou em termos de chances e (b) se as disparidades na evidência total são melhor registradas como razões ou diferenças. As linhas na tabela a seguir correspondem às diferentes medidas da evidência total. As colunas correspondem aos diferentes modos de tratamento das disparidades.

Tabela 5: Quatro medidas de evidência incremental

Razão Diferença P = Total PR(H, E) = PE(H)/P(H) PD(H, E) = PE(H) −P(H) O = Total OR(H, E) = OE(H)/O(H) OD(H, E) = OE(H) −O(H)

Tabelas similares podem ser elaboradas para as medidas de evidência líquida e as medidas de saldo da evidência total (vide Tabela 5A no complemento deste capítulo).

Podemos usar várias formas do Teorema de Bayes para esclarecer as similaridades e diferenças entre essas medidas reescrevendo-as em termos de razões de likelihood.

Tabela 6: As quatro medidas expressas em termos de razões de likelihood

Razão Diferença P = Total PR(H, E) = LR(H, T; E) PD(H, E) = P(H)[LR(H, T; E) −1] O = Total OR(H, E) = LR(H, ∼H; E) OD(H, E) = O(H)[LR(H, ∼H; E) −1]

Essa tabela mostra que há duas diferenças entre cada medida multiplicativa e sua contraparte aditiva. Em primeiro lugar, o termo da likelihood que aparece em uma dada medida multiplicativa é subtraído por 1 na medida aditiva associada a ela. Em segundo, em cada medida aditiva o termo da likelihood subtraído é multiplicado por uma expressão para a probabilidade de H: P(H) ou O(H), conforme seja o caso. A primeira distinção não faz diferença; ela deve-se unicamente ao fato de que as medidas multiplicativas e aditivas empregam um ponto zero diferente para medirem a evidência. Se estabelecermos o ponto de independência probabilística PE(H) = P(H) como um zero natural comum e subtraírmos 1 de cada medida multiplicativa,67 termos de likelihood equivalentes aparecerão em ambas as colunas.

A diferença real entre as medidas de uma dada linha dizem respeito ao efeito das probabilidades incondicionais nas relações de confirmação incremental. Na coluna da direita, o grau que E fornece evidência incremental para H é diretamente proporcional à probabilidade de H expressada em unidades de P(T) ou P(∼H). Na coluna da esquerda, a probabilidade de H não faz diferença para o montante de evidência incremental que E fornece a H, uma vez que PH(E), P(E) ou P∼H(E) são fixados.68

À luz do Teorema de Bayes, a diferença entre as medidas de razão e

67Uma alternativa seria considerar o logaritmo de cada medida. No entanto, as escalas logarítmicas são bem diferentes das escalas aditivas, pois elas expressam as quantidades em termos de múltiplos de uma base comum ao invés de distâncias de um zero comum. Assim, em uma escala logarítmica, distâncias iguais representam razões iguais de aumento de evidência em vez de incrementos iguais de evidência. Para comparar coisas similares, devemos expressar as medidas multiplicativas em uma escala aditiva (ou as medidas aditivas em uma escala multiplicativa). 68Considere, por exemplo, duas probabilidades, P e Q, relacionadas pela seguinte transformação:

Q(X) = hPH(X) + [P(E) −hPH(E)]P∼H&E(X) + [P(∼E) −hPH(∼E)]P∼H&∼E(X)

medidas de diferença se resume a uma questão:

Um conjunto de dados fornece um maior incremento de apoio evidencial para uma hipótese mais provável do que para uma hipótese menos provável quando ambas as hipóteses predizem os dados igualmente bem?

A medida de diferença dá uma resposta positiva para essa questão, a medida de razão dá uma resposta negativa.

O Teorema de Bayes também pode nos ajudar a entender a diferença entre as linhas. As medidas presentes em uma dada linha concordam sobre o papel da previsibilidade na confirmação incremental. Na linha de cima a evidência incremental que E fornece a H aumenta linearmente com PH(E)/P(E), enquanto na linha inferior ela aumenta linearmente com PH(E)/P∼H(E). Desse modo, o que importa quando as probabilidades mensuram a evidência total é o grau com que H excede T como um previsor de E, mas o que importa quando as chances mensuram a evidência total é o grau com que H excede ∼H como um previsor de E.

Aqui, o problema central consiste no status da razão de likelihood. Enquanto todos concordam que a razão de likelihood deveria ter um papel central em qualquer teoria quantitativa da evidência, há visões conflitantes sobre qual é exatamente a relação de evidência que ela registra. Há três interpretações possíveis:

na qual 1/PR(H, E) > Q(H) = h ≥0. O leitor pode verificar que as razões de probabilidade de Q e P são as mesmas, mas que a diferença da probabilidade-Q é Q(H)/P(H) vezes a diferença da probabilidade-P. Similarmente, se P e Q são relacionados por

Q(X) = hPH(X) + (1 −h)P∼H(X)

em que 1 > h > 0, então as razões de likelihood são as mesmas, embora suas diferenças de chance sejam um fator de [Q(H)/Q(∼H)]/[P(H)/P(∼H)] em separado.

Tabela 7: Três interpretações da razão de likelihood

Leitura da Probabilidade como evidência total

• PR(H, E) mede mudança incremental na evidência total.

• LR(H, E) mede mudança incremental na evidência líquida.

• LR(H, H∗, E) mede a mudança incremental no saldo de evidência que E fornece a H sobre H∗. Leitura das Chances como evidência total

• LR(H, E) mede mudanças incrementais na evidência total.

• LR(H, E)2 mede mudança incremental na evidência líquida.

• LR(H, H∗, E)/LR(∼H, ∼H∗, E) mede a mudança incremental no saldo de evidência que E fornece a H sobre H∗. Leitura Likelihoodista • Nem P nem O mensuram evidência total porque as relações de evidência são essencialmente comparativas; elas sempre envolvem o saldo de evidência.

• LR(H, E) mede o saldo de evidência que E fornece a H sobre H∗.

• LR(H, H∗, E) mede o saldo de evidência que E fornece a H sobre H∗.

Na primeira leitura não há qualquer conflito entre usar as razões de probabilidade ou as razões de likelihood para medir evidências. Uma vez que tenhamos clareza sobre as distinções entre evidência total, evidência líquida e o saldo de evidência veremos que cada PR(H, E), LR(H, E) e LR(H, H∗, E) mede uma relação de evidência importante, embora as relações que elas mensurem sejam importantemente diferentes.

Quando as chances mensuram a evidência total, nem PR(H, E) ou LR(H, H∗, E) cumprem um papel fundamental na teoria da evidência. As

mudanças na razão de probabilidade para H dado E apenas indicam mudanças na evidência incremental dada a presença de informação sobre as mudanças na razão de probabilidade para ∼H dado E. Da mesma forma, mudanças na razão de likelihood para H e H∗dado E apenas indicam mudanças no balanço da evidência à luz de informação sobre mudanças na razão de likelihood para ∼H e ∼H dado E. Assim, enquanto cada uma das duas funções pode figurar como componente em uma medida significativa da confirmação, nenhuma delas nos diz algo sobre a evidência incremental quando tomadas isoladamente.

A terceira explicação, o “likelihoodismo”, é popular entre os estatísticos não Bayesianos. Seus proponentes negam o proporcionalismo da evidência. Eles sustentam que a probabilidade subjetiva que um sujeito atribui a uma hipótese reflete meramente o seu grau de incerteza sobre a verdade dessa hipótese; tal probabilidade não precisa estar vinculada de modo algum ao montante de evidência que ele tem a seu favor.69 São as razões de likelihood, ao invés das probabilidades subjetivas, que registram o “significado científico” das relações de evidência. Vejamos dois enunciados clássicos dessa posição:

Toda a informação que os dados fornecem quanto aos méritos relativos de duas hipóteses está contido na razão de likelihood da hipótese sobre os dados. (EDWARDS, 1972, p. 30). O “significado evidencial” dos resultados experimentais é totalmente caracterizado pela função de likelihood (…) De modo geral, os relatórios de resultados experimentais em jornais científicos devem ser descrições de funções de likelihood. (BRINBAUM, 1962, p. 272).

De acordo com essa explicação, tudo o que pode ser dito sobre a importância evidencial de E para H está incorporado na seguinte generalização do princípio fraco de likelihood:

“Lei de likelihood”: Se H implica que a probabilidade de E é x e H∗implica que a

69Para um enunciado claro dessa posição, vide ROYALL, 1997, p. 8-11).

probabilidade de E é x*, então E é uma evidência que suporta H em relação a H∗se e somente se x excede x* e a razão de likelihood, x/x*, mensura a força desse apoio. (HACKING, 1965, p. 106-109), (ROYALL, 1997, p. 3).

O bioestatístico Richard Royall é um defensor particulamente lúcido do likelihoodismo (ROYALL, 1997). Ele sustenta que qualquer conceito de evidência cientificamente respeitável deve analisar o impacto evidencial de E sobre H somente em termos de likelihoods. Ela não deve dizer respeito às probabilidades incondicionais de E ou H porque as likelihoods são mais conhecidas e objetivas do que as probabilidades incondicionais. Royall argumenta intensamente contra a ideia de que a evidência incremental possa ser medida em termos de disparidade entre as probabilidades condicionais e incondicionais. O ponto central da sua queixa é o seguinte:

Enquanto [LR(H, H∗; E)] mede o apoio para uma hipótese H relativamente a uma alternativa específica H∗sem considerar as probabilidades prévias das duas hipóteses ou quais outras hipóteses também poderiam ser examinadas, a lei da mudança de probabilidade [como mensurada por PR(H, E)] mede o apoio a H relativamente a uma distribição prévia específica entre H e as hipóteses a ela alternativas (... ) A lei da mudança de probabilidade tem utilidade limitada nos discursos científicos pela sua dependência da distribuição da probabilidade prévia, a qual é geralmente desconhecida e/ou pessoal. Embora concordemos (com base na lei da likelihood) que a evidência dada apoia H em relação a H∗, e H∗∗

em relação a embos H e H∗, podemos discordar sobre se essa é uma evidência que apoia H (com base na lei da mudança de probabilidade) nos baseando apenas em nossos diferentes julgamentos das probabilidades prévias de H, H∗

e H∗∗. (ROYALL, 1977, p. 10-11, com variações na notação).

O ponto em questão é que nem a razão de probabilidade ou a diferença de probabilidade registrarão o tipo de evidência objetiva requerida pela ciência porque os seus valores dependem de termos “subjetivos” P(E) e P(H) e não apenas das likelihoods “objetivas” PH(E) e P∼H(E).

Concordar com essa avaliação será uma questão de temperamento filosófico, particularmente da disposição para tolerar as probabilidades subjetivas em uma explicação das relações de evidência. Isso também dependerá crucialmente de quão se está convencido de que as likelihoods são melhor conhecidas e mais objetivas do que as probabilidades subjetivas ordinárias. Casos como o que é previsto na lei de likelihood, nos quais as hipóteses acarretam dedutivamente uma probabilidade definida para os dados, são relativamente raros. Portanto, a menos que se esteja disposta a adotar uma teoria da evidência com um campo bastante restrito de aplicação, muito dependerá de quão fácil é determinar as likelihoods objetivas em situações em que a conexão de previsão entre a hipótese e os dados é ela mesma o resultado de inferências indutivas. Contudo, seja como for que se decidam essas questões, não há como negar que as razões de likelihood terão um papel central em qualquer explicação probabilista da evidência.

De fato, o princípio fraco da probabilidade (2.1e) contém uma forma mínima de Bayesianismo com o qual todas as partes podem concordar. Isso é mais claro ainda quando recolocado em termos de likelihoods:

(2.1e) O Princípio Fraco de likelihood (expresso em termos de razões de

likelihood): Se LR(H, H∗; E) ≥1 e LR(∼H, ∼H∗; ∼E) ≥1, com uma desigualdade estrita, então E fornece mais evidência incremental para H do que a H∗e ∼E fornece mais evidência incremental para ∼H do que a ∼H∗.

Adeptos do “likelihoodismo” vão endossar (2.1e) porque as relações descritas no seu antecedente dependem apenas de probabilidades inversas. Os

proponentes das interpretações de “probabilidade” e de “chance” da evidência total aceitarão (2.1e) porque a satisfação do seu antecedente garante que o condicionamento a E aumenta a probabilidade de H e as suas chances estritamente mais do que as de H∗. Certamente, o princípio fraco de likelihood deve ser uma parte integrante de qualquer explicação de relevância da evidência que merece o título de “Bayesianismo”. Negar isso é não ter compreendido ainda a principal mensagem do Teorema de Bayes para as questões de evidência: nomedamente, as hipóteses são confirmadas pelos dados que elas prevêem. Como veremos na próxima seção, a forma “mínima” do Bayesianismo aparece de modo importante nos modelos subjetivistas de aprendizagem a partir da experiência.

4. O Papel do Teorema de Bayes nos Modelos Subjetivistas de Aprendizagem

Os subjetivistas entendem a aprendizagem como um processo de revisão de crenças no qual a probabilidade subjetiva “prévia” P é substituída por uma probabilidade posterior Q que incorpora informações recém-adquiridas. Esse processo procede em dois estágios. No primeiro, algumas das probabilidades do sujeito são diretamente alteradas pela experiência, intuição, memória ou algum outro processo de aprendizado não inferencial. No segundo, o sujeito “atualiza” o restante das suas opiniões para conciliá-las com o seu conhecimento recém-adquirido.

Muitos subjetivistas consideram as crenças iniciais como sui generis e independentes do estado de opinião prévio do crente. No entanto, na medida em que a primeira fase do processo de aprendizagem é entendida como não inferencial, o subjetivismo pode ser compatibilizado com uma epistemologia “externalista” que permite a crítica às mudanças de crença em termos da confiabilidade dos processos causais que as geram. Além disso, também é capaz de acomodar o pensamento de que o efeito direto da experiência pode depender causalmente da probabilidade prévia do crente.

Os subjetivistas estudaram detalhadamente a segunda fase do processo de aprendizagem. Aqui, as mudanças imediatas de crença são vistas como impondo restrições da forma “a probabilidade posterior Q tem tais e tais

propriedades”. O objetivo é descobrir quais tipos de restrições a experiência tende a impor e explicar como as opiniões prévias do sujeito podem ser usadas para justificar a escolha de uma probabilidade posterior dentre muitas outras que poderiam satisfazer uma dada restrição. Os subjetivistas abordam o último problema assumindo que o agente está justificado em adotar qualquer probabilidade posterior elegível que se afaste minimamente das suas opiniões prévias. Esse é um requisito do tipo “sem conclusões precipitadas”. Isso é aqui explicado como um resultado natural da ideia de que aprendizes racionais deveriam regular as suas crenças de acordo com a força da evidência que eles coletam.

As experiências de aprendizagem mais simples são aquelas nas quais o aprendiz se torna certo da verdade de alguma proposição E sobre a qual previamente estava incerto. A restrição aqui é que todas as hipóteses inconsistentes com E devem receber probabilidade zero. Os subjetivistas modelam esse tipo de aprendizagem como condicionalização simples, o processo no qual a probabilidade prévia de cada proposição H é substituída pela posterior que coincide com a probabilidade prévia de H condicionada a E.

(3.1) Condicionalização Simples

Se uma pessoa com uma “prévia” tal que 0 < P(E) < 1 tem uma experiência de aprendizagem cujo único efeito imediato é o de aumentar sua probabilidade subjetiva a favor de E para 1, então, pós-aprendizagem, a sua “posterior” para qualquer proposição H deveria ser Q(H) = PE(H).

Resumidamente, um crente racional que aprende com certeza que E é verdadeiro deveria introduzir essa informação no seu sistema doxástico por meio da sua condicionalização.

Embora seja útil como um ideal, a simples condicionalização não tem muita aplicação porque ela requer que o aprendiz esteja absolutamente certo da verdade de E. Como Richard Jeffrey argumentou (JEFFREY, 1987), a evidência que recebemos é quase sempre muito vaga ou ambígua para justificar tal “dogmatismo”. Em modelos mais realísticos, o efeito direto de uma experiência de aprendizagem será o de alterar a probabilidade subjetiva de alguma proposição

sem elevá-la a 1 ou abaixá-la a 0. As experiências desse tipo são apropriadamente modeladas pelo o que veio a ser chamado de “condicionalização de Jeffrey” (apesar de Jeffrey preferir o termo “cinemática de probabilidade”).

(3.2) Condicionalização de Jeffrey

Se uma pessoa com uma prévia tal que 0 < P(E) < 1 tem uma experiência de aprendizagem cujo único efeito imediato é o de mudar sua probabilidade subjetiva a favor de E para q, então, pós-aprendizagem, a sua “posterior” para qualquer H deveria ser Q(H) =q PE(H) + (1 −q)P∼E(H).

Obviamente a condicionalização de Jeffrey se reduz à condicionalização simples quando q = 1.

Uma variedade de argumentos a favor da condicionalização (simples ou ao modo de Jeffrey) pode ser encontrada na literatura, mas aqui não podemos explorar esses argumentos.70 No entanto, há um tipo de justificação no qual o Teorema de Bayes tem destaque. Essa justificação explora as conexões entre a revisão de crença e a noção de evidência incremental para mostrar que a condicionalização é a única regra de revisão que permite aos aprendizes regularem corretamente as suas crenças posteriores à nova evidência que eles recebem.

A chave para esse argumento repousa na junção da versão “mínima” do Bayesianismo expressa em (2.1e) com um requerimento de “proporcionalização” muito modesto para as regras de revisão de crença.

(3.3) O Princípio Fraco de Evidência

Se, relativamente à prévia P, E fornece pelo menos tanta evidência incremental para H quanto a H∗e se H é anteriormente mais provável que H∗, então H deveria permanecer mais provável do que H∗após qualquer experiência de aprendizagem cujo efeito imediato é o de aumentar a probabilidade de E.

70vide, por exemplo, (TELLER, 1976), (ARMENDT, 1980), (SKYRMS, 1987) and (VAN FRAASSEN, 1999).

Isso requer um agente que conserve seus pontos de vista sobre a probabilidade relativa das duas hipóteses quando adquire evidência que apoia mais fortemente a hipótese mais provável. Obviamente, isso exclui revisões de crenças irracionais como esta: George está mais confiante de que o New York Yankees vencerá o campeonato do que está confiante de que o Boston Red Sox vencerá o campeonato, mas ele inverte a opinião quando vem a saber (apenas) que os Yankees derrotaram os Red Sox no jogo da noite passada.

Combinar (3.3) com o Bayesianismo mínimo produz o seguinte:

(3.4) Consequência

Se a prévia de uma pessoa é tal que LR(H, H∗; E) ≥ 1, LR(∼H, ∼H∗; ∼E) ≥1 e P(H) > P(H∗), então qualquer experiência de aprendizagem cujo efeito imediato seja aumentar sua probabilidade subjetiva a favor de E deveria resultar em uma posterior tal que Q(H) > Q(H∗).

Na suposição razoável de que Q é definido no mesmo conjunto de proposições sobre os quais P é definido, essa condição é suficiente para escolher a condicionalização simples como o único método correto de revisão de crença para experiências de aprendizagem que tornam E indubitável. Ela seleciona a condicionalização de Jeffrey como o único método correto quando a aprendizagem meramente altera a probabilidade subjetiva de alguém para E. O argumento para essas conclusões utiliza os dois fatos seguintes sobre probabilidades:

(3.5) Lema

Se H e H∗implicam E quando P(H) > P(H∗), então LR(H, H∗; E) = 1 e LR(∼H, ∼H∗; ∼E) > 1. [vide o esboço da prova no complemento deste capítulo] (3.6) Lema

A condicionalização simples a E é a única regra para a revisão de probabilidades subjetivas que produz uma posterior com as propriedades seguintes para qualquer prévia tais que P(E) > 0:

i. Q(E) = 1;

ii. Similaridade Ordinal:

Se H e H∗implicam E, então P(H) ≥P(H∗) se e somente se Q(H) ≥Q(H∗).

[vide o esboço da prova no complemento deste capítulo]

A partir daqui o argumento para a condicionalização simples é uma questão de utilizar (3.4) e (3.5) para estabelecer a similaridade ordinal. Suponha que H e H∗implicam E e que P(H) > P(H∗). Segue-se de (3.5) que LR(H, H∗; E) = 1 e LR(∼H, ∼H∗; ∼E) > 1. (3.4) então implica que qualquer experiência de aprendizagem que aumente a probabilidade de E deve resultar em uma posterior com Q(H) > Q(H∗). Assim, Q e P são ordinalmente similares quanto às hipóteses que implicam H. Se continuarmos a supor que as experiências de aprendizagem aumentam a probabilidade de E para 1, então (3.6) garante que Q surge de P pela condicionalização simples a E.

O caso da condicionalização de Jeffrey é igualmente direto. Uma vez que o argumento da similaridade ordinal não depende totalmente da suposição de que Q(E) = 1, estabelecemos realmente que:

(3.7) Corolário

– Se H e H∗implicam E, então P(H) > P(H∗) se e somente se

Q(H) > Q(H∗); – Se H e H∗implicam ∼E, então P(H) > P(H∗) se e somente se

Q(H) > Q(H∗).

Por conseguinte, Q é ordinalmente similar a P quando restrito a hipóteses que implicam E ou ∼E. Ademais, já que a divisão por números positivos não atrapalha as relações ordinais, também se segue que QE é ordinalmente similar a P quando restrito a hipóteses que implicam E e Q∼E é ordinalmente similar a P quando restrito a hipóteses que implicam ∼E. Dado que QE(E) = 1 = Q∼E(E), (3.6) implica:

(3.8) Consequência

Para cada proposição H, QE(H) = PE(H) e Q∼E(H) = P∼E(H)

É fácil mostrar que (3.8) é necessário e suficiente para que Q surja de P pela condicionalização de Jeffrey a E. Sujeito à restrição Q(E) = q, garante-se que Q(H) =q PE(H) + (1 −q)P∼E(H).

A moral geral é clara:

O insight Bayesiano básico presente no princípio fraco de likelihood (2.1e) implica que a condicionalização simples e a condicionalização de Jeffrey a E são as únicas maneiras racionais de revisar as crenças em resposta à experiência de aprendizagem cujo efeito imediato é o de alterar a probabilidade de E.

Ainda que muito mais possa ser dito sobre a condicionalização simples, a condicionalização de Jeffrey e outras formas de revisão de crença, essas observações devem dar ao leitor uma noção da importância do Teorema de Bayes nas abordagens subjetivistas da aprendizagem e do apoio evidencial. Embora seja uma trivialidade matemática, o insight central do Teorema — de que uma hipótese é apoiada por qualquer conjunto de dados que a torne provável — está no cerne de todas as abordagens subjetivistas da epistemologia, estatística e lógica indutiva.

Bibliografia

ARMENDT, B. Is there a Dutch book argument for probability kinematics?,

Philosophy of Science, v. 47, n. 4, p. 583-588, 1980. BAYES, T; PRICE, M. An Essay Toward Solving a Problem in the Doctrine of

Chances, Philosophical Transactions of the Royal Society of London, n. 53, p. 370-418. BIRNBAUM, A. On the foundations of statistical inference, Journal of the

American Statistical Association, v. 57, n. 298, p. 269-306, 1962. CARNAP, R. Logical foundations of probability. Chicago: University of Chicago press, 1962. CHIHARA, C. S. Some problems for Bayesian confirmation theory, The British

Journal for the Philosophy of Science, v. 38, n. 4, p. 551-560, 1987. CHRISTENSEN, D. Measuring Evidence, Journal of Philosophy, v. 96, 437-61,

1999. DALE, A. I. Thomas Bayes: a memorial, The Mathematical Intelligencer, v. 11,

p. 18-19, 1989. DALE, A. I. A history of inverse probability: From Thomas Bayes to Karl

Pearson. Springer Science & Business Media, 1999. EARMAN, J. Bayes or Bust? A Criticial Examination of Bayesian Confirmation Theory. Cambridge, ma: MIT Press, 1992. EDWARDS, A. W. F. Likelihood. Cambridge University Press, 1972. GLYMOUR, C. Theory and Evidence. Princeton University Press, 1980. HACKING, I. Logic of Statistical Inference. Cambridge University Press, 1965. HÁJEK, A. Interpretations of the Probability Calculus. In: ZALTA, E. N. (ed.).

Stanford Encyclopedia of Philosophy. Summer Edition. URL = <https://plato.stanford.edu/archives/sum2003/entries/probability-interpret/>. HAMMOND, P. Elementary non-Archimedean representations of probability for

decision theory and games, In: HUMPHREYS, P., ed., Patrick Suppes: Scientific Philosopher, Springer, Dordrecht, p. 25-61, 1994. HARPER, W. Rational Belief Change, Popper Functions and Counterfactuals, In:

HARPER, W.; HOOKER, C., eds., In: Foundations of probability theory, statistical inference, and statistical theories of science, Springer, Dordrecht, p. 73-115, 1976. HARTIGAN, J. A. Bayes Theory. Springer Science & Business Media, 1983. HOWSON, C. Some recent objections to the Bayesian theory of support, The

British journal for the philosophy of science, v. 36, n. 3, p. 305-309, 1985. JEFFREY, R. Alias Smith and Jones: The testimony of the senses, Erkenntnis,

p. 391-399, 1987. JEFFREY, R. Probability and the Art of Judgment. Cambridge University Press,

1992. JOYCE, J. M. The foundations of causal decision theory. Cambridge University Press, 1999. KAHNEMAN, D.; TVERSKY, A. On the psychology of prediction, Psychological

Review, v. 80, n. 4, p. 237, 1973. KAPLAN, M. Decision Theory as Philosophy. Cambridge University Press,

1996. LEVI, I. Imprecision and indeterminacy in probability judgment, Philosophy of

Science, v. 52, n.3, p. 390-409, 1985. MAHER, P. Subjective and Objective Confirmation, Philosophy of Science, v. 63,

n. 2, p. 149-174, 1996. MCGEE, V. Learning the Impossible, In: EELLS, E.; SKYRMS, B., eds., Probability and conditionals: Belief revision and rational decision, p. 179-199, 1994. MORTIMER, H. The logic of induction. 1988. NOZICK, R. Philosophical Explanations. Harvard University Press, 1981. RÉNYI, A. On a new axiomatic theory of probability. Acta Mathematica Hungarica, v. 6, n. 3-4, p. 285-335, 1955. ROYALL R. Statistical Evidence: A Likelihood Paradigm. CRC Press, 1997. SKYRMS, B. Dynamic coherence and probability kinematics. Philosophy of Science, v. 54, n. 1, p. 1-20, 1987. SOBER, E. Bayesianism—Its scope and limits, In: Proceedings-British Academy. OXFORD UNIVERSITY PRESS INC., p. 21-38, 2002. SPHON, W. The representation of Popper measures, Topoi, v. 5, n. 1, p. 69-74,

1986. STIGLER, S. M. Thomas Bayes’s bayesian inference, Journal of the Royal

Statistical Society: Series A (General), v. 145, n. 2, p. 250-258, 1982. SWINBURNE, R. Bayes’s Theorem. 2002. TALBOT, W. Bayesian Epistemology. In: ZALTA, E. N. (ed.). Stanford Encyclopedia of Philosophy. Fall Edition. 2001. URL = <https: //plato.stanford.edu/archives/fall2001/entries/epistemology-bayesian/>. TELLER, P. Conditionalization, observation, and change of preference", In:

HARPER, W.; HOOKER, C.A., eds., Foundations of probability theory, statistical inference, and statistical theories of science. Springer, Dordrecht, p. 205-259, 1976. WILLIAMSON, T. Knowledge and its Limits. Oxford University Press, 2000. VAN FRAASSEN, B. C. A New Argument for Conditionalization. Topoi, v. 18, n.

2, p. 93-96, 1999.

Complemento - Exemplos, Tabelas e Esboços de Provas*

Autoria: James Joyce Tradução: Débora de Oliveira Silva & Sérgio R. N. Miranda

Revisão: Guilherme A. Cardoso

Exemplo 1: Teste Aleatório de Drogas

João Ninguém é membro (aleatoriamente escolhido) de uma grande população na qual 3% são usuários de heroína. Ele testa positivo para heroína em um teste de drogas que identifica corretamente os usuários 95% das vezes e os não usuários 90% das vezes. Para determinar a probabilidade de que João

*JOYCE, J. ‘Bayes’ Theorem”, In: ZALTA, E. N. (ed.) Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/bayes-theorem/supplement.html#1>. Acesso em: 05 jan. 2022.

The following is the translation of the supplement entry on Bayes’ Theorem by James Joyce in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/bayes-theorem/supplement.html#1>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

Ninguém seja um usuário de heroína (= H) dado o resultado positivo do teste (= E), aplicamos o Teorema de Bayes utilizando os seguintes valores:

• Sensitividade = PH(E) = 0, 95 • Especificidade = 1 −P∼H(E) = 0, 90 • Probabilidade “Prévia” Inicial = P(H) = 0, 03

O cálculo nos mostra que PE(H) = 0, 03 x 0, 95/[0, 03 x 0, 95 + 0, 97 x 0, 1] = 0, 227. Portanto, mesmo que a probabilidade do pós teste de João Ninguém ser um usuário seja mais de sete vezes maior do que a da população em geral, ainda é bastante improvável que ele seja um usuário. (Repare como um resultado positivo de um teste bastante confiável pode deixar a probabilidade de H muito baixa quando a sua probabilidade de base inicial é baixa no começo!).

Exemplo 2: Novamente o Teste Aleatório de Drogas

Lembremos que João Ninguém, um membro (aleatório) de uma população na qual 3% são usuários de heroína, testa positivo para heroína em um teste com sensitividade de 0, 95 e especificidade de 0, 90. Uma vez que PE(H) = 0, 227 excede P(H) = 0, 03, esse resultado fornece forte evidência incremental para pensarmos que ele usa heroína. Porém, a evidência total para essa conclusão permanece fraca. Como o uso de heroína é raro na população em geral é muito mais provável o teste estar errado nessa circunstância do que João Ninguém ser um usuário.

Repare como a evidência incremental e a total fazem usos diferentes da informação acerca da taxa base de uso de heroína na população. Ao avançar questões sobre a confirmação incremental, ignora-se inteiramente a taxa base porque ela é incorporada em P(H) e PE(H). Mas quando se avançam questões sobre a evidência total, deve-se acompanhar atentamente a taxa base, pois ela quase sempre fornece informação evidencialmente relevante acerca da hipótese. No caso de João Ninguém, por exemplo, a taxa base baixa afeta o resultado positivo do teste. Muitas das vezes as pessoas cometem a “falácia da taxa base” (KAHNEMAN; TVERSKY, 1973, p. 237-251) ao confundirem a evidência

incremental com a evidência total. Elas tratam o resultado de um teste altamente (mas não completamente) confiável como se ele fornecesse evidência conclusiva para a verdade de alguma hipótese mesmo quando a baixa probabilidade anterior da hipótese devesse levá-los a questionar a acurácia do resultado do teste em questão.

Tabela 3: Medidas Relacionadas à Evidência Total

P(H) como evidência total para H Multiplicativa Aditiva LÍQUIDA P(H)/P(∼H) = O(H) P(H)−P(∼H) = 2[P(H)− 1/2] SALDO P(H)/P(H∗) = B(H, H∗) P(H) −P(H∗) = P(H& ∼ H∗) −P(∼H&H∗)

O(H) como evidência total para H Multiplicativa Aditiva LÍQUIDA O(H)/O(∼H) = O(H)2 O(H) −O(∼H) = [P(H) − P(∼H)]/P(∼H)P(H) SALDO O(H)/O(H∗) = B(H, H∗)/B(∼H, ∼H∗)

O(H) −O(H∗) = [P(H) − P(H∗)]/P(∼H)P(∼H∗)

Tabela 4: Medidas da evidência incremental para H fixa e E variável

P(H) como evidência total para H Razão Diferença Efetiva PR(H, E)/PR(H, ∼ E) = PE(H)/P∼E(H) = LR(E, H)

PD(H, E) −PD(H, ∼E) = PE(H) −P∼E(H)

Diferencial PR(H, E)/PR(H, E∗) = PE(H)/PE∗(H) = LR(E, E∗; H)

PD(H, E) −PD(H, E∗) = PE(H) −PE∗(H)

O(H) como evidência total para H

Razão Diferença Efetiva OR(H, E)/OR(H, ∼E) = OE(H)/O∼E(H) = [P(E&H)P(∼ E& ∼ H)]/[P(E& ∼ H)P(∼ E&H)]

CD(H, E) −CD(H, ∼E) = [P(E&H)/[P(E& ∼H)] − [P(∼E&H)/P(∼E& ∼H)]

Diferencial OR(H, E)/OR(H, E∗) = OE(H)/OE∗(H) = [P(E&H)P(E∗& ∼ H)]/[P(E& ∼H)P(E∗&H)]

PD(H, E) −PD(H, E∗) = [P(E&H)/[P(E& ∼H)] − [P(E∗&H)/P(E∗& ∼H)]

Exemplo 3: Uma ilustração da diferença entre PR e CR

A razão de probabilidade [Probability Ratio (PR)] e a razão de chances [Odds Ratio (OD)] geram diferentes vereditos sobre o grau relativo com que E confirma incrementalmente H e H∗quando (a) de alguma maneira H prevê E mais fortemente do que H∗, mas (b) ∼H prevê E muito mais fortemente do que ∼H∗. A condição geral é a seguinte:

PR(H, E) > OR(H, E) e OR(H∗, E) < PR(H∗, E)

se e somente se

1 < LR(H, H∗; E) < LR(∼H, ∼H∗; E)

Para ilustrar, suponha que um exame que testa o conhecimento de matemática elementar seja aplicado aos estudantes no fim do segundo ano do ensino médio. Cada estudante que realiza o exame fez um curso de geometria (= H), um curso de álgebra (= H∗), ambos os cursos ou não fez qualquer curso de matemática. Estatísticas confiáveis de uma grande população mostram que os estudantes tendem a passar no exame nas seguintes proporções:

H&H∗ H& ∼H∗ ∼H&H∗ ∼H& ∼H∗

E = APROVADO 0, 12 0, 001 0, 378 0, 001 ∼E = REPROVADO 0, 003 0, 005 0, 2 0, 292

Cerca de 12% dos estudantes fazem ambos os cursos e eles são aprovados 97, 5% das vezes. A proporção minúscula de estudantes (0, 6%) que fazem geometria, mas não álgebra, são aprovados apenas uma vez em seis. Cerca de 58% dos estudantes fazem álgebra, mas não geometria, sendo então aprovados com uma taxa de 65%. Finalmente, um pouco menos de 30% dos estudantes não fazem nenhum dos cursos, sendo aprovados menos do que 0, 4% das vezes. Em geral, apenas a álgebra é um indicador moderadamente forte de aprovação, mas a geometria sozinha promove um pouco a aprovação (e é melhor do que nada), e adicionar a geometria à álgebra torna quase certa a aprovação. Dados esses números, saber que um estudante foi aprovado no exame confirmará incrementalmente a hipótese de que ele fez álgebra e a hipótese de que ele fez geometria. PR e OR discordam sobre quais das duas hipóteses recebem mais suporte incremental.

• PR(H, E) = 1, 88 > PR(H∗, E) = 1, 42 • OR(H, E) = 2, 16 < OR(H∗, E) = 106, 2

Uma comparação das razões de probabilidade nos diz que E fornece um pouco mais de evidência incremental para H do que a H∗, enquanto uma comparação das razões de chances indicam que E fornece muito mais evidência incremental para H∗do que a H. A comparação da razão de probabilidade reflete o fato de que um curso de geometria é muito melhor do que um curso de álgebra como

um indicador de que um estudante tenha feito ambos os cursos. Em contraste, a grande, opostamente direcionada disparidade nas razões de chance é devida ao fato de que os estudantes têm uma chance decente de serem aprovados sem geometria ((44%)) porque é mais provável que eles tenham feito álgebra, mas eles quase não têm nenhuma chance de serem aprovados sem álgebra ((0, 7%)) porque eles provavelmente não terão feito nenhum curso de matemática.

Exemplo 4: Uma ilustração da diferença entre PR e PD

A razão de probabilidade e a diferença de probabilidade discordam sobre o grau relativo com que E confirma incrementalmente H e H∗quando (a) de alguma maneira H prevê E mais fortemente do que H∗, mas (b) H∗é muito mais provável do que H. Aqui está a condição geral:

PR(H, E) > PR(H, E) e PD(H, E) < PD(H, E)

se e somente se

1 < (PR(H, E) −1)/(PR(H∗, E) −1) < P(H∗)/P(H)

Para ilustrar, suponha que um paciente apareça em uma sala de emergência com dor de cabeça severa, dores musculares e fadiga. Esses sintomas são consistentes com a doença de Lyme (= H), a qual é rara na área, e a influenza (= H∗), que é mais comum. Nós estamos prestes a saber se o paciente tem febre (= E). As estatísticas conhecidas para as pessoas que exibem os sintomas do paciente são as seguintes:

H&H∗ H& ∼H∗ ∼H&H∗ ∼H& ∼H∗

E = febre 0, 007 0, 020 0, 184 0, 004 ∼E = sem febre 0, 001 0, 002 0, 080 0, 702

Enquanto somente 3% das pessoas têm doença de Lyme, essa doença é acompanhada por febre 90% das vezes. Um grupo muito maior de pacientes (cerca de 27%) que têm gripe ficam febris em apenas 70% das vezes. Um tanto

paradoxalmente, os pacientes com gripe e doença de Lyme apresentam febre um pouco menos frequentemente do que os pacientes que têm apenas a doença de Lyme (talvez porque febres induzidas por gripe tendem a aparecer mais rápido do que aquelas causadas pela doença de Lyme). Dadas essas estatísticas, saber que um paciente tem febre confirma incrementalmente a hipótese de que ele tem doença de Lyme e a hipótese de que ele tem gripe. PR e PD discordam sobre quais das duas hipóteses recebe maior incremento de apoio.

• PR(H, E) = 4, 19 > PR(H∗, E) = 3, 27 • PD(H, E) = 0, 09 < PD(H∗, E) = 0, 61

Segundo a medida de razão, uma febre fornece mais evidência incremental para a doença de Lyme do que para a gripe simplesmente porque a febre acompanha mais frequentemente a primeira do que a última. No entanto, segundo a medida de razão, uma febre confirma incrementalmente mais um diagnóstico de influenza do que um diagnóstico de doença de Lyme. Já que muitos mais pacientes são acometidos por gripe do que por doença de Lyme e dado que ambas as doenças produzem febre com uma taxa alta, a probabilidade de H∗acaba sendo aumentada em uma quantidade absoluta maior do que a probabilidade de H. Em geral, quando duas hipóteses têm poder preditivo similar no que diz respeito a alguma porção de evidência, a medida de diferença de probabilidade tem um incremento maior de confirmação para a hipótese que é antecedentemente mais provável.

Exemplo 5: Uma ilustração da diferença entre OR e PD

A razão de chances e a diferença de probabilidade geram vereditos díspares sobre o grau relativo com que E confirma incrementalmente H e H∗

nas condições que se seguem:

PD(H, E) > PD(H, E) e OR(H, E) < OR(H, E)

se e somente se

[P(∼H&E)P(H)]/[P(∼H∗&E)P(H∗)] > [P(H&E) −P(H)P(E)]/[P(H∗&E) −P(H∗)P(E)] > 1

Para ter uma ideia do que isso envolve, imagine uma corporação na qual os funcionários podem ou não ser muito bem pagos (= H) e podem ou não ter trabalhos fáceis (= H∗). A distribuição de trabalhos entre homens (= E) e mulheres na folha de pagamento é a seguinte:

H&H∗ H& ∼H∗ ∼H&H∗ ∼H& ∼H∗

E = homem 0, 018 0, 102 0, 019 0, 162 ∼E = mulher 0, 002 0, 098 0, 001 0, 598

Em uma firma sexista, apenas 2% dos funcionários têm trabalhos fáceis que pagam bem e 90% deles são homens. Já 20% da equipe têm trabalhos que pagam bem, mas são difíceis de serem executados; esses trabalhos são dividos quase igualmente entre homens (51%) e mulheres (49%). Outros 2% dos funcionários têm trabalhos fáceis e de baixo salário; 95% deles são homens. A maioria dos trabalhadores (76%) é mal remunerada e têm trabalhos difíceis. Essas vagas são ocupadas predominantemente (79%) pelas mulheres. Dadas essas estatísticas, saber que um funcionário é um homem confirmará incrementalmente a hipótese de que ele é bem pago e a hipótese de que ele tem um trabalho fácil. PD e OR discordam acerca de qual das duas hipóteses recebe o maior incremento de apoio da evidência.

• PD(H, E) = 0, 18 > PD(H∗, E) = 0, 08 • OR(H, E) = 2, 36 < OR(H∗, E) = 3, 37

A medida de diferença de probabilidade tem H ganhando um incremento (ligeiramente) maior de confirmação do que H∗. Isso ocorre em grande parte porque: (i) o número de homens em trabalhos bem pagos e difíceis é muito maior do que o número de homens em trabalhos mal pagos e fáceis; e (ii) o número de homens em trabalhos de baixo salário e difíceis é grande relativamente ao número total de homens. A medida da razão de chance tem H∗ganhando um incremento (ligeiramente) maior de confirmação do que H porque: (i*) trabalhos com baixo salário ou difíceis são igualmente bons como contraindicadores de E; mas (ii) trabalhos fáceis são muito melhores do que trabalhos bem pagos como indicadores positivos de E.

Tabela 5A: Medidas de evidência incremental para E fixo e H variável

Quatro medidas de mudança incremental na evidência LÍQUIDA

Razão Diferença P = Total PR(H, E)/PR(∼ H, E) = LR(H, E)

PD(H, E) −PD(∼H, E) = 2PD(H, E) O = Total OR(H, E)/OR(∼H, E) = LR(H, E)2

CD(H, E) −CD(∼H, E) = [P(H)−P(∼H)]/[P(H)P(∼ H)O(E)]

Quatro medidas de mudança incremental no SALDO da evidência TOTAL

Razão Diferença P = Total PR(H, E)/PR(H∗, E) = PD(H, E) −PD(H∗, E) = [PE(H)−PE(H∗)]−[P(H)− P(H∗)] O = Total OR(H, E)/OR(H∗, E) = LR(H, H∗; E)/LR(∼ H, ∼ H∗; E)

CD(H, E) −CD(∼H, E) = [P(H) − P(H∗)]/[P(∼ H)P(∼H∗)O(E)]

Esboço de Prova: Lema 3.5

(3.5) Lema: Se H e H∗implicam E e se P(H) > P(H∗), então LR(H, H∗, E) = 1 e LR(∼H, ∼H∗; ∼E) > 1.

Esboço da Prova: Se H e H∗implicam E, então

a. PH(E) = PH∗(E) = 1 b. P∼H(∼E) = P(∼E)/P(∼H) c. P∼H∗(∼E) = P(∼E)/P(∼H∗)

(a) implica que LR(H, H∗, E) = 1. (b) e (c) implicam que LR(∼H, ∼H∗; ∼ E) > 1 se e somente se P(∼H∗)/P(∼H) > 1, que sempre será assim quando P(H) > P(H∗).

Esboço de Prova: Lema 3.6

(3.6) Lema: A condicionalização simples a E é a única regra para a revisão de

probabilidades subjetivas que produz uma posterior Q com as seguintes propriedades para quaisquer prévia tais que P(E) > 0:

i. Q(E) = 1. ii. Similaridade Ordinal: Se H e H∗implicam E, então P(H) ≥P(H∗) se e somente se Q(H) ≥Q(H∗).

Esboço da Prova: A condicionalização a E obviamente satisfaz (i)-(ii) para qualquer P. Para ver por que ela é a única regra de revisão que possui essas propriedades para todas as probabilidades, repare que P pode ser não atômica no sentido de que qualquer hipótese à qual ela atribui uma probabilidade positiva pode ser subdividida em hipóteses disjuntas que também têm probabilidades positivas. Para uma não atômica P com P(E) > 0, PE também será não atômica. Uma vez que Q é definida sobre o mesmo conjunto de proposições que P, as claúsulas (i)-(ii) garantem que Q é não atômica e ordinariamente similar a PE. Acontece que funções de probabilidade não atômicas definidas sobre o mesmo conjunto de proposições só podem ser ordinariamente similares se elas são idênticas (JOYCE, 1999, p. 134-135). Assim, Q = PE, o que significa que (i)-(ii) só pode valer em plena generalidade se a regra de revisão em questão é condicionante.
