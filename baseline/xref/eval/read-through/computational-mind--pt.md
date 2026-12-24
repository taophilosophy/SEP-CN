# 通读单（pt）：computational-mind

- 条目：`pt-sif-ufpel-15522402__computational-mind`｜版次：**Spring 2020**｜译者：Jessica Nunes Vergara
- 出版：Série Investigação Filosófica — Série Investigação Filosófica - Textos Selecionados de Filosofia da Cognição (Philosophical Research Series - Selected Texts on the Philosophy of Cognition), 2022；pp. 42–111｜段数：443｜法：全篇逐段读，判 ok / query，问题入 issues TSV

### computational-mind#pt.p001
**文**：(II) A Teoria Computacional da Mente*

### computational-mind#pt.p002
**文**：Uma máquina poderia pensar? Poderia a própria mente ser uma máquina pensante? A revolução computacional transformou a discussão dessas questões, oferecendo nossas melhores candidatas até agora para máquinas que emulam raciocínio, tomada de decisão, resolução de problemas, percepção, compreensão linguística e outros processos mentais. Avanços em computação levantam a hipótese de que a mente é um sistema computacional, uma concepção conhecida como a teoria computacional da mente (TCM). Computacionalistas são pesquisadores que endossam a TCM, ao menos quanto a certos processos mentais importantes. A TCM desempenhou um papel central nas ciências cognitivas durante as décadas de 1960 e 1970. Por muitos anos, desfrutou de caráter ortodoxo. Mais recentemente,

### computational-mind#pt.p003
**文**：* RESCORLA, M. The Computational Theory of Mind. In: ZALTA, E. N. (ed.). Stanford Encyclopedia of Philosophy. Spring Edition. Stanford, CA: The Metaphysics Research Lab, 2020. Disponível em: https://plato.stanford.edu/archives/spr2020/entries/ computational-mind/. Acesso em: 10 out. 2021. The following is the translation of the entry on The Computational Theory of Mind by Michael Rescorla, in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at https://plato.stanford.edu/archives/spr2020/ entries/computational-mind/. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. The current version is located at https://plato.stanford.edu/entries/computational-mind/. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

### computational-mind#pt.p004
**文**：tem sido pressionada por vários paradigmas rivais. Uma tarefa essencial enfrentada pelos computacionalistas é a de explicar o que se pretende dizer quando se diz que a mente “computa”. Uma segunda tarefa é a de defender que a mente “computa” em um sentido relevante do termo. Uma terceira tarefa é a de elucidar como as descrições computacionais se relacionam com outros tipos comuns de descrições, especialmente descrições neurofisiológicas (as quais utilizam propriedades neurofisiológicas do corpo ou do cérebro do organismo) e descrições intencionais (as quais utilizam propriedades representacionais dos estados mentais).

### computational-mind#pt.p005
**文**：1. Máquinas de Turing

### computational-mind#pt.p006
**文**：As noções intuitivas de computação e algoritmo são centrais à matemática. Grosso modo, um algoritmo é um procedimento passo a passo explícito para responder alguma questão ou solucionar algum problema. Um algoritmo provê instruções mecânicas de rotina prescrevendo como proceder a cada passo. Obedecer às instruções não requer qualquer habilidade especial ou criatividade. Por exemplo, os algoritmos familiares ensinados nos primeiros anos do ensino fundamental descrevem como computar a adição, a multiplicação e a divisão. Até o início do século XX, os matemáticos se apoiavam em noções informais de computação e algoritmo sem nenhuma tentativa de realizar qualquer coisa próxima a uma análise formal. Progressos nas fundamentações da matemática eventualmente impeliram lógicos a buscar um tratamento mais sistemático. O artigo divisor de águas de Alan Turing (1936), On Computable Numbers, With an Application to the Entscheidungsproblem4 ofereceu a análise que se mostrou mais influente.

### computational-mind#pt.p007
**文**：Uma máquina de Turing é um modelo abstrato de um dispositivo computacional ideal com tempo e espaço de armazenamento ilimitados à sua disposição. O dispositivo manipula símbolos, da mesma forma que um agente humano que computa manipulando riscos de lápis num papel durante uma computação aritmética. Turing diz muito pouco sobre a natureza dos símbolos. Ele assume que símbolos primitivos são retirados de um alfabeto finito. Ele também assume que símbolos podem ser inscritos e apagados nos “locais de memória”. O modelo de Turing trabalha da seguinte forma:

### computational-mind#pt.p008
**文**：4 N.T.: “Dos números computáveis, com uma aplicação ao Problema da Decisão”.

### computational-mind#pt.p009
**文**：● Há locais de memória infinitos, arranjados numa estrutura linear. Metaforicamente, esses locais de memória são “células” numa “fita de papel” infinitamente longa. Colocando de uma forma mais literal, os locais de memória podem ser realizados fisicamente em diferentes mídias (por exemplo, chips de silício). ● Há um processador central, o qual pode acessar um local de memória por vez. Metaforicamente, o processador central é um escâner (scanner) que se move ao longo da fita de papel de “célula” em “célula”, uma por vez. ● O processador central pode entrar em finitamente muitos estados de máquina (machine states). ● O processador central pode executar quatro operações elementares: escrever um símbolo num local de memória; apagar um símbolo de um local de memória; acessar o próximo local de memória no arranjo linear (“mover-se para a direita da fita”); acessar o local de memória anterior no arranjo linear (“mover-se para a esquerda na fita”). ● Qual operação elementar o processador central executa depende inteiramente de dois fatos: qual símbolo está atualmente inscrito no local de memória atual e o estado de máquina atual do próprio escâner. ● Uma tabela de máquina dita qual operação elementar o processador executa, dado o seu estado de máquina atual e o símbolo que está atualmente acessando. A tabela de máquina também dita como o estado de máquina do processador central muda dados estes mesmos fatores. Desse modo, a tabela de máquina engloba um conjunto finito de instruções mecânicas de rotina governando a computação.

### computational-mind#pt.p010
**文**：Turing traduz essa descrição informal para um modelo matemático rigoroso. Para mais detalhes, consulte o verbete da SEP Turing machine.

### computational-mind#pt.p011
**文**：Turing inspira sua abordagem na reflexão sobre agentes humanos ideais. Mencionando limites finitários de nosso aparato perceptual e cognitivo, ele argumenta

### computational-mind#pt.p012
**文**：que qualquer algoritmo simbólico executado por um humano pode ser replicado por uma máquina de Turing adequada. Ele conclui que o formalismo da máquina de Turing, apesar de sua simplicidade extrema, é poderoso o suficiente para capturar todos os procedimentos mecânicos sobre configurações simbólicas humanamente executáveis. Quase a totalidade de seus interlocutores subsequentes concordaram com ele.

### computational-mind#pt.p013
**文**：A computação de Turing é frequentemente descrita como digital em oposição à analógica. O que isso significa não é sempre tão claro, mas a ideia básica da descrição digital é normalmente a de que a computação opera sobre configurações discretas. Comparativamente, muitos algoritmos historicamente importantes operam sobre configurações que variam de forma contínua. Por exemplo, a geometria euclidiana dá um papel enorme para construções de régua e compasso, as quais manipulam formas geométricas. Para cada forma, pode-se encontrar outra que difere dela em uma pequena extensão arbitrariamente estipulada. Configurações simbólicas manipuladas por uma máquina de Turing não se diferem por pequenas extensões estipuladas arbitrariamente. Máquinas de Turing operam sobre cadeias de elementos discretos (dígitos) retirados de um alfabeto finito. Uma controvérsia recorrente diz respeito a se o paradigma digital é satisfatoriamente adequado para modelar a atividade mental ou se um paradigma analógico seria mais adequado (MACLENNAN, 2012; PICCINI; BAHAR, 2013)

### computational-mind#pt.p014
**文**：Além de introduzir as máquinas de Turing, Turing (1936) provou inúmeros resultados matemáticos seminais as envolvendo. Em particular, ele provou a existência de uma máquina de Turing universal (MTU). Grosso modo, uma MTU é uma máquina de Turing que pode mimetizar qualquer outra máquina de Turing. Mune-se a MTU com uma entrada simbólica que codifica a tabela da máquina de Turing M. A MTU replica o comportamento de M, executando instruções prescritas pela tabela de máquina de M. Nesse sentido, a MTU é um computador programável de uso geral. Numa primeira aproximação, todos os computadores pessoais são de uso geral: eles podem mimetizar qualquer máquina de Turing, quando adequadamente programados. A principal ressalva é a de que computadores físicos têm memória finita, enquanto a máquina de Turing tem memória ilimitada. Mais precisamente, então, um computador pessoal pode mimetizar qualquer máquina de Turing até que seu suprimento limitado de memória seja exaurido.

### computational-mind#pt.p015
**文**：A discussão de Turing ajudou a estabelecer as bases da ciência da computação, a qual objetiva desenhar, construir e compreender sistemas computacionais. Como nós sabemos, cientistas da computação podem hoje construir máquinas computacionais extremamente sofisticadas. Todas essas máquinas implementam

### computational-mind#pt.p016
**文**：algo parecido com a computação de Turing, embora nos detalhes se diferenciem do modelo simplificado de Turing.

### computational-mind#pt.p017
**文**：2. Inteligência artificial

### computational-mind#pt.p018
**文**：O rápido progresso na ciência da computação incitou muitos, incluindo Turing, a se perguntar se poderíamos construir um computador capaz de pensar. A Inteligência Artificial (IA) visa construir “maquinarias pensantes”. Mais precisamente, visa construir máquinas computacionais que executam tarefas mentais essenciais, tais como raciocínio, tomada de decisão, resolução de problemas e assim por diante. Durante as décadas de 1950 e 1960, esse objetivo passou a parecer cada vez mais realista (HAUGELAND, 1985).

### computational-mind#pt.p019
**文**：Estudos iniciais em IA enfatizavam a lógica. Os pesquisadores visavam “mecanizar” o raciocínio dedutivo. Um exemplo famoso foi o programa de computador Logic Theorist (NEWELL; SIMON, 1956, o qual provou 38 dos primeiros 52 teoremas do Principia Mathematica (WHITEHEAD; RUSSELL, 1925). Em um dos casos, encontrou uma prova mais simples que a do Principia.

### computational-mind#pt.p020
**文**：Sucesso inicial desse tipo estimulou um interesse imenso dentro e fora da academia. Muitos pesquisadores previram que em poucos anos existiriam máquinas inteligentes. Obviamente, essas previsões não se realizaram. Robôs inteligentes ainda não caminham entre nós. Mesmo processos mentais de nível relativamente baixo, tais como a percepção, excedem de longe as capacidades dos atuais programas de computador. Quando as previsões confiantes acerca de máquinas pensantes se provaram otimistas demais, muitos observadores perderam o interesse ou concluíram que a IA era uma missão tola. No entanto, as décadas têm testemunhado um progresso gradual. Um sucesso impressionante foi o Deep Blue, da IBM, que derrotou o campeão de xadrez Gary Kasparov em 1997. Outro grande sucesso foi o carro sem motorista, Stanley (THRUN; MONTEMERLO; DAHLKAMP et al., 2006), que completou um percurso de 132 milhas no Deserto de Mojave, vencendo o Grande Desafio da Defense Advanced Research Projects Agency (DARPA)5 em 2005. Uma história de sucesso com menos holofotes é a grande melhoria nos

### computational-mind#pt.p021
**文**：5 N.T.: Agência de Projetos de Pesquisa Avançada de Defesa.

### computational-mind#pt.p022
**文**：algoritmos de reconhecimento de voz.

### computational-mind#pt.p023
**文**：Um problema que atrapalhou o trabalho inicial em IA foi a incerteza. Quase todo raciocínio e tomada de decisão opera sob condições de incerteza. Por exemplo, você pode precisar decidir se irá a um piquenique mesmo estando incerto acerca de se irá chover. A teoria bayesiana da decisão é o modelo matemático padrão para inferência e tomada de decisão realizados sob incerteza. A incerteza é codificada em termos de probabilidade. Regras precisas ditam como atualizar as probabilidades à luz de novas evidências e como selecionar ações à luz das probabilidades e utilidades. (Veja os verbetes da SEP “Bayes’s theorem” e “normative theories of rational choice: expected utility” para mais detalhes.) Nas décadas de 1980 e 1990, desenvolvimentos tecnológicos e conceituais possibilitaram programas de computador eficientes que implementaram, ou se aproximaram de implementar, a inferência bayesiana em cenários realistas. Seguiu-se uma explosão de IA Bayesiana (THRUN; BURGARD; FOX, 2006), incluindo os avanços anteriormente mencionados acerca do reconhecimento de fala e de veículos sem motorista. Algoritmos tratáveis que lidam com a incerteza são uma grande conquista da IA contemporânea (MURPHY, 2012) e, possivelmente, um prenúncio de um progresso futuro ainda mais impressionante. Alguns filósofos insistem que computadores, não importa o quão sofisticados se tornem, irão, na melhor das hipóteses, mimetizar o pensamento, mas não o replicar. Em uma simulação meteorológica feita em computador não chove realmente. Uma simulação de um voo feita em computador não voa realmente. Mesmo que um sistema computacional pudesse simular uma atividade mental, por que pensar que seria um caso genuíno de um evento desse tipo?

### computational-mind#pt.p024
**文**：Turing (1950) antecipou essas preocupações e tentou neutralizá-las. Ele propôs um cenário, agora conhecido como o Teste de Turing, no qual se avalia se um interlocutor oculto é um computador ou um humano. Um computador passa no teste de Turing se não se puder estabelecer que ele é um computador. Turing propôs que abandonássemos a pergunta “um computador pode pensar?” uma vez que seria desanimadoramente vaga, substituindo-a por “um computador poderia passar no teste de Turing?”. A discussão proposta por Turing recebeu uma atenção considerável, provando-se especialmente influente dentro do campo de IA. Ned Block (1981) ofereceu uma crítica influente. Ele argumentou que algumas máquinas possíveis passariam no teste de Turing mesmo que essas máquinas não chegassem perto de possuir pensamentos ou inteligência genuínos. Veja o verbete da SEP, , para uma discussão da objeção de Block e outros problemas que circundam o Teste de Turing.

### computational-mind#pt.p025
**文**：Mais sobre IA pode ser encontrado no verbete , na SEP. Para mais detalhes, confira Russell e Norvig (2010).

### computational-mind#pt.p026
**文**：3. A teoria clássica computacional da mente

### computational-mind#pt.p027
**文**：Warren McCulloch e Walter Pitts (1943) foram os primeiros a sugerir que algo que parecesse uma máquina de Turing talvez fosse um bom modelo para a mente. Na década de 1960, a computação de Turing tornou-se central para a iniciativa interdisciplinar que estava emergindo, as ciências cognitivas, a qual estuda a mente a partir da psicologia, da ciência da computação (especialmente IA), da linguística, da filosofia, da economia (especialmente da teoria dos jogos (game theory) e da economia comportamental (behavioral economics)), da antropologia e da neurociência. O nome “teoria clássica computacional da mente” (a qual abreviaremos como TCCM) é hoje relativamente padrão. De acordo com a TCCM, a mente é um sistema computacional similar em pontos importantes a uma máquina de Turing e processos mentais centrais (por exemplo, raciocínio, tomada de decisão e resolução de problemas) são computações similares em pontos importantes a computações executadas por uma máquina de Turing. Essas formulações são imprecisas. A TCCM é melhor compreendida como uma família de concepções, ao invés de uma concepção unitária e bem definida6 .

### computational-mind#pt.p028
**文**：É comum descrever a TCCM como incorporando a “metáfora do computador”. Essa descrição é duplamente enganosa.

### computational-mind#pt.p029
**文**：Primeiramente, a TCCM é melhor formulada como descrevendo a mente como um “sistema que computa” ou como um “sistema computacional” ao invés de como um “computador”. Como David Chalmers (2011) apontou, descrever um sistema como um “computador” sugere fortemente que o sistema é programável.

### computational-mind#pt.p030
**文**：6 O rótulo “clássico” é, por vezes, tido como incluindo doutrinas adicionais, para além da tese central segundo a qual a atividade mental é computação ao estilo Turing: por exemplo, que a computação mental manipula símbolos com conteúdo representacional ou que a computação mental manipula representações mentais com estrutura de constituintes de estilo parte/todo ou, ainda, que a computação mental instancia algo como a arquitetura de Von Neumann para computadores digitais. Note, também, que a abreviação “TCCM” é, às vezes, utilizada como sigla para a teoria computacional conexionista da mente.

### computational-mind#pt.p031
**文**：Como Chalmers também apontou, não se está obrigado a alegar que a mente é programável simplesmente porque se entende a mente como um sistema computacional ao estilo Turing. (A maioria das máquinas de Turing não são programáveis). Portanto, a expressão “metáfora do computador” fortemente sugere um compromisso teórico que não é essencial à TCCM. O ponto aqui não é meramente terminológico. Críticos da TCCM geralmente objetam argumentando que a mente não é um computador programável de uso geral (CHURCHLAND; KOCH; SEJNOWSKI, 1990). Uma vez que os computacionalistas clássicos não precisam alegar (e normalmente não alegam) que a mente é um computador programável de uso geral, a objeção é mal direcionada.

### computational-mind#pt.p032
**文**：Em segundo lugar, a TCCM não foi pensada para ser metafórica. A TCCM não defende simplesmente que a mente é como um sistema que computa. A TCCM defende que a mente é literalmente um sistema que computa. Obviamente, os sistemas artificiais de computação mais familiares são feitos de chips de silício ou materiais semelhantes, enquanto o corpo humano é feito de carne e sangue. Mas a TCCM defende que essa diferença esconde uma similaridade mais fundamental, a qual podemos capturar por meio de um modelo computacional ao estilo Turing. Ao oferecer tal modelo, nós prescindimos dos detalhes físicos. Nós alcançamos uma descrição computacional abstrata que poderia ser fisicamente implementada em diversos meios (por exemplo, por meio de chips de silício, ou de neurônios, ou de roldanas e alavancas). A TCCM defende que um modelo computacional abstrato adequado oferece uma descrição literalmente correta dos processos mentais essenciais.

### computational-mind#pt.p033
**文**：É comum resumir a TCCM com o slogan “a mente é uma máquina de Turing”. Esse slogan é também um tanto enganosa, pois ninguém considera o formalismo preciso de Turing como um modelo plausível de atividade mental. O formalismo parece restritivo demais por muitos motivos:

### computational-mind#pt.p034
**文**：● As máquinas de Turing executam computação simbólica pura. As entradas (inputs) e as saídas (outputs) são símbolos inscritos nos locais de memória. A mente, por contraste, recebe entradas sensórias (por exemplo, estímulos retinais) e produz saídas motoras (por exemplo, ativações musculares). Uma teoria completa precisa descrever como a computação mental interage com as entradas sensórias e as saídas motoras. ● Uma máquina de Turing tem capacidade infinita de memória discreta. Sistemas biológicos ordinários têm

### computational-mind#pt.p035
**文**：capacidade finita de memória. Um modelo psicológico plausível deve substituir a disponibilidade infinita de memória por uma disponibilidade de memória que seja grande, mas finita. ● Computadores modernos têm memória de acesso aleatório: locais de memória endereçáveis que o processador central pode acessar diretamente. Memórias de máquinas de Turing não são endereçáveis. O processador central pode acessar um local apenas acessando sequencialmente os locais intermediários. A computação sem memória endereçável é irremediavelmente ineficiente. Por essa razão, C. R. Gallistel e Adam King (2009) argumentam que a memória endereçável fornece um melhor modelo da mente do que a memória não endereçável. ● Uma máquina de Turing tem um processador central que opera de forma seriada, executando uma instrução por vez. Outros formalismos computacionais flexibilizam essa presunção, permitindo várias unidades de processamento que operam em paralelo. Computacionalistas clássicos podem aceitar computações paralelas (FODOR; PYLYSHYN, 1988; GALLISTEL; KING, 2009, p. 174). Veja Gandy (1980) e Sieg (2009) para tratamentos matemáticos gerais que abrangem tanto a computação serial quanto a paralela. ● A computação de Turing é determinística: o estado total computacional determina o estado computacional subsequente. Pode-se, ao invés, permitir computações estocásticas. Em um modelo estocástico, o estado atual não determina um estado posterior único. Em vez disso, existe uma certa probabilidade de que a máquina fará a transição de um estado para outro.

### computational-mind#pt.p036
**文**：A TCCM alega que a atividade mental é “computação ao estilo Turing”, permitindo esses e outros distanciamentos do formalismo do próprio Turing.

### computational-mind#pt.p037
**文**：3.1 Funcionalismo de máquina

### computational-mind#pt.p038
**文**：Hilary Putnam (1967) introduziu a TCCM na filosofia. Ele contrastou sua posição com o behaviorismo lógico e com a teoria tipo-identidade (type-identity theory). Cada teoria pretende revelar a natureza dos estados mentais, incluindo as atitudes proposicionais (por exemplo, crenças), as sensações (por exemplo, dores) e as emoções (por exemplo, medo). De acordo com o behaviorismo lógico, estados mentais são disposições comportamentais. De acordo com a teoria tipo-identidade, estados mentais são estados cerebrais. Putnam avançou uma visão funcionalista alternativa, para a qual estados mentais são estados funcionais. De acordo com o funcionalismo, um sistema tem uma mente quando o sistema tem uma organização funcional adequada. Estados mentais são estados que desempenham papeis apropriados na organização funcional do sistema. Cada estado mental é individuado por suas interações com entradas sensórias, saídas motoras e outros estados mentais.

### computational-mind#pt.p039
**文**：O funcionalismo oferece vantagens significativas sobre o behaviorismo lógico e a teoria tipo-identidade:

### computational-mind#pt.p040
**文**：● Behavioristas querem associar cada estado mental com um padrão de comportamento característico - uma tarefa desanimadora, pois estados mentais individuais comumente não têm efeitos comportamentais característicos. O comportamento quase sempre resulta de estados mentais distintos operando conjuntamente (por exemplo, uma crença e um desejo). O funcionalismo evita essa dificuldade ao individuar estados mentais por meio de relações características não apenas entre as entradas sensórias e o comportamento, mas também entre estados mentais eles mesmos. ● Teóricos de tipo-identidade querem associar cada estado mental a uma característica física ou um estado neurofisiológico. Putnam coloca esse projeto em dúvida ao argumentar que estados mentais são multiplamente realizáveis: o mesmo estado mental pode ser realizado por sistemas físicos diversos, incluindo não apenas criaturas terrestres, mas também criaturas hipotéticas (por exemplo, um marciano à base de silício). O funcionalismo é confeccionado

### computational-mind#pt.p041
**文**：sob medida para acomodar a múltipla realizabilidade (multiple realizability). De acordo com o funcionalismo, o que importa para a mentalidade é um padrão de organização, o qual pode ser fisicamente implementado de muitas maneiras distintas. Veja o verbete da SEP, multiple realizability, para mais discussões a respeito desse argumento.

### computational-mind#pt.p042
**文**：Putnam defende um ramo do funcionalismo hoje chamado de funcionalismo de máquina. Ele enfatiza autômatos probabilísticos, os quais são similares às máquinas de Turing, exceto que as transições entre estados computacionais são estocásticas. Ele propõe que a atividade mental implementa um autômato probabilístico e que estados mentais particulares são estados de máquina do processador central desse autômato. A tabela de máquina especifica a organização funcional apropriada e também especifica o papel que os estados mentais individuais desempenham dentro dessa organização funcional. Desse modo, Putnam combina o funcionalismo com a TCCM.

### computational-mind#pt.p043
**文**：O funcionalismo de máquina enfrenta muitos problemas. Um problema, enfatizado por Ned Block e Jerry Fodor (1972), diz respeito à produtividade do pensamento. Um humano normal pode entreter uma potencial infinidade de proposições. O funcionalismo de máquina identifica estados mentais com estados de máquina de um autômato probabilístico. Já que há apenas uma quantidade finita de estados de máquina, não há estados de máquina suficientes para parear um a um com os possíveis estados mentais de um ser humano normal. Obviamente, um humano real sempre entreterá apenas uma quantidade finita de proposições. No entanto, Block e Fodor afirmam que essa limitação reflete limites de memória e tempo de vida, ao invés de (digamos) alguma lei psicológica que restringe a classe das proposições possíveis de serem entretidas por humanos. Um autômato probabilístico é dotado de tempo e capacidade de memória infinitos, e ainda assim tem apenas uma quantidade finita de estados de máquina. Aparentemente, então, o funcionalismo de máquina atribui mal os limites finitários à cognição humana.

### computational-mind#pt.p044
**文**：Outro problema para o funcionalismo de máquina, também enfatizado por Block e Fodor (1972), diz respeito à sistematicidade do pensamento. Uma habilidade de entreter uma proposição se correlaciona com uma habilidade de pensar outras proposições. Por exemplo, alguém que pode entreter o pensamento de que João ama Maria também pode entreter o pensamento de que Maria ama

### computational-mind#pt.p045
**文**：João. Portanto, parece haver relações sistemáticas entre estados mentais. Uma boa teoria deveria refletir essas relações sistemáticas. No entanto, o funcionalismo de máquina identifica estados mentais com estados de máquina não estruturados, os quais carecem das requisitadas relações sistemáticas com os demais. Por essa razão, o funcionalismo de máquina não explica a sistematicidade. Em resposta a essa objeção, funcionalistas de máquina podem negar que eles sejam obrigados a explicar a sistematicidade. Ainda assim, a objeção sugere que o funcionalismo de máquina negligencia características essenciais da mentalidade humana. Uma teoria melhor explicaria essas características a partir de princípios.

### computational-mind#pt.p046
**文**：Embora as objeções da produtividade e da sistematicidade ao funcionalismo de máquina possam não ser decisivas, elas fornecem um forte ímpeto para buscar uma versão melhorada da TCCM. Veja Block (1978) para problemas adicionais enfrentados pelo funcionalismo de máquina e pelo funcionalismo em geral.

### computational-mind#pt.p047
**文**：3.2 A teoria representacional da mente

### computational-mind#pt.p048
**文**：Fodor (1975, 1981, 1987, 1990, 1994, 2008) defende uma versão da TCCM que acomoda a sistematicidade e a produtividade de forma muito mais satisfatória. Ele desloca a atenção para os símbolos manipulados durante a computação ao estilo Turing.

### computational-mind#pt.p049
**文**：Uma visão antiga, que remonta até, pelo menos, a Summa Logicae7 de Guilherme de Ockham, sustenta que o pensamento ocorre em uma linguagem do pensamento (algumas vezes chamada de mentalês [Mentalese]). Fodor revive essa visão. Ele postula um sistema de representações mentais, incluindo tanto representações primitivas quanto representações complexas formadas de representações primitivas. Por exemplo, as palavras primitivas em mentalês João, Maria e ama podem ser combinadas para formar a frase complexa em mentalês João ama Maria. O mentalês é composicional: o significado de uma expressão complexa em mentalês é uma função dos significados das suas partes e do modo como essas partes são combinadas. Atitudes proposicionais são relações com símbolos em mentalês. Fodor chama essa visão de a teoria representacional da mente (TRM). Combinando a TRM com a TCCM, ele argumenta que a atividade mental envolve computação

### computational-mind#pt.p050
**文**：7 N.T.: Suma de Lógica.

### computational-mind#pt.p051
**文**：ao estilo Turing sobre a linguagem do pensamento. A computação mental armazena símbolos em mentalês em locais de memória, manipulando esses símbolos de acordo com regras mecânicas.

### computational-mind#pt.p052
**文**：Uma das principais virtudes da TRM é a rapidez com que acomoda a produtividade e a sistematicidade:

### computational-mind#pt.p053
**文**：Produtividade: a TRM postula um conjunto finito de expressões em mentalês, combináveis em potencialmente infinitas expressões complexas em mentalês. Uma pensante com acesso ao vocabulário mentalês primitivo e aos dispositivos de composição do mentalês tem o potencial para entreter uma quantidade infinita de expressões em mentalês. Ela, então, tem o potencial para instanciar uma quantidade infinita de atitudes proposicionais (desconsiderando os limites de tempo e memória).

### computational-mind#pt.p054
**文**：Sistematicidade: de acordo com a TRM, há relações sistemáticas entre as atitudes proposicionais que uma pensante pode entreter. Por exemplo, suponha que eu posso pensar que João ama Maria. De acordo com a TRM, esse meu pensar envolve que eu esteja em uma relação R com uma frase em mentalês João ama Maria, composta das palavras em mentalês João, ama e Maria combinadas do modo certo. Se em tenho essa capacidade, então eu também tenho a capacidade de estar em uma relação R com a frase em mentalês distinta Maria ama João, e, assim, estar pensando que Maria ama João. Portanto, a capacidade de pensar que João ama Maria é sistematicamente relacionada com a capacidade de pensar que Maria ama João.

### computational-mind#pt.p055
**文**：Ao tratar as atitudes proposicionais como relações com símbolos mentais complexos, a TRM explica tanto a produtividade quanto a sistematicidade.

### computational-mind#pt.p056
**文**：A TCCM+TRM difere do funcionalismo de máquina em vários outros pontos. Primeiramente, o funcionalismo de máquina é uma teoria sobre estados mentais em geral, enquanto a TRM é uma teoria apenas acerca de atitudes proposicionais. Em segundo lugar, proponentes da TCCM+TRM não precisam dizer que atitudes proposicionais são funcionalmente individuadas. Como aponta Fodor (2000, p. 105), precisamos distinguir o computacionalismo (processos mentais são computacionais) do funcionalismo (estados mentais são estados funcionais). O funcionalismo de máquina endossa ambas as teses. A TCCM+TRM endossa apenas a primeira. Infelizmente, muitos filósofos ainda presumem erroneamente que o computacionalismo implica uma abordagem funcionalista sobre as atitudes proposicionais (vide PICCININI, 2004).

### computational-mind#pt.p057
**文**：Discussões filosóficas sobre a TRM tendem a focar, majoritariamente, em pensamento humano de alto nível, especialmente crenças e desejos. No entanto, a TCCM+TRM é aplicável a um conjunto mais amplo de estados e processos

### computational-mind#pt.p058
**文**：mentais. Muitos cientistas cognitivos a aplicam a animais não humanos. Por exemplo, Gallistel e King (2009) a aplicam a certos fenômenos de invertebrados (por exemplo, navegação de abelhas). Mesmo quando se restringe a análise a humanos, pode- se aplicar a TCCM+TRM a processamentos subpessoais. Fodor (1983) argumenta que a percepção envolve um “módulo” subpessoal que converte entradas retinais em símbolos em mentalês e então executa computação sobre esses símbolos. Portanto, falar sobre uma linguagem do pensamento é potencialmente enganoso, já que isso sugere uma inexistente restrição a atividades mentais de alto nível.

### computational-mind#pt.p059
**文**：Também potencialmente enganosa é a descrição do mentalês como uma linguagem, o que sugere que todos os símbolos mentalês se assemelham a expressões em linguagem natural. Muitos filósofos, incluído Fodor, aparentam endossar essa posição às vezes. No entanto, há formatos não proposicionais possíveis para os símbolos do mentalês. Proponentes da TCCM+TRM podem adotar uma linha pluralista, permitindo que a computação mental opere sobre itens semelhantes a imagens, mapas, diagramas, ou outras representações não proposicionais (JOHNSON-LAIRD, 2004, p. 187; MCDERMOTT, 2001, p. 69; PINKER, 2005, p. 7; SLOMAN, 1978, p. 144-176). A linha pluralista parece especialmente plausível quando aplicada a processos subpessoais (tais como a percepção) e a animais não humanos. Michael Rescorla (2009a; 2009b) analisa pesquisas sobre mapas cognitivos (TOLMAN, 1948; O’KEEFE; NADEL, 1978; GALLISTEL, 1990), sugerindo que alguns animais podem navegar pelo ambiente ao executar computações sobre representações mentais mais semelhantes a mapas do que a frases. Elisabeth Camp (2009), citando pesquisas sobre interações sociais de babuínos (CHENEY; SEYFARTH, 2007), argumenta que babuínos podem codificar relações de dominância social por meio de representações que não são frasais nem estruturadas em formato de árvore.

### computational-mind#pt.p060
**文**：A TCCM+TRM é esquemática. Para preencher o esquema, deve-se prover modelos computacionais detalhados dos processos mentais específicos. Um modelo completo irá:

### computational-mind#pt.p061
**文**：● descrever os símbolos em mentalês manipulados pelo processo; ● isolar operações elementares que manipulam os símbolos (por exemplo, inscrever um símbolo em um local de memória); e ● delinear regras mecânicas que governam a aplicação das operações elementares.

### computational-mind#pt.p062
**文**：Ao prover um modelo computacional detalhado, decompomos um processo mental complexo em uma série de operações elementares governadas por instruções de rotina precisas.

### computational-mind#pt.p063
**文**：A TCCM+TRM permanece neutra com respeito ao debate tradicional entre o fisicismo e o dualismo de substância. Um modelo ao estilo Turing opera em um nível muito abstrato, sem dizer se as computações mentais são implementadas em coisas físicas ou em coisas como uma alma nos moldes cartesianos (BLOCK, 1983, p. 522). Na prática, todos os proponentes da TCCM+TRM abraçam um modelo fisicista amplo. Eles defendem que computações mentais são implementadas não por coisas como almas, mas, sim, pelo cérebro. Nessa visão, símbolos em mentalês são realizados por estados neurais e operações sobre símbolos em mentalês são realizadas por processos neurais. Em última análise, proponentes fisicistas da TCCM+TRM precisam produzir teorias empíricas amplamente confirmadas que expliquem como exatamente a atividade neural implementa uma computação ao estilo Turing. Como Gallistel e King (2009) enfatizam, atualmente não temos tais teorias, confira, no entanto, Zylberberg, Dehaene, Roelfsema e Sigman (2011) para algumas especulações.

### computational-mind#pt.p064
**文**：Fodor (1975) desenvolve a TCCM+TRM como uma base para as ciências cognitivas. Ele discute fenômenos mentais tais como tomada de decisão, percepção e processamento de linguagem. Em cada caso, ele sustenta, as nossas melhores teorias científicas postulam computação ao estilo Turing sobre representações mentais. De fato, ele argumenta que nossas únicas teorias viáveis têm essa forma. Ele conclui que a TCCM+TRM é a única opção disponível. Muitos cientistas cognitivos argumentam nessa mesma linha. C. R. Gallistel e Adam King (2009), Philip Johnson- Laird (1988), Allen Newell e Herbert Simon (1976) e Zenon Pylyshyn (1984), todos tomam a computação ao estilo Turing sobre símbolos mentais como a melhor base para uma teorização científica a respeito da mente.

### computational-mind#pt.p065
**文**：4. Redes neurais

### computational-mind#pt.p066
**文**：Na década de 1980, o conexionismo emergiu como um rival proeminente ao computacionalismo clássico. Conexionistas inspiram-se na neurofisiologia ao invés de na lógica e na ciência da computação. Eles empregam modelos computacionais,

### computational-mind#pt.p067
**文**：redes neurais, que diferem significativamente dos modelos ao estilo Turing. Uma rede neural é uma coleção de nós interconectados. Nós caem sob três categorias: nós de entrada, nós de saída e nós ocultos (os quais mediam os nós de entrada e de saída). Os nós têm valores de ativação (activation values), dados por números reais. Um nó pode manter uma conexão ponderada (weighted connection) com outro nó, a qual também é dada por um número real. As ativações dos nós de entrada são determinadas exogenamente: essas são as entradas da computação. A ativação total de entrada de um nó oculto ou de saída é uma soma ponderada da ativação dos nós que a alimentam. A ativação de um nó oculto ou de saída é uma função de sua ativação total de entrada; a função particular varia de acordo com a rede. Durante a computação numa rede neural, ondas de ativação se propagam dos nós de entrada até os nós de saída, determinadas pelas conexões ponderadas entre os nós.

### computational-mind#pt.p068
**文**：Em uma rede não circular (feedforward network), as conexões ponderadas fluem em apenas uma direção. Redes recorrentes (recurrent networks) têm laços de retorno (feedback loops), nos quais conexões emanadas de unidades ocultas retornam para unidades ocultas. Redes recorrentes são menos tratáveis matematicamente do que as redes não circulares. No entanto, elas são cruciais na modelagem psicológica de vários fenômenos, tais como os fenômenos que envolvem algum tipo de memória (ELMAN, 1990).

### computational-mind#pt.p069
**文**：Os pesos (weights) em uma rede neural são tipicamente mutáveis, evoluindo de acordo com um algoritmo de aprendizagem. A literatura oferece vários algoritmos de aprendizagem, mas a ideia básica normalmente é a de ajustar os pesos para que as saídas reais gradualmente se aproximem das saídas desejadas as quais são esperadas a partir das entradas relevantes. O algoritmo de retropropagação (backpropagation algorithm) é um algoritmo desse tipo amplamente utilizado (RUMELHART; HINTON; WILLIAMS, 1986).

### computational-mind#pt.p070
**文**：O conexionismo remonta a McCulloch e Pitts (1943), que estudaram redes de interconexão de portas lógicas (por exemplo, porta-E e porta-OU). Pode-se ver uma rede de portas lógicas como uma rede neural, com ativações restritas a dois valores (0 e 1) e funções de ativação dadas pelas funções de verdade habituais. McCulloch e Pitts desenvolveram as portas lógicas como modelos idealizados de neurônios individuais. A discussão que propuseram exerceu uma profunda influência da ciência da computação (VON NEUMANN, 1945). Computadores digitais modernos são simplesmente redes de portas lógicas. Dentro das ciências cognitivas, no entanto, pesquisadores geralmente focam em redes cujos elementos sejam mais “parecidos com neurônios” do que as portas lógicas. Mais especificamente,

### computational-mind#pt.p071
**文**：conexionistas nos dias de hoje geralmente enfatizam as redes neurais analógicas, cujos nós têm valores contínuos ao invés de discretos. Alguns autores chegam a utilizar a expressão “redes neurais” como denotando exclusivamente redes desse último tipo.

### computational-mind#pt.p072
**文**：As redes neurais receberam relativamente pouca atenção dos cientistas cognitivos durante as décadas de 1960 e 1970, quando os modelos ao estilo Turing dominavam. Mas a década de 1980 testemunhou um grande ressurgimento do interesse em redes neurais, especialmente redes neurais analógicas, com os dois volumes de Parallel Distributed Processing8 (RUMELHART; MCCLELLAND; THE PDP RESEARCH GROUP, 1986; MCCLELLAND, RUMELHART; THE PDP RESEARCH GROUP, 1987) servindo como um manifesto. Pesquisadores construíram modelos conexionistas de diversos fenômenos: reconhecimento de objetos, percepção de fala, compreensão de frases, desenvolvimento cognitivo e assim por diante. Impressionados com o conexionismo, muitos pesquisadores concluíram que a TCCM+TRM não era mais a única opção disponível.

### computational-mind#pt.p073
**文**：Na década de 2010, uma classe de modelos computacionais conhecidos como redes neurais profundas (deep neural networks) tornou-se bastante popular (KRIZHEVSKY; SUTSKEVER; HINTON, 2012; LECUN; BENGIO; HINTON, 2015). Esses modelos são redes neurais com múltiplas camadas de nós ocultos (às vezes centenas de tais camadas). Redes neurais profundas - treinadas em conjuntos imensos de dados a partir de um ou outro algoritmo de aprendizagem (geralmente de retropropagação) - atingiram um grande sucesso em muitas áreas da IA, incluindo reconhecimento de objetos e jogos de estratégia. Redes neurais profundas são amplamente empregadas em aplicações comerciais e são foco de extensas investigações em andamento tanto na academia quanto na indústria. Pesquisadores começaram a utilizá-las também para modelar a mente (por exemplo, MARBLESTONE, WAYNE; KORDING, 2016; KRIEGESKORTE, 2015).

### computational-mind#pt.p074
**文**：Para uma visão detalhada sobre redes neurais, veja Haykin (2008). Para uma introdução amigável, com ênfase nas aplicações psicológicas, veja Marcus (2001). Para uma introdução filosoficamente orientada de redes neurais profundas, veja Buckner (2019).

### computational-mind#pt.p075
**文**：8 N.T.: Processamento Distribuído Paralelo.

### computational-mind#pt.p076
**文**：4.1 Relações entre a computação das redes neurais e a computação clássica

### computational-mind#pt.p077
**文**：As redes neurais têm uma “pegada” muito diferente dos modelos clássicos (ou seja, ao estilo Turing). Ainda assim, a computação clássica e a computação das redes neurais não são mutualmente excludentes:

### computational-mind#pt.p078
**文**：● Pode-se implementar uma rede neural em um modelo clássico. De fato, toda rede neural já construída fisicamente foi implementada em um computador digital. ● Pode-se implementar um modelo clássico em uma rede neural. Os computadores digitais modernos implementam computação ao estilo Turing em redes de portas lógicas. Alternativamente, pode-se implementar computação ao estilo Turing utilizando uma rede neural recorrente analógica, cujos nós têm valores contínuos de ativação (SIEGELMANN; SONTAG, 1991; SIEGELMANN; SONTAG, 1995)9 .

### computational-mind#pt.p079
**文**：Embora alguns pesquisadores sugiram uma oposição fundamental entre a computação clássica e a das redes neurais, parece mais preciso identificar duas tradições de modelagem que em alguns casos se sobrepõem e em outros não (vide BODEN, 1991; PICCININI, 2008b). Nessa linha, é também digno de nota que tanto o computacionalismo clássico quanto o computacionalismo conexionista têm sua origem comum no trabalho de McCulloch e Pitts.

### computational-mind#pt.p080
**文**：Filósofos frequentemente dizem que a computação clássica envolve “manipulação de símbolos governada por regras” enquanto a computação realizada pelas redes neurais é não simbólica. O quadro intuitivo é o de que a “informação” nas redes neurais é distribuída globalmente ao longo dos pesos e das ativações, ao invés de concentrada em símbolos localizados. No entanto, a noção de “símbolo” ela mesma requer explicações, já que geralmente não é claro o que os teóricos querem dizer ao descrever a computação como simbólica versus não simbólica. Como mencionado na seção 1, o formalismo de Turing impõe muito poucas condições

### computational-mind#pt.p081
**文**：9 N.T.: O autor também inclui como fonte o texto Neural Turing Machines, manuscrito de Graves, Wayne e Danihelka (2014). Disponível em: https://arxiv.org/abs/1410.5401. Acesso em: 20 jan. 2022.

### computational-mind#pt.p082
**文**：aos “símbolos”. Com respeito a símbolos primitivos, Turing assume apenas que há uma quantidade finita deles e que podem ser inscritos em locais de memória de leitura/gravação. Redes neurais também podem manipular símbolos que satisfazem essas duas condições: como já dito, pode-se implementar um modelo ao estilo Turing em uma rede neural.

### computational-mind#pt.p083
**文**：Muitas discussões sobre a dicotomia simbólica/não-simbólica empregam uma noção mais robusta de “símbolo”. Na abordagem mais robusta, um símbolo é o tipo de coisa que representa algo. Assim, uma coisa é um símbolo apenas se tem propriedades semânticas ou representacionais. Se empregarmos essa noção mais robusta de símbolo, então a distinção simbólica/não-simbólica corta verticalmente a distinção entre computação ao estilo Turing e a computação das redes neurais. Uma máquina de Turing não precisa empregar símbolos no sentido mais robusto. Até onde vai o formalismo de Turing, símbolos manipulados durante a computação de Turing não precisam ter propriedades representacionais (CHALMERS, 2011). Por outro lado, uma rede neural pode manipular símbolos com propriedades representacionais. Na verdade, uma rede neural analógica pode manipular símbolos que tenham uma sintaxe combinatória e uma semântica (HORGAN; TIENSON, 1996; MARCUS, 2001). Seguindo Steven Pinker e Alan Prince (1988), podemos distinguir entre o conexionismo eliminativo (eliminative connectionism) e o conexionismo implementacionalista (implementationist connectionism).

### computational-mind#pt.p084
**文**：Conexionistas eliminativos desenvolvem o conexionismo como um rival do computacionalismo clássico. Eles argumentam que o formalismo de Turing é irrelevante para a explicação psicológica. Geralmente, embora nem sempre, eles tentam reviver a tradição associacionista (associationist) na psicologia, uma tradição que a TCCM fortemente desafiou. Geralmente, embora nem sempre, eles atacam a linguística mentalista e inatista lançada por Noam Chomsky (1965). Geralmente, embora nem sempre, eles manifestam notória hostilidade à própria noção de representação mental. Mas a característica definidora do conexionismo eliminativo é que ele utiliza as redes neurais como substitutos aos modelos ao estilo Turing. Conexionistas eliminativos veem a mente como um sistema computacional de um tipo radicalmente diferente do da máquina de Turing. Alguns autores defendem o conexionismo eliminativo explicitamente (CHURCHLAND, 1989; RUMELHART; MCCLELLAND, 1986; HORGAN; TIENSON, 1996), e muitos outros se inclinam para ele.

### computational-mind#pt.p085
**文**：O conexionismo implementacionalista é uma posição mais ecumênica. Ela permite um papel potencialmente valioso tanto para os modelos ao estilo Turing

### computational-mind#pt.p086
**文**：quanto para as redes neurais, operando harmoniosamente em níveis diferentes de descrição (MARCUS, 2001; SMOLENSKY, 1988). Um modelo ao estilo Turing é um modelo de nível mais alto, enquanto um modelo de rede neural é um modelo de nível mais baixo. A rede neural lança luz sobre como o cérebro implementa o modelo ao estilo Turing, exatamente como uma descrição em termos de portas lógicas lança luz acerca de como um computador pessoal executa um programa escrito em uma linguagem de programação de alto nível.

### computational-mind#pt.p087
**文**：4.2 Argumentos a favor do conexionismo

### computational-mind#pt.p088
**文**：O conexionismo entusiasma muitos pesquisadores por causa da analogia entre redes neurais e o cérebro. Nós se parecem com neurônios, enquanto as conexões entre os nós se parecem com sinapses. A modelagem conexionista parece, portanto, mais “biologicamente plausível” que a modelagem clássica. Um modelo conexionista de um fenômeno psicológico aparentemente captura (de um modo ideal) como neurônios interconectados podem gerar o fenômeno.

### computational-mind#pt.p089
**文**：Ao avaliar o argumento da plausibilidade biológica, deve-se reconhecer que redes neurais variam amplamente a respeito do quão bem elas se parecem com a atividade real do cérebro. Muitas redes que se destacam nos textos conexionistas não são tão biologicamente plausíveis (BECHTEL; ABRAHAMSEN, 2002, p. 341- 343; BERMÚDEZ, 2010, p. 237-239; CLARK, 2014, p. 87-89; HARNISH, 2002, p. 359-362). Alguns exemplos:

### computational-mind#pt.p090
**文**：● Neurônios reais são muito mais heterogêneos do que os nós intersubstituíveis que figuram em redes conexionistas típicas. ● Neurônios reais emitem disparos (spikes) discretos (potenciais de ação [action potentials]) como saídas. Mas os nós que figuram em muitas redes neurais proeminentes, incluindo as redes neurais profundas mais conhecidas, ao contrário, têm saídas contínuas. ● O algoritmo de retropropagação requer que os pesos (weights) entre os nós possam variar entre excitador (excitatory) e inibidor (inhibitory), no entanto, as sinapses reais não podem variar assim (CRICK; ASANUMA, 1986). Além disso, o algoritmo assume

### computational-mind#pt.p091
**文**：saídas desejadas suplementadas exogenamente por modeladores que sabem a resposta desejada. Nesse sentido, a aprendizagem é supervisionada. Muito pouca aprendizagem nos sistemas biológicos reais envolve qualquer coisa parecida com treinamento supervisionado.

### computational-mind#pt.p092
**文**：Por outro lado, algumas redes neurais são mais biologicamente realistas (BUCKNER; GARSON, 2019; ILLING; GERSTNER; BREA, 2019). Por exemplo, há redes neurais que substituem a retropropagação por algoritmos de aprendizagem mais realistas, como um algoritmo de aprendizagem por reforço (reinforcement learning algorithm)10 ou um algoritmo de aprendizagem não supervisionada (KROTOV; HOPFIELD, 2019). Há também redes neurais cujos nós emitem disparos discretos grosso modo parecidos com os emitidos por neurônios reais no cérebro (MAASS, 1996; BUESING; BILL; NESSLER; MAASS ,2011). Mesmo quando uma rede neural não é biologicamente plausível, ela ainda é mais biologicamente plausível que modelos clássicos. Redes neurais certamente parecem mais próximas, tanto em detalhes quanto em “espírito”, de descrições neurofisiológicas do que modelos ao estilo Turing. Muitos cientistas cognitivos temem que a TCCM reflita uma tentativa errônea de impor a arquitetura de computadores digitais ao cérebro. Alguns duvidam que o cérebro implemente qualquer coisa parecida com a computação digital, ou seja, computação sobre configurações discretas de dígitos (PICCININI; BAHAR, 2013). Outros duvidam que o cérebro exiba uma separação clara ao estilo Turing entre o processador central e a memória de leitura/gravação (DAYAN, 2009). Redes neurais se saem melhor em ambas as alas: não requerem computação sobre configurações discretas de dígitos e não postulam uma separação clara entre processador central e memória de leitura/gravação.

### computational-mind#pt.p093
**文**：Computacionalistas clássicos tipicamente respondem que é prematuro tirar conclusões baseadas em plausibilidade biológica, dado o quão pouco entendemos sobre a relação entre descrições ao nível neural, computacional e cognitivo (GALLISTEL; KING, 2009; MARCUS, 2001). Utilizando técnicas de mensuração

### computational-mind#pt.p094
**文**：10 N. T.: O autor recomenda como fonte o manuscrito A Biologically Plausible Learning Rule for Deep Learning in the Brain, de Isabella Pozzi, Sander M. Bohté e Pieter R. Roelfsema (2019). Disponível em: https://arxiv.org/pdf/1811.01768.pdf. Acesso em: 22 jan. 2022.

### computational-mind#pt.p095
**文**：tais como a gravação celular (cell recordings) e a imagem por ressonância magnética funcional (fMRI - functional magnetic resonance imaging, em inglês) e se apoiando em disciplinas tão diversas quanto a física, a biologia, a IA, a teoria da informação (information theory), a estatística, a teoria dos grafos (graph theory) e a teoria dos sistemas dinâmicos, neurocientistas têm acumulado um conhecimento substancial sobre o cérebro em vários níveis de refinamento (ZEDNIK, 2019). Hoje sabemos muito sobre neurônios individuais, sobre como neurônios interagem dentro de uma população neural, sobre a localização de atividade mental em regiões corticais (por exemplo, o córtex visual) e sobre interações entre regiões corticais. Ainda assim, temos imensamente muito a aprender sobre como o tecido neural realiza as tarefas que certamente realiza: percepção, raciocínio, tomada de decisão, aquisição da fala e tantas outras. Dado o nosso atual estado de relativa ignorância, seria precipitado insistir que o cérebro não implementa qualquer coisa parecida com computação ao estilo Turing.

### computational-mind#pt.p096
**文**：Conexionistas oferecem muitos outros argumentos para sustentar que deveríamos empregar modelos conexionistas ao invés de, ou paralelamente a, modelos clássicos. Veja o verbete da SEP, sobre connectionism, para uma visão geral. Para os propósitos deste verbete, mencionaremos mais dois argumentos.

### computational-mind#pt.p097
**文**：O primeiro argumento enfatiza a aprendizagem (BECHTEL; ABRAHAMSEN, 2002, p. 51). Um grande número de fenômenos cognitivos envolve aprendizagem a partir da experiência. Muitos modelos conexionistas são explicitamente desenhados para modelar a aprendizagem por meio de retropropagação ou algum outro algoritmo que modifique o peso entre os nós. Por outro lado, conexionistas frequentemente reclamam que não há bons modelos clássicos para a aprendizagem. Computacionalistas clássicos podem responder citando defeitos constatáveis nos algoritmos de aprendizagem conexionistas (por exemplo, a forte dependência de retropropagação em treinamento supervisionado). Computacionalistas clássicos também podem mencionar a teoria da decisão bayesiana, que modela a aprendizagem como atualização probabilística. Mais especificamente, computacionalistas clássicos podem mencionar as façanhas das ciências cognitivas bayesianas, que utilizam a teoria da decisão bayesiana para construir modelos matemáticos da atividade mental (MA, 2019). No curso das últimas décadas, as ciências cognitivas bayesiana acumularam muitos sucessos explicativos. Esse histórico impressionante sugere que alguns processos mentais são bayesianos ou aproximadamente bayesianos (RESCORLA, 2020). Além disso, os avanços mencionados na seção 2 mostram como sistemas computacionais clássicos podem executar, ou pelo menos executar de forma aproximada, atualizações bayesianas em vários cenários realistas. Esses

### computational-mind#pt.p098
**文**：desenvolvimentos fornecem esperanças de que a computação clássica possa modelar diversos casos importantes de aprendizagem.

### computational-mind#pt.p099
**文**：O segundo argumento enfatiza a velocidade da computação. Neurônios são muito mais lentos que componentes à base de silício dos computadores digitais. Por essa razão, neurônios não poderiam executar uma computação seriada com rapidez suficiente para corresponder à veloz performance humana na percepção, compreensão de fala, tomada de decisão, etc. Conexionistas sustentam que a única solução viável é substituir a computação seriada por uma arquitetura computacional “massivamente paralela”, exatamente o que as redes neurais fazem (FELDMAN; BALLARD, 1982; RUMELHART, 1989). No entanto, esse argumento é efetivo apenas contra computacionalistas clássicos que insistem em processamento seriado. Como dito na seção 3, alguns modelos ao estilo Turing envolvem processamento paralelo. Muitos computacionalistas clássicos aceitam felizes uma computação mental “massivamente paralela” e o argumento não tem efeito contra esses pesquisadores. Dito isso, o argumento explicita uma questão importante que qualquer computacionalista, seja clássico, conexionista ou qualquer outro, precisa responder: Como um cérebro construído de neurônios relativamente lentos executa computações sofisticadas com tanta velocidade? Nem computacionalistas clássicos nem conexionistas responderam satisfatoriamente a essa questão (GALLISTEL; KING, 2009, p. 174; p. 265).

### computational-mind#pt.p100
**文**：4.3 Sistematicidade e produtividade

### computational-mind#pt.p101
**文**：Fodor e Pylyshyn (1988) oferecem uma crítica ao conexionismo eliminativista amplamente discutida. Eles argumentam que a sistematicidade e a produtividade não ocorrem nos modelos conexionistas, exceto quando o modelo conexionista implementa um modelo clássico. Portanto, o conexionismo não constitui uma alternativa viável à TCCM. Na melhor das hipóteses, fornece uma descrição de baixo-nível que ajuda a preencher a lacuna entre a computação ao estilo Turing e a descrição neurocientífica.

### computational-mind#pt.p102
**文**：Essa argumentação fomentou muitas respostas e contrarrespostas. Alguns argumentam que as redes neurais podem exibir sistematicidade sem implementar qualquer coisa parecida com a arquitetura computacional clássica (HORGAN; TIENSON, 1996; CHALMERS, 1990; SMOLENSKY, 1991; VAN GELDER, 1990). Alguns argumentam que Fodor e Pylyshyn exageraram demasiadamente a sistematicidade (JOHNSON, 2004) ou a produtividade (RUMELHART; MCCLELLAND

### computational-mind#pt.p103
**文**：1986), especialmente para animais não humanos (DENNETT, 1991). Tais problemas, assim como muitos outros levantados pela argumentação de Fodor e Pylyshyn, têm sido amplamente investigados na literatura. Para uma maior discussão, veja Bechtel e Abrahamsen (2002, p. 156-199), Bermúdez (2005, p. 244-278), Chalmers (1993), Clark (2014, p. 84-86) e os verbetes da SEP the language of thought hypothesis e connectionism.

### computational-mind#pt.p104
**文**：Gallistel e King (2009) desenvolveram um argumento da produtividade parecido, mas distinto. Eles enfatizaram a produtividade da computação mental, em oposição à produtividade dos estados mentais. A partir de detalhados estudos de casos empíricos, argumentaram que muitos animais não humanos podem extrair, armazenar e recuperar registros detalhados do ambiente que os circula. Por exemplo, o pássaro Aphelocoma californica11 registra onde estocou alimento, qual tipo de alimento estocou em cada localização, quando estocou o alimento e se esgotou os recursos de um determinado estoque (CLAYTON; EMERY; DICKINSON, 2006). Esse pássaro pode acessar esses registros e utilizá-los em diversas computações: computar se um alimento armazenado em um certo estoque pode ter se deteriorado; computar uma rota de uma localização para outra e assim por diante. O número de computações que esse pássaro pode executar é, para todos os efeitos práticos, infinito.

### computational-mind#pt.p105
**文**：A TCCM explica a produtividade da computação mental postulando um processador central que armazena e recupera símbolos em memória endereçável de gravação/leitura. Quando precisa, o processador central pode recuperar combinações arbitrárias e imprevistas de símbolos da memória. Gallistel e King argumentam que o conexionismo, ao contrário, tem dificuldade em acomodar a produtividade da computação mental. Embora Gallistel e King não façam uma distinção cuidadosa entre o conexionismo eliminativista e o implementacionalista, podemos resumir o argumento deles da seguinte forma:

### computational-mind#pt.p106
**文**：● O conexionismo eliminativista não consegue explicar como os organismos combinam memórias armazenadas (por exemplo, em locais de estocagem) para fins computacionais (por exemplo, computar uma rota de um estoque para outro). Há virtualmente uma infinidade de possibilidades de combinação que podem ser

### computational-mind#pt.p107
**文**：11 N.T.: Western Scrub Jay, no original.

### computational-mind#pt.p108
**文**：úteis, sem previsão antecipada sobre quais peças de informação devem ser combinadas por computações futuras. A única solução computacionalmente tratável é o armazenamento de símbolos em locais de memória de gravação/leitura prontamente acessíveis - uma solução que os conexionistas eliminativistas rejeitam. ● Conexionistas implementacionalistas podem postular o armazenamento de símbolos numa memória de leitura/gravação, como implementada por uma rede neural. No entanto, os mecanismos que os conexionistas geralmente propõem para a implementação de memória não são plausíveis. As propostas existentes são majoritariamente variações da mesma ideia: uma rede neural recorrente que permite que a atividade de reverberação viaje ao longo de um laço (ELMAN, 1990). Há muitas razões para sustentar que o modelo de laço reverberatório é desanimador enquanto uma teoria acerca da memória de longo prazo (long-term memory). Por exemplo, ruído no sistema nervoso assegura que os sinais iriam rapidamente se degradar em poucos minutos. Conexionistas implementacionalistas até agora não ofereceram um modelo plausível para a memória de gravação/leitura12 .

### computational-mind#pt.p109
**文**：Gallistel e King concluem que a TCCM é muito mais adequada para explicar um vasto conjunto de fenômenos cognitivos do que o conexionismo eliminativista e o implementacionalista.

### computational-mind#pt.p110
**文**：12 A ciência da computação oferece muitas técnicas para a implementação da memória de leitura/gravação nas redes neurais. Por exemplo, se usarmos uma rede neural recorrente analógica adequada, então poderemos codificar os conteúdos da fita de memória nos valores de ativação dos nós (SIEGELMANN; SONTAG, 1995). No entanto, conexionistas implementacionalistas não propõem que a memória nos sistemas biológicos trabalhe, na realidade, desse modo, talvez porque eles considerem a implementação biologicamente implausível (HADLEY, 2000).

### computational-mind#pt.p111
**文**：Os críticos atacam esse novo argumento da produtividade por vários ângulos, focando majoritariamente nos estudos de casos empíricos apresentados por Gallistel e King. Peter Dayan (2009), John Donahoe (2010) e Christopher Mole (2014) argumentam que modelos de redes neurais biologicamente plausíveis podem acomodar pelo menos alguns dos casos estudados. Dayan e Donahoe argumentam que modelos de redes neurais empiricamente adequados podem prescindir de qualquer coisa que pareça uma memória de leitura/gravação. Mole argumenta que, em certos casos, modelos de redes neurais empiricamente adequados podem implementar os mecanismos de memória de leitura/gravação postos por Gallistel e King. O debate desses problemas fundamentais parece destinado a continuar no futuro.

### computational-mind#pt.p112
**文**：4.4 Neurociência computacional

### computational-mind#pt.p113
**文**：A neurociência computacional descreve o sistema nervoso por meio de modelos computacionais. Embora esse programa de pesquisa seja ancorado em modelagem matemática de neurônios individuais, o foco distintivo da neurociência computacional é sistemas de neurônios interconectados. A neurociência computacional geralmente modela esses sistemas como redes neurais. Nesse sentido, ela é uma variante, uma ramificação ou uma descendente do conexionismo. No entanto, a maioria dos neurocientistas computacionais não se autointitulam conexionistas. Há várias diferenças entre o conexionismo e a neurociência computacional:

### computational-mind#pt.p114
**文**：● As redes neurais empregadas pelos neurocientistas computacionais são biologicamente muito mais realistas que as empregadas pelos conexionistas. A literatura neurocientífica computacional é repleta de falas sobre taxas de disparo (firing rates), potenciais de ação (action potentials), curvas de sincronização (tuning curves), etc. Essas noções desempenham um papel, na melhor das hipóteses, limitado nas pesquisas conexionistas, tal qual a maioria das pesquisas levantadas em Rogers e McClelland (2014). ● A neurociência computacional é impulsionada em grande medida por conhecimento sobre o cérebro e atribui enorme importância aos dados neurofisiológicos (por exemplo, gravação celular). Conexionistas

### computational-mind#pt.p115
**文**：atribuem muito menos ênfase a esses dados. Sua pesquisa é impulsionada primariamente por dados comportamentais (embora textos conexionistas mais recentes citem dados neurofisiológicos com uma frequência um pouco maior). ● Neurocientistas computacionais geralmente tomam os nós individuais nas redes neurais como descrições ideais de neurônios reais. Conexionistas, ao contrário, geralmente tomam os nós como unidades de processamento parecidas com neurônios (ROGERS; MCCLELLAND, 2014), permanecendo neutros sobre como exatamente essas unidades mapeiam entidades neurofisiológicas reais.

### computational-mind#pt.p116
**文**：Pode-se dizer que a neurociência computacional está preocupada majoritariamente com a computação neural (computação realizada por um sistema de neurônios), enquanto o conexionismo está preocupado majoritariamente com modelos computacionais abstratos inspirados por computação neural. Mas as fronteiras entre o conexionismo e a neurociência computacional são admitidamente um tanto porosas. Para uma visão geral da neurociência computacional, consulte Trappenberg (2010) ou Miller (2018).

### computational-mind#pt.p117
**文**：O engajamento sério da filosofia com as neurociências remonta pelo menos ao Neurophilosophy (1986)13 de Patricia Churchland. À medida que as neurociências amadureceram, Churchland se tornou um de seus defensores filosóficos mais importantes (CHURCHLAND; KOCH; SEJNOWSKI, 1990; CHURCHLAND; SEJNOWSKI, 1992). Se juntaram a ela Paul Churchland (1995; 2007) e outros (ELIASMITH, 2013; ELIASMITH; ANDERSON, 2003; PICCININI; BAHAR, 2013; PICCININI; SHAGRIR, 2014). Todos esses autores sustentam que a teorização sobre a computação mental deveria começar com o cérebro, não com máquinas de Turing ou outras ferramentas inapropriadas extraídas da lógica e da ciência da computação. Eles também defendem que a modelagem de redes neurais deveria se esforçar para obter um realismo biológico maior do que aquele tipicamente obtido pelos modelos conexionistas. Chris Eliasmith (2013) desenvolve esse ponto de vista neurocomputacional por meio do Enquadramento da Engenharia Neural [Neural

### computational-mind#pt.p118
**文**：13 N.T.: Neurofilosofia.

### computational-mind#pt.p119
**文**：Engineering Framework], o qual suplementa a neurociência computacional com ferramentas oriundas da teoria do controle (BROGAN, 1990). Ele pretende produzir uma “engenharia reversa” do cérebro, construindo modelos de redes neurais de larga escala e biologicamente plausíveis para fenômenos cognitivos.

### computational-mind#pt.p120
**文**：A neurociência computacional difere da TCCM e do conexionismo em um ponto crucial: ela abandona a múltipla realizabilidade. Neurocientistas computacionais citam propriedades e processos neurofisiológicos específicos, assim, seus modelos não se aplicam igualmente bem a (digamos) uma criatura suficientemente diferente à base de silício. Desse modo, a neurociência computacional sacrifica uma característica central que originalmente fez com que os filósofos se atraíssem pela TCM. Os neurocientistas computacionais responderão que as descobertas resultantes sobre os fundamentos neurofisiológicos valem esse sacrifício. Mas muitos computacionalistas temem que, ao focar de mais em fundamentos neurais, corremos o risco de perder de vista a floresta cognitiva para as árvores neurais. Detalhes neurofisiológicos são importantes, mas não devemos também adicionar um nível abstrato de descrição computacional que prescinda desses mesmos detalhes? Gallistel e King (2009) argumentam que uma fixação míope sobre o que nós atualmente sabemos sobre o cérebro tem conduzido a neurociência computacional a simplificar fenômenos cognitivos essenciais como a navegação, aprendizagem espaço-temporal e outros. Similarmente, Edelman (2014) reclama que o Enquadramento da Engenharia Neural substitui uma tempestade de detalhes neurofisiológicos por explicações psicológicas satisfatórias.

### computational-mind#pt.p121
**文**：Parcialmente para responder tais preocupações, alguns pesquisadores propõem uma neurociência cognitiva computacional integrada que conecte teorias psicológicas com mecanismos de implementação neural (NASELARIS et al., 2018; KRIEGESKORTE; DOUGLAS, 2018). A ideia básica é utilizar modelos de redes neurais para esclarecer como os processos mentais são instanciados no cérebro, desse modo, fundamentando a descrição cognitiva multiplamente realizável na descrição neurofisiológica. Um bom exemplo é o trabalho recente em implementação neural de inferências bayesianas [Bayesian inference] (por exemplo, POUGET et al., 2013; ORHAN; MA, 2017; AITCHISON; LENGYEL, 2016). Pesquisadores articulam modelos bayesianos (multiplamente realizáveis) de vários processos mentais; eles constroem redes neurais biologicamente plausíveis que executam, ou executam aproximadamente, as computações bayesianas postuladas; e eles avaliam o quão bem esses modelos de redes neurais se adequam aos dados neurofisiológicos.

### computational-mind#pt.p122
**文**：Apesar das diferenças entre o conexionismo e a neurociência computacional, esses dois movimentos fazem surgir muitos problemas parecidos. Em particular, a dialética da subseção 4.4 acerca da sistematicidade e da produtividade surgem de forma parecida.

### computational-mind#pt.p123
**文**：5. Computação e representação

### computational-mind#pt.p124
**文**：Filósofos e cientistas cognitivos usam o termo “representação” de modos diferentes. Dentro da filosofia, o uso mais dominante liga a representação à intencionalidade, ou seja, a sobredade [aboutness]14 dos estados mentais. Filósofos contemporâneos geralmente explicam a intencionalidade invocando conteúdo representacional. Um estado mental representacional tem um conteúdo que representa o mundo como sendo de um certo modo, então podemos perguntar se o mundo é de fato desse modo. Assim, estados mentais com conteúdo em sentido representacional são semanticamente avaliáveis com respeito a propriedades como verdade, precisão [accuracy], cumprimento [fulfillment] e assim por diante. Para ilustrar:

### computational-mind#pt.p125
**文**：● Crenças são o tipo de coisas que podem ser verdadeiras

### computational-mind#pt.p126
**文**：ou falsas. Minha crença de que Emmanuel Macron é francês é verdadeira se Emmanuel Macron for francês, falsa se ele não for. ● Estados perceptuais são o tipo de coisas que podem ser precisas ou imprecisas. Minha experiência perceptual como a de uma esfera vermelha é precisa apenas se uma esfera vermelha estiver diante de mim. ● Desejos são o tipo de coisas que podem ser cumpridas ou frustradas. Meu desejo de comer chocolate é cumprido se eu comer chocolate, frustrado se eu não comer chocolate.

### computational-mind#pt.p127
**文**：Crenças têm condições de verdade (condições sob as quais elas são verdadeiras), estados perceptuais têm condições de precisão (condições sob as quais eles são precisos) e desejos têm condições de cumprimento (condições sob as quais eles são cumpridos).

### computational-mind#pt.p128
**文**：14 N.T.: Trata-se da capacidade que alguma coisa tem de ser sobre alguma outra coisa. A tradução mais comum do neologismo em inglês aboutness para o português é “acerca de”.

### computational-mind#pt.p129
**文**：Na vida ordinária, nós frequentemente predizemos e explicamos comportamentos invocando crenças, desejos e outros tipos de estados mentais com conteúdo representacional. Nós identificamos esses estados por meio de suas propriedades representacionais. Quando dizemos “Frank acredita que Emmanuel Macron é francês”, nós especificamos as condições sob as quais a crença de Frank é verdadeira (a saber, que Emmanuel Macron seja francês). Quando nós dizemos “Frank quer comer chocolates”, nós especificamos as condições sob as quais o desejo de Frank é cumprido (a saber, que Frank coma chocolate). Então, a psicologia popular [folk psychology] atribui um papel central às descrições intencionais, ou seja, descrições que identificam estados mentais por meio de suas propriedades representacionais. Se a psicologia científica também deve empregar descrições intencionais é uma questão disputada dentro da filosofia da mente contemporânea.

### computational-mind#pt.p130
**文**：O realismo intencional é o realismo com respeito à representação. No mínimo, essa posição sustenta que as propriedades representacionais são aspectos genuínos da mentalidade. Geralmente, também defende que a psicologia científica deveria empregar livremente as descrições intencionais quando apropriado. O realismo intencional é uma posição popular, defendida por Tyler Burge (2010a), Jerry Fodor (1987), Christopher Peacocke (1992; 1994) e muitos outros. Um argumento proeminente a favor do realismo intencional menciona as práticas das ciências cognitivas. O argumento sustenta que a descrição intencional figura centralmente em muitas áreas essenciais das ciências cognitivas, tais como a psicologia da percepção e a linguística. Por exemplo, a psicologia da percepção descreve como a atividade perceptual transforma as entradas sensórias (por exemplo, estímulos retinais) em representações de um ambiente distal (por exemplo, representações perceptuais de formatos, tamanhos e cores distais). A ciência identifica estados perceptuais por meio da menção a propriedades representacionais (por exemplo, relações representacionais a formatos, tamanhos e cores distais). Assumindo uma perspectiva realista científica ampla, as conquistas explicativas da psicologia da percepção dão suporte a uma postura realista com respeito à intencionalidade.

### computational-mind#pt.p131
**文**：O eliminativismo é uma forma forte de antirrealismo sobre a intencionalidade. Eliminativistas atacam a descrição intencional qualificando-a como vaga, sensível ao contexto, relativa aos interesses, explicativamente superficial ou problemática por outros motivos. Eles recomendam que a psicologia científica descarte o conteúdo representacional. Um exemplo antigo é o Word and Object (1960), de W. V. Quine15 , o qual busca substituir

### computational-mind#pt.p132
**文**：15 N.T.: Palavras e Objeto.

### computational-mind#pt.p133
**文**：a psicologia intencional por uma psicologia behaviorista de estímulo-resposta. Paul Churchland (1981), outro eliminativista proeminente, quer substituir a psicologia intencional pela neurociência.

### computational-mind#pt.p134
**文**：Entre o realismo intencional e o eliminativismo existem muitas posições intermediárias. Daniel Dennett (1971; 1987) reconhece que o discurso intencional é útil para predições, mas questiona se estados mentais realmente têm propriedades representacionais. Segundo Dennett, teóricos que empregam descrições intencionais não estão afirmando, literalmente, que estados mentais têm propriedades representacionais. Eles estão meramente adotando a “postura intencional”. Donald Davidson (1980) defende uma interpretação interpretativista (interpretivist) vizinha. Ele enfatiza o papel central que a atribuição intencional desempenha na prática interpretativa ordinária, ou seja, nossa prática de interpretar estados mentais e atos de fala uns dos outros. Ao mesmo tempo, ele questiona se a psicologia intencional irá encontrar um lugar dentro da teorização científica madura. Davidson e Dennett ambos professam o realismo sobre os estados mentais intencionais. Não obstante, ambos os filósofos são costumeiramente lidos como antirrealistas intencionais. Em particular, Dennett é frequentemente lido como um tipo de instrumentalista sobre a intencionalidade. Uma fonte dessa leitura habitual envolve a indeterminação da interpretação. Suponha que a evidência comportamental permita duas interpretações conflitantes dos estados mentais de um pensante. Seguindo Quine, Davidson e Dennett ambos dizem que não há então “nenhum fato relevante” acerca de qual interpretação está correta. Esse diagnóstico indica uma atitude não totalmente realista com respeito à intencionalidade.

### computational-mind#pt.p135
**文**：Debates sobre intencionalidade figuram em destaque da discussão filosófica da TCM. Examinemos alguns pontos relevantes.

### computational-mind#pt.p136
**文**：5.1 Computação como formal

### computational-mind#pt.p137
**文**：Computacionalistas clássicos tipicamente assumem o que se pode chamar de concepção sintático-formal da computação (CSF). A ideia intuitiva é a de que a computação manipula símbolos em virtude de suas propriedades sintáticas formais e não de suas propriedades semânticas.

### computational-mind#pt.p138
**文**：A CSF emerge das inovações na lógica matemática durante o fim do século XIX e início do XX, especialmente com as contribuições seminais de George Boole

### computational-mind#pt.p139
**文**：e Gottlob Frege. Em sua Begriffsschrift16 (1967[1879]), Frege efetuou uma formalização completa do raciocínio dedutivo. Para formalizar, especificamos uma linguagem formal cujas expressões linguísticas componentes são individuadas não-semanticamente (por exemplo, por seus formatos geométricos). Podemos ter em mente alguma interpretação pretendida, mas os elementos da linguagem formal são entidades puramente sintáticas que podemos discutir sem invocar propriedades semânticas, tais como referência ou condições de verdade. Em particular, podemos especificar regras de inferência em termos sintático-formais. Se escolhermos nossas regras de inferência com sabedoria, então elas serão coerentes com nossa interpretação pretendida: elas irão conduzir premissas verdadeiras a conclusões verdadeiras. Por meio de formalização, Frege investiu a lógica com um rigor sem precedentes. Com isso, ele estabeleceu o trabalho de base para inúmeros desenvolvimentos matemáticos e filosóficos subsequentes.

### computational-mind#pt.p140
**文**：A formalização desempenha um papel fundacional significativo dentro da ciência da computação. Podemos programar um computador ao estilo Turing que manipula expressões linguísticas retiradas de uma linguagem formal. Se programarmos o computador com sabedoria, então suas maquinações sintáticas serão coerentes com nossa interpretação semântica pretendida. Por exemplo, podemos programar o computador de modo que ele conduza premissas verdadeiras apenas a conclusões verdadeiras, ou de modo que atualize probabilidades de acordo com o que preconiza a teoria da decisão bayesiana.

### computational-mind#pt.p141
**文**：A CSF sustenta que toda a computação manipula itens sintático-formais, sem levar em conta quaisquer propriedades semânticas que esses itens possam ter. Formulações precisas da CSF variam. A computação é considerada como sendo “sensível” à sintaxe, mas não à semântica, ou como tendo “acesso” apenas a propriedades sintáticas, ou como operando “em virtude” de propriedades sintáticas ao invés das semânticas, ou como sendo impactada por propriedades semânticas apenas quando “mediadas” por propriedades sintáticas. Não é sempre claro o que essas formulações significam ou se são equivalentes entre si. Mas o quadro intuitivo é o de que propriedades sintáticas têm primazia causal/explicativa sobre as propriedades semânticas na condução da computação.

### computational-mind#pt.p142
**文**：16 N.T.: Conceitografia.

### computational-mind#pt.p143
**文**：O artigo “Methodological Solipsism Considered as a Research Strategy in Cognitive Psychology” (1980) de Fodor17 oferece uma formulação inicial. Fodor combina a CSF com a TCCM+TRM. Ele faz a analogia entre o mentalês e as linguagens formais estudadas pelos lógicos: o mentalês contém itens simples e complexos individuados não-semanticamente, assim como as linguagens formais tipicamente contêm expressões simples e complexas individuadas por seus formatos. Símbolos em mentalês têm uma interpretação semântica, mas essa interpretação não impacta (diretamente) a computação mental. As propriedades formais de um símbolo, ao invés de suas propriedades semânticas, determinam como a computação manipula o símbolo. Nesse sentido, a mente é um “motor sintático”. Virtualmente todos os computacionalistas clássicos seguem Fodor no endosso da CSF.

### computational-mind#pt.p144
**文**：Os conexionistas geralmente negam que redes neurais manipulam itens estruturados sintaticamente. Por essa razão, muitos conexionistas hesitariam em aceitar a CSF. Não obstante, muitos conexionistas endossam uma tese de formalidade generalizada: a computação é insensível a propriedades semânticas. A tese de formalidade generalizada levanta muitos dos mesmos problemas filosóficos levantados pela CSF. Focaremos aqui na CSF, a qual tem recebido mais atenção no debate filosófico.

### computational-mind#pt.p145
**文**：Fodor combina a TCCM+TRM+CSF com o realismo intencional. Ele defende que a TCCM+TRM+CSF faz jus à psicologia popular ao ajudar a converter o discurso intencional do senso comum em uma ciência rigorosa. Ele justifica sua posição com o famoso argumento abdutivo a favor da TCCM+TRM+CSF (1987, p. 18-20). Surpreendentemente, a atividade mental rastreia propriedades semânticas de forma coerente. Por exemplo, inferências dedutivas conduzem premissas a conclusões que são verdadeiras se as premissas são verdadeiras. Como podemos explicar esse aspecto crucial da atividade mental? A formalização mostra que as manipulações sintáticas são capazes de rastrear as propriedades semânticas, e a ciência da computação mostra como construir máquinas físicas que executam as manipulações sintáticas desejadas. Se tratarmos a mente como uma máquina orientada pela sintaxe, podemos explicar por que a atividade mental rastreia propriedades semânticas de forma coerente. Além do mais, nossa explicação não postula mecanismos causais radicalmente diferentes daqueles postulados dentro das ciências físicas. Respondemos, consequentemente, à questão crucial: como a racionalidade é mecanicamente possível?

### computational-mind#pt.p146
**文**：17 N.T.: “Solipsismo Metodológico considerado como uma Estratégia de Pesquisa em Psicologia Cognitiva”.

### computational-mind#pt.p147
**文**：Stephen Stich (1983) e Hartry Field (2001) combinam a TCCM+CSF com o eliminativismo. Eles recomendam que as ciências cognitivas modelem a mente em termos sintático-formais, evitando totalmente a intencionalidade. Eles admitem que os estados mentais têm propriedades representacionais, mas se perguntam qual valor explicativo a psicologia científica ganha ao evocar essas propriedades. Por que suplementar a descrição sintático-formal com descrição intencional? Se a mente é uma máquina conduzida por sintaxe, então o conteúdo representacional não é dispensável por ser explicativamente irrelevante?

### computational-mind#pt.p148
**文**：Em um ponto de sua carreira, Putnam (1983, p. 139-154) combinou a TCCM+CSF com um interpretativismo à la Davidson. Nessa concepção, as ciências cognitivas deveriam seguir as linhas sugeridas por Stich e Field, delineando modelos computacionais puramente sintático-formais. A modelagem sintático-formal coexiste com a prática interpretativa ordinária, na qual atribuímos conteúdos intencionais aos estados mentais e atos de fala de alguém. A prática interpretativa é governada por restrições holísticas e heurísticas, as quais impedem as tentativas de converter o discurso intencional em ciência rigorosa. Para Putnam, assim como para Field e Stich, a atividade científica ocorre no nível sintático-formal ao invés de no nível intencional.

### computational-mind#pt.p149
**文**：A TCM+CSF está sob ataque de várias direções. Uma linha de crítica mira na relevância causal do conteúdo representacional (BLOCK, 1990; FIGDOR, 2009; KAZEZ, 1995). Intuitivamente falando, os conteúdos dos estados mentais são causalmente relevantes para a atividade mental e para o comportamento. Por exemplo, meu desejo de beber água ao invés de suco de laranja causa que eu caminhe até à torneira e não até à geladeira. O conteúdo do meu desejo (de beber água) parece desempenhar um papel causal relevante na formatação de meu comportamento. De acordo com Fodor (1990, p. 137-159), a TCCM+TRM+CSF acomoda tais intuições. A atividade sintático-formal implementa a atividade mental intencional, garantindo, por consequência, que os estados mentais intencionais interajam causalmente de acordo com seus conteúdos. No entanto, não fica claro se essa análise garante a relevância causal do conteúdo. A CSF diz que a computação é “sensível” à sintaxe, mas não à semântica. Dependendo de como alguém utiliza o termo chave “sensível”, pode parecer que o conteúdo representacional é irrelevante, com a sintaxe formal desempenhando todo o papel causal. Aqui vai uma analogia para ilustrar a preocupação. Quando um carro anda ao longo da estrada, há padrões estáveis envolvendo as sobras do carro. No entanto, a posição da sombra em um dado momento não influencia a posição da sombra de um momento posterior. De forma similar, a TCCM+TRM+CSF pode ser capaz de explicar como a atividade

### computational-mind#pt.p150
**文**：mental instancia padrões estáveis descritos em termos intencionais, mas isso não é suficiente para garantir a relevância causal do conteúdo. Se a mente é uma máquina guiada pela sintaxe, então a eficácia causal parece residir no nível sintático e não no semântico. A semântica está apenas “pegando carona”. Aparentemente, portanto, a TCM+CSF encoraja a conclusão de que as propriedades representacionais são causalmente inertes. A conclusão pode não incomodar os eliminativistas, mas os realistas intencionais geralmente querem evitá-la.

### computational-mind#pt.p151
**文**：Uma segunda linha de crítica recusa a imagem sintático-formal por considerá- la uma especulação sem fundamentos na prática científica. Tyler Burge (2010a; 2010b; 2013, p. 479-480) afirma que a descrição sintático-formal da atividade mental não desempenha papel relevante em grandes áreas das ciências cognitivas, incluindo o estudo do raciocínio teórico, do raciocínio prático e da percepção. Em cada caso, Burge argumenta, a ciência emprega a descrição intencional ao invés da descrição sintático-formal. Por exemplo, a psicologia da percepção individua estados perceptuais não por meio de propriedades sintático-formais, mas por meio de relações representacionais com formatos distais, tamanhos distais, cores distais e assim por diante. Para entender essa crítica, precisamos distinguir descrição sintático-formal e descrição neurofisiológica. Todos concordam que uma psicologia científica completa irá atribuir uma importância primordial à descrição neurofisiológica. No entanto, a descrição neurofisiológica é distinta da descrição sintático-formal, pois a descrição sintático-formal deve ser multiplamente realizável no plano neurofisiológico. O problema aqui é se a psicologia científica deveria complementar as descrições intencionais e as descrições neurofisiológicas com descrições sintático-formais não intencionais multiplamente realizáveis.

### computational-mind#pt.p152
**文**：5.2 Externalismo18 acerca do conteúdo mental

### computational-mind#pt.p153
**文**：O artigo divisor de águas The meaning of ‘Meaning’ (1975, p. 215-271) de Putnam19 introduziu o experimento de pensamento da Terra Gêmea, o qual postula

### computational-mind#pt.p154
**文**：18 N.T.: O termo original em inglês externalism também é comumente traduzido como “externismo” na literatura filosófica lusófona. Sua contraparte, internalism, é traduzido por vezes como “internalismo”, por vezes como “internismo”. 19 N.T.: O Significado de ‘Significado’.

### computational-mind#pt.p155
**文**：um mundo exatamente com o nosso exceto que H2O é substituída por uma substância qualitativamente similar XYZ com uma composição química diferente. Putnam argumenta que XYZ não é água e que os falantes na Terra Gêmea usam a palavra água para se referir a XYZ e não a água. Burge (1982) estende essa conclusão da referência linguística para o conteúdo mental. Ele argumenta que os Terráqueos Gêmeos instanciam estados mentais com conteúdos diferentes. Por exemplo, se Oscar na Terra pensa que a água mata a sede, então seu duplicado na Terra Gêmea pensa um pensamento com conteúdo diferente, que podemos colocar como que a água mata a sede. Burge concluiu que o conteúdo mental não sobrevém à neurofisiologia interna. O conteúdo mental é individuado parcialmente por fatores externos à pele do pensante, incluindo relações causais com o ambiente. Essa posição é o externalismo sobre o conteúdo mental.

### computational-mind#pt.p156
**文**：Propriedades sintático-formais dos estados mentais são amplamente tidas como supervenientes à neurofisiologia interna. Por exemplo, Oscar e Oscar Gêmeo instanciam as mesmas manipulações sintático-formais. Assumindo o externalismo de conteúdo, segue- se que há um enorme abismo entre a descrição intencional ordinária e a descrição sintático-formal.

### computational-mind#pt.p157
**文**：O externalismo de conteúdo levanta sérias questões sobre a utilidade explicativa do conteúdo representacional para a psicologia científica:

### computational-mind#pt.p158
**文**：O Argumento da Causalidade [Argument from Causation] (FODOR, 1987; 1991): como um conteúdo mental pode exercer qualquer influência causal exceto conforme manifestado dentro da neurofisiologia interna? Não há “ação psicológica à distância”. Diferenças no ambiente físico impactam o comportamento apenas quando induzem diferenças em estados cerebrais locais. Então, os únicos fatores causalmente relevantes são aqueles que sobrevém à neurofisiologia interna. O conteúdo externamente individuado é causalmente irrelevante.

### computational-mind#pt.p159
**文**：O Argumento da Explicação [Argument from Explanation] (STICH, 1983): explicações científicas rigorosas não deveriam levar em conta fatores externos à pele do sujeito. A psicologia popular pode fornecer uma taxonomia dos estados mentais por meio de relações com o ambiente externo, porém a psicologia científica deveria fornecer uma taxonomia dos estados mentais inteiramente a partir de fatores que sobrevém à neurofisiologia interna. Deveria tratar Oscar e Oscar Gêmeo como sendo psicologicamente duplicados20 .

### computational-mind#pt.p160
**文**：20 N.T.: Um argumento semelhante alega apenas que a explicação internalista oferece algumas vantagens sobre a explicação externalista (BLOCK, 1986; CHALMERS, 2002; LEWIS, 1994). Esse argumento não tenta expurgar o conteúdo amplo da explicação psicológica. Simplesmente defende que ganhamos benefícios explicativos mencionando o conteúdo exíguo.

### computational-mind#pt.p161
**文**：Alguns autores desenvolvem os dois argumentos em conjunto. Ambos levam à mesma conclusão: o conteúdo mental externamente individuado não encontra um lugar legítimo dentro da explicação causal fornecida pela psicologia científica. Stich (1983) argumenta nessa linha para fundamentar seu eliminativismo sintático-formal.

### computational-mind#pt.p162
**文**：Muitos filósofos respondem a essas preocupações promovendo o internalismo de conteúdo. Se externalistas de conteúdo favorecem o conteúdo amplo (wide content) (o conteúdo que não sobrevém à neurofisiologia interna), internalistas de conteúdo favorecem o conteúdo exíguo (narrow content) (o conteúdo que sobrevém à neurofisiologia interna). O conteúdo exíguo é o que permanece do conteúdo mental quando se retira todos os elementos externos. Em um ponto de sua carreira, Fodor (1981; 1987) seguiu o internalismo como uma estratégia para integrar a psicologia intencional com a TCCM+TRM+CSF. Ao mesmo tempo que concedia que o conteúdo amplo não devesse figurar em uma psicologia científica, sustentava que o conteúdo exíguo deveria desempenhar um papel explicativo central.

### computational-mind#pt.p163
**文**：Internalistas radicais insistem que todo o conteúdo é exíguo. Uma análise típica nessa linha sustenta que Oscar está pensando não sobre água, mas sobre algo de uma categoria de substância mais geral que englobe XYZ, assim, Oscar e Oscar Gêmeo entretêm estados mentais como os mesmos conteúdos. Tim Crane (1991) e Gabriel Segal (2000) endossam uma tal análise. Eles sustentam que a psicologia popular sempre individua as atitudes proposicionais do modo exíguo. Um internalismo menos radical recomenda que reconheçamos o conteúdo exíguo em conjunto com o conteúdo amplo. A psicologia popular pode, às vezes, individuar atitudes proposicionais do modo amplo, mas podemos também delinear uma noção viável de conteúdo exíguo que avança objetivos filosóficos ou científicos importantes. Internalistas têm proposto várias noções candidatas a conteúdo exíguo (BLOCK, 1986; CHALMERS, 2002; CUMMINS, 1989; FODOR, 1987; LEWIS, 1994; LOAR, 1988; MENDOLA, 2008). Veja o verbete da SEP, narrow mental contente, para uma visão geral dos candidatos proeminentes.

### computational-mind#pt.p164
**文**：Externalistas reclamam que as teorias existentes acerca do conteúdo exíguo são apenas rascunhos, são implausíveis, são inúteis para a explicação psicológica, ou, senão, são objetáveis (BURGE, 2007; SAWYER, 2000; STALNAKER, 1999). Externalistas também questionam os argumentos internalistas de que a psicologia científica requer conteúdo exíguo.

### computational-mind#pt.p165
**文**：Argumento da Causalidade: Externalistas insistem que o conteúdo amplo pode ser causalmente relevante. Os detalhes variam entre os externalistas e a

### computational-mind#pt.p166
**文**：discussão frequentemente se torna entrelaçada a problemas complexos que cercam a causalidade, os contrafactuais e a metafísica da mente. Veja o verbete da SEP, mental causation, para uma visão introdutória e veja Burge (2007), Rescorla (2014a) e Yablo (1997, 2003) para uma discussão externalista representativa.

### computational-mind#pt.p167
**文**：Argumento da Explicação: Externalistas alegam que a explicação psicológica pode legitimamente fornecer uma taxonomia dos estados mentais por meio de fatores que ultrapassam a neurofisiologia interna (PEACOCKE, 1993; SHEA, 2018). Burge pontua que as ciências não psicológicas geralmente individuam espécies explicativas de modo relacional, ou seja, por meio de relações com fatores externos. Por exemplo, se uma entidade conta como um coração depende (grosso modo) de se sua função biológica em seu ambiente normal seja bombear sangue. Então a fisiologia individua espécies de órgãos relacionalmente. Por que a psicologia não pode, do mesmo modo, individuar os estados mentais relacionalmente? Para um debate notável dessas questões, veja Burge (1986; 1989; 1995) e Fodor (1987; 1991).

### computational-mind#pt.p168
**文**：Externalistas duvidam que tenhamos qualquer boa razão para substituir ou suplementar o conteúdo amplo com o conteúdo exíguo. Eles rejeitam a busca pelo conteúdo exíguo por considerá-la uma busca infrutífera.

### computational-mind#pt.p169
**文**：Burge (2007; 2010a) defende o externalismo analisando a ciência cognitiva atual. Ele argumenta que muitos ramos da psicologia científica (especialmente a psicologia da percepção) individuam o conteúdo mental por meio das relações causais com o ambiente externo. Ele conclui que a prática científica incorpora uma perspectiva externalista. Por outro lado, ele mantém que o conteúdo exíguo é uma fantasia filosófica sem fundamento na ciência atual.

### computational-mind#pt.p170
**文**：Suponhamos que abandonemos a busca por um conteúdo exíguo. Quais são os candidatos para combinar a TSM+CSF com a psicologia intencional externalista? A opção mais promissora enfatiza níveis de explicação. Podemos dizer que a psicologia intencional ocupa um nível de explicação, enquanto a psicologia computacional sintático-formal ocupa um nível diferente. Fodor defende essa abordagem em seus trabalhos posteriores (1994; 2008). Ele passou a rejeitar o conteúdo exíguo por considerá-lo ocioso. Ele sugere que os mecanismos sintático- formais implementam leis psicológicas externalistas. A computação mental manipula expressões em mentalês de acordo com suas propriedades sintático-formais e essas manipulações sintático-formais garantem que a atividade mental instancie os padrões regulares apropriados definidos por meio dos conteúdos amplos.

### computational-mind#pt.p171
**文**：À luz da distinção internalismo/externalismo, revisitemos o desafio eliminativista levantado na subseção 5.1: qual valor explicativo a descrição intencional

### computational-mind#pt.p172
**文**：adiciona à descrição sintático-formal? Internalistas podem responder que manipulações sintático-formais adequadas determinam, e até mesmo constituem, conteúdos exíguos, de modo que a descrição intencional internalista já está implícita na descrição sintático-formal (vide FIELD, 2001, p. 75). Talvez essa resposta justifique o realismo intencional, talvez não. O ponto crucial, no entanto, é que tal resposta não está disponível aos externalistas de conteúdo. A descrição intencional externalista não está implícita na descrição sintático-formal, porque se pode manter fixa a sintaxe formal enquanto se varia o conteúdo amplo. Portanto, externalistas de conteúdo que simpatizam com a TCM+CSF precisam dizer o que ganhamos ao suplementar as explicações sintático-formais com explicações intencionais. Uma vez que se aceite que a computação mental é sensível à sintaxe, mas não à semântica, está muito longe de claro que reste ao conteúdo amplo qualquer trabalho explicativo útil. Fodor aborda esse desafio em vários momentos, oferecendo seu mais sistemático tratamento em The Elm and the Expert (1994)21 . Veja Arjo (1996), Aydede (1998), Aydede e Robbins (2001), Wakefield (2002), Perry (1998) e Wakefield (2002) para críticas. Veja Rupert (2008) e Schneider (2005) para posições próximas à de Fodor. Dretske (1993) e Shea (2018, p. 197-226) percorrem estratégias alternativas para reivindicar relevância explicativa ao conteúdo amplo.

### computational-mind#pt.p173
**文**：5.3 Computação envolvedora-de-conteúdo

### computational-mind#pt.p174
**文**：O abismo perceptível entre a descrição computacional e a descrição intencional estimula muitos escritos em TCM. Alguns filósofos tentam construir a ponte sob o abismo usando descrições computacionais que individuam estados computacionais em termos representacionais. Essas descrições são envolvedoras- de-conteúdo [content-involving], para usar a terminologia de Christopher Peacocke (1994). Na abordagem envolvedora-de-conteúdo, não há uma demarcação rígida entre a descrição computacional e a intencional. Em particular, certas descrições da atividade mental cientificamente valiosas são tanto computacionais quanto intencionais. Chame essa posição de computacionalismo envolvedor-de-conteúdo.

### computational-mind#pt.p175
**文**：21 N.T.: O Ulmeiro e o Especialista.

### computational-mind#pt.p176
**文**：O computacionalismo envolvedor-de-conteúdo não precisa dizer que toda a descrição computacional é intencional. Para ilustrar, suponha que descrevamos uma máquina de Turing simples que manipule símbolos individuados por seus formatos geométricos. Então, a descrição computacional resultante plausivelmente não será envolvedora-de-conteúdo. Portanto, computacionalistas envolvedores-de- conteúdo geralmente não desenvolvem a computação envolvedora-de-conteúdo como uma teoria geral da computação. Eles alegam apenas que algumas descrições computacionais importantes são envolvedoras-de-conteúdo.

### computational-mind#pt.p177
**文**：Pode-se desenvolver um computacionalismo envolvedor-de-conteúdo em uma direção internalista ou externalista. Computacionalistas envolvedores-de- conteúdo internalistas sustentam que algumas descrições computacionais identificam os estados mentais parcialmente por meio de seus conteúdos exíguos. Murat Aydede (2005) recomenda uma posição nessa linha. Computacionalistas envolvedores-de- conteúdo externalistas sustentam que certas descrições computacionais identificam os estados mentais parcialmente por meio de seus conteúdos amplos. Tyler Burge (2010a, p. 95-101), Christopher Peacocke (1994; 1999), Michael Rescorla (2012) e Mark Sprevak (2010) simpatizam com essa posição. Oron Shagrir (2001; 2020) defende um computacionalismo envolvedor-de-conteúdo que é neutro com relação ao internalismo e ao externalismo.

### computational-mind#pt.p178
**文**：Computacionalistas envolvedores-de-conteúdo externalistas tipicamente citam a prática das ciências cognitivas como um fator motivador. Por exemplo, a psicologia da percepção descreve o sistema perceptual como computando uma estimativa do tamanho de algum objeto a partir dos estímulos retinais e de uma estimativa da profundidade do objeto. As “estimativas” perceptuais são identificadas representacionalmente, como representações de tamanhos e profundidades distais específicos. Muito plausivelmente, relações representacionais com tamanhos e profundidades distais não sobrevêm à neurofisiologia interna. Muito plausivelmente, então, a psicologia da percepção identifica as computações perceptuais em tipos por meio de seu conteúdo amplo. Portanto, o computacionalismo envolvedor-de- conteúdo externalista parece harmonizar-se bem com as ciências cognitivas atuais.

### computational-mind#pt.p179
**文**：Um grande desafio enfrentado pelo computacionalismo envolvedor-de- conteúdo diz respeito à interface com os formalismos padrão do computacionalismo, tais como a máquina de Turing. Como exatamente as descrições envolvedoras-de- conteúdo se relacionam com os modelos computacionais encontrados na lógica e na ciência da computação? Filósofos geralmente assumem que esses modelos oferecem descrições não intencionais. Se for assim, esse seria um grande, e talvez

### computational-mind#pt.p180
**文**：fatal, golpe no computacionalismo envolvedor-de-conteúdo.

### computational-mind#pt.p181
**文**：É possível argumentar, no entanto, que muitos formalismos computacionais familiares permitem uma construção envolvedora-de-conteúdo ao invés de uma construção sintático-formal. Para ilustrar, considere a máquina de Turing. Pode-se individuar não semanticamente os “símbolos” que compõem o alfabeto da máquina de Turing, por meio de fatores semelhantes a um formato geométrico. Mas o formalismo de Turing requer um esquema de individuação não semântico? Pode- se argumentar que o formalismo permite que individuemos símbolos parcialmente por meio de seus conteúdos. Obviamente, a tabela de máquina para uma máquina de Turing não menciona explicitamente propriedades semânticas de símbolos (por exemplo, denotações ou condições de verdade). Não obstante, a tabela de máquina pode codificar regras mecânicas que descrevem como manipular símbolos, onde esses símbolos sejam identificados quanto ao tipo em termos que envolvam conteúdo. Dessa forma, a tabela de máquina dita transições entre os estados envolvedores- de-conteúdo sem mencionar explicitamente propriedades semânticas. Aydede (2005) sugere uma versão internalista dessa visão, com símbolos identificados quanto ao tipo por meio de se conteúdo exíguo22 . Rescorla (2017a) desenvolve uma visão em uma direção externalista, com símbolos identificados quanto ao tipo por meio de seus conteúdos amplos. Ele argumenta que alguns modelos ao estilo Turing descrevem operações computacionais sobre símbolos em mentalês individuados de modo externalista23 .

### computational-mind#pt.p182
**文**：22 A discussão inicial de Fodor (1980) sugeria uma visão similar: dois espécimes de um único tipo sintático em mentalês compartilhariam o mesmo conteúdo exíguo, mas não necessariamente o mesmo conteúdo amplo. Por exemplo, haveria um tipo sintático em mentalês ÁGUA que poderia denotar tanto H2O quanto XYZ, mas que necessariamente expressaria um único conteúdo exíguo fixo. A computação mental é formal (pois é insensível a propriedades semânticas determinadas externamente) e envolvedoras-de- conteúdo-exíguo (pois os tipos sintáticos em mentalês têm em essência seus conteúdos exíguos). O trabalho posterior de Fodor (do início da década de 1990 em diante) abandona o conteúdo exíguo e, conjuntamente, abandona toda inclinação em favor de uma computação envolvedora-de-conteúdo. 23 Horowitz (2007), Bontly (1998) e Shea (2013) também favorecem a individuação externalista dos veículos computacionais, embora por razões um pouco diferentes das consideradas aqui.

### computational-mind#pt.p183
**文**：À princípio, pode-se abraçar em conjunto a descrição computacional envolvedora-de-conteúdo externalista e a descrição sintático-formal. Pode-se dizer que esses dois tipos de descrição ocupam níveis distintos de explicação. Peacocke sugere uma visão assim. Outros computacionalistas envolvedores-de-conteúdo se mantêm mais céticos com respeito às descrições sintático-formais da mente. Por exemplo, Burge questiona com qual valor explicativo a descrição sintático-formal pode contribuir para certas áreas da psicologia científica (tal como a psicologia da percepção). Segundo esse ponto de vista, o desafio eliminativista posto na subseção 5.1 tem um efeito oposto. Não deveríamos assumir que as descrições sintático- formais são explicativamente valiosas e então perguntar com o que as descrições intencionais podem contribuir. Deveríamos, ao contrário, abraçar as descrições intencionais externalistas oferecidas pelas ciências cognitivas atuais e, então, perguntar com o que a descrição sintático-formal pode contribuir.

### computational-mind#pt.p184
**文**：Proponentes da descrição sintático-formal respondem mencionando mecanismos de implementação. A descrição externalista da atividade mental pressupõe que relações histórico-causais adequadas entre a mente e o ambiente físico externo estão em jogo. Mas certamente queremos uma descrição “local” que ignore as relações histórico-causais externas, uma descrição que revele os mecanismos causais subjacentes. Fodor (1987; 1994) argumenta nessa linha para justificar o panorama sintático-formal. Para respostas externalistas possíveis ao argumento dos mecanismos de implementação, veja Burge (2010b), Rescorla (2017b), Shea (2013) e Sprevak (2010). Debates sobre esse argumento e, de um modo mais geral, sobre a relação entre computação e representação, parecem estar fadados a continuar por um futuro indefinido.

### computational-mind#pt.p185
**文**：6. Concepções alternativas de computação

### computational-mind#pt.p186
**文**：A literatura oferece diversas concepções alternativas, geralmente levadas adiante como fundamentos para a TCM. Em muitos casos, essas concepções se sobrepõem umas às outras ou às concepções consideradas anteriormente.

### computational-mind#pt.p187
**文**：6.1 Processamento de informação

### computational-mind#pt.p188
**文**：É comum que cientistas cognitivos descrevam computação como processamento de informação. É menos comum que os proponentes clarifiquem o que querem dizer com “processamento” e “informação”. Sem clarificação, a descrição é pouco mais que um slogan vazio.

### computational-mind#pt.p189
**文**：Claude Shannon introduziu uma noção cientificamente importante de “informação” em seu artigo A Mathematical Theory of Communication24 , de 1948. A ideia intuitiva é a de que a informação mede a redução da incerteza [reduction in uncertainty], em que a incerteza reduzida se manifesta como uma distribuição de probabilidade alterada sobre estados possíveis. Shannon codificou essa ideia em um rigoroso esquema matemático, lançando as bases da teoria da informação (COVER; THOMAS, 2006). A informação de Shannon é fundamental para a engenharia moderna. Ela encontra aplicação frutífera dentro das ciências cognitivas, especialmente das neurociências cognitivas. Ela apoia uma análise convincente da computação em termos de “processamento de informação”? Considere um toca fitas antiquado que grava mensagens recebidas por um rádio sem fio. Usando o esquema de Shannon, pode-se medir o quanto de informação é carregada por alguma mensagem gravada. Há um sentido em que o toca fitas “processa” a informação de Shannon quando reproduzimos uma mensagem gravada. Ainda assim, a máquina não parece implementar um modelo computacional não trivial25 . Certamente, nem o formalismo da máquina de Turing nem o formalismo das redes neurais oferecem muitos esclarecimentos sobre as operações na máquina. Pode-se argumentar, então, que um sistema pode processar informações de Shannon sem executar computações em qualquer sentido interessante.

### computational-mind#pt.p190
**文**：Confrontando-se com tais exemplos, pode-se tentar isolar uma noção mais robusta de processamento, de modo que o toca fitas não “processe” informações de Shannon. Alternativamente, pode-se insistir que o toca fitas executa computações não triviais. Piccinini e Scarantino (2010) desenvolvem uma noção altamente geral

### computational-mind#pt.p191
**文**：24 N.T.: Uma Teoria Matemática da Comunicação. 25 Como discutido mais à frente na subseção 7.1, a máquina pode implementar um modelo computacional trivial (por exemplo, um autômato finito de um único estado). No entanto, um modelo trivial desse tipo ilumina muito pouco, se é que ilumina alguma coisa, a respeito das operações da máquina.

### computational-mind#pt.p192
**文**：de computação que tem essa consequência, a qual chamam de computação genérica.

### computational-mind#pt.p193
**文**：Uma segunda noção proeminente de informação deriva da influente discussão de Paul Grice (1989) sobre significado natural. Significado natural envolve correlações que suportem contrafactuais e sejam confiáveis. Por exemplo, os anéis dos troncos das árvores correlacionam-se com a idade da árvore e feridas de varicela se correlacionam com varicela. Coloquialmente descrevemos anéis de troncos de árvores como carregando informações sobre a idade da árvore, feridas de varicela como carregando informação sobre varicela e assim por diante. Tais descrições sugerem uma concepção que atrela a informação a correlações que suportam contrafactuais e são confiáveis. Fred Dretske (1981) desenvolve essa concepção em uma teoria sistemática, assim como o fazem vários filósofos posteriores. A informação ao estilo de Dretske é capaz de suprir uma análise plausível da computação como “processamento de informação”? Considere um antiquado termostato bimetálico. Dois metais são unidos em uma chapa. A dilatação diferenciada dos metais faz com que a chapa se curve, desse modo ativando ou desativando uma unidade de aquecimento. O estado da chapa se correlaciona confiavelmente com a temperatura atual do ambiente e o termostato “processa” esses estados que têm informação quando ativa ou desativa o aquecedor. Ainda assim, o termostato não parece implementar qualquer modelo computacional não trivial. Normalmente, não se consideraria que o termostato computa. Pode-se argumentar, então, que um sistema pode processar informações ao estilo Dretske sem executar computações em qualquer sentido interessante. Claro, pode-se tentar lidar com esses exemplos por meio de artimanhas paralelas às do parágrafo anterior.

### computational-mind#pt.p194
**文**：Uma terceira noção proeminente de informação é a informação semântica, ou seja, conteúdo representacional26 . Alguns filósofos sustentam que um sistema físico computa apenas se os estados desse sistema têm propriedades representacionais (DIETRICH, 1989; FODOR, 1998, p. 10; LADYMAN, 2009; SHAGRIR, 2006; SPREVAK, 2010). Nesse sentido, o processamento de informação é necessário para a computação. Como Fodor (1975, p. 34) memoravelmente coloca, “não há computação sem representação”. No entanto, essa posição é discutível. Chalmers (2011) e Piccinini (2008a) afirmam que uma máquina de Turing pode executar

### computational-mind#pt.p195
**文**：26 Filósofos de mentalidade naturalista geralmente tentam reduzir o conteúdo representacional à informação ao estilo Dretske (DRETSKE, 1981; FODOR, 1990). Esse projeto reducionista é controverso.

### computational-mind#pt.p196
**文**：computações mesmo que os símbolos manipulados pela máquina não tenham interpretação semântica. As computações da máquina são puramente sintáticas em sua natureza, desprovidas de qualquer coisa próxima a propriedades semânticas. Nessa visão, o conteúdo representacional não é necessário para que um sistema físico conte como computacional.

### computational-mind#pt.p197
**文**：Ainda não é claro se o slogan “computação é processamento de informação” fornece alguma revelação relevante. Não obstante, parece improvável que essa frase desapareça da literatura tão cedo. Para uma maior discussão sobre as possíveis conexões entre computação e informação, veja Gallistel e King (2009, p. 1-26), Lizier, Flecker e Williams (2013), Milkowski (2013), Piccinini e Scarantino (2010) e Sprevak (2020).

### computational-mind#pt.p198
**文**：6.2 Resolução de funções

### computational-mind#pt.p199
**文**：Em uma passagem amplamente citada, o psicólogo da percepção David Marr (1982) distingue três níveis por meio dos quais se pode descrever um “dispositivo de processamento de informação”:

### computational-mind#pt.p200
**文**：Teoria computacional: “o dispositivo é caracterizado como mapeando de um tipo de informação para outro, as propriedades abstratas desse mapeamento são definidas com precisão e sua conveniência e adequação para a tarefa em questão são demonstradas” (p. 24). Representação e algoritmo: “a escolha da representação para a entrada e para a saída e o algoritmo utilizado para transformar uma na outra” (p. 24-25). Implementação física [hardware implementation]: “os detalhes de como o algoritmo e a representação são fisicamente realizados” (p. 25).

### computational-mind#pt.p201
**文**：Os três níveis de Marr têm atraído intenso escrutínio filosófico. Para nossos propósitos, o ponto central é que o “nível computacional” de Marr descreve um mapeamento das entradas às saídas, sem descrever passos intermediários. Marr ilustra sua abordagem providenciando teorias do “nível computacional” de vários processos perceptuais, tais como a detecção de bordas.

### computational-mind#pt.p202
**文**：A discussão de Marr sugere uma concepção funcional da computação, na qual a computação é uma questão de transformação de entradas em saídas apropriadas. Frances Egan elabora a concepção funcional em uma série de artigos (1991; 1992; 1999; 2003; 2010; 2014; 2019). Como Marr, ela trata a descrição computacional como a descrição das relações entre entradas e saídas. Ela também alega que modelos computacionais descrevem uma função puramente matemática: isso é, um mapeamento de entradas matemáticas para saídas matemáticas. Ela ilustra isso considerando um mecanismo visual (chamado Visua) que computa a profundidade de um objeto a partir da disparidade retinal. Ela imagina um duplicado neurofisiológico (Visua Gêmeo) situado de maneira tão diferente no ambiente físico que ele não representa a profundidade. Visua e Visua Gêmeo instanciam estados perceptuais com diferentes propriedades representacionais. Não obstante, Egan diz, a ciência da visão trata Visua e Visua Gêmeo como duplicados computacionais. Visua e Visua Gêmeo computam a mesma função matemática, embora as computações tenham teores representacionais diferentes nos dois casos. Egan conclui que a modelagem computacional da mente produz uma “descrição matemática abstrata” consistente com muitas descrições representacionais possíveis distintas. A atribuição intencional é apenas uma formulação heurística sobre uma descrição computacional subjacente.

### computational-mind#pt.p203
**文**：Chalmers (2012) argumenta que a concepção funcional negligencia características importantes da computação. Como ele observa, modelos computacionais geralmente descrevem mais do que apenas relações entre entradas e saídas. Eles descrevem passos intermediários através dos quais as entradas são transformadas em saídas. Esses passos intermediários, os quais Marr aloca no nível algorítmico, figuram proeminentemente nos modelos computacionais oferecidos por lógicos e cientistas da computação. Restringir o termo computação a descrições de entrada e saída não captura a prática computacional padrão.

### computational-mind#pt.p204
**文**：Uma preocupação adicional é enfrentada pelas teorias funcionais, tais como a de Egan, que enfatizam exclusivamente as entradas e saídas matemáticas. Críticos reclamam que Egan erroneamente superestima as funções matemáticas, às custas das explicações intencionais rotineiramente oferecidas pelas ciências cognitivas (BURGE, 2005; RESCORLA, 2015; SILVERBERG, 2006; SPREVAK, 2010). Para ilustrar, suponha que a psicologia da percepção descreva o sistema perceptual como estimando que a profundidade de algum objeto é 5 metros. A estimativa de profundidade perceptual tem um conteúdo representacional: é precisa apenas se a profundidade do objeto for 5 metros. Nós mencionamos o número 5 para identificar a estimativa de profundidade. Mas nossa escolha do número depende

### computational-mind#pt.p205
**文**：de escolhas arbitrárias acerca das unidades de medidas. Críticos afirmam que o conteúdo da estimativa de profundidade – não o número escolhido arbitrariamente a partir do qual nós teóricos especificamos esse conteúdo – é o que importa para a explicação psicológica. A teoria de Egan põe o número, ao invés do conteúdo, no centro da explicação. De acordo com Egan, a explicação computacional deveria descrever o sistema visual como computando uma função matemática específica que conduz entradas matemáticas específicas a saídas matemáticas específicas. Essas entradas e saídas matemáticas específicas dependem das nossas escolhas arbitrárias acerca de unidades de medida, então, podemos argumentar, elas carecem da significância explicativa que Egan atribui a elas.

### computational-mind#pt.p206
**文**：Devemos distinguir a abordagem funcional, como a percorrida por Marr e Egan, do paradigma de programação funcional [functional programming paradigma] da ciência da computação. O paradigma de programação funcional modela a resolução de uma função complexa em sucessivas resoluções de funções simples. Para pegar um exemplo simples, pode-se resolver ƒ(x,y)=(x²+y) resolvendo primeiramente a função quadrática e então resolvendo a função de adição. A programação funcional difere das descrições de “nível computacional” enfatizadas por Marr, pois ela especifica etapas computacionais intermediárias. O paradigma da programação funcional remonta ao Cálculo Lambda, de Alonzo Church (1936), continuado com linguagens de programação como PCF e LISP. Ele desempenha um papel importante na IA e na ciência da computação teórica. Alguns autores sugerem que ele seja capaz de iluminar a investigação sobre a computação mental (KLEIN, 2012; PIANTADOSI; TENENBAUM; GOODMAN, 2012). No entanto, muitos formalismos computacionais não estão em conformidade com o paradigma funcional: máquinas de Turing; linguagens de programação imperativas, como a C; linguagens de programação lógicas, como a Prolog; e assim por diante. Embora o paradigma funcional descreva numerosas computações importantes (incluindo possivelmente computações mentais), ela não captura plausivelmente a computação em geral.

### computational-mind#pt.p207
**文**：6.3 Estruturalismo

### computational-mind#pt.p208
**文**：Muitas discussões filosóficas incorporam uma concepção estruturalista da computação: um modelo computacional descreve uma estrutura causal abstrata, sem levar em conta estados físicos específicos que instanciam a estrutura. Essa concepção remonta pelo menos até ao tratamento original de Putnam (1967).

### computational-mind#pt.p209
**文**：Chalmers (1995; 1996a; 2011; 2012) a desenvolve em detalhes. Ele introduz o formalismo de autômato de estado combinatório (AEC) [combinatorial-state automaton (CSA)] –, que engloba os modelos mais familiares de computação (incluindo as máquinas de Turing e as redes neurais). Um AEC provê uma descrição abstrata da topologia causal de um sistema físico: o padrão de interação causal entre as partes do sistema, independente da natureza dessas partes ou do mecanismo causal por meio do qual elas interagem. A descrição computacional especifica a topologia causal.

### computational-mind#pt.p210
**文**：Chalmers emprega o estruturalismo para delinear uma versão muito geral da TCM. Ele assume a visão funcionalista segundo a qual os estados mentais são individuados por meio de seus papeis num padrão de organização causal. A descrição psicológica especifica papeis causais, abstraídos dos estados físicos que realizam esses papéis. Assim, propriedades psicológicas são organizacionalmente invariantes, no sentido de que elas sobrevêm à topologia causal. Visto que a descrição computacional caracteriza uma topologia causal, satisfazer uma descrição computacional adequada é suficiente para instanciar propriedades mentais apropriadas. Segue-se também que a descrição psicológica é uma espécie da descrição computacional, de tal modo que a descrição computacional deveria desempenhar um papel central dentro da explicação psicológica. Portanto, a computação estruturalista provê uma base sólida para as ciências cognitivas. A mentalidade é fundada em padrões causais, os quais são precisamente o que os modelos computacionais articulam.

### computational-mind#pt.p211
**文**：O estruturalismo vem embalado com uma explicação atraente da relação de implementação entre modelos computacionais e sistemas físicos. Sob quais condições um sistema físico implementa um modelo computacional? Estruturalistas dizem que um sistema físico implementa um modelo apenas no caso de a estrutura causal do modelo ser isomórfica à estrutura formal do modelo. Um modelo computacional descreve um sistema físico articulando uma estrutura formal que espelha alguma topologia causal relevante. Chalmers desenvolve essa ideia intuitiva, provendo detalhadas condições necessárias e suficientes para a realização dos AECs. Poucas, se é que alguma, concepções alternativas de computação podem fornecer uma explicação tão substancial acerca da relação de implementação.

### computational-mind#pt.p212
**文**：Podemos comparar instrutivamente o computacionalismo estruturalista com algumas outras teorias discutidas anteriormente:

### computational-mind#pt.p213
**文**：Funcionalismo de máquina. O computacionalismo estruturalista abraça a ideia central por trás do funcionalismo de máquina: estados mentais são estados funcionais descritíveis por meio de um formalismo computacional adequado. Putnam

### computational-mind#pt.p214
**文**：avança a TCM como uma hipótese empírica e defende o funcionalismo com base nisso. Ao contrário, Chalmers segue David Lewis (1972) ao fundamentar o funcionalismo na análise conceitual do discurso mentalista. Enquanto Putnam defende o funcionalismo por meio de uma defesa do computacionalismo, Chalmers defende o computacionalismo assumindo o funcionalismo.

### computational-mind#pt.p215
**文**：Computacionalismo clássico, conexionismo e a neurociência computacional. O computacionalismo estruturalista enfatiza as descrições organizacionalmente invariantes, as quais são multiplamente realizáveis. Com respeito a esse ponto, diverge das neurociências computacionais. O estruturalismo é compatível tanto com o computacionalismo clássico quanto com o conexionista, mas difere em espírito dessas visões. Classicistas e conexionistas apresentam suas posições rivais como hipóteses substanciais e ousadas. Chalmers elabora o computacionalismo estruturalista como uma posição relativamente minimalista difícil de ser refutada.

### computational-mind#pt.p216
**文**：Realismo intencional e eliminativismo. O computacionalismo estruturalista é compatível com ambas as posições. A descrição do AEC não menciona explicitamente propriedades semânticas tais como referência, condições de verdade, conteúdo representacional e assim por diante. Computacionalistas estruturalistas não precisam atribuir ao conteúdo representacional qualquer papel importante dentro da psicologia científica. Por outro lado, o computacionalismo estruturalista também não impede que seja atribuído um papel relevante ao conteúdo representacional.

### computational-mind#pt.p217
**文**：A concepção sintático-formal da computação. O conteúdo amplo depende de relações histórico-causais com o ambiente externo, relações que ultrapassam a topologia causal. Assim, a descrição do AEC deixa o conteúdo amplo indeterminado. Presumivelmente, o conteúdo exíguo sobrevém à topologia causal, mas a descrição do AEC não menciona explicitamente conteúdos exíguos. De um modo geral, portanto, o computacionalismo estruturalista prioriza um nível de descrição computacional não semântica e formal. Nesse sentido, se parece com a CSF. Por outro lado, computacionalistas estruturalistas não precisam dizer que a computação é “insensível” às propriedades semânticas, portanto, eles não precisam endossar todos os aspectos da CSF.

### computational-mind#pt.p218
**文**：Embora o computacionalismo estruturalista seja distinto da TCM+CSF, ele levanta alguns problemas similares. Por exemplo, Rescorla (2012) nega que a topologia causal desempenhe o papel explicativo central dentro das ciências cognitivas ditado pelo computacionalismo estruturalista. Ele sugere que é a descrição intencional externalista, ao invés da descrição organizacionalmente invariante, que desfruta de primazia explicativa. Vindo de uma direção diferente, neurocientistas

### computational-mind#pt.p219
**文**：computacionais recomendam que renunciemos às descrições organizacionalmente invariantes e, no lugar, empreguemos modelos computacionais mais especificamente neuronais. Em resposta a essas objeções, Chalmers (2012) argumenta que a descrição computacional organizacionalmente invariante rende benefícios explicativos que nem a descrição intencional nem a descrição neurofisiológica replicam: ela revela os mecanismos subjacentes à cognição (diferentemente da descrição intencional) e ela se abstrai dos detalhes da implementação neural que são irrelevantes para muitos fins explicativos.

### computational-mind#pt.p220
**文**：6.4 Teorias mecanicistas

### computational-mind#pt.p221
**文**：A natureza mecanicista da computação é um tema recorrente em lógica, filosofia e ciências cognitivas. Gualtiero Piccinini (2007; 2012; 2015) e Marcin Milkowski (2013) evoluíram esse tema para uma teoria mecanicista dos sistemas computacionais. Um mecanismo funcional é um sistema de componentes interconectados, onde cada componente desempenha alguma função dentro do sistema geral. A explicação mecanicista procede decompondo o sistema em partes, descrevendo como as partes são organizadas dentro do sistema maior e isolando a função desempenhada por cada parte. Um sistema computacional é um mecanismo funcional de um tipo específico. Na abordagem de Piccinini, um sistema computacional é um mecanismo cujos componentes são organizados funcionalmente para processar veículos de acordo com regras. Ecoando a discussão de Putnam sobre a múltipla realizabilidade, Piccinini exige que as regras sejam independentes do meio, no sentido de que elas sejam abstratas em relação à implementação física específica dos veículos. A explicação computacional decompõe o sistema em partes e descreve como cada parte ajuda o sistema a processar os veículos relevantes. Se o sistema processa veículos cuja estrutura é discreta, então a computação é digital. Se o sistema processa veículos contínuos, então a computação é analógica. A versão da abordagem mecanicista de Milkowski é similar. Ele se difere de Piccinini ao buscar uma explicação em termos de “processamento de informação”, de modo que mecanismos computacionais operem sobre estados que carreguem informações. Milkowski e Piccinini empregam suas respectivas teorias mecanicistas para defender o computacionalismo.

### computational-mind#pt.p222
**文**：Computacionalistas mecanicistas tipicamente individuam estados computacionais de maneira não semântica. Eles, portanto, encontram inquietações

### computational-mind#pt.p223
**文**：sobre o papel explicativo do conteúdo representacional similares às encontradas pela CSF e pelo estruturalismo. Nesse sentido, Shagrir (2014) se queixa de que o computacionalismo mecanicista não acomoda as explicações das ciências cognitivas que são simultaneamente computacionais e representacionais. O reconhecimento da força dessa crítica irá depender da simpatia que se tenha pelo computacionalismo envolvedor-de-conteúdo.

### computational-mind#pt.p224
**文**：6.5 Pluralismo

### computational-mind#pt.p225
**文**：Vimos várias concepções de computação contrastantes e que por vezes se sobrepõem: computação clássica, computação conexionista, computação neural, computação sintático-formal, computação envolvedora-de-conteúdo, computação como processamento de informação, computação funcional, computação estruturalista e computação mecanicista. Cada concepção fornece uma forma diferente de computacionalismo. Cada concepção tem suas próprias forças e fraquezas. Pode- se adotar uma posição pluralista que reconheça concepções distintas como legítimas. Ao invés de elevar uma concepção acima das outras, pluralistas empregam alegremente a concepção que pareça útil em um dado contexto explicativo. Edelman (2008) segue uma linha pluralista, assim como o faz Chalmers (2012) em sua discussão mais recente.

### computational-mind#pt.p226
**文**：A linha pluralista levanta algumas questões naturais. Podemos fornecer uma análise geral que englobe todos ou a maioria dos tipos de computação? Todas as computações compartilham umas com as outras certas características distintivas? Elas são, alternativamente, unidas por algo como uma semelhança de família? Um entendimento aprofundado da computação exige que enfrentemos essas questões.

### computational-mind#pt.p227
**文**：7. Argumentos contra o computacionalismo

### computational-mind#pt.p228
**文**：A TCM tem atraído muitas objeções. Em muitos casos, as objeções são aplicáveis apenas a versões específicas da TCM (tais como o computacionalismo clássico ou o computacionalismo conexionista). Aqui vão algumas objeções proeminentes. Veja também o verbete da SEP, The Chinese room argument, para uma discussão mais ampla acerca da objeção ao computacionalismo clássico desenvolvida por John Searle (1980).

### computational-mind#pt.p229
**文**：7.1 Argumentos de trivialidade

### computational-mind#pt.p230
**文**：Uma preocupação recorrente é a de que a TCM é trivial, pois podemos descrever quase qualquer sistema físico como executando computações. Searle (1990) alega que uma parede implementa qualquer programa de computador, desde que consigamos discernir algum padrão de movimentos de moléculas na parede que seja isomórfico à estrutura formal do programa. Putnam (1988, p. 121- 125) defende uma tese acerca da trivialidade da TCM menos extrema, porém ainda muito forte, nessa mesma linha. Argumentos de trivialidade desempenham um papel significativo na literatura filosófica. Anticomputacionalistas empregam argumentos de trivialidade contra o computacionalismo, enquanto computacionalistas buscam evitar a trivialidade.

### computational-mind#pt.p231
**文**：Computacionalistas normalmente rebatem os argumentos de trivialidade insistindo que os argumentos ignoram as restrições à implementação computacional, restrições que barram a trivialização das implementações. As restrições podem ser contrafactuais, causais, semânticas, ou de outro tipo, a depender da teoria da computação que se prefira. Por exemplo, David Chalmers (1995, 1996a) e B. Jack Copeland (1996) sustentam que o argumento da trivialidade de Putnam ignora condicionais contrafactuais que um sistema físico deve satisfazer para que implemente um modelo computacional. Outros filósofos dizem que um sistema físico deve ter propriedades representacionais para implementar um modelo computacional (FODOR, 1998, p. 11-12; LADYMAN, 2009; SPREVAK, 2010) ou pelo menos para implementar um modelo computacional envolvedor-de-conteúdo (RESCORLA, 2013; 2014b). Os detalhes variam bastante e os computacionalistas debatem entre si sobre exatamente quais tipos de computação podem escapar de quais argumentos de trivialidade. Mas a maioria dos computacionalistas concordam que podemos escapar de quaisquer preocupações devastadoras envolvendo a trivialidade por meio de uma teoria suficientemente robusta acerca das relações de implementação entre os modelos computacionais e os sistemas físicos.

### computational-mind#pt.p232
**文**：O pancomputacionalismo sustenta que cada sistema físico implementa um modelo computacional. Essa tese é plausível, uma vez que podemos argumentar que qualquer sistema físico implementa um modelo computacional suficientemente trivial (por exemplo, um autômato finito de um único estado). Como Chalmers (2011) notou, o pancomputacionalismo não parece preocupante para o computacionalismo.

### computational-mind#pt.p233
**文**：O que seria preocupante seria uma tese de trivialidade muito mais forte a qual prescrevesse que quase todo o sistema físico implementa quase qualquer modelo computacional.

### computational-mind#pt.p234
**文**：Para uma maior discussão sobre argumentos de trivialidade e implementação computacional, veja Sprevak (2019) e o verbete da SEP computation in physical systems.

### computational-mind#pt.p235
**文**：7.2 Teorema da incompletude do Gödel

### computational-mind#pt.p236
**文**：De acordo com alguns autores, os teoremas da incompletude de Gödel mostram que as capacidades matemáticas humanas superam as capacidades de qualquer máquina de Turing (NAGEL; NEWMAN, 1958). J. R. Lucas (1961) desenvolve essa posição em uma famosa crítica à TCCM. Roger Penrose desenvolve a crítica em The Emperor’s New Mind (1989)27 e escritos subsequentes. Vários filósofos e lógicos têm respondido à crítica, argumentando que as formulações existentes cometem falácias, petição de princípio e mesmo francos erros matemáticos (BOWIE, 1982; CHALMERS, 1996b; FEFERMAN, 1996; LEWIS, 1969; 1979; PUTNAM, 1975, p. 365-366; 1994; SHAPIRO, 2003). Há um amplo consenso de que esse criticismo à TCCM carece de qualquer força. Pode até acontecer de certas capacidades mentais humanas superarem a capacidade computacional de Turing, mas os teoremas da incompletude de Gödel não fornecem razões para antecipar esse resultado.

### computational-mind#pt.p237
**文**：7.3 Limites da modelagem computacional

### computational-mind#pt.p238
**文**：Um computador poderia compor a sinfonia Eroica? Ou descobrir a relatividade geral? Ou mesmo replicar a habilidade, que uma criança tem sem esforço algum, de perceber o ambiente, de amarrar seus cadarços e de discernir as emoções dos outros? Atividades humanas intuitivas, criativas ou habilidosas parecem resistir à formalização de um programa de computador (DREYFUS, 1972; 1992). De um modo mais geral, pode-se suspeitar que aspectos cruciais da cognição humana escapem à modelagem computacional, especialmente à modelagem computacional clássica.

### computational-mind#pt.p239
**文**：27 N.T.: A Nova Mente do Imperador, também traduzido para A Mente Nova do Rei.

### computational-mind#pt.p240
**文**：Ironicamente, Fodor propaga uma versão contundente dessa crítica. Mesmo em suas formulações mais antigas da TCCM, Fodor (1975, p. 197-205) expressa um ceticismo considerável acerca da possibilidade de a TCCM lidar com todos os fenômenos cognitivos importantes. O pessimismo se torna mais notável em seus textos mais recentes (1983, 2000), os quais focam especialmente no raciocínio abdutivo como um fenômeno mental que potencialmente escapa à modelagem computacional. Seu argumento central pode ser resumido como:

### computational-mind#pt.p241
**文**：A computação ao estilo Turing é sensível apenas a propriedades “locais” da representação mental, as quais são exauridas pela identidade e arranjo dos constituintes da representação. Muitos processos mentais, paradigmaticamente a abdução, são sensíveis a propriedades “não locais” tais como relevância, simplicidade e conservadorismo. Portanto, talvez precisemos abandonar a modelagem ao estilo Turing para os processos relevantes. Infelizmente, atualmente não temos ideia de qual teoria alternativa possa servir como uma substituta adequada.

### computational-mind#pt.p242
**文**：Alguns críticos negam (1), argumentando que computações ao estilo Turing adequadas podem ser sensíveis às propriedades “não locais” (SCHNEIDER, 2011; WILSON, 2005). Alguns desafiam (2), argumentando que inferências abdutivas típicas são sensíveis apenas às propriedades “locais” (CARRUTHERS, 2003; LUDWIG; SCHNEIDER, 2008; SPERBER, 2002). Alguns aceitam (3), mas disputam (4), insistindo que temos modelos promissores dos processos mentais relevantes que não são de estilo Turing (PINKER, 2005). Parcialmente estimulado por tais críticas, Fodor elaborou seu argumento em detalhes. Para defender (2), ele critica as teorias que modelam a abdução por meio do emprego de algoritmos heurísticos “locais” (2005, p. 41-46; 2008, p. 115-126) ou por meio da postulação de uma profusão de módulos cognitivos de domínios específicos (2005, p. 56-100). Para defender (4), ele critica várias teorias que lidam com a abdução por meio de modelos que não são ao estilo Turing (2000, p. 46-53; 2008), tais como as redes conexionistas.

### computational-mind#pt.p243
**文**：O escopo e os limites da modelagem computacional permanecem como uma questão controversa. Nós podemos esperar que esse tópico continue sendo um foco ativo de investigação, examinado em conjunto com a IA.

### computational-mind#pt.p244
**文**：7.4 Argumentos temporais

### computational-mind#pt.p245
**文**：A atividade mental se desenvolve no tempo. Além disso, a mente realiza tarefas sofisticadas (por exemplo, estimativa perceptual) muito rapidamente. Muitos críticos suspeitam que o computacionalismo, especialmente o computacionalismo clássico, não acomoda adequadamente os aspectos temporais da cognição. Um modelo ao estilo Turing não faz menção explícita à escala de tempo na qual a computação ocorre. Pode-se implementar fisicamente a mesma máquina de Turing abstrata em um dispositivo à base de silício, ou em um dispositivo de tubos de vácuo mais lento, ou mesmo em um dispositivo de alavancas e roldanas ainda mais lento. Críticos recomendam que rejeitemos a TCCM em favor de algum enquadramento alternativo que incorpore mais diretamente as considerações temporais. Van Gelder e Port (1995) usam esse argumento para promover um enquadramento não computacional de sistemas dinâmicos para modelar a atividade mental. Eliasmith (2003; 2013, p. 12-13) o utiliza para sustentar sua Estruturação da Engenharia Neural.

### computational-mind#pt.p246
**文**：Computacionalistas respondem que podemos complementar um modelo computacional abstrato com considerações temporais (PICCININI, 2010; WEISKOPF, 2004). Por exemplo, um modelo de máquina de Turing pressupõe “estágios de computação” discretos, sem descrever como os estágios se relacionam com o tempo físico. Mas podemos complementar nosso modelo descrevendo por quanto tempo cada estágio pode durar, desse modo, convertendo nosso modelo de máquina de Turing atemporal em uma teoria que provê predições temporais detalhadas. Muitos defensores da TCM empregam complementações nessa linha para estudar as propriedades temporais da cognição (NEWELL, 1990). Complementações similares figuram proeminentemente na ciência da computação, cujos praticantes estão muito preocupados em construir máquinas com as propriedades temporais apropriadas. Computacionalistas concluem que uma versão apropriadamente complementada da TCM pode capturar adequadamente como a cognição se desdobra no tempo.

### computational-mind#pt.p247
**文**：Uma segunda objeção temporal enfatiza o contraste entre a evolução temporal discreta e contínua (VAN GELDER; PORT, 1995). A computação executada por uma máquina de Turing se desdobra em estágios discretos enquanto a atividade mental se desdobra em um tempo contínuo. Portanto, há uma profunda desconformidade entre as propriedades temporais da computação ao estilo Turing e aquelas da

### computational-mind#pt.p248
**文**：atividade mental real. Precisamos de uma teoria psicológica que descreva a evolução temporal contínua.

### computational-mind#pt.p249
**文**：Os computacionalistas respondem que essa objeção assume o que está tentando provar: que a atividade cognitiva não cai sob estágios discretos explicativamente significantes (WEISKOPF, 2004). Assumindo que o tempo físico é contínuo, segue- se que a atividade mental se desdobra em um tempo contínuo. Não se segue que os modelos cognitivos devam ter uma estrutura temporal contínua. Um computador pessoal opera em um tempo contínuo e seus estados físicos evoluem de forma contínua. Uma teoria física completa refletirá todas essas mudanças físicas. Mas nosso modelo computacional não reflete cada mudança física do computador. Nosso modelo computacional tem estrutura temporal discreta. Por que assumir que um bom modelo da mente ao nível cognitivo precisa refletir cada mudança física do cérebro? Mesmo que haja um continuum de estados físicos transcorrentes, por que assumir um continuum de estados cognitivos transcorrentes? O mero fato de a evolução temporal ser contínua não milita contra modelos computacionais com estruturas temporais discretas.

### computational-mind#pt.p250
**文**：7.5 Cognição corporificada

### computational-mind#pt.p251
**文**：A cognição corporificada é um programa de pesquisa que encontra inspiração no filósofo continental Maurice Merleau-Ponty, no psicólogo perceptual J. J. Gibson e em outras influências variadas. É um movimento bastante heterogêneo, mas a estratégia básica é enfatizar as ligações entre cognição, ação corporal e o ambiente circundante. Veja Varela, Thompson e Rosch (1991) para uma formulação inicial influente. Em muitos casos, os proponentes empregam ferramentas da teoria dos sistemas dinâmicos. Os proponentes normalmente apresentam sua abordagem como uma alternativa radical ao computacionalismo (CHEMERO, 2009; KELSO, 1995; THELEN; SMITH, 1994). A TCM, eles reclamam, trata a atividade mental como manipulação de símbolos estáticos afastada do ambiente circundante [embedding environment]. Ela negligencia uma miríade de maneiras complexas pelas quais o ambiente molda causal ou constitutivamente a atividade mental. Deveríamos substituir a TCM por um novo quadro que enfatize as ligações contínuas entre mente, corpo e ambiente. A dinâmica agente-ambiente, não a computação mental interna, é a chave para a compreensão da cognição. Frequentemente, uma atitude amplamente eliminativista em relação à intencionalidade impulsiona essa crítica.

### computational-mind#pt.p252
**文**：Computacionalistas respondem que a TCM permite o devido reconhecimento da corporeidade da cognição. Modelos computacionais podem levar em consideração como mente, corpo e ambiente interagem continuamente. Afinal, modelos computacionais podem incorporar entradas sensórias e saídas motoras. Não há razões óbvias para que uma ênfase na dinâmica agente-ambiente impeça uma ênfase também na computação mental interna (CLARK, 2014, p. 140-165; RUPERT, 2009). Computacionalistas defendem que a TCM pode incorporar quaisquer intuições legítimas oferecidas pelo movimento da cognição corporificada. Eles também insistem que a TCM continua sendo nosso melhor paradigma geral para explicar vários fenômenos psicológicos essenciais.

### computational-mind#pt.p253
**文**：Referência bibliográfica

### computational-mind#pt.p254
**文**：AITCHISON, L.; LENGYEL, M. The Hamiltonian Brain: Efficient Probabilistic Inference

### computational-mind#pt.p255
**文**：with Excitatory-Inhibitory Neural Circuit Dynamics. PloS Computational Biology, v. 12, p. 1005186, 2016. ARJO, D. Sticking Up for Oedipus: Fodor on Intentional Generalizations and Broad

### computational-mind#pt.p256
**文**：Content. Mind and Language, v. 11, p. 231-245, 1996. AYDEDE, M. Fodor on Concepts and Frege Puzzles. Pacific Philosophical Quarterly,

### computational-mind#pt.p257
**文**：v. 79, p. 289-294, 1998. AYDEDE, M. Computationalism and Functionalism: Syntactic Theory of Mind

### computational-mind#pt.p258
**文**：Canadian Journal of Philosophy, v. 31, p. 1-22, 2001. BECHTEL, W.; ABRAHAMSEN, A. Connectionism and the Mind. Malden: Blackwell,

### computational-mind#pt.p259
**文**：2002. BERMÚDEZ, J. Philosophy of Psychology: A Contemporary Introduction. New

### computational-mind#pt.p260
**文**：York: Routledge, 2005. BERMÚDEZ, J. Cognitive Science: An Introduction to the Science of the Mind.

### computational-mind#pt.p261
**文**：Cambridge: Cambridge University Press, 2010. BLOCK, N. Troubles With Functionalism. Minnesota Studies in the Philosophy

### computational-mind#pt.p262
**文**：of Science, v. 9, p. 261-325, 1978. BLOCK, N. Psychologism and Behaviorism. Philosophical Review, v. 90, p. 5-43, 1981.

### computational-mind#pt.p263
**文**：BLOCK, N. Mental Pictures and Cognitive Science. Philosophical Review, v. 92,

### computational-mind#pt.p264
**文**：p. 499-539, 1983. BLOCK, N. Advertisement for a Semantics for Psychology. Midwest Studies in

### computational-mind#pt.p265
**文**：Philosophy, v. 10, p. 615-678, 1986. BLOCK, N. Can the Mind Change the World?. In: BOOLOS, G. (Ed.). Meaning and

### computational-mind#pt.p266
**文**：Method: Essays in Honor of Hilary Putnam. Cambridge: Cambridge University Press, 1990. BLOCK, N. The Mind as the Software of the Brain. In: THINKING, E.; OSHERSON,

### computational-mind#pt.p267
**文**：B. (Eds.). Invitation to Cognitive Science. Cambridge, MA: MIT Press, 1995. v. 3. BLOCK, N.; FODOR, J. What Psychological States Are Not. The Philosophical

### computational-mind#pt.p268
**文**：Review, v. 81, p. 159-181, 1972. BODEN, M. Horses of a Different Color?. In: RAMSEY et al. (1991), p. 3-19. BONTLY, T. Individualism and the Nature of Syntactic States. The British Journal

### computational-mind#pt.p269
**文**：for the Philosophy of Science, v. 49, p. 557-574, 1998. BOWIE, G. Lucas’s Number is Finally Up. Journal of Philosophical Logic, v. 11,

### computational-mind#pt.p270
**文**：p. 79-285, 1982. BROGAN, W. Modern Control Theory. Englewood Cliffs: Prentice Hall, 1990. BUCKNER, C. Deep Learning: A Philosophical Introduction. Philosophy Compass,

### computational-mind#pt.p271
**文**：v. 14, p. 12625, 2019. BUCKNER, C.; GARSON, J. Connectionism and Post-Connectionist Models.

### computational-mind#pt.p272
**文**：(Sprevak, Colombo, Eds.), 2019. BUESING, L. et al. Neural Dynamics of Sampling: A Model for Stochastic Computation

### computational-mind#pt.p273
**文**：in Recurring Networks of Spiking Neurons. PLOS Computational Biology, v. 7, p. 1002211, 2011. BURGE, T. Other Bodies. In: WOODFIELD, A. (Ed.). Thought and Object. Oxford:

### computational-mind#pt.p274
**文**：Oxford University Press, 1982. Reimpresso em BURGE (2007), p 82-89. BURGE, T. Individualism and Psychology. The Philosophical Review, v. 95, p. 3-45, 1986. BURGE, T. Individuation and Causation in Psychology. Pacific Philosophical

### computational-mind#pt.p275
**文**：Quarterly, v. 70, p. 303-322, 1989. BURGE, T. Intentional Properties and Causation. In: MACDONALD, C.; MACDONALD,

### computational-mind#pt.p276
**文**：G. (Eds.). Philosophy of Psychology. Oxford: Blackwell. Reimpresso em BURGE (2007), p. 334-343. BURGE, T. Disjunctivism and Perceptual Psychology. Philosophical Topics, v. 33,

### computational-mind#pt.p277
**文**：p. 1-78, 2005. BURGE, T. Foundations of Mind. Oxford: Oxford University Press, 2007.

### computational-mind#pt.p278
**文**：BURGE, T. Origins of Objectivity. Oxford: Oxford University Press, 2010a. BURGE, T. Origins of Perception. Disputatio, v. 4, p. 1-38, 2010b. BURGE, T. Steps Towards Origins of Propositional Thought. Disputatio, v. 4, p. 39-

### computational-mind#pt.p279
**文**：67, 2010c. BURGE, T. Cognition through Understanding. Oxford: Oxford University Press, 2013. CAMP, E. A Language of Baboon Thought?. In: LURZ, R. (Ed.).. The Philosophy

### computational-mind#pt.p280
**文**：of Animal Minds. Cambridge: Cambridge University Press, 2009. CARRUTHERS, P. On Fodor’s Problem. Mind and Language, v. 18, p. 508-523, 2003. CHALMERS, D. Syntactic Transformations on Distributed Representations. Connection

### computational-mind#pt.p281
**文**：Science, v. 2, p. 53-62, 1990. CHALMERS, D. Why Fodor and Pylyshyn Were Wrong: The Simplest Refutation.

### computational-mind#pt.p282
**文**：Philosophical Psychology, v. 63, p. 305-319, 1993. CHALMERS, D. On Implementing a Computation. Minds and Machines, v. 4, p.

### computational-mind#pt.p283
**文**：391-402, 1995. CHALMERS, D. Does a Rock Implement Every Finite State Automaton?. Synthese,

### computational-mind#pt.p284
**文**：v. 108, p. 309-333, 1996a. CHALMERS, D. Minds, Machines, and Mathematics. Psyche, v. 2, p. 11-20, 1996b. CHALMERS, D. The Components of Content. In: CHALMERS, D. (Ed.). Philosophy

### computational-mind#pt.p285
**文**：of Mind: Classical and Contemporary Readings. Oxford: Oxford University Press, 2002. CHALMERS, D. A Computational Foundation for the Study of Cognition. The Journal

### computational-mind#pt.p286
**文**：of Cognitive Science, v. 12, p. 323-357, 2011. CHALMERS, D. The Varieties of Computation: A Reply. The Journal of Cognitive

### computational-mind#pt.p287
**文**：Science, v. 13, p. 213-248, 2012. CHEMERO, A. Radical Embodied Cognitive Science. Cambridge, MA: MIT Press, 2009. CHENEY, D.; SEYFARTH, R. Baboon Metaphysics: The Evolution of a Social

### computational-mind#pt.p288
**文**：Mind. Chicago: University of Chicago Press, 2007. CHOMSKY, N. Aspects of the Theory of Syntax. Cambridge, MA: MIT Press, 1965. CHURCH, A. An Unsolvable Problem of Elementary Number Theory. American

### computational-mind#pt.p289
**文**：Journal of Mathematics, v. 58, p. 345-363, 1936. CHURCHLAND, P. Eliminative Materialism and the Propositional Attitudes. Journal

### computational-mind#pt.p290
**文**：of Philosophy, v. 78, p. 67-90, 1981. CHURCHLAND, P. Neurophilosophy, Cambridge, MA: MIT Press, 1986. CHURCHLAND, P. A Neurocomputational Perspective: The Nature of Mind and

### computational-mind#pt.p291
**文**：the Structure of Science. Cambridge, MA: MIT Press, 1989.

### computational-mind#pt.p292
**文**：CHURCHLAND, P. The Engine of Reason, the Seat of the Soul. Cambridge, MA:

### computational-mind#pt.p293
**文**：MIT Press, 1995. CHURCHLAND, P. Neurophilosophy At Work. Cambridge: Cambridge University

### computational-mind#pt.p294
**文**：Press, 2007. CHURCHLAND, P.; KOCH, C.; SEJNOWSKI, T. What Is Computational Neuroscience?.

### computational-mind#pt.p295
**文**：In: SCHWARTZ, E. (Ed.).. Computational Neuroscience. Cambridge, MA: MIT Press, 1990. CHURCHLAND, P.; SEJNOWSKI, T. The Computational Brain. Cambridge, MA:

### computational-mind#pt.p296
**文**：MIT Press, 1992. CLARK, A. Mindware: An Introduction to the Philosophy of Cognitive Science.

### computational-mind#pt.p297
**文**：Oxford: Oxford University Press, 2014. CLAYTON, N.; EMERY, N.; DICKINSON, A. The Rationality of Animal Memory:

### computational-mind#pt.p298
**文**：Complex Caching Strategies of Western Scrub Jays. In: NUDDS, M.; HURLEY, S. (Eds.). Rational Animals? Oxford: Oxford University Press, 2006. COPELAND, J. What is Computation?. Synthese, v. 108, p. 335-359, 1996. COVER, T.; THOMAS, J. Elements of Information Theory. Hoboken: Wiley, 2006. CRANE, T. All the Difference in the World. Philosophical Quarterly, v. 41, p. 1-25, 1991. CRICK, F.; ASANUMA, C. Certain Aspects of the Anatomy and Physiology of the

### computational-mind#pt.p299
**文**：Cerebral Cortex. In: MCCLELLAND et al (1987), p. 333-371. CUMMINS, R. Meaning and Mental Representation. Cambridge, MA: MIT Press, 1989. DAVIDSON, D. Essays on Actions and Events. Oxford: Clarendon Press, 1980. DAYAN, P. A Neurocomputational Jeremiad. Nature Neuroscience, v. 12, p. 1207, 2009. DENNETT, D. Intentional Systems. Journal of Philosophy, v. 68, p. 87-106, 1971. DENNETT, D. The Intentional Stance. Cambridge, MA: MIT Press, 1987. DENNETT, D. Mother Nature versus the Walking Encyclopedia. In: RAMSEY et al

### computational-mind#pt.p300
**文**：(1991), p. 21-30. DIETRICH, E. Semantics and the Computational Paradigm in Cognitive Psychology.

### computational-mind#pt.p301
**文**：Synthese, v. 79, p. 119-141, 1989. DONAHOE, J. Man as Machine: A Review of Memory and Computational Brain, by

### computational-mind#pt.p302
**文**：C.R. Gallistel and A.P. King, Behavior and Philosophy, v. 38, p. 83-101, 2010. DRETSKE, F. Knowledge and the Flow of Information. Oxford: Blackwell, 1981. DRETSKE, F. Mental Events as Structuring Causes of Behavior. Oxford: Clarendon

### computational-mind#pt.p303
**文**：Press, 1993. DREYFUS, H. What Computers Can’t Do. Cambridge, MA: MIT Press, 1972.

### computational-mind#pt.p304
**文**：DREYFUS, H. What Computers Still Can’t Do. Cambridge, MA: MIT Press, 1992.

### computational-mind#pt.p305
**文**：EDELMAN, S. Computing the Mind. Oxford: Oxford University Press, 2008. EDELMAN, S. How to Write a “How a Build a Brain” Book. Trends in Cognitive

### computational-mind#pt.p306
**文**：Science, v. 18, p. 118-119, 2014. EGAN, F. Must Psychology be Individualistic? Philosophical Review, v. 100, p.

### computational-mind#pt.p307
**文**：179-203, 1991. EGAN, F. Individualism, Computation, and Perceptual Content. Mind, v. 101, p. 443-

### computational-mind#pt.p308
**文**：459, 1992. EGAN, F. In Defense of Narrow Mindedness. Mind and Language, v. 14, p. 177-194, 1999. EGAN, F. Naturalistic Inquiry: Where Does Mental Representation Fit In? In: ANTONY,

### computational-mind#pt.p309
**文**：L.; HOSTEIN, N. (Eds.). Chomsky and His Critics. Malden: Blackwell, 2003. EGAN, F. A Modest Role for Content. Studies in History and Philosophy of

### computational-mind#pt.p310
**文**：Science, v. 41, p. 253-259, 2010. EGAN, F. How to Think About Mental Content. Philosophical Studies, v. 170, p.

### computational-mind#pt.p311
**文**：115-135, 2014. EGAN, F. The Nature and Function of Content in Computational Models. In: SPREVAK

### computational-mind#pt.p312
**文**：& COLOMBO (2019). ELIASMITH, C. Moving Beyond Metaphors: Understanding the Mind for What It Is.

### computational-mind#pt.p313
**文**：Journal of Philosophy, v. 100, p. 493-520, 2003. ELIASMITH, C. How to Build a Brain. Oxford: Oxford: University Press, 2013. ELIASMITH, C.; ANDERSON, C. Neural Engineering: Computation, Representation

### computational-mind#pt.p314
**文**：and Dynamics in Neurobiological Systems. Cambridge, MA: MIT Press, 2003. ELMAN, J. Finding Structure in Time. Cognitive Science, v. 14, p. 179-211, 1990. FEFERMAN, S. Penrose’s Gödelian Argument. Psyche, v. 2, p. 21-32, 1996. FELDMAN, J.; BALLARD, D. Connectionist Models and their Properties. Cognitive

### computational-mind#pt.p315
**文**：Science, v. 6, p. 205-254, 1982. FIELD, H. Truth and the Absence of Fact. Oxford: Clarendon Press, 2001. FIGDOR, C. Semantic Externalism and the Mechanics of Thought. Minds and

### computational-mind#pt.p316
**文**：Machines, v. 19, p. 1-24, 2009. FODOR, J. The Language of Thought. New York: Thomas Y. Crowell, 1975. FODOR, J. Methodological Solipsism Considered as a Research Strategy in Cognitive

### computational-mind#pt.p317
**文**：Psychology. Behavioral and Brain Science, v. 3, p. 63-73, 1980. FODOR, J. Representations. Cambridge: MIT Press, 1981. FODOR, J. The Modularity of Mind. Cambridge, MA: MIT Press, 1983. FODOR, J. Psychosemantics. Cambridge: MIT Press, 1987. FODOR, J. A Theory of Content and Other Essays. Cambridge, MA: MIT Press, 1990.

### computational-mind#pt.p318
**文**：FODOR, J. A Modal Argument for Narrow Content. Journal of Philosophy, v. 88,

### computational-mind#pt.p319
**文**：p. 5-26, 1991. FODOR, J. The Elm and the Expert. Cambridge, MA: MIT Press, 1994. FODOR, J. Concepts. Oxford: Clarendon Press, 1998. FODOR, J. The Mind Doesn’t Work That Way. Cambridge, MA: MIT Press, 2000. FODOR, J. Reply to Steven Pinker “So How Does the Mind Work?”. Mind and

### computational-mind#pt.p320
**文**：Language, v. 20, p. 25-32, 2005. FODOR, J. LOT2. Oxford: Clarendon Press, 2008. FODOR, J.; PYLYSHYN, Z. Connectionism and Cognitive Architecture: A Critical

### computational-mind#pt.p321
**文**：Analysis. Cognition, v. 28, p. 3-71, 1988. FREGE, G. Begriffsschrift, eine der Arithmetischen Nachgebildete Formelsprache

### computational-mind#pt.p322
**文**：des Reinen Denkens. Reimpresso como: Concept Script, a Formal Language of Pure Thought Modeled upon that of Arithmetic. In: VAN HEIJENOORT (Ed.). From Frege to Gödel: A Source Book in Mathematical Logic. Tradução: S. Bauer-Mengelberg. Cambridge: Harvard University Press, 1978/1967. GALLISTEL, C. The Organization of Learning. Cambridge, MA: MIT Press, 1990. GALLISTEL, C.; KING, A. Memory and the Computational Brain. Malden: Wiley-

### computational-mind#pt.p323
**文**：Blackwell, 2009. GANDY, R. Church’s Thesis and Principles for Mechanism. In: BARWISE, J.;

### computational-mind#pt.p324
**文**：KEISLER, H.; KUNEN, K. (Eds.). The Kleene Symposium. Amsterdam: North Holland, 1980. GÖDEL, K. On Formally Undecidable Propositions of Principia Mathematica and

### computational-mind#pt.p325
**文**：Related Systems. Reimpresso com um Postscript em DAVIS, M. (Ed.). The Undecidable. New York: Raven Press Books, 1936/65. GRICE, P. Studies in the Ways of Words. Cambridge: Harvard University Press, 1989. HADLEY, R. Cognition and the Computational Power of Connectionist Networks.

### computational-mind#pt.p326
**文**：Connection Science, v. 12, p. 95-110, 2000. HARNISH, R. Minds, Brains, Computers. Malden: Blackwell, 2002. HAUGELAND, J. Artificial Intelligence: The Very Idea. Cambridge, MA: MIT Press, 1985. HAYKIN, S. Neural Networks: A Comprehensive Foundation. New York: Prentice

### computational-mind#pt.p327
**文**：Hall, 2008. HORGAN, T.; TIENSON, J. Connectionism and the Philosophy of Psychology.

### computational-mind#pt.p328
**文**：Cambridge, MA: MIT Press, 1996. HOROWITZ, A. Computation, External Factors, and Cognitive Explanations.

### computational-mind#pt.p329
**文**：Philosophical Psychology, v. 20, p. 65-80, 2007.

### computational-mind#pt.p330
**文**：JOHNSON, K. On the Systematicity of Language and Thought. Journal of Philosophy,

### computational-mind#pt.p331
**文**：v. 101, p. 111-139, 2004. JOHNSON-LAIRD, P. The Computer and the Mind. Cambridge: Harvard University

### computational-mind#pt.p332
**文**：Press, 1988. JOHNSON-LAIRD, P. The History of Mental Models. In: MANKTELOW, K.; CHUNG,

### computational-mind#pt.p333
**文**：M. (Eds.). Psychology of Reasoning: Theoretical and Historical Perspectives. New York: Psychology Press, 2004. KAZEZ, J. Computationalism and the Causal Role of Content. Philosophical Studies,

### computational-mind#pt.p334
**文**：v. 75, p. 231-260, 1995. KELSO, J. Dynamic Patterns. Cambridge, MA: MIT Press, 1995. KLEIN, C. Two Paradigms for Individuating Implementations. Journal of Cognitive

### computational-mind#pt.p335
**文**：Science, v. 13, p. 167-179, 2012. KRIEGESGORTE, K. Deep Neural Networks: A New Framework for Modeling

### computational-mind#pt.p336
**文**：Biological Vision and Brain Information Processing. Annual Review of Vision Science, v. 1, p. 417-446, 2015. KRIEGESGORTE, K.; DOUGLAS, P. Cognitive Computational Neuroscience. Nature

### computational-mind#pt.p337
**文**：Neuroscience, v. 21, p. 1148-1160, 2018. KRISHEVSKY, A.; SUTSKEVER, I.; HINTON, G. ImageNet Classification with Deep

### computational-mind#pt.p338
**文**：Convolutional Neural Networks. Advances in Neural Information Processing Systems, v. 25, p. 1097-1105, 2012. KROTOV, D.; HOPFIELD, J. Unsupervised Learning by Competing Hidden Units.

### computational-mind#pt.p339
**文**：Proceedings of the National Academy of Sciences, v. 116, p. 7723- 7731, 2019. LADYMAN, J. What Does it Mean to Say that a Physical System Implements a

### computational-mind#pt.p340
**文**：Computation? Theoretical Computer Science, v. 410, p. 376-383, 2009. LECUN, Y.; BENGIO, Y.; HINTON, G. Deep Learning. Nature, v. 521, p. 436-444, 2015. LEWIS, D. Lucas against Mechanism. Philosophy, v. 44, p. 231-3, 1969. LEWIS, D. Psychophysical and Theoretical Identifications. Australasian Journal

### computational-mind#pt.p341
**文**：of Philosophy, v. 50, p. 249-58, 1972. LEWIS, D. Lucas Against Mechanism II. Canadian Journal of Philosophy, v. 9, p.

### computational-mind#pt.p342
**文**：373-376, 1979. LEWIS, D. Reduction of Mind. In: GUTTENPLAN, S. (Ed.). A Companion to the

### computational-mind#pt.p343
**文**：Philosophy of Mind. Oxford: Blackwell, 1994. LIZIER, J.; FLECKER, B.; WILLIAMS, P. Towards a Synergy-based Account of

### computational-mind#pt.p344
**文**：Measuring Information Modification. In: Proceedings of the 2013 IEEE Symposium on Artificial Life. Singapore, 2013, p. 43-51.

### computational-mind#pt.p345
**文**：LUCAS, J. Minds, Machines, and Gödel. Philosophy, v. 36, p. 112-137, 1961. LUDWIG, K.; SCHNEIDER, S. Fodor’s Critique of the Classical Computational

### computational-mind#pt.p346
**文**：Theory of Mind. Mind and Language, v. 23, p. 123-143, 2008. MA, W. Bayesian Decision Models: A Primer. Neuron, v. 104, p. 164-175, 2019. MAASS, W. Networks of Spiking Neurons: The Next Generation of Neural Network

### computational-mind#pt.p347
**文**：Models. Neural Networks, v. 10, p. 1659-1671, 1997. MACLENNAN, B. Analog Computation. In: MEYERS, R. (Ed.). Computational

### computational-mind#pt.p348
**文**：Complexity. New York: Springer, 2012. MARBLESTONE, A.; WAYNE, G.; KORDING, K. Toward an Integration of Deep

### computational-mind#pt.p349
**文**：Learning and Neuroscience. Frontiers in Computational Neuroscience, v. 10, p. 1-41, 2016. MARCUS, G. The Algebraic Mind. Cambridge, MA: MIT Press, 2001. MARR, D. Vision. San Francisco: W.H. Freeman, 1982. MCCLELLAND, J.; RUMELHART, D.; HINTON, G. The Appeal of Parallel Distributed

### computational-mind#pt.p350
**文**：Processing. In: RUMELHART et al (1986), p. 3-44. MCCLELLAND, J.; RUMELHART, D.; PDP Research GROUP. Parallel Distributed

### computational-mind#pt.p351
**文**：Processing. Cambridge, MA: MIT Press, 1987. MCCULLOCH, W.; PITTS, W. A Logical Calculus of the Ideas Immanent in Nervous

### computational-mind#pt.p352
**文**：Activity. Bulletin of Mathematical Biophysics, v. 7, p. 115-133, 1943. MCDERMOTT, D. Mind and Mechanism. Cambridge, MA: MIT Press, 2001. MENDOLA, J. Anti-Externalism. Oxford: Oxford University Press, 2008. MILKOWSKI, M. Explaining the Computational Mind. Cambridge, MA: MIT Press, 2013. MILLER, P. An Introductory Course in Computational Neuroscience. Cambridge,

### computational-mind#pt.p353
**文**：MA: MIT Press, 2018. MOLE, C. Dead Reckoning in the Desert Ant: A Defense of Connectionist Models.

### computational-mind#pt.p354
**文**：Review of Philosophy and Psychology, v. 5, p. 277-290, 2014. MURPHY, K. Machine Learning: A Probabilistic Perspective. Cambridge, MA:

### computational-mind#pt.p355
**文**：MIT Press, 2012. NAGEL, E.; NEWMAN, J. Gödel’s Proof. New York: New York University Press, 1958. NASELARIS, T. et al. Cognitive Computational Neuroscience: A New Conference

### computational-mind#pt.p356
**文**：for an Emerging Discipline. Trends in Cognitive Science, v. 22, p. 365- 367, 2018. NEWELL, A. Computer Science as Empirical Inquiry: Symbols and Search.

### computational-mind#pt.p357
**文**：Communications of the ACM, v. 19, p. 113-126, 1976. NEWELL, A. Unified Theories of Cognition. Cambridge: Harvard University Press, 1990.

### computational-mind#pt.p358
**文**：NEWELL, A.; SIMON, H. The Logic Theory Machine: A Complex Information

### computational-mind#pt.p359
**文**：Processing System. IRE Transactions on Information Theory, v. IT-2, 3, p. 61-79, 1956. OCKHAM, W. Summa Logicae, in his Philosophical Writings, A Selection.

### computational-mind#pt.p360
**文**：London: Nelson, 1957. O’KEEFE, J.; NADEL, L. The Hippocampus as a Cognitive Map. Oxford: Clarendon

### computational-mind#pt.p361
**文**：University Press, 1978. ORHAN, A.; MA, W. Efficient Probabilistic Inference in Generic Neural Networks

### computational-mind#pt.p362
**文**：Trained with Non-probabilistic Feedback. Nature Communications, v. 8, p. 1-14, 2017. PEACOCKE, C. A Study of Concepts. Cambridge, MA: MIT Press, 1992. PEACOCKE, C. Externalist Explanation. Proceedings of the Aristotelian Society,

### computational-mind#pt.p363
**文**：v. 67, p. 203-230, 1993. PEACOCKE, C. Content, Computation, and Externalism. Mind and Language, v.

### computational-mind#pt.p364
**文**：9, p. 303-335, 1994. PEACOCKE, C. Computation as Involving Content: A Response to Egan. Mind and

### computational-mind#pt.p365
**文**：Language, v. 14, p. 195-202, 1999. PENROSE, R. The Emperor’s New Mind: Concerning Computers, Minds, and

### computational-mind#pt.p366
**文**：the Laws of Physics. Oxford: Oxford University Press, 1989. PERRY, J. Broadening the Mind. Philosophy and Phenomenological Research,

### computational-mind#pt.p367
**文**：v. 58, p. 223-231, 1998. PIANTADOSI, S.; TENENBAUM, J.; GOODMAN, N. Bootstrapping in a Language

### computational-mind#pt.p368
**文**：of Thought. Cognition, v. 123, p. 199-217, 2012. PICCININI, G. Functionalism, Computationalism, and Mental States. Studies in

### computational-mind#pt.p369
**文**：History and Philosophy of Science, v. 35, p. 811-833, 2004. PICCININI, G. Computing Mechanisms. Philosophy of Science, v. 74, p. 501-526, 2007. PICCININI, G. Computation Without Representation. Philosophical Studies, v.

### computational-mind#pt.p370
**文**：137, p. 205-241, 2008a. PICCININI, G. Some Neural Networks Compute, Others Don’t. Neural Networks,

### computational-mind#pt.p371
**文**：v. 21, p. 311-321, 2008b. PICCININI, G. The Resilience of Computationalism. Philosophy of Science, v. 77,

### computational-mind#pt.p372
**文**：p. 852-861, 2010. PICCININI, G. Computationalism. In: MARGOLIS, E.; SAMUELS, R.; STICH, S.

### computational-mind#pt.p373
**文**：(Eds.). The Oxford Handbook of Philosophy and Cognitive Science. Oxford: Oxford University Press, 2012.

### computational-mind#pt.p374
**文**：PICCININI, G. Physical Computation: A Mechanistic Account. Oxford: Oxford

### computational-mind#pt.p375
**文**：University Press, 2015. PICCININI, G.; BAHAR, S. Neural Computation and the Computational Theory of

### computational-mind#pt.p376
**文**：Cognition. Cognitive Science, v. 37, p. 453-488, 2013. PICCININI, G.; SCARANTINO, A. Computation vs. Information processing: Why

### computational-mind#pt.p377
**文**：their Difference Matters to Cognitive Science. Studies in History and Philosophy of Science, v. 41, p. 237-246, 2010. PICCININI, G.; SHAGRIR, O. Foundations of Computational Neuroscience. Current

### computational-mind#pt.p378
**文**：Opinion in Neurobiology, v. 25, p. 25-30, 2014. PINKER, S. So How Does the Mind Work?. Mind and Language, v. 20, p. 1-24, 2005. PINKER, S.; PRINCE, A. On Language and Connectionism. Cognition, v. 28, p.

### computational-mind#pt.p379
**文**：73-193, 1988. POUGET, A. et al. Probabilistic Brains: Knowns and Unknowns. Nature Neuroscience,

### computational-mind#pt.p380
**文**：v. 16, p. 1170-1178, 2013. PUTNAM, H. Psychophysical Predicates. In: CAPITAN, W; MERRILL, D. (Eds.).

### computational-mind#pt.p381
**文**：Art, Mind, and Religion. Pittsburgh: University of Pittsburgh Press, 1967. Reimpresso em PUTNAM (1975) como “The Nature of Mental States”, p. 429-440. PUTNAM, H. Mind, Language, and Reality: Philosophical Papers. Cambridge:

### computational-mind#pt.p382
**文**：Cambridge University Press, 1975. v. 2 PUTNAM, H. Realism and Reason: Philosophical Papers. Cambridge: Cambridge

### computational-mind#pt.p383
**文**：University Press, 1983. v. 3 PUTNAM, H. Representation and Reality. Cambridge, MA: MIT Press, 1988. PUTNAM, H. The Best of All Possible Brains? The New York Times, p. 7, 1994. PYLYSHYN, Z. Computation and Cognition. Cambridge, MA: MIT Press, 1984. QUINE, W. Word and Object. Cambridge, MA: MIT Press, 1960. RAMSEY, W.; STICH, S.; RUMELHART. Philosophy and Connectionist Theory.

### computational-mind#pt.p384
**文**：Hillsdale: Lawrence Erlbaum Associates, 1991. RESCORLA, M. Chrysippus’s Dog as a Case Study in Non-Linguistic Cognition. In:

### computational-mind#pt.p385
**文**：LURZ, R. (Ed.). The Philosophy of Animal Minds. Cambridge: Cambridge University Press, 2009a. RESCORLA, M. Cognitive Maps and the Language of Thought. The British Journal

### computational-mind#pt.p386
**文**：for the Philosophy of Science, v. 60, p. 377-407, 2009b. RESCORLA, M. How to Integrate Representation into Computational Modeling, and

### computational-mind#pt.p387
**文**：Why We Should. Journal of Cognitive Science, v. 13, p. 1-38, 2012.

### computational-mind#pt.p388
**文**：RESCORLA, M. Against Structuralist Theories of Computational Implementation.

### computational-mind#pt.p389
**文**：British Journal for the Philosophy of Science, v. 64, p. 681-707, 2013. RESCORLA, M. The Causal Relevance of Content to Computation. Philosophy

### computational-mind#pt.p390
**文**：and Phenomenological Research, v. 88, p. 173-208, 2014a. RESCORLA, M. A Theory of Computational Implementation. Synthese, v. 191, p.

### computational-mind#pt.p391
**文**：1277-1307, 2014b. RESCORLA, M. Bayesian Perceptual Psychology. In: MATTHEN, M. (Ed.).. The

### computational-mind#pt.p392
**文**：Oxford Handbook of the Philosophy of Perception. Oxford: Oxford University Press, 2015. RESCORLA, M. From Ockham to Turing—and Back Again. In BOKULICH, A.;

### computational-mind#pt.p393
**文**：FLOYD, J. (Eds.). Turing 100: Philosophical Explorations of the Legacy of Alan Turing, (Boston Studies in the Philosophy and History). Springer, 2017a. RESCORLA, M. Levels of Computational Explanation”. In: POWERS, T. (Ed.).

### computational-mind#pt.p394
**文**：Philosophy and Computing: Essays in Epistemology, Philosophy of Mind, Logic, and Ethics. Cham: Springer, 2017b. RESCORLA, M. A Realist Perspective on Bayesian Cognitive Science. In: NES, A.;

### computational-mind#pt.p395
**文**：CHAN, T. (Eds.).. Inference and Consciousness. New York: Routledge, 2020. ROGERS, T.; MCCLELLAND, J. Parallel Distributed Processing at 25: Further

### computational-mind#pt.p396
**文**：Explorations of the Microstructure of Cognition. Cognitive Science, v. 38, p. 1024-1077, 2014. RUMELHART, D. The Architecture of Mind: A Connectionist Approach. In: POSNER,

### computational-mind#pt.p397
**文**：M. (Ed.). Foundations of Cognitive Science. Cambridge, MA: MIT Press, 1989. RUMELHART, D.; HINTON, G.; WILLIAMS, R. Learning Representations by Back-

### computational-mind#pt.p398
**文**：propagating Errors. Nature, v. 323, p. 533-536, 1986. RUMELHART, D.; MCCLELLAND, J. PDP Models and General Issues in Cognitive

### computational-mind#pt.p399
**文**：Science. In: RUMELHART et al (1986), p. 110-146. RUMELHART, D.; MCCLELLAND, J.; PDP RESEARCH GROUP. Parallel Distributed

### computational-mind#pt.p400
**文**：Processing. Cambridge: MIT PRESS, 1986. RUPERT, R. Frege’s Puzzle and Frege Cases: Defending a Quasi-Syntactic Solution.

### computational-mind#pt.p401
**文**：Cognitive Systems Research, v. 9, p. 76-91, 2008. RUPERT, R. Cognitive Systems and the Extended Mind. Oxford: Oxford University

### computational-mind#pt.p402
**文**：Press, 2009. RUSSELL, S.; NORVIG, P. Artificial Intelligence: A Modern Approach. New York:

### computational-mind#pt.p403
**文**：Prentice Hall, 2010.

### computational-mind#pt.p404
**文**：SAWYER, S. There Is No Viable Notion of Narrow Content. In: MCLAUGHLIN, B.;

### computational-mind#pt.p405
**文**：COHEN, J. (Eds.). Contemporary Debates in Philosophy of Mind. Malden: Blackwell, 2000. SCHNEIDER, S. Direct Reference, Psychological Explanation, and Frege Cases.

### computational-mind#pt.p406
**文**：Mind and Language, v. 20, p. 423-447, 2005. SCHNEIDER, S. The Language of Thought: A New Philosophical Direction.

### computational-mind#pt.p407
**文**：Cambridge, MA: MIT Press, 2011. SEARLE, J. Minds, Brains, and Programs. Behavioral and Brain Sciences, v. 3,

### computational-mind#pt.p408
**文**：p. 417-457, 1980. SEARLE, J. Is the Brain a Digital Computer? Proceedings and Addresses of the

### computational-mind#pt.p409
**文**：American Philosophical Association, v. 64, p. 21-37, 1990. SEGAL, G. A Slim Book About Narrow Content. Cambridge, MA: MIT Press, 2000. SHAGRIR, O. Content, Computation, and Externalism. Mind, v. 110, p. 369-400, 2001. SHAGRIR, O. Why We View the Brain as a Computer. Synthese, v. 153, p. 393-416, 2006. SHAGRIR, O. Review of Explaining the Computational Theory of Mind, by Marcin

### computational-mind#pt.p410
**文**：Milkowski. Notre Dame Review of Philosophy, 2014. SHAGRIR, O. In Defense of the Semantic View of Computation. Synthese, v. 197,

### computational-mind#pt.p411
**文**：n. 9, p. 4083-4108, 2020. SHANNON, C. A Mathematical Theory of Communication. Bell System Technical

### computational-mind#pt.p412
**文**：Journal, v. 27, p. 379-423, 623-656, 1948. SHAPIRO, S. Truth, Mechanism, and Penrose’s New Argument. Journal of

### computational-mind#pt.p413
**文**：Philosophical Logic, v. 32, p. 19-42, 2003. SHEA, N. Naturalizing Representational Content. Philosophy Compass, v. 8, p.

### computational-mind#pt.p414
**文**：496-509, 2013. SHEA, N. Representation in Cognitive Science. Oxford: Oxford University Press, 2018. SIEG, W. On Computability. In: IRVINE, A. (Ed.). Philosophy of Mathematics.

### computational-mind#pt.p415
**文**：Burlington: Elsevier, 2009. SIEGELMANN, H.; SONTAG, E. Turing Computability with Neural Nets. Applied

### computational-mind#pt.p416
**文**：Mathematics Letters, v. 4, p. 77-80, 1991. SIEGELMANN, H.; SONTAG, E. On the Computational Power of Neural Nets.

### computational-mind#pt.p417
**文**：Journal of Computer and Science Systems, v. 50, p. 132-150, 1995. SILVERBERG, A. Chomsky and Egan on Computational Theories of Vision. Minds

### computational-mind#pt.p418
**文**：and Machines, v. 16, p. 495-524, 2006. SLOMAN, A. The Computer Revolution in Philosophy. Hassocks: The Harvester

### computational-mind#pt.p419
**文**：Press, 1978.

### computational-mind#pt.p420
**文**：SMOLENSKY, P. On the Proper Treatment of Connectionism. Behavioral and Brain

### computational-mind#pt.p421
**文**：Sciences, v. 11, p. 1-74, 1988. SMOLENSKY, P. Connectionism, Constituency, and the Language of Thought. In:

### computational-mind#pt.p422
**文**：FODOR; HIS CRITICS, B.; REY, G. (Eds.). Meaning in Mind. Cambridge: Blackwell, 1991. SPERBER, D. In Defense of Massive Modularity. In: DUPOUX, E. (Ed.). Language,

### computational-mind#pt.p423
**文**：Brain, and Cognitive Development: Essays in Honor of Jacques Mehler. Cambridge, MA: MIT Press, 2002. SPREVAK, M. Computation, Individuation, and the Received View on Representation.

### computational-mind#pt.p424
**文**：Studies in History and Philosophy of Science, v. 41, p. 260-270, 2010. SPREVAK, M. Triviality Arguments About Computational Implementation. In: SPREVAK

### computational-mind#pt.p425
**文**：& COLOMBO (2019). SPREVAK, M. Two Kinds of Information Processing in Cognition. Review of

### computational-mind#pt.p426
**文**：Philosophy and Psychology, v. 11, p. 591-611, 2020. SPREVAK, M.; COLOMBO, M. (Eds.). The Routledge Handbook of the Computational

### computational-mind#pt.p427
**文**：Mind. New York: Routledge, 2019. STALNAKER, R. Context and Content. Oxford: Oxford University Press, 1999. STICH, S. From Folk Psychology to Cognitive Science. Cambridge, MA: MIT

### computational-mind#pt.p428
**文**：Press, 1983. THELEN, E.; SMITH, L. A Dynamical Systems Approach to the Development of

### computational-mind#pt.p429
**文**：Cognition and Action. Cambridge, MA: MIT Press, 1994. THRUN, S.; BURGARD, W.; FOX, D. Probabilistic Robotics. Cambridge, MA: MIT

### computational-mind#pt.p430
**文**：Press, 2006. THRUN, S.; MONTEMERLO, M.; DAHLKAMP, H. Stanley: The Robot That Won the

### computational-mind#pt.p431
**文**：DARPA Grand Challenge. Journal of Field Robotics, v. 23, p. 661-692, 2006. TOLMAN, E. Cognitive Maps in Rats and Men. Psychological Review, v. 55, p.

### computational-mind#pt.p432
**文**：189-208, 1948. TRAPPENBERG, T. Fundamentals of Computational Neuroscience. Oxford:

### computational-mind#pt.p433
**文**：Oxford University Press, 2010. TURING, A. On Computable Numbers, with an Application to the Entscheidungsproblem.

### computational-mind#pt.p434
**文**：Proceedings of the London Mathematical Society, v. 42, p. 230-265, 1936. TURING, A. Computing Machinery and Intelligence. Mind, v. 49, p. 433-460, 1950. VAN GELDER, T. Compositionality: A Connectionist Variation on a Classical Theme.

### computational-mind#pt.p435
**文**：Cognitive Science, v. 14, p. 355-384, 1990. VAN GELDER, T.; PORT, R. It’s About Time: An Overview of the Dynamical Approach

### computational-mind#pt.p436
**文**：to Cognition. In: PORT, R.; VAN GELDER, T. (Eds.). Mind as Motion:

### computational-mind#pt.p437
**文**：Explorations in the Dynamics of Cognition. Cambridge, MA: MIT Press, 1995. VARELA, F.; THOMPSON, E.; ROSCH, E. The Embodied Mind: Cognitive Science

### computational-mind#pt.p438
**文**：and Human Experience. Cambridge, MA: MIT Press, 1991. VON NEUMANN, J. First Draft of a Report on the EDVAC. Philadelphia, PA: Moore

### computational-mind#pt.p439
**文**：School of Electrical Engineering, University of Pennsylvania, 1945. WAKEFIELD, J. Broad versus Narrow Content in the Explanation of Action: Fodor

### computational-mind#pt.p440
**文**：on Frege Cases. Philosophical Psychology, v. 15, p. 119-133, 2002. WEISKOPF, D. The Place of Time in Cognition. British Journal for the Philosophy

### computational-mind#pt.p441
**文**：of Science, v. 55, p. 87-105, 2004. WHITEHEAD, A.; RUSSELL, B. Principia Mathematica, v. 1, 1925. WILSON, R. What Computers (Still, Still) Can’t Do. New Essays in Philosophy of

### computational-mind#pt.p442
**文**：Language and Mind, v. 30, p. 407-425, 2005. YABLO, S. Wide Causation. Philosophical Perspectives, v. 11, p. 251-281, 1997. YABLO, S. Causal Relevance. Philosophical Issues, v. 13, p. 316-327, 2003. ZEDNIK, C. Computational Cognitive Neuroscience (Sprevak, Colombo, Eds.), 2019. ZYLBERBERG, A. et al. The Human Turing Machine. Trends in Cognitive Science,

### computational-mind#pt.p443
**文**：v. 15, p. 293-300, 2011.


---

## 通读判定（2026-12-24，agent:pt2-e）

- 段数：443（对齐 0 行）
- 结论：**query**
- 明细：`eval/issues/pt-sif-ufpel-15522402__computational-mind.tsv`（38 条：typo 15、punctuation 6、structure 4、citation 3、residue 2、omission 2、translation 2、term 2、meta 1、wording 1）
- 实质发现：SIF 第四卷（2022，葡译自 SEP Spring 2020）；正文 p001–p252 完整（英文本 body 218 行，含目录 26 行；正文年份/引文覆盖比对无缺项），无整节删略；参考文献 p254–p443 共 190 段逐行断裂。最重：①正文 28 处跨页/脚注断句（p011/012、020/022、093/095、153/155 等）＋17 个脚注段插入正文流；②p003 英文授权声明整段未译；③p024/p025 两个 SEP 词条名空缺（the Turing test、logic and artificial intelligence）；④p108 hopeless 误作“desanimador”；⑤TCM/TCCM 缩写混用至少 11 处，Neural Engineering Framework 两译名；⑥分号全篇 260 处为 U+037E 希腊问号；⑦书目 p266/p422/p441 编者或书名错位。另：Bowie“11: 79–285”、Kriegesgorte、Krishevsky、“Philosophical Psychology 63”、§4.4、Wakefield (2002) 重出等均见英文原版，属源侧问题，未计为译本缺陷。
