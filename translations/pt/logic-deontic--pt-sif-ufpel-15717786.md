<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15717786__logic-deontic", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "logic-deontic", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Lógica Deôntica

(IV) Lógica Deôntica1

Título Original: Deontic Logic

Autor: Paul McNamara Tradução: Silvio Kavetski Revisão: Vítor M. Costa e Kherian Gracher

A lógica deôntica2 é o ramo da lógica simbólica que mais tem se preocupado com a contribuição que as seguintes noções fazem para ”o que se segue de que”(ou o que suporta o que, de modo mais geral):

• permissível (permitido)

• opcional

• impermissível (proibido)

• não-opcional

• obrigatório (dever [duty], requerido)

• dever [ought]

• omissível (não-obrigatório)

• dever [must]

1MCNAMARA, Paul; “Deontic Logic”, In: ZALTA, E. N. (ed.). Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Edward N. Zalta (ed.), Disponível em: https: //plato.stanford.edu/archives/sum2019/entries/logic-deontic/. Acesso em: 21 de mar. 2022. A seguir está a tradução da entrada sobre Lógica Deôntica de Paul McNamara na Stanford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em <https://plato.stanford.edu/archives/> sum2019/entries/logic-deontic/. Esta versão traduzida pode diferir da versão atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está localizada em <https://plato.stanford.edu/entries/> logic-deontic/. Gostaríamos de agradecer aos editores da Stanford Encyclopedia of Philosophy, principalmente o Prof. Dr. Edward Zalta, por concederem permissão para traduzir e publicar esta entrada. 2O termo “lógica deôntica” parece ter surgido no inglês como resultado da sugestão de C. D. Broad a von Wright (von Wright, 1951); Mally, mais cedo ainda, usou “Deontik” para descrever o seu trabalho (Mally, 1926). Ambos os termos derivam do termo grego 𝛿𝜖𝑜𝜐, para “aquilo que é obrigatório” e 𝜄𝜅, um sufixo grego comum de formação de adjetivos para “ao modo de”, “da natureza de”, “pertencente a”, “de”, sugerindo, assim, a ideia de uma lógica do dever. (O arbitrário “𝜏” em “𝛿𝜖𝑜𝜐𝜏𝜄𝜅” é inserido por razões fonética).

• superrogatório (para além do dever)

• reivindicação [claim] / liberdade / poder / imunidade

• indiferente / significante

• responsabilidade

• o mínimo que alguém pode fazer

• culpa / elogio

• melhor que / melhor / bom / mal

• agência / ação

Na verdade, algumas dessas noções tem recebido mais atenção na lógica deôntica do que em outras áreas. No entanto, praticamente todos que trabalham nesta área veriam sistemas designados a modelar as contribuições lógicas dessas noções como parte da lógica deôntica propriamente dita.

Como um ramo da lógica simbólica, a lógica deôntica é de interesse teórico por algumas das mesmas razões pelas quais a lógica modal o é. Contudo, apesar do fato de que deve- mos ser cautelosos sobre fazer uma conexão entre a lógica deôntica e o domínio prático, muitas das noções listadas são tipicamente empregadas na tentativa de regular e coordenar nossas vidas (mas, também, para avaliar estados de coisas). Por essas razões, a lógica deôntica frequentemente envolve diretamente tópicos de considerável significância prática, tais como moralidade, direito, organizações sociais e empresariais (suas normas, bem como sua constituição normativa) e sistemas de segurança. Neste sentido, estudar a lógica de noções com tal significância prática faz com que a própria lógica deôntica tenha significância prática.3

(Para tornar este verbete mais curto a fim de facilitar a leitura, documentos suplemen- tares, tais como o do link da nota de rodapé acima, são usados livremente para explorar questões secundárias ou primárias em maior detalhe.4 Notas de rodapé destinam-se a con- siderações menores, explicações notacionais, provas curtas, mas também para entradas com extensão de um parágrafo sobre a literatura associada ao tópico).

3Comentários adicionais sobre este tópico podem ser encontrados em Challenges in Defining Deontic Logic: <https://plato.stanford.edu/entries/logic-deontic/challenges.html>. 4N. do T.: Os links desses documentos suplementares aparecem no corpo do próprio texto. No entanto, a fim de facilitar a fluidez, optei por colocá-los em notas de rodapé

1. Preliminares Informais e Contexto [background]

A lógica deôntica foi fortemente influenciada por ideias da lógica modal. Analogias com noções modais aléticas e noções deônticas foram observadas já no século XIV, onde, pode- mos dizer, os rudimentos da lógica deôntica moderna começaram (Knuuttila, 1981). Embora o interesse informal no que pode ser argumentativamente chamado de aspectos da lógica deôntica tenha continuado, a tendência para estudar lógica usando as técnicas simbólicas e exatas da matemática se tornou dominante no século XX e a lógica se tornou, em grande parte, lógica simbólica. O trabalho na lógica modal simbólica do século XX forneceu o ímpeto explícito para von Wright (von Wright, 1951), figura inicial central para a emergência da lógica deôntica como um ramo estabelecido [full-fledged branch] da lógica simbólica. Sendo assim, começaremos observando algumas características lógicas básicas [folk-logical features] das noções modais aléticas para dar uma impressão do quão natural era imitar os desenvolvi- mentos da lógica modal para a lógica deôntica. Passaremos, então, a uma exploração mais direta da lógica deôntica como um ramo da lógica simbólica. No entanto, a ênfase será em questões conceituais e fundacionais, e não em questões técnicas.

No entanto, antes de nos ocuparmos de von Wright e da lógica deôntica como uma área contínua e ativa de estudo acadêmico, precisamos notar que houve um episódio significante, (Mally, 1926), que não teve a influência que poderia ter tido na lógica simbólica deôntica de- vido, em parte, a problemas técnicos. A despeito dos problemas com o sistema que Mally encontrou (notavelmente, o colapso do que deve ser o caso no que é o caso), ele foi um importante pioneiro da lógica deôntica. Aparentemente, ele não foi influenciado, e portanto não foi beneficiado por desenvolvimentos anteriores da lógica modal alética. Isso se opõe à tendência posterior da década de 1950 em que a lógica deôntica reemergiu, desta vez como uma disciplina estabelecida profundamente influenciada pelos desenvolvimentos anteriores na lógica modal alética. Mally foi o primeiro a encontrar a lógica deôntica na sintaxe do cálculo proposicional explicitamente, uma estratégia a que outros rapidamente se voltaram após ela ter sido desviada no primeiro trabalho de von Wright. Mally foi o primeiro a empregar constantes deônticas na lógica deôntica (que lembra o uso posterior de constantes deônticas por Kanger e Anderson, mas sem a sua “redução”; mais sobre isso abaixo). Ele também foi o primeiro a tentar fornecer uma abordagem integrada de sentenças de dever condicionais e não-condicionais, abordagem esta que forneceu uma análise dos “deves” condicionais atra- vés de um operador deôntico monádico juntamente com um condicional material (que faz

lembrar as tentativas falhas de von Wright (1951) de analisar a noção diádica de comprome- timento [commitment]) e permitiu uma forma de desapego factual (mais sobre isso abaixo). Isso parece ser uma conquista notável em retrospecto. Para mais informação sobre o sis- tema de Mally, incluindo um diagnóstico da origem do seu principal problema técnico e um rascunho de um modo pelo qual ele o poderia ter evitado, veja o verbete Mally’s Deontic Logic.5

1.1 Algumas Noções Informais da Lógica Modal Alética

A lógica modal alética é, grosso modo, a lógica da verdade necessária e noções rela- cionadas. Considere cinco categorias [statuses] modais aléticas básicas, expressas como operadores sentenciais - construções que, quando aplicadas a uma sentença, produzem [yield] uma sentença (tal como “não é o caso que”):

• é necessário (necessariamente verdadeiro) que (2)

• é possível que (3)

• é impossível que

• é não-necessário que

• é contingente que6

Embora todos os operadores acima sejam geralmente considerados definíveis em ter- mos de qualquer um dos quatro primeiros, o operador de necessidade é tipicamente tomado como básico e o restante é definido a partir dele:

• É possível que 𝑝(3𝑝) =𝑑𝑓¬2¬𝑝

• É impossível que 𝑝=𝑑𝑓2¬𝑝

5N. do T.: <https://plato.stanford.edu/entries/mally-deontic/>. 6Em acordo com tendências da lógica bastante amplas ao longo do século passado, mais ou menos, iremos tratar as noções modais e deônticas como operadores sentenciais (ou proposicionais), salvo indicações do contrário. Embora seja controverso se as noções modais e deônticas mais fundamentais (se há tais noções) tenham a forma e operadores proposicionais, focar nessas formas permite integração perfeita dessas lógicas com as lógicas proposicionais.

• É não-necessário que 𝑝=𝑑𝑓¬2𝑝

• É contingente que 𝑝=𝑑𝑓¬2𝑝∧¬2¬𝑝

Normalmente, assume-se que a seguinte repartição tripla de proposições é válida [holds]:

As três células retangulares são conjuntamente exaustivas e mutuamente exclusivas: toda proposição é ou necessária ou contingente ou impossível, mas nenhuma é algo além dessas três opções. As proposições possíveis são aquelas que são ou necessárias ou con- tingentes e as proposições não-necessárias são aquelas que são ou impossíveis ou contin- gentes.

Outro elemento da lógica básica [piece of folk logic] para essas noções é o seguinte quadrado modal das oposições:7

7O traço colorido usado na partição anterior e no seguinte quadrado será usado no decorrer do texto para dia- gramas similares (com linhas azuis para itens secundários externos às partições e linhas cinza claro puramente estéticas para completar a figura). Lembre que proposições são contrárias se não podem ambas serem verdadei- ras, sub-contrárias se não podem ambas serem falsas, e contraditórias se elas sempre têm valores de verdade opostos. O quadrado pode ser facilmente aumentado como um hexágono ao incluir pontos para a contingência. (Cf. o hexágono deôntico abaixo).

Além disso, geralmente assume-se que o seguinte é válido [holds]:

• Se 2𝑝, então 𝑝(se é necessário que 𝑝, então 𝑝é verdadeiro).

• Se 𝑝, então 3𝑝(se 𝑝é verdadeiro, então 𝑝é possível).

Isso reflete a ideia de que aqui estamos interessados na necessidade alética (e, as- sim, implicando a verdade [and thus truth-implicating]) necessidade e expressões próximas [siblings].

Passemos agora a algumas das analogias envolvidas no que corresponde a um pouco da lógica deôntica básica: “O Esquema Tradicional” (McNaamra, 1996a). Esta é uma elabo- ração mais simples do que pode ser encontrado em von Wright (1953) e nas duas edições de Prior (1962, 1955).

1.2 O Esquema Tradicional e as Analogias Modais

As cinco noções [statuses] normativas do Esquema Tradicional são:8

• é obrigatório que (OB)

• é permissível que (PE)

• é impermissível que (IM)

• é omissível que (OM)

• é opcional que (OP)

As três primeiras são familiares, mas a quarta é amplamente ignorada e a quinta tem sido regularmente confundida com “é uma questão de indiferença que p” (sendo definida em termos de uma das três primeiras), o que, na verdade, não é parte do esquema tradicional (mais sobre isso abaixo). Tipicamente, uma das duas primeiras é tomada como básica e as outras são definidas em termos dela, mas qualquer uma das quatro primeiras pode desem- penhar o mesmo papel definidor. A abordagem mais predominante é tomar a primeira como básica e definir as restantes do seguinte modo:

• 𝑃𝐸𝑝↔¬𝑂𝐵¬𝑝

8Apenas operadores deônticos aparecerão em negrito. Essas abreviações não são padrão. “O” normalmente é usado ao invés de “OB”, e “O” frequentemente é lido como “Deve ser o caso que”. “P” normalmente é usado ao invés de “PE” e, se usado, “F” (para “proibido” [forbidden]) ao invés de “IM” e “I” (para “indiferente”) ao invés de “OP”. Não-necessidade deôntica, denotada aqui por “OM” é raramente nomeada e mesmo em inglês é difícil encontrar termos para esta condição. A escolha das letras duplas aqui para expressar todas as cinco condições básicas (as quais, de um ponto de vista lógico, estão em pé de igualdade) é facilmente memorizável e irá facilitar a discussão futura envolvendo quais noções devem modeladas pela LDP e similares e como podem ser enrique- cidas para lidar com outras noções normativas relacionadas. A lógica deôntica assim como a teoria ética estão repletas de dificuldades quando se trata de intercambiar expressões supostamente equivalentes entre uma e outra. Aqui, escolhemos ler o operador básico como “é obrigatório que” de modo que toda a continuidade com a permissibilidade, impermissibilidade e indiferença não é perdida tal como seria com a leitura “deve ser o caso que”. Uma escolha deve ser feita. “É obrigatório que” também pode ser lida pessoalmente, mas não agencial- mente como “é obrigatório para Jones que” (Krogh e Herrestad, 1996). Retornaremos a essas questões no que se segue.

• 𝐼𝑀𝑝↔𝑂𝐵¬𝑝

• 𝑂𝑀𝑝↔¬𝑂𝐵𝑝

• 𝑂𝑃𝑝↔(¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝)9

Isso significa que algo é permissível sse (se e somente se) a sua negação não é obri- gatória, impermissível sse a sua negação é obrigatória, omissível sse não é obrigatório e opcional sse nem a sua afirmação e nem a sua negação são obrigatórias. Chamemos isso de “O Esquema Definicional Tradicional (EDT)”. Se alguém começasse com OB apenas e considerasse as fórmulas da direita, poderia facilmente ser levado a considerá-las ao menos como candidatas a condições definidoras para as fórmulas da esquerda. Embora não sejam incontestáveis, são naturais e esse esquema ainda é amplamente empregado. Agora, se o leitor olhar para o nosso uso do operador de necessidade para definir os quatro operadores modais aléticos restantes, estará claro que o esquema definicional é perfeitamente análogo ao esquema deôntico acima. Do ponto de vista formal, um é meramente uma variação sin- tática do outro: apenas substitui OB por 2, PE por 3, etc.

Além do EDT, comumente assumiu-se que a seguinte, denominemos “A Classificação Tradicional Tríplice (CTT)” é válida [holds]:

Também aqui todas as proposições são divididas em três classes conjuntamente exaus- tivas e mutuamente exclusivas: toda proposição é obrigatória, opcional ou impermissível, mas nenhuma proposição recai em mais do que uma dessas três categorias. Além disso,

9Neste ensaio, denominaremos tais equivalências de “definições”, ignorando a distinção entre definições abre- viadas dos operadores que não estão oficialmente na linguagem formal e sistemas axiomáticos com linguagens contendo esses operadores juntamente com axiomas codificando diretamente a força de tais definições como equivalências.

as proposições permissíveis são aquelas que são ou obrigatórias ou opcionais e as proposi- ções omissíveis são aquelas que são impermissíveis ou opcionais. O leitor pode facilmente confirmar que este esquema natural também é perfeitamente análogo com a classificação tríplice dada acima para as noções modais aléticas.

Além disso, o “Quadrado Deôntico” (QD) é parte do Esquema Tradicional:

Os operadores lógicos nas extremidades devem ser interpretados tal como no quadrado modal das oposições. Os dois quadrados também são perfeitamente análogos. Se ligarmos os pontos, teremos um hexágono deôntico:10

10Note o uso de 𝑂𝑃¬𝑝ao invés de ¬𝑂𝑃𝑝e a relação de co-implicação ao invés da própria implicação (sub-alternância). Isso quebra com as simetrias do quadrado tradicional das oposições no intuito de representar uma característica deôntica fundamental deste operador, sua indiferença à negação, que não é tautológica. Mais tarde, faremos o mesmo com o operador de indiferença, que não deve ser confundido com o operador de opcionalidade. (Veja A Framework for Common Sense Morality [https://plato.stanford.edu/entries/logic-deontic/ aframework.html]). Para trabalhos recentes sobre a representação geométrica das relações lógicas, assim como sobre a história fascinante a respeito disso, veja Moretti (2004, 2009) sobre a Teoria da Oposição-N (TON) [N- Opposition Theory - NOT], uma teoria que oferece uma generalização estrita e poderosa do quadrado tradicional das oposições. Veja também o verbete sobre o Quadrado Tradicional das Oposições [https://plato.stanford.edu/ entries/square/].

Dadas essas correspondências, é esperado que o nosso operador básico, lido aqui como “é obrigatório que”, seja frequentemente referido como “necessidade deôntica”. No entanto, há também desanalogias óbvias. Anteriormente, vimos que esses dois princípios são parte da concepção tradicional da modalidade alética:

• Se 2𝑝, então 𝑝(se é necessário que 𝑝, então 𝑝é verdadeiro)

• Se 𝑝, então 3𝑝(se 𝑝é verdadeiro, então 𝑝é possível)

Seus análogos deônticos são:

• Se 𝑂𝐵𝑝, então 𝑝(se é obrigatório que 𝑝, então 𝑝é verdadeiro)

• Se 𝑝, então 𝑃𝐸𝑝(se 𝑝é verdadeiro, então é permissível)

Os dois últimos são transparentemente falsos, pois obrigações podem ser violadas e coisas impermissíveis são verdadeiras [hold].11 Entretanto, quando os pesquisadores se

11A lógica de Mally (1926) foi confundida com o T-análogo [T-analog] acima como um teorema: 𝑂𝐵𝑝→𝑝. Mally abraçou-o com relutância, dado que ele parecia se seguir de premissas que não conseguia encontrar problemas. Veja o verbete Mally’s Deontic Logic. [https://plato.stanford.edu/entries/mally-deontic/].

voltaram para generalizações da lógica modal alética, eles começaram considerando clas- ses mais amplas das lógicas modais, incluindo aquelas em que o operador de necessidade não era [truth implicating]. Isso também encorajou a ver a necessidade deôntica, e, por conseguinte, a lógica deôntica, enquanto recaindo na lógica modal assim-generalizada [so- generalized]. E reconhecer possibilidades como essa, ajudou, de fato, a incentivar gene- ralizações do que começou com um foco na lógica modal alética (Lemmon, 1957 e Scott, 1977).

1.3 Em Direção à Lógica Deôntica Propriamente

Neste ponto, será conveniente introduzir um pouco mais de arregimentação. Vamos as- sumir que temos uma linguagem proposicional simples com suas características usuais, um conjunto infinito de variáveis proposicionais (digamos, P1,...,Pn,...) e um conjunto completo (por sua interpretação padrão) de operadores com funções de verdade (digamos, ¬ e →), assim como o operador deôntico unitário OB.12

Salvo indicação do contrário, estaremos interessados apenas nas lógicas deônticas que contêm cálculo proposicional clássico (CP). Assim, vamos assumir que adicionamos isso como o primeiro ingrediente para especificar qualquer lógica deôntica, de modo que, por exemplo, 𝑂𝐵𝑝→¬¬𝑂𝐵𝑝pode ser derivado em qualquer sistema a ser considerado aqui.

Quando tratamos do Esquema Definicional Tradicional acima, notamos que, das cinco noções normativas primárias listadas como básicas, poderíamos ter tomado qualquer uma das quatro primeiras e definido o restante em termos dela. Assim, queremos ser capazes de gerar as equivalências correspondentes derivativamente a partir do esquema que esta- belecemos, onde OB é básica. Mas até agora não podemos. Por exemplo, é obviamente desejável ter 𝑂𝐵𝑝→¬𝑃𝐸¬𝑝como um teorema do ponto de vista tradicional. Afinal, esta fórmula bem formada (fbf) expressa apenas metade da equivalência entre o que teria sido definiens e definiendum caso tivéssemos escolhido o esquema alternado de definição em que “PE”, ao invés de “OB”, foi tomado como básico. No entanto, 𝑂𝐵𝑝→¬𝑃𝐸¬𝑝 até agora não é derivável. Pois 𝑂𝐵𝑝→¬𝑃𝐸¬𝑝é definicionalmente equivalente a 𝑂𝐵𝑝→¬¬𝑂𝐵¬¬𝑝, o que, pelo CP se reduz a 𝑂𝐵𝑝→𝑂𝐵¬¬𝑝, mas a última fór-

12Uma definição mais formal pode ser encontrada no documento suplementar Deontic Wffs. [https://plato. stanford.edu/entries/logic-deontic/deontic.html].

mula não é tautológica, de modo que não podemos completar a prova. Até agora temos fbf deônticas e lógica proposicional, mas não lógica deôntica. Para isso, precisamos de alguns princípios distintivos governando o nosso operador deôntico e, em particular, para gerar as equivalências alternativas que refletem os esquemas definicionais alternativos alu- didos acima, precisamos o que talvez seja a mais fundamental e menos controversa regra de inferência na lógica deôntica e característica das “lógicas modais clássicas” (Chellas, 1980):

• OB-RE: Se 𝑝↔𝑞é um teorema, então 𝑂𝐵𝑝↔𝑂𝐵𝑞também é.

Esta regra nos diz (grosso modo) que se duas fórmulas são demonstravelmente equi- valentes, então os resultados de precedê-las com o nosso operador básico OB também são. Com este auxílio (e com o Esquema Definicional Tradicional), agora é fácil provar as equivalências correspondentes aos esquemas definicionais alternativos. Por exemplo, dado ⊢𝑝↔¬¬𝑝, pela OB-RE, temos ⊢𝑂𝐵𝑝↔𝑂𝐵¬¬𝑝, i.e., ⊢𝑂𝐵𝑝↔¬¬𝑂𝐵¬¬𝑝, o que gera ⊢𝑂𝐵𝑝↔¬𝑃𝐸¬𝑝, dado o nosso esquema definicional. À medida que as equi- valências definicionais alternativas sejam deriváveis, podemos ver RE como pressuposta no Esquema Tradicional.

Todos os sistemas que considerarmos aqui irão conter a RE (seja como básico ou derivá- vel). Eles também irão conter (salvo indicação contrária) outro princípio, uma tese que afirma que uma contradição lógica (convencionalmente denotada por “⟂”é sempre omissível:

• OD: ¬𝑂𝐵⟂

Assim, por exemplo, OD implica que é uma verdade lógica que não é obrigatório que os meus impostos sejam pagos e não pagos. Embora OD não seja completamente incontestá- vel,13 é plausível e, assim como a RE, tem sido amplamente pressuposta no trabalho sobre lógica deôntica. Neste artigo, iremos focar em sistemas que endossam ambas RE e OD.

Antes de irmos para o nosso primeiro sistema completo de lógica deôntica, notemos um princípio muito importante que não está contido em todas as lógicas deônticas e que tem gerado muita controvérsia na lógica deôntica e teoria ética.

13Se Romeo solenemente prometesse a Julieta quadrar o círculo, isso se tornaria obrigatório?

1.4 A Pressuposição Fundamental do Esquema Tradicional

Retornando ao Esquema Tradicional por um momento, sua Classificação Tríplice e Qua- drado Deôntico das Oposições podem ser expressos formalmente do seguinte modo:

• QD: (𝑂𝐵𝑝↔¬𝑂𝑀𝑝) ∧(𝐼𝑀𝑝↔¬𝑃𝐸𝑝) ∧¬(𝑂𝐵𝑝∧𝐼𝑀𝑝) ∧¬(𝑃𝐸𝑝∧ ¬𝑂𝑀𝑝) ∧(𝑂𝐵𝑝→𝑃𝐸𝑝) ∧(𝐼𝑀𝑝→𝑂𝑀𝑝)

• CTT: (𝑂𝐵𝑝∨𝑂𝑃𝑝∨𝐼𝑀𝑝)∧[¬(𝑂𝐵𝑝∧𝐼𝑀𝑝)∧¬(𝑂𝐵𝑝∧𝑂𝑃𝑝)∧¬(𝑂𝑃𝑝∧ 𝐼𝑀𝑝)]

Dado o Esquema Definicional Tradicional, verifica-se que QD e CTT são tautologica- mente equivalentes com o princípio de que obrigações não podem conflitar (e, assim, um ao outro):

• NC: ¬(𝑂𝐵𝑝∧𝑂𝐵¬𝑝) 14

Assim, o Esquema Tradicional depende [rests] diretamente da solidez [soundness] do NC (e das definições tradicionais dos operadores). Na verdade, o Esquema Tradicional não é nada mais do que uma versão mascarada [disguised] do NC, dado o componente definicional de tal esquema.

NC não deve ser confundido em conteúdo com o princípio previamente mencionado, OD: (¬𝑂𝐵⟂). OD afirma que nenhuma contradição lógica pode ser obrigatória enquanto que NC afirma que nunca pode haver duas coisas que são separadamente obrigatórias em que uma é negação da outra. A presença ou ausência de NC, argumentativamente, re- presenta uma das divisões mais fundamentais entre esquemas deônticos. Assim como até recentemente na ética normativa moderna (ver Gowans, 1987), as lógicas deônticas inici- ais pressupunham essa tese. Antes de irmos aos desafios a NC, iremos considerar vários

14QD se torna (𝑂𝐵𝑝↔¬¬𝑂𝐵𝑝) ∧(𝑂𝐵¬𝑝↔¬¬𝑂𝐵¬𝑝) ∧¬(𝑂𝐵𝑝∧𝑂𝐵¬𝑝) ∧¬(¬¬𝑂𝐵¬𝑝∧ ¬¬𝑂𝐵𝑝) ∧𝑂𝐵𝑝→¬𝑂𝐵¬𝑝) ∧(𝑂𝐵¬𝑝→¬𝑂𝐵𝑝) e, embora os dois primeiros conjuntos sejam tautologias, os quatro restantes são cada um tautologicamente equivalentes a NC. Similarmente, CTT se torna (𝑂𝐵𝑝∨(¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝) ∨𝑂𝐵¬𝑝) ∧[¬(𝑂𝐵𝑝∧𝑂𝐵¬𝑝) ∧¬(𝑂𝐵𝑝∧(¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝)) ∧ ¬((¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝) ∧𝑂𝐵¬𝑝)] e a cláusula da exaustividade é tautológica, assim como os dois últimos conjuntos da cláusula da exclusividade, mas o primeiro conjunto de tal cláusula é apenas NC novamente. Da mesma forma para as suposições de que o omissível é a disjunção do permissível e do obrigatório e que o permissível é a disjunção do obrigatório e do opcional.

sistemas que o endossam, começando com o que passou a ser normalmente chamado de “Lógica Deôntica Standard”, o sistema de referência da lógica deôntica.

2. Lógica Deôntica Standard

2.1 Sintaxe Standard

A Lógica Deôntica Standard (LDS) é o sistema de lógica deôntica mais citado e estudado e uma das primeiras lógicas deônticas especificadas axiomaticamente. Ela tem como base a lógica proposicional e é, de fato, apenas um membro distinto da classe mais estudada das lógicas modais, as “lógicas modais normais”. É uma lógica deôntica monádica, dado que seu operador deôntico básico é um ”operador de um lugar”[is a one-place operator] (tal como ¬, e diferente de →): sintaticamente, aplica-se a uma única sentença para formar uma sentença composta.15

Suponha, novamente, que tenhamos uma linguagem da lógica proposicional clássica com um conjunto infinito de variáveis proposicionais, os operadores ¬ e →e o operador OB. A LDS é, então, axiomatizada do seguinte modo:

LDS: A1. Todas as fbf tautológicas da linguagem (TAUT) A2. 𝑂𝐵(𝑝→𝑞) →(𝑂𝐵𝑝→𝑂𝐵𝑞) (OB-K) A3. 𝑂𝐵𝑝→¬𝑂𝐵¬𝑝 (OB-D) R1. Se ⊢𝑝e ⊢𝑝→𝑞, então ⊢𝑞 (MP) R2. Se ⊢𝑝, então ⊢𝑂𝐵𝑝 (OB-NEC)16

A LDS é simplesmente a lógica modal normal “D” ou “KD” com uma notação sugestiva expressando a interpretação desejada.17 TAUT é padrão para sistemas modais normais. OB-K, que é o axioma K presente em todas as lógicas modais normais, nos diz que se um condicional material é obrigatório, e o seu antecedente é obrigatório, então o seu conse-

15Num sistema monádico pode-se facilmente definir operadores deônticos diádicos de tipos (Hintikka, 1971). Por exemplos, podemos definir “implicação deôntica” do seguinte modo: 𝑝→𝑑𝑞=𝑑𝑓𝑂𝐵(𝑝→𝑞). Iremos considerar sistemas não-monádicos adiante. 17Note que esta axiomatização, e todas as outras apresentadas aqui, usa o “esquema axioma”: especificações esquemáticas por padrão sintático de axiomas (ao invés de axiomas particulares generalizados através de uma regra de substituição). Não obstante, iremos minimizar a distinção aqui.

quente também o é.18 OB-D nos diz que é obrigatório somente se a sua negação não é obrigatória. É apenas “NC” novamente, mas também é denominado “D” (para “Deôntico”) nas lógicas modais normais. MP é simplesmente o Modus Ponens nos dizendo que se um condicional material e o seu antecedente são teoremas, então o seu consequente também é. TAUT combinado com MP nos dá todo o poder inferencial do Cálculo Proposicional (fre- quentemente referido como CP). Como notado anteriormente, o CP não tem uma importação deôntica distinta. OB-NEC nos diz que se algo é um teorema, então a afirmação de que aquilo é obrigatório é, também, um teorema. Note que isso garante que algo sempre é obrigatório (mesmo que apenas verdades lógicas).19 Cada um dos princípios deônticos distintivos, OB- K, OB-D e OB-NEC são contestáveis e, adiante, iremos considerar algumas críticas a eles. No entanto, para evitar confusão imediata para aqueles que são leigos em lógica deôntica, talvez valha a pena notar que OB-NEC geralmente é considerado uma conveniência que, entre outras coisas, assegura que a LDS seja de fato uma das lógicas modais normais bas- tante estudadas com uma interpretação deôntica Poucos tem se esforçado para defender a sua cogência substantivamente e esses compromissos práticos podem ser estratégicos, especialmente nos estágios iniciais de pesquisa.20

A respeito dos potenciais expressivos da LDS, os defensores tipicamente endossam o Esquema Definicional Tradicional.

Abaixo, listamos alguns teoremas e duas importantes regras derivadas da LDS.21

Discutiremos vários desses teoremas adiante. Agora, vamos mostrar, brevemente, que RM é uma regra derivada da LDS. Observamos, também, alguns corolários simples.

(Show): Se ⊢𝑝→𝑞, então ⊢𝑂𝐵𝑝→𝑂𝐵𝑞. (OB-RM)

Prova: Suponha ⊢𝑝→𝑞. Então, por OB-NEC, ⊢𝑂𝐵(𝑝→𝑞) e por K ⊢𝑂𝐵𝑝→ 𝑂𝐵𝑞.

18Também justifica uma versão do Destacamento Deôntico [Deontic Detachment], de OBp e OB (𝑝→𝑞) deriva OBq, um padrão de inferência que será discutido mais tarde. 19Compare com a regra de que contradições não são permissíveis: se ⊢¬𝑝, então ⊢¬𝑃𝐸𝑝. Usualmente se diz que R2 é equivalente a “nem tudo é permissível” e, assim, exclui apenas “sistemas normativos” que não tem nenhuma força normativa. 20Uma comparação rápida entre a LDS com o sistema seminal de von Wright (1951) pode ser encontrada no documento suplementar von Wright’s 1951 System and SDL. [https://plato.stanford.edu/entries/logic-deontic/von. html]. 21Ignoramos a maioria das equivalências definicionais simples mencionadas acima, assim como QD e CTT.

𝑂𝐵⊤ (OB-N) ¬𝑂𝐵⊤22 (OB-OD) 𝑂𝐵(𝑝∧𝑞) →(𝑂𝐵𝑝∧𝑂𝐵𝑞) (OB-M) (𝑂𝐵𝑝∧𝑂𝐵𝑞) →𝑂𝐵(𝑝∧𝑞) (OB-C / Agregação) 𝑂𝐵𝑝∨𝑂𝑃𝑝∨𝐼𝑀𝑝 (OB-Exaustão) 𝑂𝐵𝑝→¬𝑂𝐵¬𝑝 (OB-NC ou OB-D) Se ⊢𝑝→𝑞, então ⊢𝑂𝐵𝑝→𝑂𝐵𝑞 (OB-RM) Se ⊢𝑝↔𝑞, então ⊢𝑂𝐵𝑝↔𝑂𝐵𝑞 (OB-RE)

Corolário 1: ⊢𝑂𝐵𝑝→𝑂𝐵(𝑝∨𝑞) [Weakening]

Corolário 2: Se ⊢𝑝↔𝑞, então ⊢𝑂𝐵𝑝↔𝑂𝐵𝑞(OB-RE)2324

A LDS pode ser fortalecida de vários modos. Em particular, podemos considerar a adi- ção de axiomas onde os operadores deônticos estão incorporados um no outro. Por exem- plo, suponha que adicionamos a seguinte fórmula como um axioma da LDS. Para facilitar a referência, denominemos o resultado “LDS+”:

• A4. OB (𝑂𝐵𝑝→𝑝)

Esta fórmula diz (grosso modo) que é necessário que as obrigações sejam cumpridas.25

Ela não é um teorema da LDS (como veremos na próxima seção), portanto LDS+ é um forta- lecimento da LDS. Além disso, ela torna uma proposição lógica contingente (i. e., que OBp →p) obrigatória como uma questão de lógica deôntica. A LDS não tem essa característica substantiva. Com essa adição a LDS é fácil provar OBOBp →OBp, uma fórmula envol- vendo uma ocorrência repetida do nosso principal operador.26 Essa fórmula afirma que se é obrigatório que p seja obrigatório, então p é obrigatório. (Cf. “as únicas coisas que devem

23RE é a regra fundamental para os “Sistemas Clássicos de Lógica Modal”, uma classe que inclui lógica modal normal como um subconjunto próprio. Veja Chellas (1980). 24Uma formulação alternativa da LDS pode ser encontrada no documento suplementar Alternative Axiomatization of SDL. [https://plato.stanford.edu/entries/logic-deontic/alternative.html]. 25De forma equivalente, é requerido que somente coisas permissíveis sejam verdadeiras: OB (𝑝→𝑃𝐸𝑝). 26Pois OB (𝑂𝐵𝑝→𝑝) →(𝑂𝐵𝑂𝐵𝑝→𝑂𝐵𝑝) é apenas uma instância especial de OB-K. Assim, usando A4 acima e MP, temos 𝑂𝐵𝑂𝐵𝑝→𝑂𝐵𝑝diretamente.

ser obrigatórias são aquelas que realmente são).27 Deve-se notar que frequentemente se faz uma leitura de dever impessoal dessas fórmulas, de modo que A4 seria lido como “Deve ser o caso que (se deve ser o caso que p, então é o caso que p)”.28

2.2 Semântica Standard

O leitor familiarizado com os manuais de lógica elementar talvez tenha notado que o quadrado deôntico e o quadrado modal ambos têm análogos ainda mais conhecidos para os quantificadores tal como interpretados na lógica de predicados clássica (“todo x: p” é lido como todo objeto x satisfaz a condição p; similarmente “nenhum x: p” e “algum x: p”):

27Veja Chellas (1980, p. 193-194) para uma discussão crítica concisa da plausibilidade comparativa dessas duas fórmulas sob a sua interpretação padrão em termos de mundos possíveis. (Note que os ricos capítulos de Chellas sobre lógica deôntica nesse livro excepcional e seminal são jóias raras [gems]). No entanto, é enganoso onde Chellas afirma que se há quaisquer obrigações não cumpridas (i.e., em que OBp e ¬𝑝são verdadeiras [hold]) então “o nosso é um dos piores dos mundos possíveis”, dado que a semântica não classifica os mundos para além de aceitáveis e não aceitáveis (relativos a um mundo). O ponto esclarecedor fundamental é que para todo mundo j cujas alternativas são todas mundos-p, mas em que p é falso, se segue não apenas que j não pode ser uma alternativa aceitável a si próprio, mas também que não pode ser uma alternativa aceitável para nenhum outro mundo i. De forma mais simples, A4 implica que todo mundo-(𝑂𝐵𝑝∧¬𝑝) é universalmente inaceitável. Todavia, esta qualificação, embora significante, não expressa o grau ou extensão de maldade: dado algum princípio de classificação que permite mundos indefinidamente melhores e piores relativos a algum mundo i (tal como na semântica de preferência para versões diádicas da LDS e similares - veja abaixo), j pode estar entre os absolutamente melhores dos mundos i-inaceitáveis (i.e., classificado em segundo lugar apenas em relação àqueles que são inteiramente i-aceitáveis), para todos os mundos que A4 implica. 28Para uma discussão crítica anterior sobre a interação deôntica, veja Marcus (1996).

Embora seja menos notado nos manuais, há também uma classificação tríplice para os quantificadores clássicos:

Aqui, todas as condições são divididas em três classes conjuntamente exaustivas e mu- tuamente exclusivas: aquelas que valem [hold] para todos os objetos, aquelas que não valem para nenhum objeto e aquelas que valem para uns e não para outros objetos, onde nenhuma condição recai em mais de uma dessas três categorias. Essas profundas analogias quan- tificacionais refletem muito da inspiração por trás do que é frequentemente chamado de “semântica de mundos possíveis” para tais lógicas, para as quais dedicaremos atenção a partir de agora.29 Uma vez que as analogias são notadas, este tipo de semântica se torna inevitável.

Agora, forneceremos uma semântica de mundos possíveis standard no “estilo-Kripke” para a LDS. Informalmente, assumimos que temos um conjunto de mundos possíveis W e

29von Wright (1953) e a edição anterior (e primeira) de Prior (1962) [1955].

uma relação A relacionando os mundos com a intenção de que Aij sse j é um mundo em que tudo o que é obrigatório em i é verdadeiro [holds] (i. e., nenhuma violação das obriga- ções que valem [holding] para i ocorre em j). Para abreviar, chamaremos todos os mundos assim relacionados a i como mundos “i-Aceitáveis” e os denotaremos por A𝑖.30 Adiciona- mos, então, que a relação de aceitabilidade é “serial”: para todo mundo i há pelo menos um mundo i-aceitável. Finalmente, em um mundo possível as proposições são ou verda- deiras ou falsas, e nunca verdadeiras e falsas, e quando uma proposição p é verdadeira num mundo, indicaremos isso se referindo a tal mundo como um “mundo-p”. Os operadores de verdade funcionais [truth functional operators] tem o seu comportamento usual em cada mundo. Nosso foco será na contribuição que os operadores deônticos fazem [are taken to make].

A ideia fundamental aqui é que o status normativo de uma proposição a partir de um mundo i pode ser acessado olhando para como tal proposição se comporta [fairs] nos mun- dos i-aceitáveis. Vejamos como. Para qualquer mundo i, podemos facilmente imaginar os mundos i-aceitáveis todos juntos [all coralled together] no espaço lógico, como segue (em que a serialidade é refletida por um pequeno ponto representando a presença de pelo menos um mundo):

As condições de verdade pretendidas para os nossos cinco operadores deônticos, rela- tivas a i, podem ser colocadas do seguinte modo:

30Os mundos relacionados a i por A também são frequentemente chamados de “mundos ideais”. Esta linguagem não é gratuita (McNamara, 1996b).

Assim, p é obrigatório sse é válido [holds] em todos os mundos i-aceitáveis, permissível sse é válido em algum mundo i-aceitável, impermissível sse não é válido em nenhum mundo i-aceitável, omissível sse sua negação é válida em algum mundo i-aceitável e opcional sse 𝑝e ¬𝑝é válido em algum mundo i-aceitável. Quando uma fórmula deve ser verdadeira em todo mundo em qualquer um desses modelos de mundos serialmente-relacionados, então a fórmula é válida.31

Para ilustrar o funcionamento dessa abordagem [framework], considere NC (OB-D), 𝑂𝐵𝑝→¬𝑂𝐵¬𝑝. Nesta abordagem, [framework] isso é válido. Pois suponha que OBp vale [holds] em qualquer mundo i em qualquer modelo. Então, cada mundo i-acessível é um mundo em que p é válido [holds] e, pela serialidade da acessibilidade, deve haver pelo menos um tal mundo. Denominemos j. Agora, podemos ver que ¬𝑂𝐵¬𝑝também deve ser válido [holds] em i, senão 𝑂𝐵¬𝑝seria válido [hold] em i, caso em que ¬𝑝teria que ser válido [hold] em todos os mundos i-acessíveis, incluindo j. Mas, então, p, assim como ¬𝑝, seriam válidos [hold] em j, o que é impossível (pela semântica para “¬”). A validade dos outros axiomas e regras da LDS pode ser demonstrada de maneira similar, assim como todos os princípios listados acima como deriváveis na LDS.

No entanto, A4, o axioma que adicionamos a LDS para chegar a LDS+, não é válido nos modelos seriais standard. Para validar A4, OB (𝑂𝐵𝑝→𝑝), precisamos da condição adicional da “reflexividade secundária”: que todo mundo i-aceitável, j, deve, por sua vez, ser aceitável para si mesmo. Podemos ilustrar isso da seguinte maneira:

31Uma caracterização mais formal dessa abordagem semântica pode ser encontrado no documento suplementar Kripke-Style Semantics for SDL [https://plato.stanford.edu/entries/logic-deontic/kripke.html].

A seta indica a aceitabilidade relativa, de modo que j (e somente j) é aceitável para i e j (e somente j) é aceitável para j. Se, em todos os modelos elegíveis, todos os mundos que são aceitáveis para qualquer outro mundo tenham essa propriedade da auto-aceitabilidade, então nosso axioma é válido. Pois suponha que essa propriedade seja válida [holds] nos nossos modelos e que para algum mundo arbitrário i OB (𝑂𝐵𝑝→𝑝) seja falsa em i. Então, nem todos os mundos i-aceitáveis são mundos onde 𝑂𝐵𝑝→𝑝é verdadeiro. Portanto, deve haver um mundo i-aceitável, digamos j, onde OBp é verdadeiro, mas p é falso. Dado que OBp é verdadeiro em j, então p deve ser verdadeiro em todos os mundos i-aceitáveis. Mas, por estipulação, j é aceitável a si mesmo, de modo que p deve ser verdadeiro em j. Mas isso contradiz a nossa suposição de que p era falso em j. Portanto, OB (𝑂𝐵𝑝→𝑝) deve ser verdadeiro em todos os mundos.32

Também devemos notar que uma semântica alternativa para a LDS é uma em que temos um conjunto de relações de ordenação mundo-relativas para cada mundo i em W, onde 𝑗≥𝑖𝑘sse j é tão bom quanto k (e talvez melhor) relativo a i [world-relative ordering relations one for each world i in W, where 𝑗≥𝑖𝑘iff j is as good as k (and perhaps better) relative to i.]. Assumimos, então, que do ponto de vista de todo mundo i, a) cada mundo é tão bom quanto si próprio, b) se um mundo é tão bom quanto um segundo mundo, e o segundo é tão bom quanto um terceiro, então o primeiro é tão bom quanto o terceiro e c) para dois mundos, ou o primeiro é tão bom quanto o segundo ou vice-versa (i.e., cada ≥𝑖é reflexivo, transitivo e conectado em W, respectivamente). É amplamente reconhecido que essa abordagem também irá determinar a LDS, mas provas disso não estão amplamente disponíveis.33 Se adicionarmos, então, a “Suposição Limite” [“The Limit Assumption”] de que para cada mundo i sempre há pelo menos um mundo tão bom quanto todos os mundos (i.e., um mundo i- melhor), podemos facilmente gerar, derivativamente, a nossa semântica anterior para a LDS.

32Dois contra-modelos que mostram que A4 não é derivável na LDS e que a 𝐿𝐷𝑆+ 𝑂𝐵𝑂𝐵𝑝→𝑂𝐵𝑝 não implica A4 podem ser encontrados no documento suplementar Two Counter-Models Regarding Additions to SDL [https://plato.stanford.edu/entries/logic-deontic/twocounter.html]. 33Mas veja Goble (2003).

Precisamos apenas adicionar o análogo natural às nossas condições de verdade anteriores para OB: OBp é verdadeiro em um mundo i sse p é verdadeiro em todos os mundos i- melhores.

Essencialmente, a relação de ordenação juntamente com a Suposição Limite nos dão simplesmente um modo de gerar o conjunto de mundos i-aceitáveis ao invés de tomá-los como primitivos na semântica: j é i-aceitável sse j é i-melhor. Uma vez gerado, olhamos apenas para o que está acontecendo nos mundos i-aceitáveis para interpretar as condições de verdade para os vários operadores deônticos, assim como nossa semântica Estilo-Kripke simples. O análogo à serialidade da nossa relação anterior de i-aceitabilidade também é assegurada pela Suposição Limite, já que ela implica que para cada mundo i sempre há um mundo i-aceitável (agora, i-melhor). Embora esta abordagem de semântica ordenada pareça um pouco exagerada aqui, ela se torna bastante importante mais tarde no esforço para desenvolver lógicas deônticas expressivamente mais ricas (lógicas que vão além dos recursos linguísticos da LDS). Retornaremos a isso mais tarde.

Agora, passamos à segunda abordagem mais conhecida da lógica deôntica monádica. Abordagem esta em que a LDS emerge de forma derivada.

3. A Redução Anderson-Kangeriana

A redução Anderson-Kangeriana é nomeada de forma dupla em reconhecimento às for- mulações independentes de Kanger e Anderson à mesma época.34 Como aponta Hilpinem

34Kanger (1971) [1957] (circulando datilografado em 1950) e Anderson (1967) [1956] e Anderson (1958).

(2001a), a abordagem é delineada muito antes em Leibniz. Aqui, seguimos o desenvolvi- mento de Kanger dando atenção ao trabalho de Anderson na parte final.

3.1 Sintaxe Standard

Assumamos que temos uma linguagem da lógica proposicional modal clássica com uma constante proposicional (deôntica) distinta:

“d” para “todas as demandas normativas (relevantes) são cumpridas”.

Agora, considere o seguinte sistema axiomático “Kd”:

Kd: A1: Todas as Tautologias (TAUT) A2: 2(𝑝→𝑞) →(2𝑝→2𝑞) (K) A3: 3𝑑 (3𝑑) R1: Se ⊢𝑝e ⊢𝑝→𝑞, então ⊢𝑞 (MP) R2: Se ⊢𝑝, então ⊢2𝑝 (NEC)

Kd é simplesmente a lógica modal normal K com a adição de A3.35 A3 é interpretado como: é possível que todas as demandas normativas sejam cumpridas. Quando adicionado ao sistema K, é similar ao axioma “NC”, A3, da LDS. Todos os operadores deônticos do Esquema Tradicional são operadores definidos em Kd:

𝑂𝐵𝑝=𝑑𝑓2(𝑑→𝑝)

𝑃𝐸𝑝=𝑑𝑓3(𝑑∧𝑝)

𝐼𝑀𝑝=𝑑𝑓2(𝑝→¬𝑑)

35K é a lógica modal normal básica (fraca). (Veja o verbete Modal Logic [https://plato.stanford.edu/entries/ logic-modal/]). Tradicionalmente, e em consonância com a interpretação pretendida, a lógica modal fundamental tinha T como um teorema, indicando que a necessidade estava “implicando verdade” [truth-implicating]. Come- çamos com K porque T gera um sistema mais forte do que a LDS. Abordaremos a adição de T adiante. Aqvist (2002) [1948] é uma fonte excelente sobre a meta-teoria da relação entre as lógicas deônticas e as lógicas mo- dais Anderson-Kangerianas correspondentes, assim como as principais versões diádicas (operador condicional primitivo) dessas lógicas. Smiley (1963) é um ponto e referência no estudo comparativo de tais sistemas deônti- cos. McNamara (1999) dá resultados de determinação [determination results] para várias lógicas deônticas que empregam três constantes deônticos.

𝑂𝑀𝑝=𝑑𝑓3(𝑑∧¬𝑝)

𝑂𝑃𝑝=𝑑𝑓3(𝑑∧𝑝) ∧3(𝑑∧¬𝑝)

Desse modo, em Kd, p é obrigatório sse p é tornado necessário [necessitated] por todas as demandas normativas sendo cumpridas, permissível sse p é compatível com todas as demandas normativas sendo cumpridas, impermissível sse p é incompatível com todas as demandas normativas, omissível sse a negação de 𝑝é compatível com todas as demandas normativas e opcional sse p, assim como ¬𝑝, é compatível com todas as demandas norma- tivas. Dado que nenhum dos operadores do Esquema Tradicional é tomado como primitivo, e a lógica básica é uma lógica modal com necessidade e possibilidade como operadores modais básicos, isso é chamado de “redução” (da lógica deôntica para a lógica modal).3637

Além de conter todos os teoremas da LDS, observamos alguns teoremas que são es- pecíficos para Kd devido aos ingredientes sintáticos não-convergentes d, 2 e 3:

⊢𝑂𝐵𝑑

⊢2(𝑝→𝑞) →(𝑂𝐵𝑝→𝑂𝐵𝑞) (RM’)

⊢2𝑝→𝑂𝐵𝑝(NEC’)

⊢𝑂𝐵𝑝→3𝑝(“Lei de Kant”)38

⊢¬3(𝑂𝐵𝑝∧𝑂𝐵¬𝑝) (NC’)

Esses teoremas são facilmente provados.39

36Provas das fbf da LDS são apenas provas-K das fórmulas modais correspondentes envolvendo “d”. Duas dessas provas simples podem ser encontradas no documento suplementar Two Simple Proofs in Kd ([https: //plato.stanford.edu/entries/logic-deontic/twosimple.html]. 37Uma prova de que a LDS está realmente contida em Kd pode ser encontrada no documento suplementar SDL Containment Proof [https://plato.stanford.edu/entries/logic-deontic/sdl.html]. 38Aspas porque a lei de Kant é interpretada de forma mais precisa como envolvendo agência (se Doe é obrigada a fazer algo então Doe é capaz de fazer algo), mas o rótulo é frequentemente usado na lógica deôntica para quase toda implicação de algo ser obrigatório para algo ser possível. Grosso modo, qualquer fórmula no sistema está próxima de Kant. Vou seguir o exemplo aqui. 39Provamos o primeiro acima e, dada a nossa definição de OB, RM’ e NEC’ se seguem a partir de características standards da lógica modal K apenas, mas a Lei de Kant e NC’ dependem também do axioma deôntico distintivo 3𝑑.

Embora o nosso sistema modal básico seja apenas K, adicionar o esquema de axiomas não-deônticos (i.e., aqueles que não são nem abreviáveis através das fbf da LDS e nem envolvem d especificamente) pode, não obstante, ter um impacto deôntico. Para ilustrar, suponha que adicionamos um quarto axioma no qual a necessidade é [truth-implicating]. Denominemos axioma T:

• T: 2𝑝→𝑞

Denominemos o sistema que resulta da adição desta fórmula ao nosso sistema corrente de KTd. O axioma T certamente é plausível o suficiente aqui, já que, como mencionado acima, esta abordagem da lógica deôntica é mais sensível se a necessidade é interpre- tada como [truth-implicating], pois ela toma as obrigações como sendo necessitadas pelo cumprimento de todas as demandas normativas. Mas, que em sentido se não um sentido [truth-implicating] de necessidade?

Agora, com a adição de T a Kd, fomos além da LDS, pois agora podemos provar coisas expressáveis na linguagem da LDS que já mostramos não serem teoremas da LDS. A adição de T torna derivável o nosso axioma A4 da LDS+, o qual mostramos não ser derivável na própria LDS:

• ⊢𝑂𝐵(𝑂𝐵𝑝→𝑝) 40

Assim, ao refletir sobre o fato de a LDS+ ser derivável no KTd, vemos que a redu- ção Anderson-Kangeriana deve ou depender de uma concepção de necessidade [non-truth- implicating] para que o seu fragmento deôntico puro se encaixe na LDS, ou a própria LDS não é suscetível à redução Anderson-Kangeriana. Dito de outra forma, a versão mais plau- sível da redução Anderson-Kangeriana não pode deixar de ver a “Lógica Deôntica Standard” como sendo muito fraca.41

A abordagem de Anderson é praticamente equivalente à de Kanger. Primeiramente, considere o fato de que podemos facilmente definir outra constante em Kd, como segue:

40Prova: Por T, ⊢2(𝑑→𝑝) →(𝑑→𝑝). Assim, por PC, podemos ter ⊢𝑑→[2(𝑑→𝑝) →𝑝]. Disso, por NEC, temos ⊢2(𝑑→[2(𝑑→𝑝) →𝑝]), isto é, OB (𝑂𝐵𝑝→𝑝). 41Uma exploração breve das implicações catastróficas para questões deônticas no contexto do KTd pode ser encontrada no documento suplementar Determinism and Deontic Collapse in the Classic A-K Framework [https: //plato.stanford.edu/entries/logic-deontic/determinism.html].

𝑠=𝑑𝑓¬𝑑,

em que esta nova constante seria lida derivativamente do seguinte modo:

“algumas demandas normativas (relevantes) foram violadas”.

Nosso axioma atual, 3𝑑, claramente poderia ser substituído por ¬2𝑠, asserindo que não é necessário que alguma demanda normativa é violada. Poderíamos, então, definir OB do seguinte modo:

𝑂𝐵𝑝=𝑑𝑓2(¬𝑝→𝑠),

e similarmente para os outros quatro operadores. Essencialmente, Anderson tomou esse rumo equivalente a “s” sendo sua constante pri- mitiva (inicialmente estando para algo como “a sanção foi invocada” ou “há uma exigência para a sanção”) e ¬2𝑠o axioma adicionado a algum sistema modal (pelo menos tão forte quanto o sistema modal K𝑇).

Devemos também notar que Anderson era famoso como uma figura fundadora na Lógica da Relevância42 e, ao invés de usar a implicação estrita 2(𝑝→𝑞), ele explorou o uso de um condicional relevante ⇒(e, portanto, nem material nem estrito) para expressar a redução como: 𝑂𝐵𝑝=𝑑𝑓¬𝑝⇒𝑠.43 Essa alternativa reflete o fato de que há um problema nas abordagens sobre necessitação estrita de Kanger e Anderson a respeito de qual noção de “necessidade” podemos dizer que está envolvida ao dizer que cumprir todas as demandas normativas (ou evitar a sanção) torna p necessário.

Como uma questão substantiva, como devemos pensar essas “reduções”? Por exem- plo, devemos vê-las como uma análise sobre o que significa para algo o ser obrigatório? Bem, tomando o caminho de Kanger, primeiramente, parece que d deve ser lido como um ingrediente deôntico distintivo se quisermos obter uma leitura deôntica derivativa para os operadores deônticos “reduzidos”. Também, como a nossa leitura sugere, não é claro que d não expressa, a menos por intenção, uma noção quantificacional complexa envolvendo o próprio conceito de obrigação (demanda) como uma parte própria, a saber, que todas as

42[https://plato.stanford.edu/entries/logic-relevance/]. 43Pode-se encontrar um pouco mais sobre isso no verbete Mally’s Deontic Logic [https://plato.stanford.edu/ entries/mally-deontic/]. Ver, também, Mares (1992).

obrigações foram cumpridas, de modo que a “redução”, apresentada como uma análise, pa- receria circular. Se ao invés disso lermos d como “circunstâncias ideais são válidas” [ideal circunstances obtain], a reivindicação de uma redução substantiva ou análise parece mais promissora até que perguntemos: “são as circunstâncias ideais apenas com respeito a cum- prir demandas ou obrigações normativas ou são ideais em outros sentidos (superrogatórios, por exemplo) que vão além de meramente satisfazer demandas normativas? A abordagem da “exigência para a sanção” de Anderson pode parecer mais promissora, já de que a ideia de que algo é obrigatório se (e somente se), e porque, a não-conformidade torna neces- sária (em algum sentido) a exigência para a (ou, talvez, o merecimento de) punição, não parece ser circular (a menos que a própria noção de “responsabilidade” envolva, em última análise, a ideia da permissibilidade da punição). Mas ainda é controversa (e.g. pensa-se que obrigações imperfeitas incluem obrigações onde ninguém tem o direito de sancioná-lo por violações). Alternativamente, talvez uma norma que é meramente um ideal não pode ser violada, caso em que talvez normas que foram violadas podem ser distinguidas (como um subconjunto) de normas que não foram cumpridas, e, então, a noção de uma obrigação como algo que deve ser o caso [must obtain], a menos que alguma norma seja violada, não será obviamente circular. O ponto aqui é que há uma persistente questão filosófica subs- tantiva que a linguagem de uma “redução” traz naturalmente à tona. A utilidade formal da redução não depende disso, mas a sua significância filosófica sim.

3.2 Semântica Standard

Os elementos semânticos são, em grande parte, análogos aos da LDS. Temos uma re- lação binária novamente, mas dessa vez ao invés de uma relação interpretada como relaci- onando mundos aceitáveis a um dado mundo, teremos uma relação R relacionando mundos “acessíveis” a um dado mundo (i.e., possíveis relativamente a um dado mundo). As inova- ções são apenas duas: (1) adicionamos um elemento semântico simples para se encaixar à nossa constante sintática “d” e (2) adicionamos um elemento um pouco mais complexo análogo à serialidade, que conecta a relação de acessibilidade ao elemento semântico adi- cionado para modelar d. Introduzimos os elementos em estágios.

Novamente, vamos assumir que temos um conjunto de mundos possíveis W, uma re- lação R relacionando os mundos com a intensão Rij sse j é acessível para i (e.g., j é um

mundo em que tudo o que é verdadeiro em j é possível em relação a i).44 Para abreviar, chamaremos todos os mundos possíveis em relação a i de “mundos i-acessíveis” e os de- notaremos por Ri. Por enquanto, nenhuma restrição é colocada na relação R. Podemos ilustrar essas condições de verdade para os nossos operadores modais com um conjunto de diagramas análogos àqueles usados para dar as condições de verdade para os operadores deônticos da LDS. Usamos abreviações para necessidade, possibilidade, impossibilidade, não-necessidade e contingência:

Aqui, nós imaginamos que, para todo mundo i, colocamos todos os mundos i-acessíveis juntos. Assim, simplesmente olhamos para o status quantificacional de p (e/ou ¬𝑝) nesses mundos i-acessíveis para determinar o status modal de p em i: em um dado mundo i, p é necessário sse p é válido [holds] ao longo de Ri, possível sse p é válido [holds] em algum lugar de R𝑖, impossível sse p é válido [holds] em nenhum lugar de R𝑖, não-necessário sse ¬𝑝é válido [holds] em algum lugar de R𝑖e contingente sse p e ¬𝑝são válidos [holds] em algum lugar de R𝑖.

O único elemento deôntico na sintaxe de Kd é a nossa constante distinta d, para expres- sar o fato de que todas as demandas normativas são cumpridas. Para modelar esta caracte- rística, simplesmente assumimos que os mundos são divididos entre aqueles em que todas as demandas normativas são cumpridas e aqueles em que não são. Denotamos o primeiro

44Note que isso significa que, por generalidade, assumimos que o que é possível pode variar de um mundo para outro. Isso é padrão neste tipo de semântica para lógica modal. Por exemplo, se quiséssemos modelar possibilidade física e necessidade, o que é fisicamente possível no nosso mundo pode não ser para algum outro mundo logicamente possível com leis físicas fundamentais diferentes do nosso. Adicionando certas restrições, podemos gerar uma representação onde o que é possível não varia de um mundo para outro. Veja o verbete sobre Lógica Modal [https://plato.stanford.edu/entries/logic-modal/].

subconjunto de mundos em um modelo por “DEM”. Então, d é verdadeiro em um mundo j sse j pertence a DEM. Eis um exemplo em que d é verdadeiro em um mundo arbitrário j:

Dado que j está contido em DEM, isso significa que todas as demandas normativas são cumpridas em j.45

Correspondendo à serialidade simples para a LDS (que há sempre um mundo i-aceitável), assumimos o que irei chamar de “serialidade forte” para Kd: para todo mundo i, há um mundo i-aceitável que está entre aqueles em que todas as demandas normativas são cumpridas. Em outras palavras, para todo mundo i, a intersecção dos mundos i-acessíveis com aqueles em que todas as demandas normativas são cumpridas é não-vazio. Dadas as condições de verdade para d, a serialidade forte valida 3𝑑, garantindo que, para todo mundo i, sempre há algum mundo i-acessível em que d é verdadeiro:

Dados esses elementos semânticos, se você aplicá-los às definições dos cinco opera- dores deônticos de Kd, verá que em cada caso o status normativo de p em i depende da

45Note que poderíamos adicionar uma semântica de relação-ordenação [ordering-relation], tal como aquela des- crita no final da nossa seção sobre LDS, à fim de gerar o componente DEM desses modelos. A principal diferença seria que, ao invés de um conjunto de relações ordenadas mundo-relativas [world-relative ordering relations] para cada mundo (e.g., ≥𝑖), haveria apenas uma relação de ordenação ≥pela qual todos os mundos em W (num dado modelo) seriam classificados apenas uma vez. Esta relação seria reflexiva, transitiva e conectada en- quanto satisfaria a Suposição Limite em W. DEM seria o conjunto de todos os melhores mundos em W e, assim, as condições de verdade para d e os cinco operadores deônticos seria moldada através de DEM assim gerado.

relação de p com essa intersecção dos mundos i-acessiveis e dos mundos em que todas as demandas normativas são cumpridas:

Se aquela inter-secção é permeada por mundos-p, p é obrigatório; se contém algum mundo-p, p é permissível, se não contém um mundo-p, p é impermissível, se contém al- gum mundo-¬𝑝, p é omissível e se contém algum mundo-p e algum mundo-¬𝑝, então p é opcional.4647

Se quisermos validar T, 2𝑝→𝑝(e, derivativamente, A4, 𝑂𝐵(𝑂𝐵𝑝→𝑝)), preci- samos apenas estipular que a relação de acessibilidade R é reflexiva: que cada mundo i é i-acessível (possível em relação a si próprio):

46Mais explicitamente, dado 𝑂𝐵𝑝=𝑑𝑓2(𝑑→𝑝), precisamos apenas olhar para 2(𝑑→𝑝). Essa última parte será verdadeira em um mundo i sse (𝑑→𝑝) é verdadeiro em todos os mundos i-acessíveis. Mas dadas as condições de verdade para o condicional material “→”, isso significa apenas dizer que p é verdadeiro em todos aqueles mundos i-acessíveis (se algum) em que d é verdadeiro, o que é válido [holds] sse p é verdadeiro em todos os mundos i-acessíveis que recaem em DEM, i.e., em sua intersecção (que é não-vazia pela serialidade forte). O mesmo vale para os outros quatro operadores deônticos. 47Uma caracterização mais formalizada dessa ilustração semântica pode ser encontrada no documento suple- mentar Kripke-Style Semantics for Kd [https://plato.stanford.edu/entries/logic-deontic/kripkek.html].

Então, 2𝑝→𝑝deve ser verdadeiro em todo mundo i, pois se 2𝑝é verdadeiro em i, então p é verdadeiro em cada mundo i-acessível que é auto-acessível, o que inclui i. Isso indiretamente irá gerar o resultado de que 𝑂𝐵(𝑂𝐵𝑝→𝑝) também é verdadeiro em todos os modelos.

Passamos agora a uma ampla variedade de problemas atribuídos aos sistemas anteri- ores.

4. Desafios à Lógica Deôntica Standard

Consideremos aqui alguns dos “paradoxos” atribuídos à “Lógica Deôntica Standard”. Embora o uso de “paradoxo” seja amplo dentro da lógica deôntica e esteja em conformidade com o uso técnico na lógica filosófica, a saber, a distinção entre “paradoxo” e “antinomia” de- corrente do seminal “The Ways of Paradox” de Quine (Quine, 1976 [1962]), irei usar também “puzzle”, “problema” e “dilema”.

Parafraseando von Wright, o número dos problemas salientes na lógica deôntica é grande e a maior parte deles pode ser enquadrada como problemas ou limitações atribuídas às LDS. Nesta seção iremos listar e descrever brevemente a maioria deles tentando agrupá-los onde for possível sob princípios cruciais da LDS ou temas mais gerais.

4.1 Um Puzzle Para a Própria Ideia de Lógica Deôntica

O Dilema de Jorgensen (Jorgensen, 1937)

Uma ideia ainda defendida por muitos pesquisadores dentro da lógica deôntica e me- taética, e particularmente popular nas primeiras décadas seguintes à emergência do positi- vismo, é de que sentenças avaliativas não são o tipo de sentença que pode ser verdadeira ou falsa. Mas, então, como pode haver uma lógica das sentenças normativas, dado que a lógica é o estudo sobre que se segue de que, e uma coisa pode se seguir de outra somente se as coisas em questão são do tipo que podem ser verdadeiras ou falsas? Portanto, não pode haver lógica deôntica. Por outro lado, algumas sentenças normativas parecem se se- guir de outras, portanto a lógica deôntica deve ser possível. O que fazer? Este é o dilema

de Jorgensen.48

Há uma distinção bastante difundida entre uma norma e uma proposição normativa.49 A ideia é que uma sentença normativa como “Você pode estacionar aqui por uma hora” pode ser usada por uma autoridade para fornecer permissão ou pode ser usada por um transeunte para informar sobre uma norma existente (e.g., um regulamento municipal permanente). A atividade de usar uma sentença normativa tal como no primeiro exemplo é, às vezes, refe- rida como “normatizar” — ela cria uma norma concedendo permissão por seu próprio uso. Costuma-se dizer que o segundo uso é descritivo, já que a sentença não é usada para for- necer permissão, mas para relatar que a permissão para fazê-lo é um estado permanente. Normalmente, sustenta-se que os dois usos são mutuamente exclusivos e somente o úl- timo uso permite verdade ou falsidade. Alguns têm desafiado a exclusividade da divisão combinando semântica e teoria dos atos de fala (especialmente com respeito aos atos per- formativos) sugerindo, assim, que aquele que está na condição de autoridade para fornecer a permissão, não apenas o faz performando um ato de fala ao enunciar a sentença relevante (como no primeiro exemplo), mas também faz com que aquilo que é dito seja verdadeiro (que a pessoa tem permissão para estacionar).50

48Deixe-me mencionar que há duas tradições relacionadas que são intimamente associadas com este dilema: uma que tenta fornecer uma lógica para imperativos e outra que rejeita a perspectiva para uma lógica de im- perativos, mas enfatiza a importância dos imperativos como componentes semânticos na concepção de uma fundamentação lógica para proposições normativas. Sobre a primeira tradição, Vranas (2010) fornece uma de- fesa impressionante da cogência de uma lógica de imperativos e (2008) esboça uma nova estrutura para uma lógica de imperativos simples. Sobre a segunda tradição, veja Hansen (2004, 2008) que inclui uma história das duas tradições e uma defesa, assim como contribuições técnicas sistemáticas, da segunda. 49von Wright (1963); Hedenius (1963) [1941); Alchourron e Bulygin (1971); Alchorrun e Bulygin (1981); Makinson (1991). von Wright (1963) atribui a distinção a Ingemar Hedenius (Hedenius (1963) [1041]). Mais recentemente, veja Makinson e van der Torre (2003) para uma tentativa de fornecer uma lógica das normas em uma nova estrutura criada para a “lógica input-output”. Veja também Makinson (1999) para um esboço e motivação para esta nova abordagem. 50Veja Lemmon (1962a) e Kamp (1974, 1979). Geralmente se pensa que enunciados performativos funcionam desse modo (Hedenius, 1963 [1941]). Por exemplo, se uma cerimônia de casamento conduzida por uma auto- ridade legítima requer que tal autoridade termine a cerimônia com “Vocês são agora marido e esposa” à fim de completar o ato do casamento, o ato de fala utilizando esta sentença não apenas casa o casal (em tal contexto), mas parece ser também uma descrição verdadeira do seu estado naquele momento.

4.2 Um Problema Para a NEC51

O Problema da Necessidade Lógica das Obrigações.52

Considere

(1) Nada é obrigatório.

Uma representação natural disso na linguagem da LDS seria:

(1’) ¬𝑂𝐵𝑞, para todo 𝑞.

Observamos acima que 𝑂𝐵-NEC implica 𝑂𝐵−𝑁∶⊢𝑂𝐵⊤; mas dado (1’), temos ¬𝑂𝐵⊤e, assim, uma contradição. A LDS parece implicar que é uma verdade lógica que algo sempre é obrigatório. Mas parece que o que (1) expressa, uma ausência de obriga- ções, é possível. Por exemplo, considere a época em que não existia agentes racionais no universo. Por que deveríamos pensar que existiam obrigações?

von Wright (1951) observa que dado que a negação de ¬𝑂𝐵⊤é demonstravelmente [provably] equivalente a 𝑃𝐸⊥(considerando o esquema definicional tradicional e 𝑂𝐵− 𝑅𝐸) e dado que 𝑂𝐵⊤e 𝑃𝐸⊥são inconsistentes, devemos optar por um “princípio de con- tingência” que diz que 𝑂𝐵⊤e 𝑛𝑒𝑔𝑃𝐸⊥são logicamente contingentes. von Wright (1963, p. 152-154) argumenta que 𝑂𝐵⊤(e 𝑃𝐸⊤) não expressam prescrições reais. Føllesdal e Hilpinen (1971, p. 13) sugerem que excluir 𝑂𝐵−𝑁apenas exclui “sistemas normativos vazios” (i.e., sistemas normativos sem obrigações) e, talvez, nem isso, pois já que ninguém pode falhar em cumprir 𝑂𝐵⊤, por que se preocupar? (Cf. Prior, 1958). No entanto, dado que é duvidoso que alguém possa fazer ⊤, parece ser igualmente duvidoso que alguém pode “cumprir” 𝑂𝐵⊤e, desse modo, a questão não é tão simples. al-Hibri (1978) discute vários pontos anteriores a este problema, rejeita 𝑂𝐵−𝑁e desenvolve uma lógica deôntica sem esta fórmula. Jones e Porn (1985) rejeitam explicitamente 𝑂𝐵−𝑁para “dever” em seu sistema em que a preocupação é como o que as pessoas devem fazer. Se estamos lendo

51O conteúdo desta seção não aparece no corpo do texto do verbete. Há apenas um link direcionando para o documento suplementar em que tal problema se encontra. Neste caso, somente, optei por traduzir o documento suplementar intitulado The Logical Necessity of Obligations Problem para não deixar uma lacuna no texto. [N. do T.]. 52Não conheço nenhuma denominação padrão para este e para o próximo problema. Portanto, dou apenas nomeação descritiva.

𝑂𝐵simplesmente como “deve ser o caso que”, não é claro que há algo contraintuitivo sobre 𝑂𝐵⊤(agora lido essencialmente como “deve ser o caso que contradições são falsas”), mas também não há mais nenhuma conexão óbvia com o que é obrigatório, permissível ou com o que as pessoas devem fazer.

4.3 Puzzles Para a RM

Paradoxo da Permissão da Escolha Livre (Ross, 1941) Considere:

(1) Você pode ou dormir no sofá ou dormir na cama do quarto de hóspedes.53

(2) Você pode dormir no sofá e você pode dormir na cama do quarto de hóspedes.

A simbolização mais direta disso, na LDS, parece ser:

(1’) 𝑃𝐸(𝑠∨ℎ)

(2’) 𝑃𝐸𝑠∧𝑃𝐸ℎ

É natural ver (2) como se seguindo de (1): se você me permite dormir ou no sofá ou na cama do quarto de hóspedes, parece que estou permitido a dormir no sofá e estou permitido a dormir na cama do quarto de hóspedes (embora talvez não durma em ambos, juntando os dois, por assim dizer). Mas (2’) não se segue de (1’) e o seguinte não é um teorema da LDS:

∗𝑃𝐸(𝑝∨𝑞) →(𝑃𝐸𝑝∧𝑃𝐸𝑞)

Além disso, suponha que ∗fosse adicionado a um sistema que contém LDS. Resultaria num desastre. Pois, se segue de 𝑂𝐵−𝑅𝑀que 𝑃𝐸𝑝→𝑃𝐸(𝑝∨𝑞).54 Portanto, com ∗se seguiria que 𝑃𝐸𝑝→(𝑃𝐸𝑝∧𝑃𝐸𝑞), para qualquer q. Então, teríamos

∗∗𝑃𝐸𝑝→𝑃𝐸𝑞,

53Irei destacar letras chave para servir de pista para esquemas simbólicos deixados implícitos, mas espero, suficientemente claros. 54Isso se segue de RM e da definição de PÉ: suponha ⊢𝑝→𝑞. Então, ¬𝑞→¬𝑝. Assim, por RM, ⊢𝑂𝐵¬𝑞→𝑂𝐵¬𝑝, e, portanto, ⊢¬𝑂𝐵¬𝑝→¬𝑂𝐵¬𝑞, i.e., ⊢𝑃𝐸𝑝→𝑃𝐸𝑞. Agora, apenas assuma que q seja (𝑝∨𝑞).

que se algo é permissível, então tudo é permissível e, assim, também seria um teorema que nada é obrigatório, ⊢¬𝑂𝐵𝑝.55

Algumas pessoas têm argumentado por dois sentidos de “permissibilidade”56.57

Considere:

(1) É obrigatório que a carta seja enviada.

(2) É obrigatório ou que a carta seja enviada ou que a carta seja queimada.

Na LDS, isso parece ser naturalmente expresso como:

(1’) 𝑂𝐵𝑒

(2’) 𝑂𝐵(𝑒∨𝑞)

Mas ⊢𝑂𝐵𝑝→𝑂𝐵(𝑝∨𝑞) se segue por RM de ⊢𝑝→(𝑝∨𝑞). Portanto, (2’) se segue de (1’), mas parece estranho dizer que uma obrigação para entregar a carta implica uma obrigação que pode ser cumprida queimando a carta (algo presumivelmente proibido) e, além disso, uma obrigação que pareceria ser violada se a carta não fosse queimada, caso eu não entregasse a carta.

O Paradoxo do Bom Samaritano (Prior, 1958)58

Considere:

(1) Deve ser o caso que Jones ajude Smith, que foi roubado.

55Suponha que algo é obrigatório, digamos 𝑂𝐵𝑝. Por NC, se segue que 𝑃𝐸𝑝. Uma instância de ∗∗acima é 𝑃𝐸𝑝→𝑃𝐸¬𝑝. Assim teríamos 𝑃𝐸¬𝑝, que, por RE, PC e a definição de PE, equivale a ¬𝑂𝐵𝑝, contradizendo a nossa suposição. Assim, nada poderia ser obrigatório. 56Por exemplo, um dos sentidos seria como na LDS (a simples ausência de uma proibição). Outro seria um sentido de permissão mais forte (von Wright, 1968) com uma lógica distinta que iria, ratificar ∗, mas não ∗∗. Outra abordagem seria dizer que isso é um pseudo-problema, dado que o uso conjuntivo de “ou” no contexto de uma palavra de permissão pode ser expresso como uma conjunção de conjuntos permissíveis, 𝑃𝐸𝑝∧𝑃𝐸𝑞 (Føllesdal e Hilpinen (1971)). Kamp (1974, 1979) fornece uma análise detalhada dessas questões que é sensível tanto à semântica quanto à pragmática da permissão. 57Outro puzzle para a RM pode ser encontrado no documento suplementar The Violability Puzzle <https://plato>. stanford.edu/entries/logic-deontic/theviolability.html. 58Prior o apresentou usando esta variante de RM: Se ⊢𝑝→𝑞, então ⊢𝐼𝑀𝑞→𝐼𝑀𝑝(a impermissibilidade de Smith ser roubado, aparece incorretamente implicar a impermissiblidade de ajudá-lo, que foi roubado). Veja também Åqvist (1967), que tem sido bastante influente.

(2) Deve ser o caso que Smith foi roubado.

Parece que o seguinte deve ser verdadeiro..

Jones ajuda Smith, que foi roubado, se e somente se Jones ajuda Smith e Smith foi roubado.

Então, parece que uma maneira correta de simbolizar ((1) e (2) na LDS é:

(1’) 𝑂𝐵(𝑎∧𝑟)

(2’) 𝑂𝐵𝑟

Mas, é uma tese do CP que (𝑎∧𝑟) →𝑟, portanto, por RM, se segue que 𝑂𝐵(𝑎∧𝑟) → 𝑂𝐵𝑟, e, então, podemos derivar (2’) de (1’) por MP. Mas dificilmente parece que, se ajudar o homem roubado é obrigatório, se segue que também é obrigatório que ele seja roubado59.60

59Este paradoxo pode ser colocado de forma equivalente com apenas um agente via IM: “O Paradoxo da Vítima” nota que a vítima de um crime ajuda a si própria somente se houve um crime. Se é impermissível que haja um crime, se segue, sob simbolização similar que é impermissível, para a vítima do crime, ajudar a si própria, o que dificilmente soa como correto. Similarmente para “O Paradoxo do Ladrão (do Arrependido)” em que agora focamos no ladrão reparando (ou se arrependendo) o seu crime e, novamente, parece que chegamos no resultado de que é impermissível para o ladrão fazer reparos ao seu crime, sugerindo um argumento bastante conveniente contra todas as obrigações de reparar os próprios crimes. Essas primeiras variações foram usadas para mostrar que certas soluções iniciais propostas ao Paradoxo do Bom Samaritano não resolviam o problema realmente. As duas versões são encontradas em Nowell Smith e Lemmon (1960). 60Uma variação bastante discutida deste paradoxo pode ser encontrada no documento suplementar The Paradox of Epistemic Obligation <https://plato.stanford.edu/entries/logic-deontic/theparadox.html>.

Tem havido várias respostas aos paradoxos RM-relacionados.61

61Uma resposta padrão para o Paradoxo de Ross, o Paradoxo do Bom Samaritano e o Paradoxo da Obrigação Epistêmica, é tentar explicá-los. Por exemplo, O Paradoxo de Ross é frequentemente rejeitado como confusão elementar ((Føllesdal e Hilpinen (1971)) ou com o argumento de que a inferência é apenas pragmaticamente estranha em modos que são independentemente previsíveis por qualquer teoria adequada da pragmática da linguagem deôntica (Castañeda, 1981)). De forma similar, argumenta-se que o Paradoxo só Bom Samaritano é, na verdade, um paradoxo da obrigação condicional e, assim, RM não é a origem real do paradoxo (Cas- tañeda, (1981); Tomberlin (1981)). No entanto, dado que todos esses paradoxos pelo menos parecem depender de OB-RM, uma solução natural para os problemas é impedir os paradoxos rejeitando o próprio OB-RM. Dois exemplos acessíveis e intimamente relacionados de abordagens à lógica deôntica que rejeitam OB-RM de uma perspectiva filosófica de princípios são Jackson (1985) e Goble (1990a). Jackson (1985) argumenta a favor de uma abordagem de “dever ser” que a conecta a contrafactuais e explora informalmente sua lógica e semântica; Goble (1990a) defende algo similar para “bom” e “mau” (assim como para “deve”), vinculando-os explicitamente a características lógicas de contrafactuais. (Goble (1990b) contém os principais detalhes técnicos). Interessan- temente, suas abordagens também se interrelacionam com a questão do “atualismo” [actualism] e “possibilismo” [possibilism] tal como usados na teoria ética. Grosso modo, o possibilismo é a visão de que devo fazer p se p é parte do melhor resultado geral que eu poderia fazer, mesmo se a bondade deste resultado geral dependa de todas as outras coisas que eu, de fato, não faria se fosse realizar p. O atualismo, em contraste, é a visão de que devo fazer p se fazer isso seria, de fato, melhor do que não fazer p, e isso, obviamente, pode depender crucialmente do que mais eu faria (idealmente ou não) se fosse para realizar p. (Veja Jackson e Pargetter (1986); Jackson (1988) e, para discussões anteriores sobre essa questão, veja Goldman (1976) e Thomason (1981a). S. O. Hansson (1990 e, de forma mais elaborada, 2001) desenvolve sistemas de lógica deôntica em que analisa noções deônticas proibitivas e prescritivas em termos de propriedades abstratas de várias ordenações de prefe- rência [preference orderings] (e.g., um status normativo é proibitivo sempre que algo pior do que algo que tenha este status também o tem). Ele também vê OB-RM como o principal culpado nos paradoxos da lógica deôntica standard e, assim, explora metodicamente estruturas não-standards em que OB-RM não é válido. Hansson (2001) também é importante pelo seu trabalho extenso e original na lógica deôntica (e em outras áreas). Uma fonte geral bastante útil que cobre muito bem alguns dos problemas a respeito de OB-RM, assim como vários outros, é van der Torre (1997).

4.4 Puzzles Para NC, OD e Análogos

O Dilema de Sartre (Lemmon, 1962b)62

Um conflito de obrigações é uma situação em que há duas obrigações e não é possível que as duas sejam cumpridas.

Considere o seguinte conflito:

(1) É obrigatório que eu encontre Jones agora (como uma promessa ao meu amigo Jo-

nes, digamos).

(2) É obrigatório que eu não encontre Jones agora (como uma promessa ao meu outro

amigo, Smith, digamos).63

Aqui parece que eu tenho um conflito de obrigações, na verdade um conflito bem direto e explícito, pois se o que eu prometi a uma pessoa for cumprido, o que eu prometi a outra pes- soa não será cumprido. As pessoas fazem (e.g., sob pressão ou distração) essas promessas conflitantes e parece que, como resultado, elas incorrem em obrigações conflitantes.64 Mas considere a representação natural disso na LDS:

(1’) 𝑂𝐵𝑗

(2’) 𝑂𝐵¬𝑗

Mas, dado que NC, 𝑂𝐵𝑝→¬𝑂𝐵¬𝑝, é um teorema de todas as LDS, podemos rapidamente derivar uma contradição de (1) e (2), o que significa que (1’), em conjunção

62Mudei o exemplo para que o conflito seja direto e explícito (i.e., o conteúdo de uma obrigação é a negação da outra). O exemplo bastante citado de Sartre é de um homem obrigado a se juntar à resistência (para vingar a morte de seu irmão e lutar contra a ocupação nazista) e obrigado a ficar em casa e cuidar de sua mãe doente (que está devastada pela perda do seu filho e profundamente ligada ao filho que ainda vive). von Wright (1968) se refere a um conflito de obrigações como uma “situação perplexa” [“predicament”] e ilustra isso com o exemplo bastante citado de Jephthah (do livro Book of Judges), que promete a Deus sacrificar o primeiro ser vivo que ele encontrar ao retornar da guerra, se ele o conceder a vitória (cujo desejo é concedido), mas o primeiro ser vivo que ele encontra após o seu retorno é a sua filha. 63Marcus (1980) aponta a possibilidade de tais conflitos de obrigação originários de um princípio. 64Se essas obrigaçõe são ou não obrigações não sobrepostas [non-overridden] tudo considerado, é um outro problema. Para nossos propósitos aqui, o ponto é que elas parecem ser obrigações. Veja o puzzle a seguir (O Dilema de Platão) para outras questões.

com (2), representa uma situação logicamente inconsistente. No entanto, a situação original dificilmente parece ser logicamente incoerente65, 66, 67.

Deixe-me notar que um outro puzzle para obrigações conflitantes, longamente ignorado, denominado “O Puzzle de van Fraassen” (van Fraassen, 1973) tem recebido crescente aten- ção: Horty, 1994; Horty, 2003; van der Torre e Tan, 2000; McNamara, 2004a; Hansen, 2004 e Goble, 2005.

O Dilema de Platão (Lemmon, 1962b)68

(1) Tenho a obrigação de encontrá-lo para um almoço ao meio dia.

(2) Tenho a obrigação de levar meu filho com problemas respiratórios ao hospital ao meio

dia.

Aqui, parece que temos um conflito de obrigações indireto e não explícito, se assumirmos que satisfazer as duas obrigações é praticamente impossível. Ainda assim, diferentemente do nosso exemplo anterior em que as duas promessas poderiam naturalmente estar em pé de igualdade, todos concordaríamos que a obrigação de ajudar meu filho se sobrepõe à mi- nha obrigação de almoçar com você, e que a primeira obrigação, a qual tem precedência, é derrotada pela segunda obrigação. Ordinariamente, também assumiríamos que nenhuma outra obrigação se sobrepõe à minha obrigação de levar meu filho para o hospital de modo que esta obrigação é uma obrigação não-sobreposta [all things considered non-overridden obligation], mas isso não se aplica à obrigação de encontrá-lo para o almoço. Além disso, também estamos dispostos a dizer que trata se de uma situação em que a obrigação geral

65Lemmon (1962a) aponta que um conflito de obrigações não implica uma contradição. Williams (1965) aponta para a contingência dos conflitos de obrigação e contrasta isso com a inconsistência como irrealizabilidade em qualquer mundo. Marcus (1980) salienta a concepção de consistência mundo-teórica [world-theoretic] mais explicitamente e a aplica a códigos morais por meio da qual a consistência de um código implica somente que há algum mundo elegível em que o código é obedecido, e que isso não implica de modo algum que o código deve ser obedecido em todos os mundos elegíveis. Cf. Marcus (1996). 66Um puzzle sobre 𝑂𝐵𝑝→3𝑝pode ser encontrado no documento suplementar A Puzzle Surrounding Kant’s Law <https://plato.stanford.edu/entries/logic-deontic/apuzzle.html>. 67Outro puzzle associado com NC e OD pode ser encontrado no documento suplementar Collapse of Conflits and Impossible Obligations <https://plato.stanford.edu/entries/logic-deontic/collapse.html>. 68Aqui também mudei o exemplo. O exemplo de Platão envolve o cumprimento de uma promessa de devol- ver armas a alguém (agora com raiva) que pretende injustamente matar um amigo com tais armas. Lemmon interpreta os problemas levantados pelo Dilema de Sartre de uma forma um pouco diferente da minha.

que temos de cumprir os nossos compromissos (ou, de maneira mais geral, de cumprir as nossas promessas) tem uma exceção — as circunstâncias são atenuantes. Se definirmos um “dilema de obrigações” como um conflito de obrigações em que nenhuma das obrigações conflitantes se sobrepõe (cf. Sinnott-Armstrong, 1988), então o caso acima envolve um con- flito de obrigações, mas não um dilema de obrigações. Uma vez que reconhecemos conflitos de obrigações, há a questão de representar a lógica de raciocinar sobre obrigações confli- tantes em que algumas se sobrepõem sobre outras (outras não), algumas são derrotadas (outras não), algumas são obrigações não-sobrepostas [all things considered non-overridden obligations] (outras não) em que algumas talvez são parte dos dilemas de obrigação, em que algumas são válidas em geral, mas não excepcionalmente, em que algumas talvez são absolutas etc. Neste sentido, o problema central aqui é sobre obrigações conflitantes de diferentes pesos e sobre a derrotabilidade das obrigações. Certamente, não há nenhum mecanismo na LDS para isso, já que, para começar, a LDS não permite conflitos, ainda que esse seja um problema que vai muito além de apenas ter uma lógica que permita conflitos. Tem havido várias abordagens sobre esse dilema e sobre a derrotabilidade entre obrigações

conflitantes.69

4.5 Puzzles Para os Condicionais Deônticos

O Paradoxo da Contrariedade ao Dever (ou Paradoxo de Chisholm) (Chisholm, 1963a)70

Considere o seguinte:

(1) É um dever que Jones vá (para auxiliar os seus vizinhos).

(2) É um dever que, se Jones vai, então ele diga a eles que está indo.

69von Wright (1968) afirmou que minimizar o mal é uma abordagem natural para a resolução de conflitos suge- rindo, desse modo, que um tipo de minimização (e, assim, de dependência de uma ordenação) está disponível. Alchourron e Makinson (1981) fornecem uma análise formal da resolução de conflitos através de ordenações parciais de regulação e conjuntos de regulações. Chishom (1964), tem sido bastante influente conceitualmente, como foi testemunhado, por exemplo, por Loewer e Belzer (1983). Em teoria ética, o ponto de referência con- ceitualmente informal é Ross (1939). Horty (1994) apresenta uma discussão bastante influente criando uma conexão entre a lógica default [default logic] desenvolvida em IA (veja Brewka, 1989) e uma influente aborda- gem anterior para o conflito de obrigação (van Fraassen, 1973) que combina uma ordenação de preferência com uma abordagem de imperativos à lógica deôntica. Prakken (1996) discute a abordagem de Horty e uma abor- dagem alternativa que separa estritamente o componente derrotável do componente deôntico, argumentando que o tratamento dos conflitos deveria ser deixado para o primeiro componente apenas. Veja também Makinson (1993) para extensa discussão da derrotabilidade e do lugar dos condicionais deônticos neste contexto. Outras abordagens sobre a derrotabilidade na lógica deôntica que tem afinidades com as técnicas semânticas desenvol- vidas em inteligência artificial para modelar o raciocínio derrotável sobre condicionais derrotados em geral, são Asher e Bonevac (1996) e Morreau (1996). Ambos tentam representar as noções de obrigação prima facie do tipo-Ross, etc. Também são notáveis as discussões da derrotabilidade e condicionalidade de Alchourron (1993, 1996) em que é postulado um operador de revisão (operando nos antecedentes de condicionais) em conjunção com um operador de implicação estrita e um operador deôntico monádico estrito. Note que Alchourron (1996), Prakken (1996), Asher e Bonevac (1996), Morreau (1996) e Prakken (1996) são todos encontrados em Studia Lógica, 57.1, 1996 (editado por A. Jones e M. Sergot). Nute (1997) é dedicado à derrotabilidade na lógica deôn- tica e é a melhor fonte sobre o tópico, com artigos de várias figuras chave, incluindo o próprio Nute. Veja Bartha (1999) para uma abordagem de condicionais contrários-ao-dever e de condicionais derrotáveis [layered over a branching time framework with an agency operator]. Smith (1994) contém uma discussão informal interessante das obrigações conflitantes, derrotabilidade, violabilidade e condicionais contrários-ao-dever. Dado que é um assunto de muita controvérsia e dúvida se as noções deônticas contribuem com algo especial para as relações de inferência derrotáveis (tal como opostas aos condicionais derrotáveis), deixamos essa questão de lado aqui e nos voltamos para os condicionais e para o problema que tem recebido mais atenção na lógica deôntica. 70Um precursor deste paradoxo pode ser encontrado no documento suplementar The Paradox of Derived Obli- gation/Commintment <https://plato.stanford.edu/entries/logic-deontic/theparadoxderived.html>.

(3) Se Jones não vai, então ele não deve dizer a eles que está indo.

(4) Jones não vai.

Isso certamente parece descrever uma situação possível. Pensa-se amplamente que (1)–(4) constitui um conjunto de sentenças mutuamente consistente e logicamente indepen- dente. Tratamos essas duas condições como desiderata.

Note que (1) é uma obrigação primária, que diz o que Jones deve fazer incondicional- mente.71 (2) é uma obrigação compatível-com-o-dever, aparentemente dizendo (no contexto de (1)) o que mais Jones deve fazer sob a condição de que Jones cumpra a sua primeira obrigação. Em contraste, (3) é uma obrigação contrária-ao-dever ou “imperativa” (CAD) apa- rentemente dizendo (no contexto de (1)) o que Jones deve fazer condicionalmente à violação da sua obrigação primária. (4) é uma afirmação factual que, em conjunção com (1), implica que Jones viola a sua obrigação primária. Assim, esse puzzle coloca no centro do palco não apenas construções deônticas condicionais, mas a violabilidade das obrigações. Ele levanta a questão: o que constitui um raciocínio adequado sobre o que fazer diante de violações de obrigações?

Como podemos apresentar o quarteto acima na LDS? A simbolização mais direta é:

(1’) 𝑂𝐵𝑣

(2’) 𝑂𝐵(𝑣→𝑑)

(3’) ¬𝑣→𝑂𝐵¬𝑑

(4’) ¬𝑣

No entanto, Chisholm salienta que de (2’), pelo princípio 𝑂𝐵−𝐾, temos 𝑂𝐵𝑣→ 𝑂𝐵𝑑, e, então, de (1’), por MP, temos 𝑂𝐵𝑑; mas por MP apenas temos 𝑂𝐵¬𝑑de (3’) e (4’). Dessas duas conclusões, pelo CP, temos ¬(𝑂𝐵𝑑→¬𝑂𝐵¬𝑑), contradizendo assim 𝑂𝐵−𝑁𝐶da LDS. Portanto, pela LDS, (1’)–(4’) leva à inconsistência. Mas (1)–(4) não parece ser inconsistente, de modo que a representação não pode ser fiel.

71Aqui, seguimos a tradição (embora auto conscientemente) ao passar por cima das diferenças entre o que deve ser, o que alguém deve fazer e o que é obrigatório.

Várias representações menos plausíveis na LDS são, similarmente, não fiéis. Por exem- plo, podemos tentar ler a segunda e terceira premissas de maneira uniforme, ou no modelo de (2’) ou no modelo de (3’). Suponha que, ao invés de (3’), usemos (3”) 𝑂𝐵(¬𝑣→¬𝑑). O problema é que (3”) é derivável de (1’) na LDS, mas não há razão para se pensar que (3), de fato, se segue de (1). Portanto, temos uma representação não fiel novamente. Alternati- vamente, suponha que, ao invés de (2’), usemos (2”) 𝑣→𝑂𝐵𝑑. Isso é derivável de (4’) no CP (e, portanto, na LDS). Mas não há razão para se pensar que (2) se segue de (4). Então, novamente temos uma representação não fiel.

A representação seguinte mostra em forma tabular as dificuldades em se tentar inter- pretar o quarteto na LDS:72

Primeira tentativa: Segunda tentativa: Terceira tentativa: (1’) 𝑂𝐵𝑣 (1’) 𝑂𝐵𝑣 (1’) 𝑂𝐵𝑣 (2’) 𝑂𝐵(𝑣→𝑑) (2’) 𝑂𝐵(𝑣→𝑑) (2”) 𝑣→𝑂𝐵𝑑 (3’) ¬𝑣→𝑂𝐵¬𝑑 (3”) 𝑂𝐵(¬𝑣→¬𝑑) (3’) ¬𝑣→𝑂𝐵¬𝑑 (4’) ¬𝑣 (4’) ¬𝑣 (4’) ¬𝑣 De (1’), (2’), 𝑂𝐵𝑡. (3”) se segue de (1’). (2”) se segue de (4’). De (3’), (4’), 𝑂𝐵¬𝑡. Portanto, a independência Portanto, a independência Por NC, 𝑂𝐵𝑡→¬𝑂𝐵¬𝑡. é perdida. é perdida. Portanto ⊥; a consistência é perdida.

Cada leitura do quarteto original viola um dos nossos desiderata: consistência mútua ou independência conjunta.

Se von Wright iniciou a lógica deôntica como uma especialização acadêmica, o Para- doxo de Chisholm foi o que potencializou o escape que ela precisava para fugir da subsunção da lógica modal normal, solidificando, assim, o status de lógica deôntica como uma especi- alização distinta. Hoje em dia é praticamente universal o reconhecimento de que Chisholm estava certo: o tipo de condicional deôntico expresso em (3) não pode ser fidedignamente re- presentado na LDS e nem, de forma mais geral, por algum tipo de operador deôntico unitário e um condicional material. Essa é uma das poucas áreas em que há acordo quase universal

72A combinação remanescente irá substituir (2’) por (2”) e (3’) por (3”), mas isso apenas duplica o problema com a segunda e terceira leituras, de modo que é normalmente ignorada.

na lógica deôntica. Se isso se deve ao fato de algum condicional deôntico primitivo diádico especial estar operando ou apenas porque algum condicional não material é essencial para a compreensão de raciocínios deônticos importantes, ainda é uma questão aberta bastante disputada73.74

O Paradoxo do Assassino Piedoso (Forrester, 1984).75

73von Wright (1956, 1971) adota a abordagem do operador diádico não-componencial para a sintaxe das obri- gações CAD. Danielson (1968); Hansson (1969); Lewis (1973, 1974) e Feldman (1986) fornecem modelos da abordagem “next best thing”: a interpretação das obrigações condicionais através de um operador diádico pri- mitivo não-componencial interpretado, por sua vez, via ordenação de preferência dos mundos possíveis onde o antecedente é válido; veja também Åqvist (2002) [1984] para (entre outras coisas) uma apresentação extensiva sistemática deste tipo de abordagem e al-Hibri (1978) para (entre outras coisas) uma discussão sistemática am- pla de várias abordagens das obrigações CAD. van Fraassen (1972), Loewer e Belzer (1983) e Jones e Porn (1985) também oferecem discussões influentes das obrigações CAD e propõem soluções formais distintas, cada uma empregando a ordenação de resultados, mas oferecendo algumas mudanças nos modelos mais antigos. Uma importante fonte sobre a meta teoria das lógicas clássica e não-clássicas através de uma ordenação de estruturas clássica e não-clássica para o operador diádico é Goble (2003). Mott (1973) e Chellas (1974, 1980) oferecem uma análise influente desse puzzle combinando um condicional não-material e um operador deôntico unitário para formar um componencial genuíno, 𝑝⇒𝑂𝐵𝑞, para representar condicionais como 3) acima; DeCew (1981) é uma resposta crítica importante a este tipo de abordagem. Tomberlim (1983) contém uma discussão informal bastante influente de várias abordagens. Bonevac (1998) é um argumento recente contra considerar a obrigação condicional como sendo um operador primitivo não-componencial, sugerindo, grosso modo, que técnicas para raciocínios derrotáveis, como aquelas desenvolvidas em IA (veja Brewka, 1989), são suficientes para lidar com os problemas das obrigações CAD. Smith (1993, 1994) contém discussões importan- tes apontando para a diferença entre violabilidade e derrotabilidade e para a relevância da primeira, ao invés da segunda, para as obrigações CAD. Åqvist e Hoepelman (1981) e van Eck (1982) (e, novamente, Loewer e Bel- zer (1983)) são representantes clássicos de tentativas de resolver o puzzle incorporando noções temporais na lógica deôntica. Jones (1990) contém um argumento influente contra qualquer solução temporal ao puzzle. Cas- tañeda (1981) argumenta que ao se distinguir cuidadosamente proposições e ações no escopo dos operadores deônticos, o puzzle de Chisholm, assim como a maioria dos puzzles para a lógica deôntica, pode ser resolvido; Meyer (1988) apresenta uma versão desta abordagem geral usando a lógica dinâmica. Prakken e Sergot (1996) contém um argumento influente contra qualquer solução do puzzle baseada na ação. Para o trabalho recente sobre as obrigações CAD no contexto de uma estrutura de separação temporal com agência com representação a la Horty-Belnap, veja Horty (1996, 2001), Bartha (1999) e a contribuição de Bartha (capítulo 11) para Belnap (2001). Uma fonte recente que revisa boa parte da literatura sobre as obrigações CAD e propõe sua própria solução é Carmo e Jones (2002); mas veja também Nute (1997) (especialmente van del Torre e Tan (1997) e Prakken e Sergot (1997)). 74Discussão adicional sobre esse importante puzzle pode ser encontrada no documento suplementar A Bit More of Chisholm’s Paradox <https://plato.stanford.edu/entries/logic-deontic/chisholm.html>. 75Também chamado de “Paradoxo de Forrester”.

Considere:

(1) É obrigatório que John Doe não mate a sua mãe.

(2) Se Doe matar a sua mãe, então é obrigatório que Doe a mate piedosamente.

(3) Doe mata a sua mãe (por sua herança, digamos).

Parece que a maneira correta de simbolizar (1) a (3) na é:

(1’) 𝑂𝐵¬𝑚

(2’) 𝑚→𝑂𝐵𝑝

(3’) 𝑚

Primeiro, de (2”) e (3’) se segue que OBp por MP. Mas, adicionemos agora a incontes- tável afirmação:

Doe mata a sua mãe piedosamente somente se Doe mata a sua mãe.

Assumindo que isso, simbolizado como 𝑝→𝑚, é uma verdade lógica num sistema expandido, por OB-RM se segue que 𝑂𝐵𝑝→𝑂𝐵𝑚, e então, por MP novamente, temos 𝑂𝐵𝑚. Isso é bastante ruim, pois dificilmente parece que do fato de que, se eu matar minha mãe então devo matá-la piedosamente, e de que eu irei matá-la (maldoso que sou), pode- mos concluir que estou, na verdade, obrigado a matar minha mãe. Adicione a isso que de 𝑂𝐵𝑚temos ¬𝑂𝐵¬𝑚por NC da LDS e teremos, também, uma contradição. Portanto, ou devemos construir (2) de tal modo que não satisfaça o modus ponens ou devemos rejeitar OB-RM.76

76Alguns têm sugerido que este é um problema de dificuldades de escopo e outros têm argumentado que o pro- blema é que OB-RM é inválido e que, ao rejeitá-lo, resolve-se o problema. (Sinnott-Armstrong (1985) argumenta por uma solução de escopo; Goble (1991) critica a abordagem da solução de escopo e argumenta a favor da rejeição de OB-RM). Listamos este puzzle, ao invés do Puzzle do Bom Samaritano, porque, diferentemente do Puzzle Standard do Bom Samaritano, este parece envolver crucialmente um condicional contrário-ao-dever; e frequentemente se assume que uma solução para o Paradoxo de Chisholm deveria ser, também, uma solução para este puzzle (e vice versa). Alternativamente, pode-se ver o puzzle como um problema em que acabamos sendo obrigados a matar a nossa mãe piedosamente devido à nossa decisão de matá-la ([via factual detach- ment)] e, então, por OB-RM, parece que estaríamos obrigados a matá-la, o que não tem plausibilidade alguma, e ,assim, acabar rejeitando OB-RM. No entanto, isso ainda incluiria uma posição sobre [detachment] os condici- onais contrários-ao-dever.

4.6 Problemas Sobre Inadequações Expressivas (Normativas) da LDS

Nesta seção, consideramos algumas noções normativas monádicas que parecem ser inexpressáveis na LDS.

O Puzzle da Lacuna Normativa (von Wright, 1968)77

Em alguns sistemas normativos, permissões, proibições e obrigações são explicita- mente dadas. Assim, parece possível haver sistemas normativos com lacunas: sistemas em que algo não é explicitamente obrigatório, nem impermissível e nem permissível porque, digamos, não é explicitamente comandado, proibido ou permitido pela autoridade relevante. Ainda assim, 𝑂𝐵𝑝∨(𝑃𝐸𝑝∧𝑃𝐸¬𝑝) ∨𝐼𝑀𝑝é uma tese (“exaustiva”) da LDS (dado o Esquema Definicional Tradicional), o que parece fazer com que essas lacunas sejam impos- síveis.

O Puzzle de Urmson — Indiferença versus Opcionalidade (Urmson, 1958) Considere:

(1) É opcional que você participe da reunião, mas não é uma questão de indiferença.

Isso parece descrever algo bastante familiar: questões opcionais que, no entanto, não são questões de indiferença. Mas quando os lógicos deônticos e eticistas fornecem um operador para a condição (¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝) é quase que invariavelmente “É indiferente que p”, “INp”. Mas parece que do teorema 𝑂𝐵𝑝∨(¬𝑂𝐵𝑝∧¬𝑂𝐵¬𝑝) ∨𝐼𝑀𝑝se segue que (¬𝑂𝐵𝑝∧¬𝐼𝑀𝑝) →𝐼𝑁𝑝, ou seja, tudo o que não é obrigatório nem proibido é uma questão de indiferença. No entanto, muitas ações, incluindo algumas ações heróicas, não são nem obrigatórias nem proibidas e, ainda assim, dificilmente são uma questão de indiferença. Podemos colocar isso dizendo que a LDS pode representar a opcionalidade, mas não a indiferença, apesar do fato deste último conceito ter sido um objetivo pretendido de representação quase desde seu início.

O Problema Problem da Superrogação (Urmson, 1958) Algumas coisas são superrogatórias ou estão para além do dever (e.g., se voluntariar para fazer algo custoso e arriscado onde outros são igualmente qualificados e ninguém é obrigado). A LDS não tem capacidade para representar este conceito, que demanda um aumento substancial nos recursos lógicos e expressivos. (Ver também Chisholm, 1963b).

O Dilema [Must] versus [Ought] (McNamara, 1996b)

77Veja também Alchourron e Bulygin (1971).

Considere:

(1) Embora você possa ignorar a reunião, você deve ir.

Isso parece perfeitamente possível, mesmo numa situação em que não há obrigações conflitantes, como iremos supor aqui. (1) parece implicar que é opcional que você vá — que você pode ir e que você pode não ir. Parece claro que os dois últimos usos de “pode” expressam permissibilidade. No entanto, na lógica deôntica (e na teoria ética), “deve” fre- quentemente é a leitura dada para a necessidade deôntica e “permissibilidade” normalmente é apresentada como dual. Mas, se simbolizarmos (1), teremos,

(1’) 𝑃𝐸¬𝑝∧𝑂𝐵𝑝

o que é simplesmente ¬𝑂𝐵𝑝∧𝑂𝐵𝑝em outros termos (dado OB-RE e o Esquema Definicional Tradicional). Portanto, dado OB-NC, (1’) permite uma contradição. Outra forma de colocar esse problema é dizer que é mais plausível construir o “pode” de permissibilidade como sendo o dual de “deve” [must] do que como o dual de “deve” [ought]. Isso gera um dilema para a lógica deôntica standard (na verdade, para a maioria do trabalho em lógica deôntica).

Ou a necessidade deôntica representa “dever” [ought], caso em que seu dual não repre- senta permissibilidade (e nem qualquer outra construção na LDS o faz), ou a permissibilidade é representada na LDS, mas “dever” [ought] não é expressável nela, apesar da suposição onipresente do contrário.

Que “dever” [ought] é o dual de permissibilidade é realmente uma pressuposição equi- vocada amplamente ignorada que caracteriza parcialmente a teoria ética e a lógica deôntica do século XX.78

O Problema “O Mínimo que Você Pode Fazer” (McNamara, 1996b) Considere:

78Jones e Porn (1986) fornecem uma tentativa para distinguir “dever” [must] e “dever” [ought], embora o primeiro acabe parecendo mais como necessidade prática (aquela que é válida em todos os cenários - permissíveis ou não) do que necessidade deôntica (aquela que é válida em todos os cenários permissíveis). McNamara (1996b) fornece uma série de argumentos a favor de que “deve” [must], e não “deve” [ought], é o dual de permissibilidade e, assim, que é este termo quase que universalmente ignorado, “deve” [must] e não “deve” [ought], que rastreia a preocupação tradicional com a permissibilidade na teoria ética e na lógica deôntica.

(1) Você deveria ter chegado em casa na hora marcada; o mínimo que você poderia ter

feito era ter ligado, e você não fez nem mesmo isso.

A expressão na segunda cláusula foi completamente ignorada na literatura da lógica deôntica e da teoria ética. (1) parece expressar a ideia de que há alguma alternativa mínima, e aceitável (e a crítica sugerida na enfática terceira cláusula é de que nem mesmo aquela opção mínima aceitável foi tomada, muito menos a opção preferível identificada na primeira cláusula usando “dever” [ought]). Essa noção sobre o que é minimamente aceitável entre opções permissíveis não é expressável na LDS.79

4.7 A Agência em Contextos Deônticos

Normalmente falamos sobre o que deve ser e sobre o que as pessoas devem fazer. Es- sas expressões não parecem ser iguais (por exemplo, a última expressão exige um agente, a primeira não). Essa questão, assim como a questão mais geral de representar a agência em contextos deônticos, tem sido bastante discutida e continua sendo uma área de ativo interesse.

O Problema Jurisdicional e a Necessidade de Agência80

Considere o seguinte:

(1) Jane Doe tem a obrigação de não fazer com que seu filho seja disciplinado.

(2) Jane Doe tem a obrigação de não fazer com que seu filho não seja disciplinado.

79A respeito dos quatro últimos problemas, McNamara (1996a, 1996b) fornece uma estrutura lógica e semântica para distinguir “dever” [must] de “dever” [ought], indiferença de opcionalidade, assim como representar o distinto idioma “o mínimo que você pode fazer” e analisar um sentido central de “superrogação”. Uma olhada rápida no esquema resultante, que, por simplicidade, pressupõe uma atmosfera em que não há conflitos, pode ser encontrada no documento suplementar A Framework for Common Sense Morality in Non-Conflict Contexts https: //plato.stanford.edu/entries/logic-deontic/aframework.html. 80A formulação seguinte do problema tem o status reconstrutivo da tradição deôntica na forma de um argumento ou problema mostrando explicitamente a inabilidade da LDS para representar obrigações agenciais. Argumentos explícitos para a necessidade de representar a agência à fim de representar obrigações agenciais são difíceis de encontrar. A referência mais antiga que encontrei que chega perto de formular o problema do modo que vem logo a seguir é Lindahl (1977, p. 94), que usa explicitamente a terminologia “não é da sua conta”. No entanto, tal formulação certamente era conhecida por Kanger e é justo dizer que era pressuposta por ele na sua análise sobre as noções direito-relacionadas assim como em seu artigo seminal (Kanger, 1971 [1957]). Cf. von Wright (1968). Cf. “Jane Doe is obligated to see to it that ___”. von Wright (1971).

Suponha que você tenha um filho. Para quase toda Jane Doe, (1) é verdadeira: ela é obrigada a não fazer com que seu filho seja disciplinado, pois isso não é da sua conta. Similarmente para (2): ela também é obrigada a não fazer com que seu filho não seja dis- ciplinado, pois fazer isso também não é da sua conta. Como podemos representar isso na LDS? Suponha que tentemos ler a OB da LDS como “Jane Doe tem a obrigação de fazer com que”; sendo assim, como expressamos (1) e (2)? O mais perto que podemos chegar é:

(1’) ¬𝑂𝐵𝑝

(2’) ¬𝑂𝐵¬𝑝

Mas isso não funciona. Coletivamente, (1’) e (2’) equivalem a dizer que duas obrigações estão ausentes: que não é obrigatório que Jane Doe faça com que seu filho seja disciplinado e que não é obrigatório que ela faça com que seu filho não seja disciplinado. Mas isso é compatível com o caso de (1) e (2) serem falsas. Afinal de contas, suponha que você é Jane Doe, a mãe solteira do seu filho. Então, numa dada situação, pode ser o caso que você, a única guardiã da criança, seja tanto permitida a fazer com que o seu filho seja disciplinado quanto permitida a fazer com que seu filho não seja disciplinado, caso em que (1) e (2) são falsas. Essas permissões parecem, de fato, ser equivalentes às negações de (1) e (2). Mas a falsidade de (1) (e a primeira permissão) implica a verdade de (2’) na presente leitura, e a falsidade de (2 (e a segunda permissão) implica a verdade de (1) na presente leitura. Portanto, claramente (1) e (1’) não são equivalentes, assim como (2) e (2’).

Alternativamente, na leitura proposta de OB, mudar os sinais de negação de fora para a direita dos operadores em (1’) e (2’) nos dará apenas este par conflitante:

(1”) 𝑂𝐵¬𝑝

(2”) 𝑂𝐵¬¬𝑝

que são candidatos incapazes de simbolizar (1) e (2), que não conflitam um com o outro. Considere, também, esta equivalência tradicional:

𝐼𝑀𝑝↔𝑂𝐵¬𝑝

Se lermos “OB” como tendo agência incorporada, presumivelmente iremos querer fazer o mesmo para os outros operadores, de modo que IMp será lido como “é impermissível

para Jane Doe fazer com que p”. No entanto, isso torna inválida a implicação da esquerda para a direita da equivalência acima, pois pode ser verdadeiro que é impermissível para mim disciplinar o seu filho, mas falso que é obrigatório para mim cuidar para que seu filho seja positivamente disciplinado. A questão deve ser deixada por sua conta.

Diante disso, os “não”s em (1) e (2) não são externos aos operadores deônticos, por assim dizer, e nem estão operando diretamente sobre p; pelo contrário, eles pertencem à agência de Jane Doe em relação a p. Eles vem “entre” um elemento deôntico e um elemento agencial, de modo que ler OB como uma fusão de um operador deôntico e agencial não permite a “inserção” de nenhuma negação. Portanto, se quisermos representar obrigações agenciais como as de (1) e (2), simplesmente parece que devemos ter alguma representação explícita para a agência.

Uma estrutura de agência Kangeriana simples Introduzamos um operador standard para esse elemento faltante.

𝐹𝑄: Jane Doe faz com que _.81

Assim, as relações seguintes expressando uma posição simples do agente a respeito de uma proposição p, claramente devem ser distinguidas:

𝐹𝑄𝑝: Jane Doe faz com que 𝑝

𝐹𝑄¬𝑝: Jane Doe faz com que ¬𝑝

¬𝐹𝑄𝑝: Jane Doe não faz com que 𝑝

¬𝐹𝑄¬𝑝: Jane Doe não faz com que ¬𝑝

Obviamente, se nenhuma das duas primeiras é verdadeira [hold], então a conjunção das duas últimas é verdadeira [holds]. Em tal caso, devemos dizer que Jane Doe é passiva a respeito de 𝑝, ou, mais adequadamente, passiva a respeito de ela própria fazer com que 𝑝, ou sua negação.82 Introduzamos tal operador:

81“E” é normalmente usada para este operador. Com dois ou mais agentes, precisaríamos representar agentes explicitamente: FQsp, FQs’p, etc. 82Esta terminologia de “passividade”, embora seja usada em outros lugares, talvez não seja ideal e não deve ser vista como uma análise séria da passividade per se, pois alguém pode fazer com que x, sendo que x não é nem uma proposição nem a sua negação e, mesmo assim, ser bastante influente a respeito da proposição em questão (e.g., aumentando a probabilidade, intencionalmente e ativamente, sem fazer com que ela realmente aconteça) tornando a expressão mais longa e complicada.

𝑃𝑉𝑝=𝑑𝑒𝑓¬𝐹𝑄𝑝∧¬𝐹𝑄¬𝑝

Temos aqui outro conjunto potencial de operadores modais e podemos introduzir análo- gos ao nosso esquema definicional tradicional para operadores modais aléticos e deônticos do seguinte modo:

𝐸𝑋𝑝=𝑑𝑒𝑓𝐹𝑄¬𝑝

𝑁𝐸𝑝=𝑑𝑒𝑓¬𝐹𝑄¬𝑝

𝑁𝐹𝑝=𝑑𝑒𝑓¬𝐹𝑄𝑝

𝑃𝑉𝑝=𝑑𝑒𝑓¬𝐹𝑄𝑝∧¬𝐹𝑄¬𝑝

A primeira diz que é excluído que p, pelo que o nosso agente faz, se, e somente se, nosso agente faz com que ¬𝑝. Note que esta noção não se aplica a todas as coisas que são excluídas per se, mas somente àquelas que são especificamente excluídas pelo exercício da agência do nosso agente. Portanto, contradições, negações de leis da natureza e de eventos passados não são excluídos pelo que o agente faz agora. A segunda diz que, não é excluído que p, por nada do que o nosso agente faz se, e somente se, ele não faz com que ¬𝑝. Leis da lógica (que são necessariamente não-excluídas) assim como contradições (que são necessariamente excluídas) não são coisas excluídas pelo nosso agente. A terceira diz que nosso agente não faz com que 𝑝(𝑝não é não-excluído por nada do que o nosso agente faz) se, e somente se, é falso que o nosso agente faz com que 𝑝. Isso, obviamente, é compatível com p ser válido [holding] por alguma outra razão, tal como 𝑝ser uma lei da lógica ou da natureza ou porque 𝑝é válido devido ao exercício da agência de alguma outra pessoa. A quarta diz que o nosso agente é passivo a respeito de 𝑝(não faz nada que determine o status de 𝑝) se, e somente se, nosso agente não faz com que 𝑝e nem exclui 𝑝por aquilo que ele faz (se faz algo). Novamente, isso não se segue do fato de que o nosso agente deixa algo em aberto que o é per se. 𝑃𝑉𝑝é consistente com o fato de estar fixado que p e com o fato de estar fixado que ¬𝑝, desde que 𝑝não seja fixado por nada do que o nosso agente tenha feito. Pretende-se que todas essas noções tenham uma forte leitura agencial.

É bastante plausível pensar que os primeiros cinco operadores agenciais satisfazem a condição do quadrado tradicional e do esquema tríplice de classificação:

Neste último caso, por exemplo, para toda agente Jane Doe e para qualquer proposição p, ou Doe faz com que 𝑝ou Doe faz com que ¬𝑝ou Doe não faz nenhuma dessas alternativas e, além disso, não mais do que uma dessas três alternativas pode ser válida [hold] (i.e., as três são mutuamente exclusivas e conjuntamente exaustivas). Voltaremos a isso daqui a pouco.

Praticamente todas as abordagens deste operador satisfazem a regra,

Se 𝑝↔𝑞é um teorema, então 𝐹𝑄𝑝↔𝐹𝑄𝑞(FQ-RE),

e o esquema,

𝐹𝑄𝑝→𝑝(FQ-V)

(se um agente faz com que 𝑝, então 𝑝é verdadeiro [holds] - cláusula do “sucesso”) e o esquema,

(𝐹𝑄𝑝∧𝐹𝑄𝑞) →𝐹𝑄(𝑝∧𝑞) (FQ-C)83

Também é opinião majoritária que este operador satisfaz o esquema:

¬𝐹𝑄⊤(FQ-NO)

83Onde lemos o antecedente como implicando que 𝐹𝑄𝑝e 𝐹𝑄𝑞, ambos são agora verdadeiros [hold].

Considere novamente:

(1) 𝐹𝑄𝑝 (1’) ¬𝐹𝑄𝑝 (2) 𝐹𝑄¬𝑝 (2’) ¬𝐹𝑄¬𝑝

e considere emparelhá-los um com o outro. Suprimidos devido à comutatividade da conjunção, temos seis combinações:

a) 𝐹𝑄𝑝∧𝐹𝑄¬𝑝 (Contradição, dado o axioma FQ-V) b) 𝐹𝑄𝑝∧¬𝐹𝑄𝑝 (Contradição CP) c) 𝐹𝑄𝑝∧¬𝐹𝑄¬𝑝 (A segunda cláusula é implicada pela primeira) d) 𝐹𝑄¬𝑝∧¬𝐹𝑄𝑝 (A segunda cláusula é implicada pela primeira) e) 𝐹𝑄¬𝑝∧¬𝐹𝑄¬𝑝 (Contradição CP) f) ¬𝐹𝑄𝑝∧¬𝐹𝑄¬𝑝 (i.e., PVp)

Lembre que, devido ao axioma FQ-V, (1) implica (2’) e (2) implica (1’). Assim, os três se- guintes status, para uma proposição 𝑝e um agente 𝑠, são os únicos pares que permanecem (redundâncias também são eliminadas):

𝐹𝑄𝑝

𝐹𝑄¬𝑝

𝑃𝑉𝑝

Por razões já aludidas anteriormente, usando os princípios acima, é fácil provar que es- sas três noções (considerando um agente e uma proposição 𝑝) são mutuamente exclusivas e conjuntamente exaustivas, como antecipamos.84

Está para além do escopo deste ensaio investigar a não-superficialidade na lógica da agência.85 Aqui, mal tocamos na interação mais complexa dessas lógicas com as lógicas deônticas mantendo o componente agencial extremamente simples.

84Outro operador de interesse pré-teórico considerável é brevemente discutido no documento suplementar Inac- tion versus Refraining/Forebearing <https://plato.stanford.edu/entries/logic-deontic/inaction.html>. 85Veja, por exemplo, as seguintes fontes: Segerberg (1982, 1997); Elgesem (1993); Hilpinen (1997a, 1997b); Belnap (2001).

A Redução Meinong-Chisholm: Uma Receita Simples Para Obrigações Agenciais (Chisholm, 1964)86

Deixemos de lado o problema jurisdicional como tendo estabelecido a necessidade de se ir além da LDS para representar obrigações agenciais. Retornando às questões deônticas, o seguinte problema se coloca: como nós representamos, não apenas a agência, mas a obrigação agencial? Com um operador de agência em mãos, podemos agora invocar a famosa “Redução Meinong-Chisholm”: a ideia de que a obrigação de Jane Doe para fazer alguma coisa é equivalente ao que é obrigatório que Jane faça (cf. what Jane ought to do is what it ought to be that Jane does). Se organizarmos isso usando nosso operador para a agência, teremos a seguinte versão da “redução”:

Meinong-Chisholm Reduction: Jane Doe é obrigada a fazer com que 𝑝sse é obrigatório que Jane Doe faça com que 𝑝.

As vezes isso é tomado como sendo uma redução da obrigação pessoal para a obri- gação e agência impessoal (ou é reformulado como uma redução do “deve fazer” pessoal para o “deve ser” impessoal).87 Embora não seja incontestável (e.g., Horty, 2001), ao fiar-se nesta análise parece que temos um modo de representar as sentenças problemáticas (1) e (2) do problema jurisdicional:

(1”) 𝑂𝐵¬𝐵𝐴𝑝

(2”) 𝑂𝐵¬𝐵𝐴¬𝑝

Isso pode ser interpretado como afirmando que Jane Doe é positivamente obrigada a não fazer com que p e que ela também é positivamente obrigada a não fazer com que ¬𝑝. Aqui, podemos expressar propriamente o fato de que ela é positivamente obrigada a ser não- agencial com respeito ao status de 𝑝e ¬𝑝. Isso é facilmente distinguido das afirmações de que Jane Doe não é obrigada a fazer com que p (i.e., ¬𝑂𝐵𝐹𝑄𝑝) e que ela não é obrigada a fazer com que ¬𝑝(i.e., ¬𝑂𝐵𝐹𝑄¬𝑝). Considerações similares são válidas para a nossa equivalência anterior 𝐼𝑀𝑝↔𝑂𝐵¬𝑝.

86Meinong (1972 [1917]). Chisholm (1964). Chisholm (1964) também atribui o endosso da ideia a Nicolai Hart- man. 87De maneira mais geral, isso pode ser visto como uma redução de um operador deôntico agencial para um operador deôntico não-agencial (mas não necessariamente um operador impessoal) e um operador de agência não-deôntico (Krogh e Herrestad (1996)).

De forma geral, se substituirmos “𝐹𝑄𝑝” por 𝑝nas equivalências do esquema definicio- nal tradicional, temos:

𝐼𝑀𝐹𝑄𝑝↔𝑂𝐵¬𝐹𝑄𝑝

𝑃𝐸𝐹𝑄𝑝↔¬𝑂𝐵¬𝐹𝑄𝑝

𝑂𝑀𝐹𝑄𝑝↔¬𝑂𝐵𝐹𝑄𝑝

𝑂𝑃𝐹𝑄𝑝↔¬𝑂𝐵𝐹𝑄𝑝∧¬𝑂𝐵¬𝐹𝑄𝑝

Agora, se lermos cada operador deôntico como “é ___para Jane Doe que”, de modo impessoal mas não agencial, o problema anterior com 𝐼𝑀𝑝↔𝑂𝐵¬𝑝, juntamente com a tentativa de ler a agência nos operadores deônticos, desaparece. Pois o composto deôntico- agencial capta as coisas corretamente: é impermissível que Jane Doe faça com que seu filho seja disciplinado sse é obrigatório para Jane Doe que ela não faça com que seu filho seja disciplinado. Podemos agora expressar clara e distintivamente a ideia de que algo está simplesmente fora da jurisdição de Jane Doe.

Essa abordagem geral para obrigações tem sido amplamente empregada na lógica deôntica.88

Krogh e Herrestad (1996) reinterpretam a análise de tal modo que o operador deôntico é pessoal, mas não agencial. Argumentativamente, isso é um modo mais plausível de preser- var uma análise componencial da obrigação agencial. McNamara (2004a) também defende que uma pessoa ser obrigada a ser de modo tal para que certa condição seja verdadeira [holds] (e.g., ser obrigada a estar em casa ao meio dia, como prometido) é o idioma mais

88Veja, por exemplo, Porn (1970, 1977, 1989); Kanger, (1971 [1957]); Lindahl (1977); Horty (1986); Jones e Sergot (1996); Santos e Carmo (1996); Belnap (2001). Como indicado anteriormente, Horty (1996, 2001) é interessante (entre outras coisas) pelo seu argumento contra a redução Meinong-Chisholm e por fornecer uma análise não-componencial alternativa da obrigação agencial no contexto de uma análise [branching-time] da agência. McNamara (2004b) fornece uma rápida exposição informal da estrutura básica. Tal exposição contrasta com a abordagem [branching-time] aos contextos deônticos de Belnap (2001) (com Paul Bartha), em que a obrigação agencial é um componente composto de um operador de agência e de um operador de obrigação (operador este analisável através da redução Anderson-Kangeriana). Outra alternativa para a grande tendência acima, que infelizmente iria nos desviar muito do escopo do presente ensaio, é a adaptação da lógica modal para representar programas de computador (e.g., lógica dinâmica) para representar ações na lógica deôntica. Uma fonte clássica aqui é Meyer (1998) que combina uma abordagem da lógica dinâmica à ação com uma adaptação da redução Anderson-Kangeriana para gerar noções deônticas. Veja, também, Segerberg (1982).

básico; e ser obrigado a fazer com que 𝑥, é simplesmente ser obrigado ser de modo tal que se faça com que 𝑥.

Um Vislumbre da Teoria das Posições Normativas (Kanger, 1971 [1957])

Um modo em que a análise Meinong-Chisholm tem sido empregada de maneira frutífera é no estudo do que é chamado de “posições normativas”. Um conjunto de posições norma- tivas pretende descrever o conjunto de todas as posições possíveis mutuamente exclusivas e conjuntamente exaustivas em que uma pessoa, ou conjunto de pessoas, pode estar a res- peito de um conjunto seleto de noções normativas primitivas e um conjunto de operadores agenciais. Para uma dada proposição p, relembre da divisão a respeito de como Jane Doe pode ser posicionada agencialmente a respeito de p:

(𝐹𝑄𝑝∨𝐸𝑋𝑝∨𝑃𝑉) ∧¬(𝐹𝑄𝑝∧𝐸𝑋𝑝) ∧¬(𝐹𝑄𝑝∧𝑃𝑉𝑝) ∧¬(𝐸𝑋𝑝∧𝑃𝑉𝑝)

Relembre, também, nossa divisão a respeito das obrigações:

(𝑂𝐵𝑝∨𝐼𝑀𝑝∨𝑂𝑃𝑝) ∧¬(𝑂𝐵𝑝∧𝐼𝑀𝑝) ∧¬(𝑂𝐵𝑝∧𝑂𝑃𝑝) ∧¬(𝐼𝑀𝑝∧𝑂𝑃𝑝)

Podemos “fundir” essas duas divisões, tal como estão, e tentar conseguir uma represen- tação dos modos possíveis pelos quais Jane Doe pode ser posicionada normativamente a respeito da sua agência sobre 𝑝. Dadas certas escolhas da lógica para 𝐵𝐴e para 𝑂𝐵, po- demos ter um conjunto de “posições normativas” mutuamente exclusivas e exaustivas para Jane Doe a respeito de 𝑝, os status normativos básicos 𝑂𝐵e o operador de agência básico 𝐵𝐴, tal como aparece abaixo:

Como de costume, a divisão acima tem como objetivo afirmar que as sete classes se- guintes são mutuamente exclusivas e conjuntamente exaustivas:

Essa também tem sido uma área dinâmica de pesquisa que abordamos pouco aqui89.90

O Dilema do Cumprimento de Obrigações (McNamara, 2004a)91

Obrigações podem ser cumpridas e violadas. Estes estão entre os traços mais carac- terísticos das obrigações. Costuma-se pensar que cumprimento e violação daquilo que é obrigatório são noções facilmente representadas na LDS do seguinte modo:

𝑂𝐵𝑝∧𝑝(cumprimento)

𝑂𝐵𝑝∧¬𝑝(violação)

Chamemos isso de “Análise Standard”. Agora, considere casos em que o próprio p é uma sentença agencial, digamos FQq, lido como Jane Doe faz com que q. A Análise Standard, portanto, implica:

𝑂𝐵𝐹𝑄𝑞∧𝐹𝑄𝑞(cumprimento?)

𝑂𝐵𝐹𝑄𝑞∧¬𝐹𝑄𝑞(violação?)

Isso sugere que a obrigação de Doe a fazer com que q é cumprida sse ela faz com que q e é violada sse ela não faz. Mas se esta é a análise apropriada sobre o cumprimento de

89A teoria das posições normativas tem sido uma sub área importante e ativa desde a sua aparição no trabalho seminal de Stig Kanger (1971 [1957], 1972), que foi desenvolvida de forma mais abrangente por Lindahl (1977) e é, às vezes, referida como “a teoria Kanger-Lindahl”. Ela tem sido usada em tentativas de analisar relações legais, como aquelas tornadas famosas por Hohfeld (1919). A teoria Kanger-Lindahl foi ainda mais desenvolvida por Jones e Sergot (1993), Sergot (1999) Herrestad e Krogh (1995) e Lindahl (2001). Veja também Allen (1996) para uma abordagem um pouco diferente às relações legais Hohfeldianas e Porn (1970 e 1977) para uma estru- tura desenvolvida para analisar várias posições e relações sociais normativamente carregadas. Lindahl (2001) fornece uma excelente revisão e orientação sobre o trabalho de Kanger nesta área e vários problemas infor- mando a pesquisa subsequente. (Outras contribuições relevantes de Kanger à lógica deôntica são discutidas por Hilpinen (2001b) do mesmo volume). Sergot (1999) leva o trabalho formal sobre as posições normativas a um novo nível de abstração e precisão, e o último trabalho de Lindahl mencionado acima, assim como Herrestad e Krogh, continua a exploração e o refinamento da estrutura conceitual Kanger-Lindahl para adaptá-la melhor à análise das noções legais. 90Um outro problema a respeito da Redução Meinong-Chisholm pode ser encontrado no documento suplementar Deontic Complements <https://plato.stanford.edu/entries/logic-deontic/deonticcomplements.html>. 91Embora o puzzle/dilema como tal não esteja em Krogh e Herrestad (1996), o problema deriva desse artigo, em que eles notam que as obrigações podem ser suas e, ainda assim, serem cumpridas por outra pessoa. Eles usam essa distinção para oferecer uma solução para o Problema de Leakage (abaixo).

obrigações, então é difícil ver como alguém mais poderia cumprir nossas obrigações quando nós mesmos não as cumprimos, pois nossas obrigações não seriam cumpridas e violadas de acordo com a Análise Standard. Mas as pessoas certamente podem cumprir obrigações de outras pessoas e quando elas o fazem, parece se seguir que nossas obrigações são cumpridas. Assim, a questão se torna: o que é obrigatório? Parece que não pode ser que o que é obrigatório é que Jane Doe faça com que 𝑝, pois isso é incoerente com dizer que alguém outro faz com que 𝑝, a menos que digamos que alguém outro faça com que Jane Doe faça com que 𝑝; mas esse dificilmente é o modo usual pelo qual cumprimos obrigações de outros. Posso devolver o seu livro na biblioteca por você, cumprindo, desse modo, uma de suas obrigações sem fazer com que você mesmo devolva o livro te apontando uma arma, digamos. Portanto, enfrentamos um dilema:

Dado que outros às vezes podem cumprir nossas obrigações: ou nossas obrigações não são sempre nossas obrigações, e, assim, obrigações pessoais não precisam ser agenciais, ou o cumprimento de obrigações é mais complexo do que do que se pensava anteriormente; e talvez ambos.92

4.8 Desafios Sobre a Obrigação, Mudança e Tempo

Embora tenhamos visto que obrigações podem ser obrigações para ser (i.e., para sa- tisfazer uma condição) assim como obrigações para fazer, e que a primeira pode ser um caso especial da última, é plausível pensar que alguém é obrigado a fazer algo somente se este algo está no futuro. Assim, mesmo se tentativas de resolver o Paradoxo da Contrari- edade ao Dever de Chisholm invocando tempo não parecerem muito plausíveis, isso não significa que não há trabalho interessante a ser feito para moldar as relações entre tempo e obrigações. Por exemplo, considere o sistema Kd. Se lermos d atemporalmente como todas as obrigações passadas presentes e futuras cumpridas, então os únicos mundos relevantes são tão ideais que nunca houve uma única violação de uma norma obrigatória. Mas, como pai, posso estar obrigado a trancar a porta da frente a noite mesmo que isso não seja uma norma a menos que tenha havido violações passadas de outras normas (e.g., contra roubo e assassinato). As pessoas também adquirem obrigações ao longo do tempo, criam-nas para

92Um problema relacionado pode ser encontrado no documento suplementar The Leakage Peoblem <https://plato>. stanford.edu/entries/logic-deontic/theleakage.html.

si mesmas e para outros através de suas ações, desobrigam, etc.93

5. Conclusão

Como podemos ver, há uma certa quantia de problemas excepcionais para a lógica deôntica. Alguns vêem isso com um sério defeito; outros vêem isso apenas como um sério desafio, até mesmo atraente. Há alguma razão antecedente para esperar que os desafios serão grandes nesta área. A normatividade é, em geral, desafiadora, não apenas na ló- gica deôntica. As noções normativas parecem ter características semânticas e pragmáticas marcantes. Noções normativas devem ser combinadas com noções para a agência e com noções temporais para ser de interesse máximo - o que introduz complexidade lógica consi- derável. Também há razão para pensar que existem complexidades escondidas na interação das noções normativas e condicionais. Finalmente, parece haver uma grande variedade de noções normativas com interações interessantes, algumas facilmente confundidas com ou- tras (por eticistas assim como por lógicos deônticos). Claramente, há muito trabalho a ser feito.

Referências Bibliográficas

Azizah Y al Hibri. Deontic logic: A comprehensive appraisal and a new proposal. 1978. Carlos E Alchourrón. Philosophical foundations of deontic logic and the logic of defeasible

conditionals. In Deontic logic in computer science: normative system specification, pages 43–84. 1994. Carlos E Alchourrón. Detachment and defeasibility in deontic logic. Studia Logica, 57(1):

5–18, 1996. Carlos E.. Alchourron and Eugenio Bulygin. Normative Systems. Springer-Verlag, 1971.

93Dois clássicos sobre tempo e lógica deôntica são Thomason (1981b) e (1981a), em que interações temporais e deônticas são discutidas, incluindo uma distinção frequentemente invocada entre deveres deliberativos (deveres futuro-orientados / decisão-orientados) versus deveres de juízos (deveres passado, presente ou futuro orientados de uma perspectiva puramente avaliativa ao invés de ação-orientadas). (Cf. a noção de “disposição” [cues] para a ação em van Eck (1982)). Outros trabalhos anteriores importantes são Loewer e Belzer (1983), van Eck (1982) Åqvist e Hoepelman (1981 e Chellas (1969). Para uma amostra de algum trabalho recente, veja Bailhache (1998) e suas referências a trabalhos anteriores, assim como Brown (1966b) para uma tentativa de desenvolver uma lógica diacrônica das obrigações, representando as obrigações que virão a ser, sendo validadas ao longo do tempo, onde, por exemplo, alguém pode ter uma obrigação de fazer com que 𝑝somente se 𝑝é (agora) falso.

Carlos E ALCHOURRÓN and Eugenio BULYGIN. he expressive conception of norms. new

essays in deontic logic. ed. risto hilpinen. dordrecht/boston/london: Reidel. 95–124. porary sociology. eds. Ann Denis & Deborah Kalekin-Fishman. Londres: SAGE, pages 58–73, 1981. Carlos E Alchourrón and David Makinson. Hierarchies of regulations and their logic. In New

studies in deontic logic, pages 125–148. Springer, 1981a. CE Alchourrón and David Makinson. New studies in deontic logic. 1981b. Layman E Allen. From the fundamental legal conceptions of hohfeld to legal relations: Re-

fining the enrichment of solely deontic legal relations. In Deontic Logic, Agency and Nor- mative Systems, pages 1–26. Springer, 1996. Alan Ross Anderson. The formal analysis of normative systems. 1956. Alan Ross Anderson. A reduction of deontic logic to alethic modal logic. Mind, 67(265):

100–103, 1958. Alan Ross Anderson. Some nasty problems in the formal logic of ethics. Noûs, pages 345–

360, 1967. Lennart Åqvist. Good samaritans, contrary-to-duty imperatives, and epistemic obligations.

Noûs, 1(4):361–379, 1967. Lennart Åqvist. Deontic logic. In Handbook of philosophical logic, pages 147–264. Springer,

2002. Lennart Åqvist and Jaap Hoepelman. Some theorems about a “tree” system of deontic tense

logic. In New studies in deontic logic, pages 187–221. Springer, 1981. Nicholas Asher and Daniel Bonevac. Prima facie obligation. Studia Logica, 57(1):19–45,

1996. Patrice Bailhache. How to mix alethic, deontic, temporal, individual modalities. Logica trian-

guli, 2:3–16, 1998. Nuel Belnap, Michael Perloff, and Ming Xu. Facing the future: agents and choices in our

indeterminist world. Oxford University Press, 2001. Daniel Bonevac. Against conditional obligation. Noûs, 32(1):37–53, 1998. Gerhard Brewka. Nonmonotonic logics–a brief overview. AI Communications, 2(2):88–97,

1989. Mark A Brown. Doing as we ought: Towards a logic of simply dischargeable obligations. In

Deontic logic, agency and normative systems, pages 47–65. Springer, 1996a. Mark A Brown. A logic of comparative obligation. Studia Logica, 57(1):117–137, 1996b.

Jose Carmo and Mark A Brown. Deontic Logic, Agency and Normative Systems. Springer,

1996. José Carmo and Andrew JI Jones. Deontic logic and contrary-to-duties. In Handbook of

philosophical logic, pages 265–343. Springer, 2002. Hector-Neri Castaneda. The paradoxes of deontic logic: the simplest solution to all of them

in one fell swoop. In New studies in deontic logic, pages 37–85. Springer, 1981. Brian F Chellas. Conditional obligation. In Logical theory and semantic analysis, pages

23–33. Springer, 1974. Brian F Chellas. Modal logic: an introduction. Cambridge university press, 1980. Brian Farrell Chellas. The logical form of imperatives. Stanford University, 1969. Roderick M Chisholm. Contrary-to-duty imperatives and deontic logic. Analysis, 24(2):33–36,

1963a. Roderick M Chisholm. Supererogation and offence: A conceptual scheme for ethics. Ratio

(Misc.), 5(1), 1963b. Roderick M Chisholm. The ethics of requirement. American Philosophical Quarterly, 1(2):

147–153, 1964. Newton CA Da Costa and Walter A Carnielli. On paraconsistent deontic logic. Philosophia,

16(3):293–305, 1986. Sven Danielsson. Preference and obligation, studies in theelogic of ethics. PhD thesis,

Filosofiska Färeningen, 1968. Judith Wagner DeCew. Conditional obligation and counterfactuals. Journal of Philosophical

Logic, 10(1):55–72, 1981. Dag Elgesem. Action theory and modal logic. PhD thesis, Institut for filosofi, Det historisk-

filosofiske fakultetet, Universitetet i …, 1993. Dag Elgesem. The modal logic of agency. Nordic Journal of Philosophical Logic, 1997. Fred Feldman. Doing the best we can: An essay in informal deontic logic, volume 35. Springer

Science & Business Media, 1986. Jens Erik Fenstad, Ivan Timofeevich Frolov, and Risto Hilpinen. Logic, methodology and

philosophy of science VIII. Elsevier, 1989. Dagfinn Føllesdal and Risto Hilpinen. Deontic logic: An introduction. In Deontic logic: Intro-

ductory and systematic readings, pages 1–35. Springer, 1970. Dagfinn Føllesdal, Risto Hilpinen, and R HILPINEN. Deontic logic: Introductory and syste-

matic readings. d, 1971.

James William Forrester. Gentle murder, or the adverbial samaritan. The Journal of Philo-

sophy, 81(4):193–197, 1984. Dov Gabbay and John Woods. The handbook of the history of logic, vol. 7: Logic and the

modalities in the twentieth century. 2006. Dov M Gabbay and Franz Guenthner. Handbook of philosophical logic. 2002. Lou Goble. A logic of ”good, should”, and ”would”: Part ii. Journal of Philosophical Logic,

pages 253–276, 1990. Lou Goble. Murder most gentle: the paradox deepens. Philosophical Studies: An Internati-

onal Journal for Philosophy in the Analytic Tradition, 64(2):217–227, 1991. Lou Goble. Preference semantics for deontic logic part i—simple models. Logique et Analyse,

pages 383–418, 2003. Lou Goble. A logic for deontic dilemmas. Journal of Applied Logic, 3(3-4):461–483, 2005. Lou Goble. The blackwell guide to philosophical logic. Studia Logica, 84(1), 2006. Lou Goble and John-Jules Ch Meyer. Deontic Logic and Artificial Normative Systems: 8th

International Workshop on Deontic Logic in Computer Science, DEON 2006, Utrecht, The Netherlands, July 12-14, 2006, Proceedings, volume 4048. Springer, 2006. Holly S Goldman. Dated rightness and moral imperfection. The Philosophical Review, 85(4):

449–487, 1976. Christopher W Gowans. Moral dilemmas. Oxford University Press on Demand, 1987. Patricia S Greenspan. Conditional oughts and hypothetical imperatives. The Journal of

Philosophy, 72(10):259–276, 1975. Jörg Hansen. Problems and results for logics about imperatives. Journal of Applied logic, 2

(1):39–61, 2004. Jörg Hansen. Imperatives and Deontic Logic: On the Semantic Foundations of Deontic Logic.

PhD thesis, University of Leipzig., 2008. Bengt Hansson. An analysis of some deontic logics. Nous, pages 373–398, 1969. Sven Ove Hansson. Preference-based deontic logic (pdl). Journal of Philosophical Logic, 19

(1):75–93, 1990. Sven Ove Hansson. The structure of values and norms. Cambridge University Press, 2001. Ingemar Hedenius. Om rätt och moral, volume 5. Wahlström & Widstrand, 1963. Henning Herrestad and Christen Krogh. Obligations directed from bearers to counterparts.

In Proceedings of the 5th international conference on Artificial intelligence and law, pages 210–218, 1995.

Risto Hilpinen. On action and agency. In Logic, action and cognition, pages 3–27. Springer,

1997a. Risto Hilpinen. On states, actions, omissions and norms. In Contemporary Action Theory

Volume 1: Individual Action, pages 83–107. Springer, 1997b. Risto Hilpinen. Stig kanger on deontic logic. In Collected papers of Stig Kanger with essays

on his life and work, pages 131–149. Springer, 2001. Jaakko Hintikka. Some main problems of deontic logic. In Deontic logic: Introductory and

systematic readings, pages 59–104. Springer, 1970. Kaarlo Jaakko Juhani Hintikka. Quantifiers in deontic logic. Societas Scientiarum Fennica,

1957. Wesley Newcomb Hohfeld. Fundamental legal conceptions as applied in judicial reasoning:

and other legal essays. Yale University Press, 1923. Ghita Holmström-Hintikka, Sten Lindström, and Rysiek Sliwinski. Collected papers of Stig

Kanger with essays on his life and work, volume 303. Springer Science & Business Media, 2001. John F Horty. Moral dilemmas and nonmonotonic logic. Journal of philosophical logic, 23(1):

35–65, 1994. John F Horty. Agency and obligation. Synthese, 108(2):269–307, 1996. John F Horty. Agency and deontic logic. Oxford University Press, 2001. John F Horty. Reasoning with moral conflicts. Noûs, 37(4):557–605, 2003. Pörn Ingmar. The logic of power, 1970. Frank Jackson. On the semantics and logic of obligation. Mind, 94(374):177–195, 1985. Frank Jackson and JEJ Altham. Understanding the logic of obligation. Proceedings of the

Aristotelian Society, Supplementary Volumes, 62:255–283, 1988. Frank Jackson and Robert Pargetter. Oughts, options, and actualism. The Philosophical

Review, 95(2):233–255, 1986. Andrew JI Jones. Deontic logic and legal knowledge representation. Ratio Juris, 3(2):237–

244, 1990. Andrew JI Jones and Ingmar Pörn. Ideality, sub-ideality and deontic logic. Synthese, pages

275–290, 1985. Andrew JI Jones and Ingmar Pörn. ’ought’ and ’must’. Synthese, pages 89–93, 1986. Andrew JI Jones and Marek Sergot. A formal characterisation of institutionalised power. Logic

Journal of the IGPL, 4(3):427–443, 1996.

Andrew JI Jones, Marek Sergot, et al. On the characterisation of law and computer systems:

The normative systems perspective. Deontic logic in computer science: normative system specification, pages 275–307, 1993. Jørgen Jørgensen. Imperatives and logic. Erkenntnis, 7:288–296, 1937. Hans Kamp. Semantics versus pragmatics. In Formal semantics and pragmatics for natural

languages, pages 255–287. Springer, 1978. Hans Kamp. Free choice permission. In Meaning and the Dynamics of Interpretation, pages

169–184. Brill, 2013. Stig Kanger. New foundations for ethical theory. In Deontic logic: Introductory and systematic

readings, pages 36–58. Springer, 1970. Stig Kanger. Law and logic. Theoria, 38(3):105–132, 1972. Ruth M Kempson. Semantic theory. Cambridge University Press, 1977. Simo Knuuttila. The emergence of deontic logic in the fourteenth century. In New studies in

deontic logic, pages 225–248. Springer, 1981. Christen Krogh and Henning Herrestad. Getting personal some notes on the relationship

between personal and impersonal obligation. In Deontic logic, agency and normative sys- tems, pages 134–153. Springer, 1996. Dana Lemmon, Edward John Scott. The ”Lemmon Notes”: An Introduction to Modal Logic.

Basil Blackwell, 1977. Edward J Lemmon. On sentences verifiable by their use. Analysis, 22(4):86–89, 1962a. Edward John Lemmon. New foundations for lewis modal systems. The Journal of Symbolic

Logic, 22(2):176–186, 1957. Edward John Lemmon. Moral dilemmas. The philosophical review, 71(2):139–158, 1962b. David Lewis. Counterfactuals. Blackwell, 1973. David Lewis. Semantic analyses for dyadic deontic logic. In Logical theory and semantic

analysis, pages 1–14. Springer, 1974. Lars Lindahl. Position and change, dordrecht and boston: D, 1977. Lars Lindahl. Stig kanger’s theory of rights. In Collected papers of Stig Kanger with essays

on his life and work, pages 151–171. Springer, 2001. Eva Ejerhed Sten Lindström. Logic, action and cognition: Essays in philosophical logic. 1997. Barry Loewer and Marvin Belzer. Dyadic deontic detachment. Synthese, pages 295–318,

1983. Alessio Lomuscio and Donald Nute. Deontic Logic in Computer Science: 7th International

Workshop on Deontic Logic in Computer Science, DEON 2004, Madeira, Portugal, May 26-28, 2004. Proceedings, volume 3065. Springer, 2004. Benedikt Löwe, Wolfgang Malzkorn, and Thoralf Räsch. Foundations of the Formal Sciences

II: Applications of Mathematical Logic in Philosophy and Linguistics, volume 17. Springer Science & Business Media, 2003. David Makinson. Five faces of minimality. Studia Logica, 52(3):339–379, 1993. David Makinson and Leendert van der Torre. What is input/output logic? In Foundations of

the Formal Sciences II, pages 163–174. Springer, 2003. Ernst Mally. Grundgesetze des Sollens: Elemente der Logik des Willwns. Leuschner &

Lubensky, 1926. Ruth Barcan Marcus. Iterated deontic modalities. Mind, 75(300):580–582, 1966. Ruth Barcan Marcus. Moral dilemmas and consistency. The Journal of Philosophy, 77(3):

121–136, 1980. Ruth Barcan Marcus. More about moral dilemmas. 1996. Edwin D Mares. Andersonian deontic logic. Theoria, 58(1):1–2, 1992. Homer E Mason. Moral dilemmas and moral theory. Oxford University Press on Demand,

1996. P McNamara and H Prakken. On a fundamental problem of deontic logic. Norms, logics and

information systems: New studies in deontic logic and computer science, 49:29, 1999a. P McNamara and H Prakken. Moral preference, contrary-to-duty obligation and. Norms,

Logics and Information Systems: New Studies in Deontic Logic and Computer Science, 49:93, 1999b. Paul McNamara. Making room for going beyond the call. Mind, 105(419):415–450, 1996a. Paul McNamara. Must i do what i ought?(or will the least i can do do?). In Deontic logic,

agency and normative systems, pages 154–173. Springer, 1996b. Paul McNamara. Agency and deontic logic. Mind, 113(449):179–179, 2004a. Paul McNamara. Agential obligation as non-agential personal obligation plus agency. Journal

of Applied Logic, 2(1):117–152, 2004b. Paul McNamara. Deontic logic. In Handbook of the History of Logic, volume 7, pages 197–

288. Elsevier, 2006. Paul McNamara and Henry Prakken. Norms, Logics and Information systems: new studies

in deontic logic and computer science, volume 49. IOS press, 1999c. Alexius Meinong. On emotional presentation. Northwestern University Press, 1972.

Abraham Irving Melden. Essays in moral philosophy. University of Washington Press, 1958. John-Jules Ch Meyer and Roel J Wieringa. Deontic logic in computer science: normative

system specification. John Wiley & Sons, Inc., 1993. John-Jules Ch Meyer et al. A different approach to deontic logic: deontic logic viewed as a

variant of dynamic logic. Notre Dame J. Formal Log., 29(1):109–136, 1988. Alessio Moretti. The geometry of standard deontic logic. Logica Universalis, 3(1):19–57,

2009. Michael Morreau. Prima facie and seeming duties. Studia Logica, 57(1):47–71, 1996. Peter L Mott. On chisholm’s paradox. Journal of Philosophical Logic, 2(2):197–211, 1973. PH Nowell-Smith and EJ Lemmon. Escapism: the logical basis of ethics. Mind, 69(275):

289–300, 1960. D Nute. Defeasible deontic logic. synthese library (studies in epistemology, logic, methodo-

logy, and philosophy of science) 263. Springer, 10:978–94, 1997. Ingmar Pörn. Action Theory and Social Science. Springer Library, 1977. Ingmar Pörn. On the nature of a social order. In Studies in Logic and the Foundations of

Mathematics, volume 126, pages 553–567. Elsevier, 1989. Henry Prakken. Two approaches to the formalisation of defeasible deontic reasoning. Studia

Logica, 57(1):73–90, 1996. Henry Prakken and Marek Sergot. Contrary-to-duty obligations. Studia Logica, 57(1):91–115,

1996. Henry Prakken and Marek Sergot. Dyadic deontic logic and contrary-to-duty obligations. In

Defeasible deontic logic, pages 223–262. Springer, 1997. A N Prior. Escapism: The logical basis of ethics. In Essays in moral philosophy, pages

135–146. University of Washington Press, 1958. AN Prior. Formal logic, 1962. Arthur N Prior. The paradoxes of derived obligation. Mind, 63(249):64–65, 1954. Willard V Quine. The ways of paradox and other essays. Harvard Univ. Press, 1976. Nicholas Rescher. The logic of decision and action. University of Pittsburgh Press, 1956. Hilpinen Risto and L Goble. Deontic logic. The Blackwell Guide to Philosophical Logic

Blackwell, 2001. Alf Ross. Imperatives and logic. Theoria, 7, 1941. W D Ross. Foundations of ethics. 1939. Filipe Santos and José Carmo. Indirect action, influence and responsibility. In Deontic Logic,

Agency and Normative Systems, pages 194–215. Springer, 1996. Peter K Schotch and Raymond E Jennings. Non-kripkean deontic logic. In New studies in

deontic logic, pages 149–162. Springer, 1981. Krister Segerberg. A deontic logic of action. Studia logica, 41(2):269–282, 1982. Krister Segerberg. Delta logic and brown’s logic of ability. In Logic, Action and Cognition,

pages 29–45. Springer, 1997. Marek Sergot. Normative positions. Norms, logics and information systems, 49:289–308,

1999. Walter Sinnott-Armstrong. A solution to forrester’s paradox of gentle murder. The journal of

Philosophy, 82(3):162–168, 1985. Timothy Smiley. The logical basis of ethics. Acta Philosophica Fennica, 16:237–246, 1963. Tina Smith. Violation of norms. In Proceedings of the 4th international conference on Artificial

intelligence and law, pages 60–65, 1993. Tina Smith. Legal expert systems: discussion of theoretical assumptions. Faculty of Law.

University of Utrecht, 1994. Sören Stenlund. Logical theory and semantic analysis: essays dedicated to Stig Kanger on

his fiftieth birthday. Springer, 1974. Richmond H Thomason. Deontic logic as founded on tense logic. In New studies in deontic

logic, pages 165–176. Springer, 1981. James E Tomberlin. Contrary-to-duty imperatives and conditional obligation. Noûs, pages

357–375, 1981. Raimo Tuomela and Ghita Holmström-Hintikka. Contemporary action theory. Kluwer Acade-

mic, 1997. James O Urmson. Saints and heroes. In Essays in moral philosophy, pages 198–216. 1958. Leendert Van der Torre and Yao-Hua Tan. Two-phase deontic logic. Logique et Analyse,

pages 411–456, 2000. Leendert WN van der Torre and Yao-Hua Tan. The many faces of defeasibility in defeasible

deontic logic. In Defeasible deontic logic, pages 79–121. Springer, 1997. LWN van deTorre. Reasoning about obligations: defeasibility in preference-based deontic

logic. PhD thesis, Tinbergen Institute. Erasmus University Rotterdam, 1997. Jacobus Adrianus Van Eck. A system of temporally relative modal and deontic predicate logic

and its philosophical applications 2. Logique et analyse, 25(100):339–381, 1982. Bas C Van Fraassen. The logic of conditional obligation. In Exact Philosophy, pages 151–

172. Springer, 1973a. Bas C Van Fraassen. Values and the heart’s command. The Journal of Philosophy, 70(1):

5–19, 1973b. Georg Henrik Von Wright. Deontic logic. Mind, 60(237):1–15, 1951. Georg Henrik Von Wright. An essay in modal logic. Humanities Press, 1953. Georg Henrik von Wright. A note on deontic logic and derived obligation. Mind, 65(260):

507–509, 1956. Georg Henrik Von Wright. Norm and action: a logical enquiry. Humanities Press, 1963. Georg Henrik Von Wright. An essay in deontic logic and the general theory of action. North

Holland Publishing Company, 1968. Georg Henrik Von Wright. A new system of deontic logic. In Deontic Logic: Introductory and

Systematic Readings, pages 173–182. Springer, 1971. Peter Vranas. In defense of imperative inference. Journal of Philosophical Logic, 39(1):

59–71, 2010. Peter BM Vranas. New foundations for imperative logic i: Logical connectives, consistency,

and quantifiers. Noûs, 42(4):529–572, 2008. Sinnott-Armstrong Walter. Moral Dilemmas. Blackwell, Oxford, 1988. BAO Williams and WF Atkinson. Ethical consistency. In Aristotelian Society Supplementary

Volume, volume 39, 1965.
