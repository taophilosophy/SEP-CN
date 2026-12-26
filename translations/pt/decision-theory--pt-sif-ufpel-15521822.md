<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15521822__decision-theory", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "decision-theory", "sep_edition": "Winter 2020", "retrieved": "2026-12-22"} -->

# Katie Steele (ANU) e H. Orri Stefánsson (Stockholm University)

(II) Teoria da Decisão*

Katie Steele (ANU) e H. Orri Stefánsson (Stockholm University)

Tradução: Ramiro de Ávila Peres (BCB) Revisão: Mariana Kuhn de Oliveira (CEBRAP)

A teoria da decisão se preocupa com o raciocínio subjacente às escolhas de um agente, seja uma escolha banal entre pegar o ônibus ou pegar um táxi, ou uma escolha mais abrangente sobre se deve ou não seguir uma carreira política exigente (note que “agente" aqui significa uma entidade, geralmente uma pessoa física, que é capaz de deliberação e ação). O pensamento padrão é que o que um agente faz em qualquer ocasião é completamente determinado por suas crenças e desejos/valores, mas isso não é incontroverso, como será observado abaixo. Em qualquer caso, a teoria da decisão é tanto uma teoria de crenças, desejos e outras atitudes relevantes quanto uma teoria da escolha; o que importa é como essas várias atitudes (chamadas de "atitudes de preferência") coexistem entre si.

* STEELE, K.; STEFÁNSSON, H. O. Decision Theory. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Winter Edition. Stanford, CA: The Metaphysics Research Lab, 2020. Disponível em: <https://plato.stanford.edu/archives/win2020/entries/> decision-theory/.

The following is the translation of the entry on “Decision Theory” by Katie Steele and H. Orri Stefánsson in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <<https://plato.stanford.edu/archives/win2020/> entries/decision-theory/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. The current version is located at a <https://plato.stanford.edu/entries/ethics-business/> We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.

O foco deste verbete é a teoria da decisão normativa. Ou seja, a principal questão de interesse é que critérios as atitudes de preferência de um agente devem satisfazer em quaisquer circunstâncias genéricas. Isso equivale a uma abordagem mínima de racionalidade, que, dada a situação em questão, deixa de lado questões mais substanciais sobre preferências apropriadas, e crenças razoáveis. A questão chave neste sentido é o tratamento da incerteza. A teoria da decisão normativa ortodoxa, a teoria da utilidade esperada (UE), diz essencialmente que, em situações de incerteza, deve-se preferir a opção com maior desejabilidade ou valor esperado (observe que, neste contexto, “desejabilidade” e “valor” devem ser entendidos como desejabilidade / valor de acordo com o agente em questão). Esta simples máxima será o foco de grande parte da nossa discussão.

A estrutura deste verbete é a seguinte: A seção 1 discute a noção básica de "preferências sobre prospectos", que está no âmago da teoria da decisão. A seção 2 descreve o desenvolvimento da teoria da decisão normativa em termos de medidas de preferências cada vez mais poderosas e flexíveis. A seção 3 discute as duas versões mais conhecidas da teoria da UE. A seção 4 considera o significado mais amplo da teoria da UE para a ação prática, inferência e avaliação. A Seção 5 volta-se para os desafios proeminentes da teoria da UE, enquanto a Seção 6 aborda decisões sequenciais e como este cenário mais rico se enquadra nos debates sobre preferências racionais.

1. O que são preferências sobre prospectos?

Os dois conceitos centrais na teoria da decisão são preferências e prospectos (ou o equivalente, opções)5 . Grosso modo, dizemos (neste verbete) que um agente "prefere" a "opção" A em relação à B no caso de, para o agente em questão, A ser mais desejável ou digna de escolha do que B. Esta definição aproximada deixa

5 N.T.: Embora, após a tradução do livro de divulgação científica Rápido e Devagar, de Daniel Kahneman, a tradução do termo prospect por “perspectiva” tenha se disseminado, “prospecto” ainda é o que melhor guarda o sentido com que prospect é usado na literatura em economia, que se refere a uma noção mais técnica de “opção” - sem a ambiguidade que a expressão “perspectiva” tem na linguagem comum, na qual denota outras noções, como “ponto de vista”.

claro que a preferência é uma atitude comparativa, a saber, a atitude de comparar opções em termos de quão desejáveis elas são. Além disso, há espaço para discussão sobre o que são as preferências em relação às opções, ou em outras palavras, o que nos interessa quando falamos das preferências de um agente (ou de nós mesmos) em relação às suas opções. Esta seção considera algumas questões elementares de interpretação que preparam o terreno para a introdução (na próxima seção) das tabelas de decisão e da regra de utilidade esperada que, para muitos, é o tópico familiar da teoria da decisão. Outras questões interpretativas relativas a preferências e prospectos serão abordadas posteriormente, à medida que surgirem.

Procedamos, no entanto, primeiro introduzindo candidatas a propriedades básicas da preferência (racional) sobre as opções, para só então voltar às questões de interpretação. Como já mencionado, a preferência diz respeito à comparação entre opções; ela é uma relação entre opções. Para um domínio de opções, falamos de ordenação de preferências de um agente, sendo ela a ordem das alternativas que é gerada pela preferência do agente entre quaisquer duas opções naquele domínio.

No que se segue, ⪯ representa uma relação de preferência fraca, ou seja, a relação "... não é preferida a ...". Logo, A ≼ B significa que o agente em que estamos interessados considera a opção B ao menos tão preferível quanto a A. A partir da preferência fraca se pode definir a preferência estrita, ≺, como segue: A ≺ B ⇔ A ≼ B & ¬ (B ⪯ A) – onde “¬X” significa “não é o caso que X”. Já a relação de indiferença ∼ é definida como: A ∼ B ⇔ A ⪯ B & B ⪯ A6 . Isto significa que o agente que nos interessa está igualmente interessado em A e B.

Dizemos que ⪯ ordena fracamente um conjunto S de opções quando quer que satisfaça os seguintes axiomas:

Axioma 1 (Completude) Para qualquer A, B ∈ S: ou A ⪯ B, ou B ⪯ A. Axioma 2 (Transitividade) Para qualquer A, B, C ∈ S: se A ⪯ B e B ⪯ C, então A ⪯ C

6 N.T.: Ou seja, preferir estritamente A a B implica preferir fracamente A a B, mas não o inverso; e indiferença entre A e B implica preferir fracamente A a B, e, também, o inverso.

O exposto pode ser tomado como uma caracterização preliminar da preferência racional sobre as opções. No entanto, mesmo esta caracterização limitada é controversa, e aponta para interpretações divergentes de "preferências sobre prospectos/opções".

Comecemos com o axioma Completude, que diz que um agente pode comparar, em termos da relação de preferência fraca, todos os pares de opções em S. Se a Completude é ou não uma restrição plausível de racionalidade depende tanto do tipo de opções que estão sendo consideradas, quanto de como interpretamos as preferências sobre essas opções. Se o conjunto de opções inclui todos os tipos de estados de coisas, então a Completude não é imediatamente convincente. Por exemplo, é questionável se um agente deve ser capaz de comparar a opção pela qual duas pessoas adicionais no mundo são alfabetizadas com a opção pela qual duas pessoas adicionais atingem a idade de sessenta anos. Se, por outro lado, todas as opções do conjunto são bastante semelhantes entre si, digamos, todas as opções são carteiras de investimento, então a completude é mais convincente. Mas mesmo se nós não restringirmos os tipos de opções em consideração, a questão de saber se a Completude deve ou não ser satisfeita depende do significado de preferência. Por exemplo, se as preferências representam apenas comportamento de escolha ou disposições de escolha, como fazem em concordância com a "teoria da preferência revelada" popular entre os economistas (vide SEN, 1973), então a completude é automaticamente satisfeita, assumindo que uma escolha deve ser inevitavelmente feita. Em contraste, se as preferências são entendidas mais como atitudes mentais, ou seja, elas são tipicamente consideradas juízos sobre se uma opção é melhor ou mais desejável do que outra, então as dúvidas sobre a Completude aludidas acima são pertinentes. Para uma discussão mais aprofundada, consulte Mandler (2001).

A maioria dos filósofos e teóricos da decisão subscrevem esta última interpretação de preferência como uma espécie de julgamento que explica, em vez de ser idêntica a algo, as disposições de escolha e o comportamento de escolha resultante (vide HAUSMAN 2011a, 2011b; DIETRICH; LIST, 2016a, 2016b; BRADLEY, 2017. Consulte Thoma (2020b) e Vredenburgh (2020) para defesas recentes da teoria da preferência revelada, pelo menos no contexto da economia empírica. Além disso, muitos sustentam que a completude não é racionalmente exigida, tendo em vista que a racionalidade exige apenas os julgamentos que um agente realmente realiza, mas nada diz sobre se um julgamento deve ser realizado em primeiro lugar. No entanto, seguindo Richard Jeffrey (1983), a maioria dos teóricos das decisões

sugere que a racionalidade exige que as preferências sejam coerentemente extensíveis. Isso significa que, mesmo que suas preferências não sejam completas, deve ser possível completá-las sem violar nenhuma das condições racionalmente exigidas, em particular, a Transitividade.

Isto nos leva ao axioma da Transitividade, que diz que se uma opção B é fracamente preferível a A, e C é fracamente preferível a B, então C é fracamente preferível a A. Um desafio recente à Transitividade gira em torno de conjuntos heterogêneos de opções, conforme a discussão da Completude acima. Mas aqui se faz uma interpretação diferente de preferência na comparação de opções. A ideia é que as preferências, ou julgamentos de desejabilidade, podem ser sensíveis a uma condição de saliência. Por exemplo, suponha que a característica mais saliente ao comparar os carros A e B seja o quão rápido eles podem ser dirigidos, e B não é pior do que A neste aspecto; ainda assim, a característica mais saliente ao comparar carros B e C é o quão seguros eles são, e C não é pior do que B neste aspecto. Além disso, quando se comparam A e C, a característica mais marcante é quão belos eles são. Neste caso, alguns argumentam (TEMKIN, 2012) que não há razão para que a Transitividade deva ser satisfeita com respeito às preferências relativas a A, B e C. Outros (BROOME, 1991a) argumentam que a Transitividade é parte do próprio significado da relação “melhor que” (ou desejabilidade comparativa objetiva); se a preferência racional é um julgamento de melhoria ou desejabilidade, então a Transitividade não é negociável. Com relação ao exemplo do carro, Broome argumentaria que a desejabilidade de uma opção totalmente especificada não deve variar, simplesmente em virtude das outras opções com as quais ela é comparada. Isso quer dizer que ou o contexto de escolha afeta como o agente percebe a opção em questão, caso em que a descrição da opção deve refletir isso, ou então o contexto de escolha não afeta a opção. De qualquer forma, a Transitividade deve ser satisfeita.

Há uma defesa mais direta da Transitividade de preferências; uma defesa que depende das perdas certas que podem ocorrer a qualquer um que viole o axioma. Este é o chamado argumento da bomba de dinheiro (money pump) – confira Davidson et. al. (1955) para um argumento inicial deste tipo; mas, para discussão e revisão recentes deste argumento, consulte Gustafsson (2010; 2013). Ele se baseia na suposição de que se você acha X pelo menos tão desejável quanto Y, então você deve ficar feliz em trocar o último pelo primeiro. Suponha que você viole a Transitividade, ou seja, por você, pois, para você: A⪯B, B⪯C, mas C≺A. Além disso, suponha que você tenha atualmente a opção A. Então você deve estar disposto a trocar A por B. O mesmo vale para B e C: você deve estar disposto a

trocar B por C. Você prefere estritamente A a C, então você deve estar disposto a trocar C, mais alguma coisa (p. ex., alguma, quantia de dinheiro), por A. Mas agora você está na mesma situação em que você começou, a saber, tendo A, e não tendo B nem C – exceto pelo fato de que você ficou mais pobre! Assim, em poucos passos, cada um deles coerente com suas preferências, você se encontra em uma situação claramente pior, a parti de seu próprio ponto de vista, do que a situação original. O quadro se torna mais dramático se imaginarmos que o processo poderia ser repetido, transformando você em uma "bomba de dinheiro". Portanto, o argumento segue, há algo (instrumentalmente) irracional em suas preferências intransitivas. Se suas preferências fossem transitivas, então você não estaria vulnerável a escolher uma opção dominada e a servir como uma bomba de dinheiro. Portanto, suas preferências devem ser transitivas.

Embora as controvérsias acima mencionadas não tenham sido resolvidas, as seguintes hipóteses serão feitas no restante deste artigo: i) os objetos de preferência podem ser prospectos heterogêneos, incorporando um domínio rico e variado de propriedades, ii) a preferência entre opções é um julgamento de conveniência comparativa ou de capacidade de escolha, e iii) as preferências satisfazem tanto a Completude quanto a Transitividade (embora esta última condição seja revisitada na Seção 5). A questão que agora se coloca é se existem outras restrições gerais à preferência racional sobre as opções.

2. Medidas de utilidade para as preferências

Continuando nossa investigação das preferências racionais sobre os prospectos, a representação numérica (ou medida) das ordenações de preferência se tornará importante. As medidas numéricas em questão são conhecidas como funções de utilidade. Os dois principais tipos de função de utilidade que desempenharão um papel são a função de utilidade ordinal e a função de utilidade mais rica em informações, com valores em intervalos (ou cardinal).

2.1 Utilidade ordinal

Acontece que, uma vez que o conjunto de prospectos/opções S é finito, qualquer ordenação fraca das opções em S pode ser representada por uma função

de utilidade ordinal. Para ser mais preciso, digamos que u é uma função de utilidade de domínio S. Dizemos que a função u representa a preferência ⪯ entre as opções em S somente se:

1. Para qualquer A,B ∈ S: u(A) ≤ u(B ) ⇔ A ≤ B

Dito de outro modo, quando o acima exposto se mantém, a relação de preferência pode ser representada como maximização da utilidade, uma vez que ela sempre favorece a opção com maior utilidade.

A única informação contida em uma representação de utilidade ordinal é como o agente cujas preferências estão sendo representadas ordena as opções, a saber, da menos para a mais preferível. Isso significa que se u é uma função de utilidade ordinal que representa a ordenação ⪯, então qualquer função de utilidade u’ que seja uma transformação ordinal de u – isto é, qualquer transformação que também satisfaça o biconditional em (1) – representa ⪯ igualmente bem. Portanto, dizemos que uma função de utilidade ordinal é única apenas até às transformações ordinais.

O resultado apresentado acima pode ser resumido da seguinte forma:

Teorema 1 (Representação Ordinal). Seja S um conjunto finito e ⪯ uma relação de preferência fraca em S. Então, há uma função de utilidade ordinal que representa ⪯ apenas quando ⪯ é completa e transitiva.

Este teorema não deve ser muito surpreendente. Se ⪯ é completa e transitiva com relação a S, então as opções em S podem ser colocadas em uma ordem, da mais para a menos preferida, em que algumas opções podem cair na mesma posição (se forem consideradas igualmente desejáveis), mas sem haver ciclos, loops ou lacunas. O teorema 1 diz apenas que podemos atribuir números às opções de uma forma que represente esta ordem. Para uma prova simples do Teorema 1, exceto por uma relação de preferência rígida em vez de fraca, consulte Peterson (2009, p. 95).

Note que as utilidades ordinais não são, por assim dizer, matematicamente muito "poderosas". Não faz sentido, por exemplo, comparar as expectativas probabilísticas de diferentes conjuntos de utilidades ordinais. Por exemplo, considere os seguintes dois pares de prospectos: aos elementos do primeiro par são atribuídas

utilidades ordinais de 2 e 4, enquanto aos do segundo par são atribuídas utilidades ordinais de 0 e 5. Vamos especificar uma distribuição de probabilidade "plana" em cada caso, de modo que cada elemento dos dois pares corresponda a uma probabilidade de 0.5. Com relação a esta distribuição de probabilidade, a expectativa do primeiro par de utilidades ordinais é 3, que é maior que a expectativa de 2.5 do segundo par. No entanto, quando transformamos as utilidades ordinais de uma forma admissível – por exemplo, aumentando a utilidade mais alta do segundo par de 5 para 10 – a ordenação das expectativas se inverte; agora a comparação é entre 3 e 5. O significado deste ponto ficará mais claro a seguir, quando nos voltarmos à avaliação comparativa das loterias e escolhas arriscadas. Uma função de utilidade intervalada ou cardinal é necessária para avaliar loterias/prospectos de risco entre si de uma forma consistente. Da mesma forma, a fim de construir ou conceituar uma função de utilidade cardinal, tipicamente apela-se para preferências sobre as loterias. A esse respeito, consulte Alt (1936) para uma construção "sem risco" de utilidade cardinal, ou seja, uma que não apela à loterias.

2.2 Utilidade Cardinal

Para obter uma representação cardinal (com valores em intervalos) de utilidade para uma ordenação de preferências – ou seja, uma medida que representa não apenas a forma como um agente ordena as opções, mas também diz algo sobre a "distância" do desejo entre as opções – precisamos de uma configuração mais rica; o conjunto de opções e a correspondente ordem de preferência precisará ter mais estrutura do que a de uma medida de utilidade ordinal. Uma dessas abordagens, devida a John von Neumann e Oskar Morgenstern (1944), será exposta em detalhe abaixo. Por enquanto, é útil focar no tipo de opção que é fundamental para entender e construir uma função utilitária cardinal: as loterias7 .

Considere primeiro uma ordenação entre três opções comuns, por exemplo, três destinos de férias: Amsterdã, Bangkok e Cardiff, indicados respectivamente por A, B e C. Suponha que a ordem de suas preferências seja A≺B≺C. Esta informação é suficiente para representar ordinalmente seu juízo; lembre-se que

7 Nossa discussão sobre a cardinalização de utilidades é bastante semelhante à proposta por Resnik (1987, p. 88-91).

qualquer atribuição de utilidades é aceitável, desde que C receba um valor maior que B, e B um valor maior que A. Mas talvez queiramos saber mais do que o que se pode inferir de tal função de utilidade – queremos saber o quanto C é preferido em relação a B, comparado com o quanto B é preferido em relação a A. Por exemplo, pode ser que Bangkok seja considerada quase tão desejável quanto Cardiff, mas Amsterdã esteja muito longe de Bangkok, relativamente falando. Ou talvez Bangkok seja apenas marginalmente melhor do que Amsterdã, em comparação com a medida em que Cardiff é melhor que Bangkok. Este tipo de informação sobre a distância relativa entre opções, em termos de força de preferência ou desejabilidade, é precisamente o que é dado por uma função de utilidade com valores em intervalos (ou intervalados). O problema é como estabelecer esta informação.

Para resolver este problema, Ramsey (1926) e, mais tarde, von Neumann e Morgenstern (doravante vNM) fizeram a seguinte sugestão: construímos uma nova opção, uma loteria L que tem A e C como possíveis "prêmios", e descobrimos quais as chances que a loteria deve dar para que você fique indiferente entre esta loteria e passar as férias em Bangkok. A ideia básica é que o seu julgamento sobre Bangkok, em relação a Cardiff, por um lado, e Amsterdã, por outro, pode ser medido pelo nível de risco que a loteria deve distribuir entre Cardiff e Amsterdã até você a considerar tão desejável quanto Bangkok. Por exemplo, se você é indiferente entre Bangkok e uma loteria que oferece uma chance muito baixa de ganhar uma viagem a Cardiff, então você evidentemente não considera Bangkok muito melhor que Amsterdã, em relação a Cardiff; para você, mesmo uma pequena melhoria em relação a Amsterdã, ou seja, uma loteria com uma pequena chance de Cardiff em vez de Amsterdã, é suficiente para se igualar a Bangkok.

A análise acima pressupõe que as loterias são avaliadas em termos de sua capacidade de escolha ou desejabilidade esperada. Ou seja, a desejabilidade de uma loteria é, de fato, a soma das chances de cada prêmio multiplicada pela desejabilidade desse prêmio. Considere o seguinte exemplo: suponha que você fique indiferente entre a loteria e o feriado em Bangkok quando a chance da loteria resultar em um feriado em Cardiff é de 3/4. Chamemos esta loteria peculiar de L′. A ideia é que Bangkok está, portanto, a três quartos da escala de desejabilidade que tem Amsterdã na parte inferior e Cardiff na parte superior. Se estipularmos que u(A)=0 e u(C)=1, então u(B) = u(L′) = 3/4. Isto corresponde à desejabilidade esperada – ou, como é normalmente chamado, a utilidade esperada – da loteria, uma vez que u(L′) = 1/4 ⋅ 0 + 3/4 ⋅ 1 = 3/4. Ou seja, o valor da loteria é uma soma ponderada de probabilidade das utilidades de seus prêmios, onde o peso de cada prêmio é

determinado pela probabilidade de que a loteria resulte nesse prêmio.

Assim, vemos que uma medida de utilidade com valores em intervalos sobre as opções pode ser construída através da introdução de opções de loteria. Como o nome sugere, a medida da utilidade em valores em intervalos transmite informações sobre os tamanhos relativos dos intervalos entre as opções de acordo com alguma escala de desejabilidade. Ou seja, as utilidades são únicas após termos fixado o ponto de partida da nossa medida e a unidade da escala de desejabilidade. No exemplo acima, poderíamos, por exemplo, ter atribuído um valor de utilidade de 1 a A, e 5 a C e neste caso teríamos que atribuir um valor de utilidade de 4 a B, já que 4 é 3/4 do caminho entre 1 e 5. Em outras palavras, uma vez atribuído o valor da utilidade a A e C, a utilidade de L′ e, consequentemente, de B estão assim determinadas. Vamos chamar esta segunda função de utilidade u′. Ela está relacionada à nossa função original como segue: u′ = 4 ⋅ u+1. Esta relação sempre se mantém entre duas funções desse tipo: se u é uma função de utilidade com valores em intervalo que representa a ordenação de preferências, ⪯, e u′ é uma outra função de utilidade que também representa esta mesma ordenação de preferência, então existem constantes a e b, em que a deve ser positivo, tal que u′=a⋅u+b. Isto equivale a dizer que funções de utilidade com valor de intervalo são únicas apenas até a transformação linear positiva.

Antes de concluir esta discussão sobre medição da utilidade, devem ser mencionadas duas limitações relacionadas com as informações que tais medidas transmitem. Em primeiro lugar, como as utilidades das opções, sejam elas ordinais ou valoradas em intervalos, só podem ser determinadas em relação às utilidades de outras opções; não existe a utilidade absoluta de uma opção, pelo menos não sem outras suposições8 . Segundo, pelo mesmo raciocínio, nem as medidas de utilidade cardinais, nem as medidas de utilidade ordinárias, como aqui discutidas, são interpessoalmente comensuráveis no que diz respeito aos níveis e unidades de utilidade. A título de ilustração rápida, suponha que tanto você quanto eu tenhamos a ordenação de preferência descrita acima sobre as opções de férias: A≺B≺C. Suponha também que, de acordo com o acima descrito, nós dois somos indiferentes

8 As premissas adicionais precisariam relacionar opções particulares a níveis privilegiados particulares de utilidade; por exemplo, seria necessário argumentar que a ordenação de preferência de um agente racional deve incorporar, digamos, uma opção privilegiada de utilidade zero, caso em que as proporções de distâncias de utilidade dessa opção seriam significativas.

entre B e a loteria L′ que tem 3/4 de chance de resultar em C e 1/4 de chance de resultar em A. Podemos então dizer que me dar a opção de Cardiff, e a você a de Bangkok, equivaleria à mesma quantidade de "desejabilidade total" que conceder a você Cardiff e a mim Bangkok? Nós não temos condições de concluir isto. Nossa preferência compartilhada é, por exemplo, coerente com o fato de eu achar que passar as férias em Cardiff é um sonho tornado realidade enquanto você simplesmente acha isso o melhor de um lote de opções ruins. Além disso, nem temos o direito de dizer que a diferença de desejo entre Bangkok e Amsterdã é a mesma para você e para mim. Da minha perspectiva, o desejo das três opções pode variar desde viver o inferno até um sonho se tornando realidade, enquanto da sua, varia de ruim a muito ruim; ambas as avaliações são consistentes com a ordenação de preferências acima. Na verdade, ele pode ser válido para nossas preferências sobre todas as opções possíveis, incluindo as loterias: mesmo que compartilhemos a mesma ordenação total de preferências, pode ser que você esteja apenas com uma disposição negativa (não encontrando nenhuma opção tão boa), enquanto eu sou muito extremista – encontrando algumas opções excelentes, mas outras uma verdadeira tortura. Assim, as funções de utilidade, sejam elas de valor intervalado ou ordinais, não permitem comparações interpessoais significativas. No trabalho de Elster e Roemer (1993) há uma série de artigos discutindo essas questões. Consulte, também, o verbete da SEP sobre Teoria da Escolha Social.

2.3 O teorema da representação de von Neumann e Morgenstern (vNM)

A última seção forneceu uma representação das utilidades, com valores em intervalos, das preferências de uma pessoa em relação às loterias, na suposição de que as loterias são avaliadas em termos de utilidade esperada. Alguns podem achar isso um pouco rápido demais. Por que devemos assumir que as pessoas avaliam as loterias em termos de utilidades esperadas? O teorema vNM efetivamente suprime as lacunas no raciocínio ao chamar a atenção de volta para a relação de preferências. Além da Transitividade e da Completude, o teorema vNM introduz outros princípios que regem as preferências racionais sobre as loterias, e mostra que as preferências de um agente podem ser representadas como maximizando a utilidade esperada sempre que suas preferências satisfazem esses princípios.

Vamos primeiro definir, em termos formais, a utilidade esperada de uma loteria: seja Li uma loteria do conjunto L de loterias, Oik o resultado, ou prêmio, da

loteria Li que acontece com probabilidade pik. A utilidade esperada de Li é então definida como:

A equação vNM EU(Li)=˙∑k u(Oik)⋅pik A suposição feita anteriormente pode agora ser formalmente afirmada: 1. Para qualquer Li, Lj ∈ L: Li ⪯ Lj ⇔ EU(Li) ≤ EU(Lj)

Quando o acima exposto se aplica, dizemos que existe uma função de utilidade esperada que representa as preferências do agente; em outras palavras, o agente pode ser representado como maximizando a utilidade esperada. A questão que vNM aborda é: Que tipos de preferências podem ser assim representados? Para responder a esta pergunta, devemos voltar à relação de preferência subjacente (⪯) sobre o conjunto de opções; neste caso envolvendo loterias. O teorema vNM exige que o conjunto de loterias seja bastante extenso: ele é “fechado sob mistura de probabilidade", isto é, se Li, Lj ∈ L então loterias compostas que tenham Li e Lj como possíveis prêmios também pertencem a L (outro pressuposto técnico, que não será discutido em detalhe, é que as loterias compostas podem sempre ser reduzidas, de acordo com as leis de probabilidade, a simples loterias que envolvam apenas prêmios básicos).

Uma restrição básica de racionalidade na relação de preferência já foi discutida - ela ordena fracamente as opções (ou seja, ela satisfaz a transitividade e a completude). A seguinte notação será utilizada para introduzir os dois axiomas vNM adicionas: {pA, (1−p)B} denota uma loteria que resulta ou em A, com probabilidade p, ou B, com probabilidade 1-p.

Axioma 3 (Continuidade) Suponha A⪯B⪯C. Logo existe p ∈ [0,1] tal que: {pA, (1−p) C} ∼ B

Axioma 4 (Independência) Suponha A⪯B. Logo, para qualquer C e qualquer p ∈ [0,1]: {pA, (1−p)C} ⪯ {pB, (1−p)C}

Continuidade implica que nenhum resultado A é tão ruim que você não estaria disposto a fazer alguma aposta que poderia resultar em você terminar com esse resultado, mas poderia resultar ao invés disso em você terminar com um resultado (C) que você acha ser uma melhoria marginal em relação a seu status quo (B), desde que a chance de A seja pequena o suficiente. Intuitivamente, a Continuidade garante que as avaliações de um agente de loterias sejam adequadamente sensíveis às probabilidades dos prêmios das loterias.

A Independência implica que, quando duas alternativas têm a mesma probabilidade para algum resultado em particular, nossa avaliação das duas alternativas deve ser independente da nossa opinião sobre esse resultado em particular. Intuitivamente, isto significa que as preferências entre loterias devem ser regidas apenas pelas características em que as loterias diferem; as semelhanças entre as loterias devem ser efetivamente ignoradas.

Algumas pessoas consideram o axioma da Continuidade uma restrição injustificada à preferência racional. Existe alguma probabilidade p tal que você estaria disposto a aceitar uma aposta com a probabilidade (1 – p) de você ganhar $10 e a probabilidade de você perder sua vida? Muitas pessoas pensam que não há. No entanto, as mesmas pessoas presumivelmente atravessariam a rua para pegar uma nota de 10 dólares que eles haviam deixado cair. Porém, isso é apenas uma aposta que tem uma probabilidade muito pequena de morte por atropelamento, mas uma probabilidade muito maior de ganhar $10! De modo mais geral, embora as pessoas raramente pensem assim, elas constantemente fazem apostas que têm chances minúsculas de levar à morte iminente e chances correspondentes muito altas de alguma recompensa modesta. Toda vez que damos uma volta, dirigimos nosso carro, vamos a algum lugar, e assim por diante, há alguma chance de termos um acidente fatal. Mas, como as probabilidades desses acidentes são suficientemente pequenas, decidimos correr riscos.

A independência parece uma exigência de racionalidade quando considerada em abstrato. No entanto, há exemplos famosos onde as pessoas frequentemente violam a Independência sem parecerem irracionais. Esses exemplos envolvem complementaridades entre os possíveis resultados da loteria. Um exemplo particularmente conhecido é o chamado Paradoxo de Allais que o economista francês Maurice Allais (1953) introduziu pela primeira vez no início da década de 1950. O paradoxo gira em torno da comparação das preferências das pessoas sobre dois pares de loterias similares aos dados na Tabela 1. As loterias são descritas em termos dos prêmios associados a determinados bilhetes numerados, onde um

bilhete será sorteado aleatoriamente (por exemplo, resulta em um prêmio de US$2500 se um dos bilhetes numerados de 2 a 34 for sorteado).

Tabela 1. O paradoxo de Allais

Nessa situação, muitas pessoas preferem estritamente L2 a L1, mas também L3 a L4 (como evidenciado pelo seu comportamento de escolha e pelo seu testemunho), um par de preferências que serão chamadas de preferências de Allais9 . Uma maneira comum de racionalizar as preferências de Allais é que, na situação da primeira escolha, o risco de acabar sem nada ao invés de ter $ 2400 garantidos não justifica o aumento das chances de um prêmio maior. Na situação da segunda escolha, no entanto, o mínimo que se pode ganhar é $0, não importa qual escolha se faça. Portanto, nesse caso muitas pessoas pensam que o leve risco extra de $0 vale a chance de um prêmio melhor.

Embora o raciocínio acima possa parecer convincente, as preferências de Allais entram em conflito com o axioma da Independência. O seguinte é verdadeiro para ambas as situações de escolha: qualquer que seja a sua escolha, você receberá o mesmo prêmio se um dos ingressos da última coluna for sorteado. Portanto, a Independência implica que tanto a sua preferência entre L1 e L2 e sua preferência entre L3 e L4 devem ser independentes dos prêmios nessa coluna. Mas quando você ignora a última coluna, L1 se torna idêntico a L3 e L2 a L4. Portanto, se você preferir L2 a L1, mas L3 a L4, parece haver uma inconsistência na sua ordenação de preferência. E, definitivamente, há uma violação da Independência. Como

9 Veja Heap et al. (1992, cap. 3) para uma discussão acessível dos resultados empíricos sobre o paradoxo de Allais, bem como alguns modelos empíricos sugeridos em resposta ao paradoxo.

resultado, o par de preferências em discussão não pode ser representado como a maximização da utilidade esperada (por isso, o "paradoxo": muitas pessoas pensam que a Independência é uma exigência de racionalidade, mas querem também afirmar que não há nada de irracional nas preferências de Allais).

Os teóricos da decisão têm reagido de diferentes maneiras ao paradoxo de Allais. Essa questão será revisitada na Seção 5.2, quando os desafios à teoria da UE forem discutidos. O presente objetivo é simplesmente mostrar que Continuidade e Independência são restrições convincentes à preferência racional, embora elas tenham seus detratores. O resultado vNM provado pode ser resumido assim:

Teorema 2 (von Neumann-Morgenstern – vNM) Seja O um conjunto finito de resultados, L um conjunto de loterias correspondentes que é fechado sob mistura de probabilidade e ⪯ uma relação de preferência fraca em L. Então, ⪯ satisfaz os axiomas 1-4 se, e somente se, existir uma função u de O no conjunto dos números reais, que é única até transformação linear positiva, e em relação à qual ⪯ pode ser representada como maximizando a utilidade esperada.

David Kreps (1988) fornece uma ilustração acessível da prova deste teorema.

3. Tomando decisões reais

O teorema vNM é um resultado muito importante para medir a força das preferências de um agente racional sobre opções seguras (as loterias efetivamente facilitam representar uma medida cardinal sobre opções seguras). Mas isto não nos leva a tomar decisões racionais no mundo real; ainda não temos uma teoria de decisão. O teorema limita-se a avaliar opções que vêm com uma distribuição objetiva de probabilidade sobre resultados – uma situação que os teóricos e economistas muitas vezes descrevem como “escolha sob risco” (KNIGHT, 1921).

Na maioria das situações de escolha comum, os objetos de escolha, sobre os quais devemos ter ou formar preferências, não são assim. Ao contrário, os tomadores de decisão devem consultar suas próprias crenças sobre a probabilidade de um ou outro desfecho resultar de uma determinada opção. Decisões em tais

circunstâncias são frequentemente descritas como “escolhas sob incerteza” (KNIGHT, 1921). Por exemplo, considere a situação de uma montanhista decidindo se vai ou não tentar uma perigosa subida ao topo, na qual o fator chave para ela é o clima. Se ela tiver sorte, poderá ter acesso às estatísticas meteorológicas abrangentes para a região. No entanto, as estatísticas meteorológicas diferem da configuração da loteria, pois não determinam as probabilidades dos possíveis resultados de tentar versus não tentar alcançar o cume em um determinado dia. Não menos importante, a montanhista deve considerar quão confiante está no procedimento de coleta de dados, se as estatísticas são aplicáveis ao dia em questão, e assim por diante, ao avaliar suas opções em função do tempo.

Alguns dos resultados mais celebrados na teoria da decisão abordam, até certo ponto, esses desafios. Eles consistem em mostrar quais condições nas preferências sobre "opções do mundo real" são suficientes para a existência de um par de funções de utilidade e probabilidade em relação ao qual o agente pode ser representado como maximizando a utilidade esperada. A interpretação padrão é que, assim como a função de utilidade representa os desejos do agente, a função de probabilidade representa suas crenças. As teorias são referidas coletivamente como teoria da utilidade esperada subjetiva (SEU), pois dizem respeito às preferências de um agente sobre prospectos que são caracterizadas inteiramente em termos de suas próprias crenças e desejos (mas continuaremos a usar o rótulo mais simples de teoria da UE). Nesta seção, dois desses resultados serão brevemente discutidos: o de Leonard Savage (1954) e o de Richard Jeffrey (1965).

Note que estas teorias de decisão da UE aparentemente prescrevem duas coisas: (a) você deve ter atitudes de preferência consistentes, e (b) você deve preferir os meios para seus fins, ou pelo menos você deve preferir os meios que você avalia que levarão, em média, aos seus fins (BUCHAK, 2016). A questão que se coloca é: Qual a relação entre essas receitas? Os teoremas de representação da UE que serão delineados em breve parecem mostrar que, apesar das aparências, as duas prescrições são na verdade apenas uma: qualquer pessoa que tenha atitudes consistentes prefere os meios aos seus fins, e vice-versa. Mas o enigma continua sendo que há muitas maneiras de ter atitudes de preferência consistentes, e certamente nem todas elas equivalem a preferir os meios aos seus próprios fins verdadeiros. Vale a pena ter em mente este quebra-cabeças ao avaliar a teoria da UE em suas diversas facetas; ele surgirá novamente mais tarde.

3.1 A teoria de Savage

A teoria da decisão de Leonard Savage, como apresentada em seu (1954) The Foundations of Statistics, é sem dúvida a mais conhecida teoria normativa de escolha sob incerteza; em particular dentro da economia e das ciências da decisão. No livro, Savage apresenta um conjunto de axiomas que restringem as preferências sobre um conjunto de opções, garantindo a existência de um par de funções de probabilidade e utilidade em relação ao qual as preferências podem ser representadas como maximização da utilidade esperada. Quase três décadas antes da publicação do livro, Frank P. Ramsey (1926) havia proposto que um conjunto diferente de axiomas poderia gerar mais ou menos o mesmo resultado. No entanto, a teoria de Savage tem sido muito mais influente que a de Ramsey, talvez porque Ramsey não deu uma prova completa de seu resultado, nem forneceu muitos detalhes de como esta seria (BRADLEY, 2004). O resultado de Savage não será descrito aqui em todos os seus detalhes. Entretanto, os ingredientes e a estrutura de seu teorema serão expostos destacando seus pontos fortes e fracos.

As opções ou prospectos na teoria de Savage são semelhantes às loterias, exceto que os possíveis resultados não vêm com chances objetivas, mas dependem de se um determinado estado de coisas do mundo é real. De fato, os elementos primitivos na teoria de Savage são resultados10 e estados (do mundo). Os primeiros são os bons ou maus estados de coisas que, em última análise, afetam e importam para um agente, enquanto os segundos são as características do mundo sobre as quais o agente não tem controle e que são o locus de sua incerteza sobre o mundo. Conjuntos de estados são chamados de eventos. Esta distinção entre resultados e estados serve para separar claramente desejo e crença: os primeiros são, de acordo com a teoria de Savage, o alvo do desejo, enquanto os segundos são o alvo da crença.

As opções semelhantes a loterias sobre as quais o agente tem preferências são um rico conjunto de atos que efetivamente equivalem a todas as possíveis atribuições de resultados aos estados do mundo. Ou seja, os “atos” são funções do espaço de estados para o espaço de resultados, e a ordenação de preferências do agente é considerada como definida sobre todas essas possíveis funções. Alguns desses “atos” parecerão bastante sensatos: considere o ato que atribui ao evento

10 O próprio Savage usa o termo “consequências” ao invés de “resultados”.

"chove" o resultado "passeio molhado e miserável" e atribui ao evento "não chove" o resultado "passeio muito confortável". Este é aparentemente o ato de dar um passeio sem o guarda-chuva. Outros atos de Savage não parecerão tão sensatos, como o ato constante que atribui ao evento "chove" e "não chove" o mesmo resultado "passeio molhado e miserável" (note que os atos constantes proporcionam uma forma de incluir resultados seguros dentro da ordenação de preferência). O problema com este ato (e muitos outros) é que ele não corresponde a nada que um agente poderia, sequer em princípio, optar por fazer ou executar11 .

A distinção de Savage entre ato/estado(evento)/resultado pode ser naturalmente representada em forma de tabela, com linhas servindo como atos que produzem um determinado resultado para cada coluna de estado/evento. A Tabela 2 mostra os dois atos mencionados acima, mais um terceiro com que o tomador de decisão pode se importar: os atos i) "passear sem guarda-chuva", ii) "passear com guarda-chuva", e iii) o bizarro “ato constante”. É claro que o conjunto de atos necessários para o teorema de Savage envolve ainda mais atos que respondem por todas as combinações possíveis de estados e resultados.

Tabela 2. Tabela de decisão ao estilo de Savage

Antes de discutir os axiomas de Savage, falemos do resultado a que eles dão origem. A seguinte notação será utilizada: f, g, etc, são vários atos, ou seja, funções do conjunto S de estados do mundo no conjunto O de resultados, sendo o conjunto destas funções F. f(si) denota o resultado de f quando o estado si∈S é verdadeiro. A utilidade esperada de f, de acordo com a teoria de Savage, designada por U(f), é dada pela

11 Este problema de atos sem sentido é considerado por alguns o principal problema com o resultado de Savage (vide JOYCE, 1999, p. 108). Levantamos essa questão novamente abaixo quando discutimos os pontos fracos da teoria de Savage.

Equação de Savage U(f) = ∑ i u(f(si)) ⋅ P(si)

Savage demonstrou que o resultado pode ser enunciado da seguinte forma12 :

Teorema 3 (Savage). Seja ⪯ uma relação de preferência fraca em F. Se ⪯ satisfizer os axiomas de Savage, então o seguinte se aplica: ● A confiança do agente na atualidade dos estados em S pode ser representada por uma função de probabilidade única (e finitamente aditiva) P; ● a “força” de seus desejos pelos resultados em O pode ser representada por uma função de utilidade, que é única até a transformação linear positiva; ● e o par (P, u) dá lugar à função de utilidade esperada, U, que representa as suas preferências pelas alternativas em F ou seja, para qualquer f, g ∈ F: f ⪯ g ⇔ U(f) ≤ U(g)

O resultado acima pode parecer notável; em particular, o fato de que as preferências de uma pessoa podem determinar uma função de probabilidade única que representa suas crenças. Em um olhar mais atento, entretanto, é evidente que algumas de nossas crenças podem ser determinadas pelo exame de nossas preferências. Suponha que lhe seja oferecida uma escolha entre duas loterias, uma que resulte em você ganhar um belo prêmio se uma moeda der cara, mas sem receber nada se a moeda der coroa, e outra que resulte em você ganhar o mesmo prêmio se a moeda der coroa, mas não receber nada se a moeda der cara. Então, assumindo que a desejabilidade do prêmio (e, de modo similar, a de não haver prêmio) é independente de como a moeda cai, sua preferência entre as duas loterias deve ser inteiramente determinada por suas crenças comparativas para as duas maneiras como a moeda pode cair. Por exemplo, se você prefere estritamente a primeira loteria à segunda, isso sugere que você considera cara mais provável do que coroa.

12 Para simplificar, assumiremos que o conjunto O é finito, mas Savage provou um resultado semelhante para um conjunto O infinito.

A observação acima sugere que se podem medir as crenças comparativas de um agente, e talvez mais, a partir de suas preferências. Savage foi um passo além disso e definiu crenças comparativas em termos de preferências. Para afirmar a definição de Savage, seja .≾. uma relação de crença comparativa fraca, definida sobre o conjunto S de estados do mundo. (.≺. e .∼. são definidos em termos de .≾. da forma usual).

Definição 1 (Crença Comparativa). Suponha que E e F sejam dois eventos (ou seja, subconjuntos de S). Suponha que X e Y sejam dois resultados, e f e g dois atos, com as seguintes propriedades: ● f(si)=X para todo si∈E, mas f(si)=Y para todo si∉E, ● g(si)=X para todo si∈F, mas g(si)=Y para todo si∉F, ● Y⪯X. Logo, E .≾. F ⇔ f ⪯ g.

A definição 1 é baseada na simples observação de que geralmente se prefere associar um bom resultado a um evento mais provável do que a um menos provável. Mas a ideia de que isso define crenças comparativas pode parecer questionável. Poderíamos, por exemplo, imaginar pessoas que são instrumentalmente irracionais e, como resultado, deixam de preferir g a f, mesmo quando todas as condições acima se mantêm e elas acham F mais provável do que E. Além disso, esta definição levanta a questão de como definir as crenças comparativas daqueles que são indiferentes entre todos os resultados (ERIKSSON; HÁJEK, 2007). Talvez não existam tais pessoas (e o axioma de Savage P5 de fato deixa claro que seu resultado não se refere a tais pessoas). No entanto, parece que uma definição de crenças comparativas não deve impedir que tais pessoas, se existirem, tenham crenças comparativas. Savage sugere que esta definição de crenças comparativas é plausível à luz do seu axioma P4, que será enunciado a seguir. Em qualquer caso, ocorre que, quando as preferências de uma pessoa satisfazem os axiomas de Savage, podemos ler a partir de suas preferências uma relação de crença comparativa que pode ser representada por uma função de probabilidade (única).

Sem mais delongas, vamos enunciar, a seguir, os axiomas de Savage. Estes são entendidos como restrições à relação de preferência de um agente sobre um conjunto de atos, tal como descrito acima. O primeiro dos axiomas de Savage é o axioma básico de ordenação.

P1. (Ordenação) A relação ⪯ é completa e transitiva.

O próximo axioma lembra o axioma de Independência de vNM. Dizemos que a alternativa f “concorda com” g se, para qualquer estado no evento E, f e g produzem o mesmo resultado.

P2. Princípio da Coisa Segura (sure thing principle) Se f, g, e f′, g′ são tais que: ● f concorda com g e f′ concorda com g′ no evento ¬E, ● f concorda com f′ e g concorda com g′ no evento E, ● e f ⪯ g, então f′ ⪯ g′.

A ideia por trás do Princípio da Coisa Segura (PCS) é essencialmente a mesma que está por trás da Independência: como devemos ser capazes de avaliar cada resultado independentemente de outros resultados possíveis, podemos seguramente ignorar estados do mundo onde dois atos que estamos comparando produzem o mesmo resultado. Colocar o princípio em forma de tabela pode tornar isso mais aparente. A configuração envolve quatro atos com a seguinte forma:

A intuição por trás do PCS é que se g é fracamente preferível a f, então isso deve ser porque a consequência Y é considerada pelo menos tão desejável quanto X; o que pelo mesmo raciocínio implica que g′ é fracamente preferido a f′.

Savage também exige que a conveniência de um resultado seja independente do estado em que ele ocorre. Para formalizar esta exigência, Savage introduz a noção de evento nulo, definido da seguinte forma:

Definição 2 (Evento nulo) O evento E é nulo para qualquer alternativa f, g ∈ F, f∼g dado que E.

A intuição é que eventos nulos são aqueles eventos que um agente tem certeza de que não ocorrerão. Se, e somente se, um agente tiver a certeza de que E não ocorrerá, então ele é indiferente quanto ao resultado, no caso de E, dos atos diante dele. O seguinte axioma estipula então que saber qual é o estado real não afeta a ordenação de preferência sobre resultados:

P3. (Neutralidade de estados) Se f(si) = X e g(si) = Y sempre que si ∈ E e E não é nulo, então f ⪯ g dado que E apenas no caso de X ⪯ Y.

O próximo axioma é realmente o que torna possível determinar uma relação de crença comparativa a partir das preferências de um agente. Acima, foi sugerido que ao pedir para você apostar um prêmio sobre se uma moeda dá cara ou coroa, pode-se determinar qual desses eventos – seja cara, seja coroa – você acha mais provável. Mas essa sugestão só é plausível se o tamanho do prêmio não afetar o seu julgamento sobre a probabilidade relativa desses dois eventos. Essa suposição é capturada pelos próximos axiomas. Uma vez que o axioma é bastante complicado, ele será declarado em forma de tabela:

P4. Considere os seguintes atos:

Agora suponha que:

X ′ ⪯ X, Y ′ ⪯ Y, f ′ ⪯ f

Logo: g′ ⪯ g.

Menos formalmente (e enunciado em termos de preferência estrita): se você prefere apostar o prêmio X em f em vez de f′, você deve considerar E mais provável que F. Portanto, você deve preferir apostar o prêmio Y em g em vez de g′ uma vez que o prêmio em si não afeta a probabilidade dos eventos.

O próximo axioma não é indiscutivelmente um requisito de racionalidade, mas um dos "axiomas estruturais" de Savage (vide SUPPES. 2002). Um agente precisa ter alguma variação na preferência para que seja possível ler suas crenças comparativas a partir de suas preferências; e, mais geralmente, para que seja possível representá-la como maximizando a utilidade esperada. Para isso, o próximo axioma requer simplesmente que haja algumas alternativas entre as quais o agente não fique indiferente:

P5. Há algum f, g ∈ F, tal que f ≺ g.

Quando estes cinco axiomas são satisfeitos, as preferências do agente dão origem a uma relação de crença comparativa, .≾., que tem a propriedade de ser uma relação de probabilidade qualitativa que é necessária para se poder representar .≾. por uma função de probabilidade. Em outras palavras, .≾. satisfaz as seguintes três condições, para quaisquer eventos E, F e G:

1. .≾. é transitiva e completa, 2. se E∩G = ∅ = F∩G, então E . ≾ . F ⇔ E ∪ G . ≾ . F ∪ G, 3. ∅.≾.E, ∅.≺.S

Ser uma relação de probabilidade qualitativa não é, entretanto, suficiente para garantir a possibilidade de representação probabilística (dados os outros

axiomas de Savage). Para garantir esta possibilidade, Savage adicionou o seguinte axioma estrutural:

P6. (Não-atomicidade) Suponha f ≺ g. Então, para qualquer X ∈ O, há uma partição finita {E1,E2,…Em} de S tal que: ● f′(si) = X para qualquer si ∈ Ej, mas f′(si) = f(si) para qualquer sj ∉ Ei, ● g′(si)=X para qualquer si ∈ Ej, mas g′(si) = g(si) para qualquer sj ∉ Ej, ● f′≺ g e f ≺ g′. Assim como o axioma da continuidade de vNM, a não-atomicidade implica que não importa quão ruim seja um resultado X, se g já é preferível a f, então se adicionarmos X como um dos resultados possíveis de f – construindo assim uma nova alternativa f′ – g ainda será preferível à alternativa modificada, desde que a probabilidade de X seja suficientemente pequena. De fato, a não-atomicidade implica que S contém eventos de probabilidade arbitrariamente pequena. Não é muito difícil imaginar como isso poderia ser satisfeito. Por exemplo, qualquer evento F pode ser particionado em dois sub-eventos equiprováveis, de acordo com o resultado de um lance de cara ou coroa. Cada sub-evento pode ser dividido de maneira semelhante, de acordo com o resultado do segundo sorteio da mesma moeda, e assim por diante, ad infinitum.

Savage mostrou que sempre que estes seis axiomas são satisfeitos, a relação de crença comparativa pode ser representada por uma função de probabilidade única. Tendo feito isso, ele poderia contar com o teorema da representação vNM para mostrar que um agente que satisfaz todos os seis axiomas13 pode ser representado como maximizando a utilidade esperada relativamente a uma função de probabilidade única que representa plausivelmente as crenças dos agentes sobre os estados de coisas e uma função de utilidade cardinal que representa plausivelmente os desejos do agente para os resultados (lembre-se da afirmação

13 Quando o conjunto de resultados é infinito, o agente precisa satisfazer um axioma adicional. Mas, para simplificar, assumiremos resultados finitos.

do teorema de Savage acima)14 . A prova do próprio Savage é bastante complicada, mas Kreps (1988) fornece uma ilustração útil dela.

Não há dúvida de que o teorema da representação da utilidade esperada, de Savage, é muito poderoso. Há, no entanto, duas perguntas importantes a serem feitas sobre se Savage atinge seus objetivos: 1) Savage caracteriza as preferências racionais, pelo menos no sentido genérico? E (2) o teorema de Savage nos diz como tomar decisões racionais no mundo real? A teoria de Savage tem problemas para atender a essas duas demandas consideradas em conjunto. Pode-se arguir que a fraqueza central da teoria é que suas várias restrições e suposições puxam em diferentes direções quando se trata de construir modelos de decisão realistas e, além disso, pelo menos uma restrição (notadamente, o Princípio da Coisa Segura) só é plausível sob premissas de modelagem de decisão que supostamente são o resultado, e não o input, da teoria.

Um requisito bem reconhecido de modelagem de decisão para a teoria de Savage é que os resultados sejam tão específicos quanto possível em todos os aspectos importantes para sua avaliação. Se não fosse assim, o axioma da Neutralidade de Estado, por exemplo, seria uma restrição de racionalidade muito implausível. Suponha que estejamos, por exemplo, nos perguntando se vamos comprar chocolate quente ou limonada para o fim de semana, e suponha que o quão bom achamos cada opção depende de como estará o clima. Então precisamos descrever os resultados de forma que eles incluam o estado meteorológico. Pois se não o fizermos, a desejabilidade dos resultados dependerá de qual estado efetivamente ocorre. Como a limonada é, suponhamos, melhor nos dias quentes do que nos frios, um resultado como “Eu bebo limonada neste fim de semana” seria

14 omo alguns apontaram (por exemplo, ZYNDA, 2000), a função de probabilidade derivada sobre estados de coisas e a função de utilidade sobre resultados não precisam representar as crenças e desejos reais do agente. Talvez o agente tenha preferências sobre atos que satisfaçam os axiomas de Savage, que são bastante desconectados de suas crenças e desejos reais. Além disso, o teorema de Savage não exclui que um agente com preferências que satisfazem seus axiomas possa ser representado usando uma forma funcional alternativa que melhor corresponda à sua psicologia de tomada de decisão. Essas são leituras alternativas do teorema. No entanto, a inferência para a melhor explicação parece apontar em favor de considerar a representação de utilidade esperada como descobrindo crenças e desejos determinantes das preferências do agente.

mais ou menos desejável dependendo de sua ocorrência em um dia quente ou frio. Isto seria contrário ao axioma da Neutralidade de Estado. Portanto, os resultados apropriados neste caso são da forma “Eu bebo limonada neste fim de semana com tempo quente”. É claro que este resultado deve ser dividido em resultados ainda mais finos, se ainda houver outras características que afetem a escolha em questão, como compartilhar a bebida com um amigo que ama limonada versus compartilhar a bebida com um amigo que ama chocolate quente, e assim por diante.

O fato de que os resultados no caso acima devem ser suficientemente específicos para conter o estado da meteorologia pode parecer bastante inócuo. Entretanto, esta exigência exacerba o problema acima mencionado que muitas das opções/ações que Savage requer para seu teorema de representação são absurdas, na medida em que o conteúdo semântico dos pares estado/resposta é contraditório. Lembre-se que o domínio da ordenação de preferências na teoria de Savage equivale a toda função desde o conjunto de estados até o conjunto de resultados (o que Broome (1991a) chama de Assunção de Campo Retangular). Então, se “eu bebo limonada neste fim de semana em clima quente” é um dos resultados com os quais estamos trabalhando, e dividimos o conjunto de estados de acordo com o tempo, então deve haver, por exemplo, um ato que tenha esse resultado num estado em que faz frio! Quanto mais detalhados os resultados (como requerido para a plausibilidade da Neutralidade do Estado), menos plausível é a Assunção de Campo Retangular. Esta é uma tensão interna no quadro de Savage. Na verdade, é difícil ver como ou por que um agente racional pode/deve formar preferências sobre atos sem sentido (contudo, veja Dreier 1996 para um argumento de que esta não é uma questão tão importante). Sem esse pressuposto, porém, o ordenamento de preferências do agente não será suficientemente rico para as restrições de racionalidade de Savage produzirem o resultado da representação da UE15 .

O axioma na teoria de Savage que tem recebido mais atenção é o Princípio da Coisa Segura. Não é difícil ver que este princípio entra em conflito com as preferências de Allais pela mesma razão por que estas preferências entram em conflito com a Independência (lembre-se da seção 2.3). O desafio de Allais será discutido novamente mais tarde. Por enquanto, nossa preocupação é antes o

15 No entanto, um resultado semelhante ao de Savage pode ser obtido sem a Suposição de Campo Retangular, em particular adicionando alguma estrutura extra ao conjunto de prospectos. (vide BRADLEY, 2007).

Princípio da Coisa Segura em relação à lógica interna da teoria de Savage. Para começar, o Princípio da Coisa Segura, assim como a Neutralidade do Estado, exacerba as preocupações com a Assunção de Campo Retangular. Isto porque o Princípio da Coisa Segura só é plausível se os resultados forem suficientemente específicos para responder por qualquer tipo de dependência entre os resultados em diferentes estados do mundo. Por exemplo, se o fato de se poder ter escolhido uma alternativa sem risco – e assim garantir um resultado aceitável – faz uma diferença para a conveniência de não receber nada depois de ter assumido um risco (como no problema de Allais), então isso tem que ser contabilizado na descrição dos resultados. Mas, novamente, se levarmos em conta tais dependências na descrição dos resultados, encontramos o problema de que haverá atos na ordenação de preferência que não fazem sentido (vide BROOME, 1991a, cap. 5).

Há um outro problema interno com a teoria de Savage associada ao Princípio da Coisa Segura: o princípio só é razoável quando o modelo de decisão é construído de tal forma que haja independência probabilística entre os atos que um agente está considerando e os estados do mundo que determinam os resultados desses atos. Lembramos que o princípio diz que se tivermos quatro opções com a seguinte forma:

Neste caso, se g é fracamente preferível a f, g′ deve ser fracamente preferível a f′. Suponha, entretanto, que exista uma dependência probabilística entre os estados do mundo e as alternativas que estamos considerando, e que nós achamos que Z é melhor que ambos X e Y, e, também, achamos W melhor que ambos X e Y. Além disso, suponha que g faz ¬E mais provável do que f o faz, e f′ faz ¬E mais provável do que g’ o faz. Então, parece perfeitamente razoável preferir g a f, mas f′ a g′.

Por que a exigência de independência probabilística é problemática? Para começar, em muitas circunstâncias de decisão do mundo real, é difícil enquadrar o modelo de decisão de tal forma que os estados sejam intuitivamente probabilisticamente

independentes dos atos. Por exemplo, suponha que uma pessoa gosta de fumar e está tentando decidir se quer parar ou não. Quanto tempo ela viverá está entre as contingências que afetam a desejabilidade de fumar. Seria natural dividir o conjunto de estados de acordo com o tempo de vida da pessoa. Mas então é óbvio que as opções que ela está considerando poderiam, e sem dúvida deveriam, afetar a probabilidade de ela encontrar cada estado do mundo, pois é bem reconhecido que a expectativa de vida é reduzida pelo cigarro. Savage, portanto, exigiria uma representação alternativa do problema de decisão – os estados não se referem diretamente à expectativa de vida, mas sim à propensão fisiológica do agente para reagir de uma certa forma ao fumo.

Talvez haja sempre uma maneira de se chegar a modelos de decisão tais que os atos sejam intuitiva e probabilisticamente independentes dos estados. Mas aí reside o problema mais sério. Lembremos que Savage estava tentando formular uma maneira de determinar as crenças de um agente racional a partir de suas preferências sobre os atos, de tal modo que as crenças possam ser representadas por uma função de probabilidade. Se estamos interessados em decisões do mundo real, então os atos em questão devem ser opções reconhecíveis para o agente (o que já vimos ser questionável). Além disso, agora vemos que uma das restrições de racionalidade de Savage sobre preferências – o Princípio da Coisa Segura – só é plausível se os atos modelados forem probabilisticamente independentes dos estados. Em outras palavras, essa independência deve ser embutida no modelo de decisão se for para facilitar medidas apropriadas de crença e desejo. Mas isto é para assumir que já temos informações importantes sobre as crenças do agente cujas atitudes estamos tentando representar; isto é, que estado-partições ela considera probabilisticamente independentes de seus atos.

Os problemas acima sugerem que existe a necessidade de uma teoria alternativa de escolha sob incerteza. A teoria de Richard Jeffrey, que será discutida a seguir, evita todos os problemas que têm sido discutidos até agora. Mas, como veremos, a teoria de Jeffrey tem problemas bem conhecidos, embora não sejam problemas intransponíveis.

3.2 A teoria de Jeffrey

A teoria da utilidade esperada, de Richard Jeffrey, difere da de Savage tanto em termos dos prospectos (ou seja, das opções) em consideração quanto

das restrições de racionalidade nas preferências sobre os prospectos. A vantagem distinta da teoria de Jeffrey é que problemas de decisão no mundo real podem ser modelados exatamente como o agente os percebe; a plausibilidade das restrições de racionalidade nas preferências não depende de problemas de decisão serem modelados de uma determinada forma (e pode-se acrescentar questionamentos). Primeiramente, descrevemos os prospectos ou a configuração da decisão e a regra de utilidade esperada resultante, antes de nos voltarmos às restrições de racionalidade pertinentes às preferências e ao teorema correspondente.

Ao contrário de Savage, Jeffrey não faz distinção entre os objetos de desejo instrumental e não instrumental (atos e resultados, respectivamente) e os objetos de crença (estados do mundo). Ao contrário, Jeffrey assume que as proposições que descrevem os estados de coisas são objetos tanto de desejo quanto de crença. À primeira vista, isto não parece objetável: assim como podemos ter visões sobre se de fato vai chover, também podemos ter visões sobre como isso seria desejável. A parte desconfortável desse arranjo é que atos também são apenas proposições – são estados de coisas comuns sobre os quais um agente tem crenças e desejos. Assim como a pessoa tem uma ordenação de preferência sobre, digamos, possíveis cenários meteorológicos para o fim de semana, ela tem uma ordenação de preferência sobre os possíveis atos que ela pode realizar, e em nenhum dos casos o estado de coisas mais preferido é necessariamente o mais provável de ser verdade. Em outras palavras, a única coisa que define os atos como especiais é o seu conteúdo substantivo – estas são as proposições de que o agente tem o poder de escolher/ tornar verdade na situação em questão. É como se o agente avaliasse suas próprias opções de atuação a partir de uma perspectiva da terceira pessoa. Se se sustenta que um modelo de decisão deve representar de forma convincente a perspectiva subjetiva do agente em questão, então este é um ponto fraco da teoria de Jeffrey – embora possa ser um ponto sem consequências relevantes16 .

16 Levi (1991), por exemplo, critica a teoria de Jeffrey por envolver probabilidades sobre atos que ele afirma que não podem ser sensatamente interpretados. Joyce (2002) e Rabinowicz (2002) argumentam, no entanto, que tais probabilidades são significativas e muitas vezes necessárias para a deliberação. Levi (1991), por exemplo, critica a teoria de Jeffrey por envolver probabilidades sobre atos, que ele afirma que não podem ser sensatamente interpretados. Joyce (2002) e Rabinowicz (2002) argumentam, no entanto, que tais probabilidades são significativas e muitas vezes necessárias para a deliberação.

Antes de prosseguir, uma palavra sobre proposições pode ser útil: elas são objetos abstratos que podem ser verdadeiros ou falsos, e são comumente identificados com conjuntos de mundos possíveis. Um mundo possível pode ser pensado como uma representação abstrata de como as coisas são ou poderiam ser (STALNAKER, 1987). Consulte, também, o verbete Mundos Possíveis, da SEP. A proposição de que “chove no tempo t”, por exemplo, é apenas o conjunto de todos os mundos onde chove no tempo t. E esta proposição é verdadeira se, e somente se, o mundo real é um membro do conjunto de todos os mundos onde chove no tempo t. No contexto da teoria da decisão, os mundos pertinentes são os epistemicamente possíveis, dado o ponto de vista do agente.

O resultado básico da teoria de Jeffrey é que a desejabilidade de uma proposição, incluindo uma representando atos, depende tanto da desejabilidade das diferentes maneiras em que a proposição pode ser verdadeira, quanto da probabilidade relativa de que ela seja verdadeira dessas respectivas maneiras. Para dizer isto mais precisamente, p, q, etc., denotarão variáveis proposicionais. Seja {p1,p2,...,pn } uma entre muitas partições finitas da proposição p; ou seja, conjuntos de maneiras nas quais a proposição p pode ser realizada que são mutuamente incompatíveis, mas conjuntamente exaustivas. Por exemplo, se p é a proposição “está chovendo”, então poderíamos particionar essa proposição muito grosseiramente de acordo com se vamos à praia ou não, mas também poderíamos particionar p muito mais precisamente – por exemplo, de acordo com a quantidade precisa de chuvas em milímetros por hora. A desejabilidade de p, segundo Jeffrey, denotada Des (p), é dada por:

Equação de Jeffrey: Des (p) = ∑i Des (pi) ∙ P (pi ∣ p )

Esta é de fato uma fórmula de utilidade esperada condicional para avaliar p. Como observado, um caso especial é quando o conteúdo de p é tal que é reconhecidamente algo que o agente pode escolher tornar verdadeiro, ou seja, um ato.

Uma diferença importante entre a fórmula de desejabilidade de Jeffrey e a fórmula de utilidade esperada de Savage é que na de Jeffrey não há distinção feita entre desejabilidade e desejabilidade "esperada", ao contrário do que deve ser feito na teoria de Savage, onde há uma distinção clara entre utilidade, que mede os desejos fundamentais de um agente em relação aos últimos resultados, e a utilidade esperada, que mede as preferências de um agente sobre prospectos ou

atos incertos. Essa desanalogia se deve ao fato de que não há nenhum sentido no qual as proposições do tipo “pi”, nos termos dos quais a variável p é avaliada, necessariamente precise referir os últimos resultados; elas próprias podem ser consideradas como prospectos incertos que são avaliados em termos de suas diferentes realizações possíveis.

Outra coisa importante a se notar sobre a maneira de Jeffrey calcular a desejabilidade é que ela não assume independência probabilística entre a alternativa que está sendo avaliada, p, e as formas possíveis, as “pi”, em que a alternativa pode ser realizada. De fato, a probabilidade de cada pi é explicitamente condicional em relação ao p em questão. Quando se trata de avaliar atos, isto quer dizer (na terminologia de Savage) que as probabilidades para os possíveis pares de estados para o ato são condicionadas ao ato em questão. Assim, vemos por que a pessoa pode descrever seu problema de decisão exatamente como ela o vê; não há nenhuma exigência de que ela identifique um conjunto de estados (no caso de Jeffrey, esta seria uma partição do espaço proposicional que é ortogonal à partição do ato) de forma que os estados sejam adequadamente refinados e probabilisticamente independentes dos atos.

Além disso, deve ser evidente, dada a discussão do Princípio da Coisa Segura (PCS) na Seção 3.1, que a teoria de Jeffrey não tem esse axioma. Como os estados podem ser probabilisticamente dependentes de atos, um agente pode ser representado como maximizando o valor da função de desejabilidade de Jeffrey e ao mesmo tempo violando o PCS. Além disso, ao contrário de Savage, o teorema da representação de Jeffrey não depende de nada como a Assunção de Campo Retangular. O agente não é obrigado a ter preferências sobre atos ou proposições artificialmente construídas que se revelem sem sentido, dada a interpretação de estados e resultados particulares. Na verdade, apenas aquelas proposições que o agente considera possíveis (no sentido de que lhes atribui uma probabilidade maior que zero) estão, segundo a teoria de Jeffrey, incluídas em sua ordenação de preferências.

Claro que ainda precisamos de certos pressupostos estruturais para provar um teorema de representação para a teoria de Jeffrey. Em particular, o conjunto Ω, sobre o qual se define a ordenação de preferências ⪯, tem de ser uma álgebra booleana sem átomos de proposições, da qual foram retiradas as proposições impossíveis, denotada por ⊥. Uma álgebra booleana é apenas um conjunto de, por exemplo, proposições ou sentenças que é fechado sob os clássicos operadores lógicos (incluindo a negação). Uma álgebra é sem átomo, caso todos os seus elementos possam ser divididos em elementos mais granulares. A suposição de

que Ω é sem átomo é, portanto, semelhante à P6 de Savage, e lhe pode ser dada uma justificação semelhante: qualquer forma pi na qual p pode ser verdadeiro pode ser dividida em duas outras proposições de acordo com o resultado de um “cara ou coroa”.

Então, em que condições uma relação de preferência ⪯ no conjunto Ω pode ser representada como maximizadora da desejabilidade? Algumas das condições exigidas de preferência devem ser familiares agora e não serão discutidas mais. Em particular, ⪯ tem que ser transitiva, completa e contínua (lembre-se de nossa discussão na Seção 2.3 do axioma de preferência de continuidade de vNM).

As próximas duas condições, no entanto, não são explicitamente parte dos dois teoremas de representação que foram considerados até agora:

Média Se p,q ∈ Ω são mutuamente incompatíveis, então p ⪯ q ⇔ p ⪯ (p∪ q) ⪯ q17

Imparcialidade Suponha que p, q ∈ Ω sejam mutuamente incompatíveis e p ∼ q. Então, se (p ∪ r) ∼ (q ∪ r) para algum r que é mutuamente incompatível com ambos p e q, e tal que ¬ ( r ∼ p ), então p ∪ r ∼ q ∪ r é verdadeiro para cada r.

A condição Média é a condição de racionalidade distintiva na teoria de Jeffrey. Na verdade, ela pode ser vista como uma versão fraca da Independência e do Princípio da Coisa Segura, tendo um papel semelhante na teoria de Jeffrey. Mas não é diretamente incompatível com as preferências de Allais, e sua plausibilidade não depende do tipo de independência probabilística que o PCS implica. O postulado exige que nenhuma proposta seja estritamente melhor ou pior do que todas as suas possíveis realizações, o que parece ser um requisito razoável. Quando p e q são mutuamente incompatíveis, p ∪ q implica que p ou q é verdade, mas não ambas. Portanto, parece razoável que p ∪ q deve não ser nem mais nem menos desejável que p e q. Suponha que ou p ou q é mais desejável que o outro. Então, como p ∪

17 N.T.: “U” aqui refere a operação de “união de conjuntos”, equivalendo, pois, ao conectivo lógico “ou” - como o autor deixa claro a seguir; Jeffrey (1963) usa o sinal “V” no lugar.

q é compatível com a verdade do mais ou do menos desejável dos dois, a desejabilidade de p ∪ q deve estar estritamente entre a de p e a de q. Entretanto, se p e q são igualmente desejáveis, então p ∪ q deve ser tão desejável quanto cada uma das duas.

O apelo intuitivo da Imparcialidade, que desempenha na teoria de Jeffrey um papel semelhante ao de P4 na de Savage, não é tão grande quanto o da Média. O próprio Jeffrey admitiu o mesmo em seu comentário: “O axioma está lá porque precisamos dele, e se justifica por nossa crença anterior na plausibilidade do resultado que pretendemos deduzir dele” (JEFFREY, 1965, p. 147).

No entanto, parece que se pode argumentar que qualquer pessoa razoável irá satisfazer este axioma. Suponha que você fique indiferente entre duas proposições, p e q, que não podem ser simultaneamente verdadeiras. E suponha agora que encontramos uma proposição r, que é incompatível com ambos p e q, e que você acha mais desejável do que ambos p e q. Então, se se verificar que você é indiferente entre “p em conjunto com r” e “q em conjunto com r”, isso deve ser porque você acha p e q igualmente prováveis. Caso contrário, você preferiria a conjunção contendo aquele entre p e q que você acha menos provável, já que isso lhe dá uma chance maior da proposta mais desejável r. Segue-se que, para qualquer outra proposição s que satisfaça as condições r acima mencionadas, você também deve ficar indiferente entre p ∪ s e q ∪ s, já que, novamente, as duas conjunções são igualmente prováveis de resultar em s.

A primeira pessoa a provar um teorema afirmando condições suficientes para que uma relação de preferência fosse representativa como maximização do valor de uma função de desejabilidade de Jeffrey não foi na verdade o próprio Jeffrey, mas o matemático Ethan Bolker (1966, 1967). Ele provou o seguinte resultado (lembre-se da definição de “medida de desejabilidade” dada acima)18 :

Teorema 4 (Bolker)

Seja Ω uma álgebra de proposições booleana completa e sem átomos, e ⪯ uma relação contínua, transitiva e completa em Ω ∖⊥, que satisfaça a Média e a Imparcialidade. Então há uma medida de

18 A prova de Bolker é bastante complicada e parece não existir nenhuma introdução para estudantes.

desejabilidade em Ω ∖⊥ e uma medida de probabilidade em Ω em relação à qual ⪯ pode ser representada como maximizando a desejabilidade.

Infelizmente, o teorema da representação de Bolker não produz um resultado nem de perto tão único quanto o de Savage. Isto é, mesmo que as preferências de uma pessoa satisfaçam todas as condições do teorema de Bolker, não é garantido que haverá apenas uma função de probabilidade que represente suas crenças, nem que a função de desejabilidade que representa seus desejos será única até uma transformação linear positiva. Pior ainda, a mesma ordenação de preferências que satisfaz todos esses axiomas poderia ser representada como maximizando a desejabilidade em relação a duas funções de probabilidade que nem sequer concordam em como ordenar as propostas de acordo com sua probabilidade19 .

Para aqueles que pensam que a única maneira de determinar as crenças comparativas de uma pessoa é olhar para suas preferências, a falta de singularidade na teoria de Jeffrey é um grande problema. Na verdade, esta pode ser uma das principais razões pelas quais os economistas ignoraram em grande parte a teoria de Jeffrey. Os economistas têm sido tradicionalmente céticos em relação a qualquer conversa sobre os desejos e crenças de uma pessoa que vá além do que pode ser estabelecido pelo exame das preferências da pessoa, que eles consideram ser a única atitude que é revelada diretamente pelo comportamento de uma pessoa. Para esses economistas, portanto, não é uma notícia bem-vinda não podermos, em princípio, determinar as crenças comparativas de uma pessoa racional através do exame das suas preferências.

Aqueles que estão menos inclinados ao behaviorismo podem, no entanto, não achar essa falta de singularidade no teorema de Bolker como um problema. James Joyce (1999), por exemplo, acha que a teoria de Jeffrey acerta exatamente nesse sentido, já que não se deve esperar que condições razoáveis impostas às preferências de uma pessoa sejam suficientes para determinar uma função de

19 Isso realmente decorre do fato de que as preferências não determinam uma única função de probabilidade, dado que o domínio da função de probabilidade é infinito (esse último ponto decorre da ausência de atomização de Ω). Pois se P e Q são funções de probabilidade em um domínio infinito que concordam com a ordem de todas as proposições em seu domínio, P e Q são a mesma função de probabilidade (VILLEGAS, 1964).

probabilidade única que represente as crenças da pessoa. Só impondo condições excessivamente fortes, como faz Savage, é que podemos conseguir isso. Entretanto, se a singularidade é o que procuramos, então podemos, como Joyce aponta, complementar os axiomas Bolker-Jeffrey com certas condições na relação de crença comparativa do agente que garantem que ela dê origem a uma e apenas uma função de probabilidade, como, por exemplo, as condições de crença comparativa propostas em Villegas (1964). Feito isso, podemos mostrar que qualquer função que represente os desejos do agente será única até uma transformação linear positiva.

Ao invés de acrescentar postulados específicos de crenças à teoria de Jeffrey, como Joyce sugere, pode-se obter o mesmo resultado de singularidade enriquecendo o conjunto de prospectos. Richard Bradley (1998), por exemplo, mostrou que se a álgebra booleana na teoria de Jeffrey for estendida aos condicionais indicativos, então uma relação de preferência no domínio estendido que satisfaça os axiomas Bolker-Jeffrey (e alguns axiomas relacionados que se aplicam especificamente aos condicionais) será representável como maximizando a desejabilidade, onde a função de probabilidade e a função de desejabilidade são únicas até uma transformação linear positiva.

4. Implicações mais amplas da teoria da Utilidade Esperada (UE)

Observou-se desde o início que a teoria da UE é tanto uma teoria da escolha racional, ou de preferências gerais entre atos, quanto uma teoria da crença e do desejo racionais. Esta seção expande, por sua vez, os compromissos epistemológicos e avaliativos da teoria da UE.

4.1 Sobre a crença racional

Alguns referem-se à teoria da UE como teoria da decisão bayesiana. Este rótulo traz à tona o compromisso com o probabilismo, ou seja, que as crenças podem vir em graus que, sob pena de irracionalidade, podem ser representados numericamente de acordo com o cálculo de probabilidade. Portanto, há uma forte conexão entre a teoria da UE e o probabilismo, ou mais geralmente, entre a preferência racional e a crença racional (os detalhes mais sutis sobre preferência racional, e a crença racional correspondente, não são o foco aqui; os desafios à

teoria da UE sobre este aspecto são abordados na Seção 5 abaixo).

Alguns consideram que a conexão entre preferência racional e crença racional é realmente muito profunda. No extremo oposto do espectro está a posição de que o próprio significado da crença envolve preferência. Aliás, lembre-se dessa manobra na teoria de Savage discutida anteriormente na Seção 3.1. No entanto, muitos questionam a plausibilidade de equiparar a crença comparativa com preferências sobre prospectos especialmente planejados. Uma posição mais moderada é considerar essas preferências como implicadas por crenças comparativas relevantes, mas não idênticas a elas. Sejam as crenças meramente fundamentadas, sejam definidas em termos de preferência, há uma outra questão sobre se a única justificativa para a crença racional que tem uma certa estrutura (digamos, em conformidade com o cálculo de probabilidade) é pragmática; ou seja, um argumento que se baseia nas preferências do agente seria, de outro modo, inconsistente ou autodestrutivo (self-defeating). Um defensor recente desse tipo de pragmatismo (embora expresso em termos mais gerais) é Rinard (2017). Outros afirmam que as concepções de crença racional podem e devem ser justificadas em termos epistêmicos; Joyce (1998), por exemplo, oferece uma justificativa não pragmática do probabilismo que se baseia na noção de “distância em relação à verdade” das crenças de alguém (para mais desenvolvimentos desta posição, veja o verbete sobre argumentos de utilidade epistêmica em favor do probabilismo).

Apesar dessas disputas mais sutis, os bayesianos concordam que as considerações pragmáticas desempenham um papel significativo no gerenciamento das crenças. Pelo menos uma maneira importante pela qual um agente pode investigar seus graus de crença é refletir sobre suas implicações pragmáticas. Além disso, buscar ou não mais evidências é uma questão pragmática; depende do “valor da informação” que se espera obter com relação ao problema de decisão em questão. A ideia é que buscar mais evidências é uma ação que vale a pena escolher apenas no caso de a utilidade esperada de buscar mais evidências (antes de tomar uma decisão) ser maior do que a utilidade esperada de tomar a decisão com base nas evidências existentes. Esse raciocínio ganhou destaque em um artigo de Good (1967), onde ele prova que sempre se devem buscar “evidências gratuitas” que possam ter influência na decisão em questão (os precursores deste teorema podem ser encontrados em Ramsey 1990, publicado postumamente, e Savage 1954). Observe que o teorema assume a regra de aprendizado Bayesiana padrão conhecida como "condicionalização", que exige que quando a experiência de aprendizagem de alguém tenha a forma de vir a conhecer com certeza alguma proposição (à qual

se tem atribuído probabilidade positiva), os novos graus de crença desse alguém devem ser iguais aos antigos graus de crença condicionais à proposição que agora tem probabilidade 1. Com efeito, o fato de que a condicionalização desempenha um papel crucial no resultado de Good sobre o valor não negativo da evidência gratuita é considerado por alguns como uma justificativa para essa regra de aprendizagem.

Portanto, a teoria da UE, ou teoria da decisão bayesiana, sustenta um poderoso conjunto de normas epistêmicas. Ela tem sido considerada a concepção apropriada de inferência científica, dando origem a uma escola de inferência estatística e design de experiências, e convidando interpretações formais de conceitos-chave como "evidência", "suporte probatório", "indução" versus "abdução" e a influência de “coerência” e “poder explicativo” sobre a verdade (veja os verbetes relevantes de tópicos correlatos na SEP). O principal concorrente do bayesianismo, no que diz respeito à inferência científica, é indiscutivelmente o conjunto de abordagens conhecidas como Estatística Clássica ou Estatística de Erros, que negam o sentido de “graus de suporte” (probabilísticos ou não) conferidos por evidências a uma hipótese. Essas abordagens enfocam, em vez disso, na questão de se uma hipótese sobreviveu a vários "testes severos", e as inferências são feitas tendo em vista as propriedades de longo prazo dos testes em oposição a como eles funcionam em qualquer caso único, o que exigiria raciocínio teórico da decisão (veja o verbete sobre filosofia da estatística, na SEP).

4.2 Sobre o desejo racional

A teoria da UE também toma uma posição sobre a estrutura do desejo racional. A este respeito, a teoria tem sido criticada em frentes opostas. Consideremos, primeiro, a crítica de que a teoria da UE é muito permissiva em relação ao que pode influenciar os desejos de um agente. Voltemo-nos, então, para a crítica oposta: que, quando se trata de desejo, a teoria da UE não é permissiva o suficiente.

A preocupação de que a teoria da UE seja muito permissiva em relação ao desejo está relacionada à preocupação de que a teoria seja não falseável. A preocupação é que preferências aparentemente irracionais, pelas luzes da teoria da UE, possam sempre ser interpretadas como racionais, sob uma descrição adequada das opções em estudo. Como discutido na Seção 1, acima, as preferências que parecem violar a Transitividade podem ser interpretadas como consistentes com este axioma, desde que as opções a serem comparadas variem em sua

descrição, dependendo, entre outras coisas, das outras opções em consideração. Isso também vale para preferências que parecem violar a Separabilidade ou Independência (da contribuição de cada resultado para o valor global de uma opção), discutidas ainda na Seção 5.1 abaixo. Pode-se argumentar que esta é a maneira correta de descrever as preferências desses agentes. Afinal, um modelo adequado de preferência é supostamente aquele que captura, na descrição de últimos resultados e de opções, tudo o que importa para um agente. Nesse caso, no entanto, a teoria da UE é efetivamente vazia ou impotente como um padrão de racionalidade a que os agentes podem aspirar. Além disso, estende a noção de o que são propriedades genuínas de resultados que podem, razoavelmente, conferir valor ou ser desejáveis para um agente.

Há duas maneiras de reagir à ideia de que as preferências de um agente são necessariamente consistentes com a teoria da UE, com as implicações acima mencionadas para o que o agente pode desejar:

● Pode-se resistir à alegação, afirmando que há restrições adicionais no conteúdo das preferências de um agente. Por um lado, pode haver restrições empíricas pelas quais o conteúdo das preferências é determinado por alguma ponderação entre adequação e simplicidade na representação da “rede” mais ampla de atitudes de preferência do agente. Por outro lado, pode haver restrições normativas com relação a quais tipos de resultados um agente pode razoavelmente discriminar. Para uma discussão relevante, confira os trabalhos de Tversky (1975), Broome (1991a, 1993), Pettit (1993), Dreier (1996), Guala (2006) e Vredenburgh (2020). ● Pode-se, alternativamente, abraçar a reivindicação, interpretando a teoria da UE não como um padrão contra o qual um agente pode passar ou falhar, mas sim como um princípio organizador que permite a caracterização dos desejos de um agente, bem como suas crenças (vide GUALA, 2008).

De qualquer forma, pode-se argumentar ainda que a teoria da UE não vai longe o suficiente ao estruturar as atitudes de preferência de um agente de tal modo que possamos entender as razões dessas atitudes de preferência. Dietrich e List

(2013, 2016a) propuseram um quadro mais geral para preencher essa lacuna. Em seu quadro, as preferências que satisfazem algumas restrições mínimas são representáveis enquanto dependentes do pacote de propriedades em termos dos quais cada opção é percebida pelo agente em um determinado contexto. As propriedades podem, por sua vez, ser categorizadas como propriedades de opção (que são intrínsecas ao desfecho), propriedades relacionais (que dizem respeito ao desfecho em um contexto específico) ou propriedades de contexto (que dizem respeito ao contexto da própria escolha). Tal representação permite uma análise mais detalhada das razões das preferências de um agente e captura diferentes tipos de dependência de contexto nas escolhas de um agente. Além disso, ela permite restrições explícitas sobre o que conta como uma razão legítima de preferência, ou, em outras palavras, quais propriedades legitimamente apresentam em uma descrição do resultado; tais restrições podem ajudar a esclarecer os compromissos normativos da teoria da UE.

Há, também, modelos menos gerais que oferecem exemplos para entender as razões subjacentes às preferências. Por exemplo, a estrutura (framework) de decisão de múltiplos critérios (vide KEENEY; RAIFFA, 1993) considera a ordenação geral de preferências de um agente sobre opções como um agregado do conjunto de ordenações de preferências a qual correspondente a todas as dimensões pertinentes de valor. Sob certas suposições, a ordenação geral ou agregada de preferências é compatível com a teoria da UE. Pode-se procurar entender o papel do tempo, ou a posição temporal dos bens, sobre as preferências. Para isso, os resultados são descritos em termos de feixes (bundles) de bens temporalmente indexados, ou fluxos de consumo. Para um modelo inicial deste tipo, confira Ramsey (1928); um tratamento posterior mais influente é o de Koopmans (1960). Pode haver uma estrutura sistemática para as preferências de um agente em relação a esses fluxos de consumo, além da estrutura imposta pelos axiomas de preferência da UE. Por exemplo, os autores supracitados consideraram e caracterizaram preferências que exibem descontos temporais exponenciais.

Vamos agora ao tipo de crítica oposta: que as restrições limitadas que a teoria da UE impõe à preferência e ao desejo racionais são, por outro lado, excessivamente restritivas. Aqui, o foco será a compatibilidade da teoria da UE com posições éticas proeminentes em relação à escolha dos atos, bem como posições metaéticas quanto à natureza do valor e à sua relação com a crença.

Pode-se muito bem perguntar se a teoria da UE, e na verdade a teoria da decisão em geral, é neutra no que diz respeito à ética normativa, ou se é compatível

apenas com o consequencialismo ético, dado que a classificação de um ato é totalmente determinada pela utilidade de seus possíveis resultados. Tal modelo parece estar em desacordo com teorias éticas não consequencialistas, para as quais a escolha de atos supostamente depende de outras coisas além do valor moral de suas consequências. O modelo não parece capaz de acomodar noções deontológicas básicas como a relatividade de agentes, proibições absolutas, ou atos permissíveis, mas sub-ótimos.

Uma resposta inicial, no entanto, é que não se deve extrapolar demais a partir dos conceitos formais da teoria da decisão. A medida de utilidade sobre atos e resultados é simplesmente uma maneira conveniente de representar uma ordenação, e deixa muito espaço para diferentes maneiras de identificar e avaliar resultados. Assim como a função de utilidade de um agente não precisa ser insensível às considerações éticas em geral (um equívoco comum devido à prevalência de preferências egoístas em modelos econômicos; consulte o trabalho de Sen, de 1977), ela também precisa ser insensível a considerações éticas especificamente deontológicas ou não consequencialistas. Tudo depende de como os atos e seus resultados são distinguidos e avaliados. Para começar, o caráter de um ato pode ser uma propriedade de todos os seus resultados possíveis. Além disso, pode ser relevante se um evento ocorre, ou se é perpetrado especificamente pelo agente tomador de decisão ou outra pessoa. O fato de um ato envolver mentira, digamos, pode ser referenciado em todos os resultados possíveis do ato e, além disso, essa mentira por parte do agente de decisão pode ser distinguida da mentira de outros. Em geral, os atos e seus resultados podem ser distinguidos de acordo com o que quer que seja moral, seja isso uma propriedade relacional complexa associada a como e quando o ato é escolhido, por quem e/ou de que forma algum estado de coisas resulta do ato. Para discussões iniciais sobre como uma ampla gama de propriedades éticas pode ser acomodada na descrição de atos e resultados, consulte, por exemplo, Sen (1982), Vallentyne (1988), Broome (1991b) e Dreier (1993). Desde então, essa ideia tem sido adotada por outros associados ao chamado programa de “consequencialização”, incluindo Louise (2004) e Portmore (2007). A ideia é que o conselho normativo de teorias éticas supostamente não consequencialistas pode ser representado em termos de uma classificação de atos/resultados correspondentes a alguma função de valor, como ocorre com teorias éticas consequencialistas (ver também Colyvan et al. 2010).

Um ponto crítico para reconciliar a teoria da decisão com todas as formas de não consequencialismo é a dificuldade em acomodar proibições absolutas ou

condições restritivas (side-constraints), confira Oddie e Milne (1999), Jackson e Smith (2006). Por exemplo, suponha que haja uma proibição moral de matar uma pessoa inocente, não importa o que esteja em jogo. Talvez tal restrição seja melhor modelada em termos de uma classificação lexical e da função de valor correspondente, na qual o status de “matar inocentes” de um ato ou resultado acaba tendo prioridade na determinação de sua classificação ou valor relativo. Mas isso tem implicações contraintuitivas em face do risco, uma vez que muitos atos terão alguma chance, embora pequena, de matar um inocente. A lição aqui pode ser simplesmente que as teorias em questão requerem desenvolvimento; qualquer teoria ética madura nos deve uma explicação de como agir sob risco ou incerteza. O que é indiscutivelmente um desafio mais convincente para reconciliar a teoria da decisão com o não consequencialismo é a acomodação de “opções centradas no agente” e a “supererrogação” associada. Portmore (2007) e Lazar (2017) oferecem propostas nesse sentido, as quais apelam (de maneiras diferentes) para a classificação moral de atos/resultados como distintos dos custos pessoais para o agente de perseguir esses atos/resultados.

Na medida em que a teoria da decisão pode ser reconciliada com toda a gama de teorias éticas, deveríamos dizer que não há distinções significativas entre essas teorias? Brown (2011) e Dietrich e List (2017) demonstram que, de fato, a representação teórica da escolha de teorias éticas facilita melhor as distinções entre elas; termos como “(não) consequencialismo” podem ser definidos com precisão, embora de maneiras discutíveis. De forma mais geral, podemos catalogar teorias em termos dos tipos de propriedades (sejam intrínsecas ou em algum sentido relacionais) que distinguem atos/resultados e, também, em termos da natureza da classificação de atos/resultados que eles produzem (seja transitiva, completa, contínua e assim por diante). Isso também serve para revelar desvios da teoria da UE.

Na verdade, alguns dos contraexemplos mais convincentes aos axiomas de preferência da UE baseiam-se em considerações éticas. Lembre-se de nossa discussão anterior sobre os axiomas básicos de ordenação na Seção 1. O axioma da transitividade foi desafiado pelo apelo a exemplos eticamente motivados de ciclos de preferência (vide TEMKIN, 2012). A noção de uma ordenação lexical não contínua foi mencionada acima em relação às condições restritivas éticas. A dispensabilidade do axioma da Completude também é frequentemente motivada pelo apelo a exemplos envolvendo valores éticos concorrentes entre os quais é difícil ponderar, como bem-estar médio versus total. Outros exemplos sugestivos contra a Completude envolvem noções concorrentes de bem-estar pessoal (vide

LEVI, 1986; CHANG, 2002). Um agente racional deve ter uma preferência definida entre, digamos, duas opções de carreira que pesam em direções diferentes no que diz respeito às oportunidades de autoexpressão criativas versus serviço comunitário (talvez uma carreira na dança versus uma carreira praticando medicina em regiões remotas)? Observe que alguns desses desafios à teoria da UE são discutidos com mais profundidade na Seção 5 abaixo.

Finalmente, voltamo-nos para os potenciais compromissos meta-éticos da teoria da UE. David Lewis (1988, 1996) empregou a teoria da UE para argumentar contra o anti-Humeanismo, a posição de que às vezes somos movidos inteiramente por nossas crenças sobre o que seria bom, ao invés de sermos por nossos desejos, como afirmam os Humeanos. Ele formulou a teoria anti-Humeana como postulando uma conexão necessária entre, por um lado, o desejo de um agente em relação qualquer proposição A, e, por outro lado, sua crença em uma proposição sobre o quanto A é bom; e alegou provar que quando tal conexão é formulada em termos da teoria da UE, o agente em questão será dinamicamente incoerente. Várias pessoas criticaram o argumento de Lewis. Por exemplo, Broome (1991c), Byrne e Hájek (1997) e Hájek e Pettit (2004) sugerem formulações do anti-Humeanismo que são imunes às críticas de Lewis, enquanto Stefánsson (2014) e Bradley e Stefánsson (2016) argumentam que a demonstração de Lewis se baseia em uma suposição falsa. Não obstante, o argumento de Lewis sem dúvida provocou um debate interessante sobre os tipos de conexões entre crença e desejo que a teoria da UE permite. Além disso, existem outras questões de relevância metaética que se pode investigar a respeito do papel e da estrutura do desejo na teoria da UE. Por exemplo, Jeffrey (1974) e Sen (1977) oferecem algumas investigações preliminares sobre se a teoria pode acomodar desejos/preferências de ordem superior e, em caso afirmativo, como eles se relacionam com os desejos/preferências de primeira ordem.

5. Desafios à teoria da UE

Até o momento o foco tem sido em versões proeminentes da teoria padrão de escolha racional: a teoria da UE. Esta seção retoma as principais críticas à teoria da UE que foram desenvolvidas em concepções alternativas de escolha racional. As inovações propostas para a teoria padrão são distintas e, por isso, são discutidas separadamente, mas não são necessariamente mutuamente exclusivas. Observe que não abordamos todas as críticas à teoria da UE que inspiraram relatos alternativos

de escolha racional. Duas omissões principais deste tipo (por falta de espaço e, também, porque foram exaustivamente abordadas em outros verbetes da SEP) são: i) o problema das anomalias causais e o desenvolvimento da teoria da decisão causal (ver o verbete sobre a teoria da decisão causal na SEP) e ii) o problema dos espaços de estado infinito e o desenvolvimento de alternativas como a “teoria da expectativa relativa” (veja os verbetes sobre teorias normativas da escolha racional: teoria da utilidade esperada e o paradoxo de São Petersburgo).

5.1 Sobre risco e atitudes de arrependimento

A teoria da utilidade esperada tem sido criticada por não ensejar interações de valor entre resultados em estados do mundo distintos e mutuamente incompatíveis. Por exemplo, lembre-se que ao decidir entre duas opções de risco você deve, de acordo com a versão da teoria de Savage, ignorar os estados do mundo onde as duas opções resultam no mesmo desfecho. Isso parece muito razoável se pudermos assumir a separabilidade entre resultados em diferentes estados do mundo; isto é, se a contribuição que um resultado em um estado do mundo faz para o valor global de uma opção for independente de quais outros desfechos a opção possa resultar. Pois, então, resultados idênticos (com probabilidades iguais) devem cancelar um ao outro numa comparação de duas opções, o que implicaria que se duas opções compartilham um resultado em algum estado do mundo, então ao comparar as opções, não importa o que esse resultado compartilhado é.

O paradoxo de Allais, discutido na Seção 2.3 acima, é um exemplo clássico onde a separabilidade anteriormente mencionada falha. Para facilitar a compreensão, as opções que geram o paradoxo são reproduzidas na Tabela 3. Lembre-se da Seção 2.3 na qual vimos que as pessoas tendem a preferir L2 a L1, e L3 a L4 – uma atitude que foi chamada preferência de Allais, em violação à teoria da utilidade esperada. A violação ocorre precisamente porque as contribuições que alguns desses resultados fazem para o valor geral de uma opção não são independentes dos outros resultados que a opção pode ter. Compare a chance extra de resultado $0 que L1 tem sobre L2 com a mesma chance extra de $0 que L3 tem sobre L4. Muitas pessoas pensam que essa chance extra conta mais fortemente na primeira comparação do que na última, ou seja, que uma chance extra de probabilidade 0,01 de $0 contribui com um valor negativo maior para L1 do que para L3. Alguns explicam isso apontando que o arrependimento que alguém experimentaria por não ganhar

nada, quando se poderia ter $ 2.400 com certeza – ou seja, ao escolher L1 em vez de L2 no caso de o primeiro bilhete ser sorteado – é muito maior do que o arrependimento que alguém experimentaria ao não ganhar nada quando a opção rejeitada também tinha uma grande chance de resultar em $0 – como ao escolher L3 em vez de L4 (vide LOOMES; SUGDEN, 1982). Mas seja a preferência em questão explicada ou não pelo potencial para arrependimento, parece que a desejabilidade do resultado $0 deveria depender do que poderia ser (ou teria sido) de outra forma – violando assim o pressuposto de separabilidade acima mencionado. Confira Thoma (2020a) para uma ampla discussão recente dessa suposição.

Tabela 3. Paradoxo de Allais

Várias tentativas têm sido feitas para tornar as preferências de Allais compatíveis com alguma versão da teoria da utilidade esperada. Uma resposta comum é sugerir que o problema de escolha foi descrito incorretamente. Se é realmente racional avaliar $0 de forma diferente dependendo de qual loteria faz parte, então talvez isto deva ser contabilizado na descrição dos resultados (BROOME, 1991a). Por exemplo, poderíamos adicionar uma variável ao resultado de $0 que poderia resultar em representar o arrependimento ou risco extra associado a esse resultado em comparação com os resultados de $0 das outras loterias (como feito na Tabela 4). Se fizermos isso, as preferências de Allais não são mais inconsistentes com a teoria da UE. A maneira mais simples de ver isso é notar que quando ignoramos o estado do mundo onde as opções que estão sendo comparadas têm o mesmo resultado (ou seja, quando ignoramos a última coluna da Tabela 4), L1 não é mais idêntico a L3, o que significa que o axioma de Independência de von Neumann e Morgenstern (e o Princípio da Coisa Segura de Savage) não exige mais que se prefira L2 a L1 apenas caso se prefira L4 a L3.

Tabela 4. Paradoxo de Allais re-descrito

A “estratégia de redescrição” acima pode ser empregada sempre que o valor e/ou contribuição de um resultado depender de outros resultados possíveis: apenas descreva os resultados de uma forma que explique esta dependência. Porém, o mais preocupante é que a estratégia pode ser empregada sempre que nos depararmos com qualquer violação da teoria da utilidade esperada ou de outras teorias da racionalidade (conforme discutido na Seção 4.2).

Lara Buchak (2013) desenvolveu recentemente uma teoria da decisão que pode acomodar as preferências de Allais sem a redescrição dos resultados. Na interpretação de Buchak, a explicação para as preferências de Allais não é o valor diferente que o resultado $0 tem, dependendo de qual loteria ele compõe. O resultado em si tem o mesmo valor. No entanto, a contribuição que $0 faz para o valor geral de uma opção depende parcialmente de quais outros resultados são possíveis, sugere ela, o que reflete o fato de que o risco da opção que a possibilidade de $0 gera depende de em quais outros desfechos a opção pode resultar. Para acomodar as preferências de Allais (e outras atitudes de risco intuitivamente racionais que violam a teoria da UE), Buchak introduz uma função de risco que representa a disposição das pessoas em trocar as chances de algo bom pelos riscos de algo ruim. E ela mostra que se um agente satisfaz um conjunto particular de axiomas, que é essencialmente o de Savage (exceto que o Princípio da Coisa Certa é substituído por um axioma estritamente mais fraco), então as preferências do agente podem ser representadas como maximizando a utilidade esperada ponderada pelo risco – que é essencialmente a utilidade esperada do estilo Savage, ponderada por uma função de risco.

Bradley e Stefánsson (2017) também desenvolveram uma nova teoria da decisão, em parte, em resposta ao paradoxo de Allais. Mas, ao contrário de Buchak, eles sugerem que o que explica as preferências de Allais é que o valor de não ganhar nada em uma loteria escolhida depende parcialmente do que teria acontecido se o agente tivesse escolhido de forma diferente. Para acomodar isso, eles estendem a álgebra booleana na teoria da decisão de Jeffrey para proposições contrafactuais e mostram que a teoria estendida de Jeffrey pode representar as dependências de valor que muitas vezes encontramos entre resultados contrafactuais e reais. Em particular, a teoria deles pode capturar a intuição de que a (in)desejabilidade de não ganhar nada depende, em parte, de se alguém tinha ou não garantia de ganhar algo caso houvesse escolhido de forma diferente. Portanto, sua teoria pode representar as preferências de Allais como maximizando o valor de uma função de desejabilidade de Jeffrey estendida.

Stefánsson e Bradley (2019) sugerem ainda outra maneira de explicar as preferências de Allais em uma extensão da teoria da decisão de Jeffrey – desta vez estendida a proposições sobre chances, isto é, proposições que descrevem distribuições de probabilidade objetivas. A ideia geral é que a conveniência de um determinado aumento ou diminuição na chance de algum resultado – por exemplo, no caso de Allais, um aumento de 0,01 na chance do resultado $0 – pode depender de quais eram as chances antes do aumento ou diminuição. A extensão de Stefánsson e Bradley da teoria de Jeffrey para proposições sobre chances também é motivada pelo fato de que as teorias de decisão padrão não distinguem a aversão ao risco com respeito a algum bem das atitudes para com as quantidades desse bem. Tal aspecto é considerado problemático, por exemplo, por Hansson (1988), Rabin (2000) e Buchak (2013)20 .

20 N.T.: Isto é, essas teorias não permitem distinguir (na respectiva função utilidade) a aversão ao risco propriamente dita (grosso modo, a ideia de $50 pode ter maior valor que uma probabilidade de 0,5 de receber $100) do desconto marginal da utilidade (grosso modo, que $1 vale mais para alguém que tem $50 do que para alguém que tem $100).

5.2 Sobre a completude: crenças e desejos vagos

Conforme observado na Seção 4, as críticas ao requisito da UE de uma ordenação de preferências completa são motivadas por considerações epistêmicas e de desejo/valor. Quanto ao valor, muitos afirmam que um agente racional pode simplesmente encontrar duas opções incomparáveis devido às suas qualidades incomensuráveis (aqui, um uso proeminente desses termos será seguido, de acordo com o qual opções específicas podem ser descritas como incomparáveis em valor, enquanto propriedades gerais ou dimensões de valor podem ser descritas como incomensuráveis). Mais precisamente, as avaliações do agente sobre a conveniência de certas opções podem não ser representadas por nenhuma função de utilidade precisa. Da mesma forma, em relação à crença, alguns afirmam (notadamente, Joyce 2010 e Bradley 2017) que a evidência pode ser tal que não vincule um agente racional com graus precisos de crença mensuráveis por uma função de probabilidade única.

Existem várias representações alternativas e mais “difusas” (fuzzier) de desejo e crença que podem ser consideradas mais adequadas. Halpern (2003), por exemplo, investiga diferentes formas de conceituar e representar a incerteza epistêmica, uma vez que partimos das probabilidades. Presumivelmente, também existem várias maneiras de representar o desejo incerto. Aqui, o foco estará em apenas uma proposta que é popular entre os filósofos: o uso de conjuntos de funções de probabilidade e utilidade para representar a incerteza, respectivamente, na crença e no desejo. Esta é uma generalização mínima do modelo padrão da UE, no sentido de que as medidas de probabilidade e utilidade ainda estão presentes. Grosso modo, quanto mais severa a incerteza epistêmica, mais medidas de probabilidade sobre o espaço de possibilidades são necessárias para representar conjuntamente as crenças do agente. Essa noção de crença racional é conhecida como probabilismo impreciso (veja o verbete sobre probabilidades imprecisas na SEP). Da mesma forma, quanto mais severa a incerteza avaliativa, mais medidas de utilidade sobre o espaço de opções seguras são necessárias para representar conjuntamente os desejos do agente. Estritamente falando, não devemos tratar a crença e o desejo separadamente, mas, sim, falar das preferências incompletas do agente sendo representadas por um conjunto de pares de probabilidade e utilidade. Lembre-se do requisito de que preferências incompletas sejam coerentemente extensíveis (veja novamente a Seção 1); nesta representação, todos os pares probabilidade-utilidade equivalem a candidatos a extensões das preferências incompletas.

Surge então a questão: existe uma generalização conservadora da regra de decisão da UE que possa lidar com conjuntos de pares de probabilidade e utilidade? As regras de decisão do contendor são padronizadas em termos de funções de escolha que tomam como entrada algum conjunto de opções viáveis e retornam como saída um conjunto não vazio de escolhas admissíveis – que é um subconjunto das opções viáveis. Uma restrição básica dessas funções de escolha é que elas respeitam as preferências do agente nos casos em que as opções são de fato comparáveis. Isto é, se todos os pares de funções de probabilidade e utilidade que caracterizam as atitudes do agente concordam na classificação de duas opções, essas opções específicas devem ser classificadas de acordo. A restrição relevante sobre as funções de escolha é que "opções dominadas pela Utilidade Esperada" não são escolhas admissíveis, ou seja, se uma opção tem utilidade esperada menor do que outra opção, de acordo com todos os pares de funções de probabilidade e utilidade, então a primeira opção dominada não é uma escolha admissível. Observe que Levi (1986) tem uma condição um pouco mais restritiva de admissibilidade: se uma opção não tem UE máxima em pelo menos um par de funções de probabilidade e utilidade, então ela não é admissível. Em casos comuns onde os conjuntos de probabilidade e funções de utilidade são conjuntos convexos fechados, entretanto, a condição de Levi é equivalente à condição acima mencionada que exclui opções dominadas pela UE (SCHERVISH et al., 2003).

O tratamento de opções genuinamente incomparáveis (aquelas que sobrevivem ao teste de admissibilidade apresentado acima, mas que ainda assim não são tais que o agente lhes seja indiferente) é onde começam as verdadeiras polêmicas. Veja Bradley (2017) para uma ampla discussão sobre as várias maneiras de proceder. Uma consideração para a qual frequentemente se apela para discriminar entre opções incomparáveis é a cautela (caution). A regra Maxmin-UE, por exemplo, recomenda escolher a ação com a maior utilidade mínima esperada (vide GILBOA; SCHMEIDLER, 1989; WALLEY, 1991). A regra é simples de usar, mas discutivelmente cautelosa demais, não prestando nenhuma atenção à amplitude da Utilidade Esperada. A regra α-Maxmin, por outro lado, recomenda executar a ação com a maior soma ponderada α das utilidades mínimas e máximas esperadas associadas a ela. Os pesos relativos para as utilidades mínimas e máximas esperadas podem ser considerados como refletindo o pessimismo do tomador de decisão em face da incerteza ou então seu grau de cautela (vide BINMORE, 2009).

Existem regras de escolha mais complicadas que dependem de uma representação mais rica da incerteza envolvendo uma noção de confiança. Por

exemplo, Klibanoff et al. (2005) propõem uma regra pela qual as escolhas são feitas entre opções incomparáveis com base na utilidade esperada ponderada pela confiança. Ele pressupõe que pesos podem ser atribuídos às várias utilidades esperadas associadas a um ato, refletindo a confiança do agente nos pares de probabilidade e utilidade correspondentes. Existem regras alternativas que apelam à confiança, mesmo na ausência de pesos cardinais precisos. Gärdenfors e Sahlin (1982), por exemplo, sugerem simplesmente excluir da consideração quaisquer funções de probabilidade (e utilidade) que caiam abaixo de um limite de confiança e, em seguida, aplicar a regra de Maxmin-EU com base no restante. A teoria da escolha de Hill (2013) é um tanto semelhante, embora os limites de confiança para pares de probabilidade e utilidade possam variar dependendo do problema de escolha (e o próprio termo “confiança” é usado de forma diferente). Existem outras propostas nas quais os atos são comparados em termos de quanta incerteza se pode tolerar (o que novamente depende dos níveis de confiança) e ainda assim ter uma opção satisfatória (vide BEN-HAIM, 2001). Essas regras são convincentes, mas levantam uma série de questões difíceis sobre como interpretar e medir as atitudes subjetivas extras que desempenham algum papel, como “quantidade de confiança em uma crença/desejo” e “nível satisfatório de desejabilidade”.

5.3 Desconhecimento

Recentemente, tem havido interesse em mais um desafio à teoria da utilidade esperada, a saber, o desafio do desconhecimento (unawareness)21 . Na verdade, isso representa um desafio para todas as teorias normativas de escolha existentes. Para manter as coisas simples, devemos, no entanto, nos concentrar na teoria da utilidade esperada de Savage para ilustrar o desafio representado pelo desconhecimento.

21 N.T.: há poucas traduções para o português do termo unawareness neste contexto - em que um tomador de decisão não está ciente de alternativas/mundos possíveis relevantes. Opções como “falta de consciência” e “ignorância”, além de ambíguas, já denotam outros conceitos na literatura. Cabe alertar ao leitor, porém, que é possível que encontre traduções bastante distintas deste termo.

Como o leitor lembrará, Savage assume um conjunto de resultados possíveis O e outro conjunto de estados possíveis do mundo S e define o conjunto de atos, F, como o conjunto de todas as funções de S em O. Além disso, o teorema da representação tem sido interpretado como justificando a afirmação de que uma pessoa racional sempre realiza o ato em F que maximiza a utilidade esperada em relação a uma medida de probabilidade sobre S e uma medida de utilidade sobre O.

Agora, a teoria de Savage é neutra sobre como interpretar os estados S e os resultados em O. Por exemplo, a teoria é consistente com a interpretação de S e O como, respectivamente, os conjuntos de todos os estados e de resultados logicamente possíveis, mas também é consistente com a interpretação de S e O como, respectivamente, os conjuntos de estados e de resultados que algum criador de modelos/representação (“modelador”) reconhece, ou os conjuntos de estados e de resultados que o próprio tomador de decisão reconhece.

Se a teoria se destina a descrever o raciocínio de um tomador de decisão, as duas primeiras interpretações pareceriam inferiores à terceira. O problema com as duas primeiras interpretações é que o tomador de decisão pode não estar ciente de alguns dos estados e resultados logicamente possíveis, bem como alguns dos estados e resultados dos quais o modelador está ciente (podem-se identificar os estados e resultados dos quais o agente não tem ciência por referência àqueles dos quais o modelador está ciente).

Quando se trata de tomadores de decisão (parcialmente) não cientes, uma importante distinção pode ser feita entre, por um lado, o que podemos chamar de "desconhecimento do desconhecimento" – isto é, uma situação em que um tomador de decisão não percebe que pode haver algum resultado ou estado do qual não está ciente – e, por outro lado, “ciência do desconhecimento” – isto é, uma situação em que um tomador de decisão pelo menos suspeita que existe algum resultado ou estado do qual ele não tem conhecimento.

Do ponto de vista da tomada de decisão, o “desconhecimento do desconhecimento” não tem muito interesse. Afinal, se alguém nem mesmo está ciente da possibilidade de não estar ciente de algum estado ou resultado, então esse desconhecimento não pode desempenhar nenhum papel em nosso raciocínio sobre o que fazer. No entanto, modelos teóricos de decisão foram propostos sobre como uma pessoa racional responde à diminuição do desconhecimento (isso deve ser aplicado até mesmo a pessoas que anteriormente não estavam cientes de seu desconhecimento). Em particular, os economistas Karni e Vierø (2013, 2015) recentemente estenderam a condicionalização Bayesiana padrão para tais eventos

de aprendizagem. Sua teoria, o Bayesianismo reverso, afirma informalmente que o crescimento da ciência não deve afetar as razões de probabilidades dos estados/ resultados de que o agente estava ciente antes do crescimento. Richard Bradley (2017) defende um princípio semelhante no contexto da estrutura mais geral ao estilo de Jeffrey, assim como o faz Roussos (2020); mas a visão é criticada por Steele e Stefánsson (2020, 2021) e por Mahtani (2021).

Em contraste, a consciência do desconhecimento parece ser de grande interesse do ponto de vista da tomada de decisão. Se você suspeita que existe algum estado possível, digamos, que você ainda não concebeu, e algum resultado correspondente, cujo conteúdo você desconhece, então você pode querer pelo menos chegar a uma opinião sobre quão provável você espera que esse estado seja, e quão bom ou ruim você espera que o resultado correspondente seja, antes de tomar uma decisão.

Várias pessoas sugeriram modelos para representar agentes que estão cientes de seu desconhecimento (vide WALKER; DIETZ, 2013; PIERMONT, 2017; KARNI; VIERØ, 2017). Steele e Stefánsson (2021) argumentam que pode não haver nada de especialmente distinto sobre como um tomador de decisão raciocina sobre estados/resultados dos quais está “ciente de que não está ciente” em termos da confiança que tem em seus julgamentos e de como gerencia o risco. Dito isso, vale a pena explorar mais a fundo a maneira como se chega a esses julgamentos de probabilidade e desejabilidade. Grant e Quiggin (2013a, 2013b), por exemplo, sugerem que esses julgamentos são feitos com base na indução de situações passadas em que se experimentou a diminuição do desconhecimento.

Em geral, a literatura sobre desconhecimento tem crescido rapidamente. Bradley (2017) e Steele e Stefánsson (2021) são novos tratamentos aprofundados desse tópico dentro da filosofia. Schipper mantém uma bibliografia sobre o assunto, principalmente com artigos em economia e ciência da computação, disponível em: <http://faculty.econ.ucdavis.edu/faculty/schipper/unaw.htm>. Acesso em: 12 jan. 2022.

6. Decisões sequenciais

As teorias de decisão de Savage e Jeffrey, bem como as de seus críticos, aparentemente dizem respeito a uma decisão única ou “de uma só vez”; foca-se a ordenação de preferência de um agente e, em última análise, sua escolha de ato, em relação a um determinado ponto no tempo. Alguém pode se referir a isso como

um problema de decisão estático. Surge então a questão de saber se este quadro é adequado para lidar com cenários mais complexos, em particular aqueles que envolvem uma série ou sequência de decisões; estes são chamados de problemas de decisão sequencial.

Pelo menos no papel, os modelos de decisão estáticos e sequenciais parecem muito diferentes. O modelo estático tem forma de tabela ou forma normal, em que cada linha representa um ato/opção disponível, e as colunas representam os diferentes estados possíveis do mundo que produzem um determinado resultado para cada ato. O modelo de decisão sequencial, por outro lado, possui forma de árvore ou extensa (como na Figura 1). Ele descreve uma série de pontos de escolha antecipados, onde os ramos que se estendem a partir de um ponto de escolha representam as opções naquele ponto de escolha. Algumas dessas ramificações levam a outros pontos de escolha, geralmente após a resolução de alguma incerteza devido a novas evidências.

● Essas diferenças básicas entre os modelos de decisão estático e sequencial levantam questões sobre como, de fato, eles se relacionam: ● Os modelos de decisão estáticos e sequenciais representam o mesmo tipo de problema de decisão? Em caso afirmativo, qual é a contraparte estática de um modelo de decisão sequencial? ● O cenário de decisão sequencial revela mais (des)vantagens da teoria da UE? De maneira mais geral, esse cenário esclarece as teorias normativas da escolha?

Essas questões acabam sendo bastante controversas. Elas serão abordadas uma a uma, depois que a cena for montada com a velha história sobre Ulisses.

6.1 Ulisses era racional?

Um problema de decisão sequencial bem conhecido é o que Ulisses enfrenta em sua jornada de volta à Ítaca no antigo épico de Homero. Ulisses deve fazer uma escolha sobre a maneira como navegará por uma ilha habitada por Sereias cantoras. Ele pode escolher navegar sem restrições ou amarrado ao mastro.

No primeiro caso, Ulisses mais tarde terá a escolha, ao ouvir as Sereias, de continuar navegando de volta para Ítaca ou de permanecer na ilha por tempo indeterminado. No último caso, ele não estará livre para fazer outras escolhas e o navio navegará para Ítaca passando pelas Sereias cantoras. O último resultado depende da sequência de escolhas que Ulisses faz. O problema de decisão de Ulisses é representado em forma de árvore (ou forma extensa) na Figura 1 (onde as duas caixas representam pontos de escolha para Ulisses).

Figura 1. Problema de decisão de Ulisses

Somos informados de que, antes de embarcar, Ulisses preferia ouvir as Sereias livremente e então voltar para casa, em Ítaca. O problema é que Ulisses prediz que o seu eu do futuro não obedecerá a isto: se ele navegar livremente, será depois seduzido pelas Sereias e, em vez de continuar rumo à sua casa em Ítaca, permanecerá na ilha indefinidamente. Portanto, Ulisses raciocina que seria melhor ser amarrado ao mastro, porque é melhor a vergonha e o desconforto de ser amarrado ao mastro do que permanecer na ilha das Sereias para sempre.

É difícil negar que Ulisses fez uma escolha sábia ao ser amarrado ao mastro. Entretanto, alguns sustentam, que Ulisses não é um agente exemplar, já que o seu eu do presente deve jogar contra o seu eu do futuro, que será involuntariamente seduzido pelas Sereias. Embora Ulysses seja racional no nó da primeira escolha pelos padrões de decisão estáticos, podemos considerá-lo irracional em geral pelos padrões de decisão sequenciais, entendidos em termos do valor relativo das sequências de escolhas. A sequência de escolhas que Ulisses inevitavelmente busca é, afinal, sub-ótima. Teria sido melhor se ele pudesse navegar desamarrado e continuar para casa em Ítaca. Essa sequência poderia ter sido alcançada se Ulisses fosse continuamente racional durante todo o tempo; digamos, se em todos os momentos ele agisse como um maximizador da UE e mudasse suas crenças e desejos apenas de acordo com as normas Bayesianas (variantes da condicionalização padrão). Nessa leitura, os modelos de decisão sequencial introduzem considerações de “racionalidade-ao-longo-do-tempo”.

Embora a “racionalidade-ao-longo-do-tempo” possa ter importância na avaliação das preferências e das normas sobre como um agente altera essas preferências (pode-se ler a discussão na Seção 6.2 abaixo desta forma), permanece a importante questão de como um agente deve agir à luz de suas preferências em qualquer momento. Para tanto, o modelo de decisão sequencial pode ser visto com sucesso como uma ferramenta para ajudar a determinar a escolha racional em um determinado momento, assim como no modelo de decisão estático. A árvore de decisão sequencial é efetivamente uma forma de visualizar a série temporal de escolhas e eventos de aprendizagem que um agente acredita que enfrentará no futuro, dependendo de em qual parte da árvore de decisão encontrar-se-á. A questão- chave, então, é: como um agente deve escolher entre suas opções iniciais à luz de sua árvore de decisão projetada? Esta questão gerou uma quantidade surpreendente de controvérsia. Três abordagens principais para lidar com árvores de decisão sequenciais têm aparecido na literatura. São elas a abordagem ingênua ou míope, a abordagem sofisticada e a abordagem resoluta. Elas serão discutidas separadamente; será sugerido que as disputas podem não ser substanciais, mas antes indicam diferenças sutis na interpretação dos modelos de decisão sequenciais.

A chamada abordagem ingênua para tratar de decisões sequenciais serve como um contraste útil com as outras duas abordagens. O agente ingênuo assume que qualquer caminho através da árvore de decisão é possível, e então parte de qualquer caminho que seja considerado ótimo, dadas suas atitudes presentes. Por exemplo, um Ulisses ingênuo simplesmente presumiria que ele tem três estratégias gerais para escolher: ou ordenar à tripulação que o amarre ao mastro, ou não emitir tal ordem e depois permanecer na ilha das Sereias, ou não emitir tal ordem e, mais tarde, retomar seu curso. Ulisses prefere o resultado associado à última combinação e, portanto, inicia essa estratégia ao não ordenar que a tripulação o contenha. A Tabela 5 apresenta a contrapartida estática do problema de decisão do ingênuo Ulisses. Com efeito, esse modelo de decisão não leva em consideração o conhecimento atual de Ulisses de suas preferências futuras e, portanto, o aconselha a buscar uma opção que se prevê ser impossível.

Tabela 5. Problema de decisão “ingênuo” de Ulysses

Não há necessidade de insistir no fato de que a abordagem ingênua da escolha sequencial é apropriadamente nomeada. A marca registrada da abordagem sofisticada, em contraste, é sua ênfase no planejamento retroativo: o agente sofisticado não assume que todos os caminhos através da árvore de decisão (ou, em outras palavras, todas as combinações possíveis de escolhas nos vários nós de escolha) serão possíveis. O agente considera, ao contrário, o que estará inclinado a escolher em nós de escolha posteriores quando chegar à posição temporal em questão. O sofisticado Ulisses perceberia que, se chegar à ilha das Sereias desamarrado, vai querer parar ali indefinidamente, devido ao efeito transformador do canto das Sereias sobre suas preferências. Isso é então refletido na representação estática do problema de decisão, conforme a Tabela 6. Os estados aqui dizem respeito às preferências futuras de Ulisses, uma vez que ele chegue à ilha. Como o segundo estado tem (por suposição) probabilidade zero, os atos são decididos com base no primeiro estado, então Ulisses sabiamente escolhe ser amarrado ao mastro.

Tabela 6. Problema de decisão “sofisticado” de Ulisses

A escolha resoluta diverge da escolha sofisticada apenas sob certas condições que não são cumpridas por Ulisses, dada sua inexplicável mudança de atitudes. Os defensores da escolha resoluta normalmente defendem as teorias de decisão e preferências associadas que violam o axioma da Independência/Princípio da Coisa Segura (MCCLENNEN, 1990; MACHINA, 1989). Confira, também, para uma discussão, Rabinowicz (1995) e Buchak (2013). Eles apelam à escolha resoluta para tornar essas preferências mais palatáveis no contexto de decisão sequencial (a ser discutido mais

detalhadamente na Seção 6.2 abaixo). De acordo com a escolha resoluta, em contextos apropriados, o agente deve em todos os pontos de escolha se ater à estratégia que foi inicialmente considerada melhor. A questão é se esse conselho faz sentido, dada a interpretação padrão de um modelo de decisão sequencial. O que significaria para um agente escolher contra suas preferências para cumprir um plano previamente selecionado? Isso parece desafiar a própria noção de preferência. Obviamente, um agente pode dar grande importância ao cumprimento de compromissos anteriores. Quaisquer preocupações com a integridade, entretanto, devem ser refletidas na especificação dos resultados e, portanto, nas preferências do agente no momento em questão. Isso é muito diferente de escolher em descompasso com suas preferências mais gerais, levando em consideração as situações relevantes em determinado momento.

Os defensores da escolha resoluta podem ter em mente uma interpretação diferente dos modelos de decisão sequencial, em que os “pontos de escolha” futuros não são realmente pontos nos quais um agente é livre para escolher de acordo com suas preferências no momento. Nesse caso, isso equivaleria a uma mudança sutil na questão ou problema de interesse. A seguir, a interpretação padrão dos modelos de decisão sequencial será assumida e, consequentemente, será assumido que os agentes racionais perseguem a abordagem sofisticada da escolha (LEVI, 1991; MAHER, 1992; SEIDENFELD, 1994).

6.2 Os axiomas da UE revisitados

Vimos que as árvores de decisão sequenciais podem ajudar um agente como Ulisses a fazer um balanço das consequências de sua escolha atual, para que ele possa refletir melhor sobre o que fazer agora. Entretanto, a literatura sobre escolha sequencial preocupa-se principalmente com questões mais ambiciosas. O cenário de decisão sequencial oferece efetivamente novas maneiras de “testar” teorias de preferência racional e normas para mudança de preferência (ou crença e desejo). A questão é se a teoria da decisão de um agente, neste sentido amplo, se mostra dinamicamente inconsistente ou autodestrutiva.

O argumento do Dutch Book22 diacrônico de Skyrms (1993) em favor da

22 N.T.: Dutch Book é uma aposta em que está garantido ao agente uma perda certa em razão da inconsistência de suas crenças ou preferências; v. a menção ao argumento da “bomba de dinheiro” na Seção 1.

condicionalização pode ser lido desta forma. Presume-se que o agente tenha preferências conforme a teoria da UE e adote uma abordagem sofisticada (com raciocínio retroativo) para problemas de decisões sequenciais. Skyrms mostra que qualquer agente que planeje aprender de uma maneira contrária à condicionalização fará escolhas contraproducentes em algumas situações de decisão sequencial especialmente planejadas. Em contraste, um agente que decide de acordo com a condicionalização nunca fará escolhas que sejam contraproducentes dessa maneira. O tipo de “escolhas autodestrutivas” em questão aqui são aquelas que geram uma perda certa. Ou seja, o agente escolhe uma estratégia que é certamente pior, segundo suas próprias preferências, do que outra estratégia que poderia ter escolhido, se sua regra de aprendizagem fosse tal que escolheria de forma diferente em um ou mais nós de decisão futuros.

Um argumento semelhante de “consistência dinâmica” pode ser usado para defender as preferências consistentes com a UE além do aprendizado de acordo com a condicionalização (vide HAMMOND, 1976, 1977, 1988b, 1988c). Como antes, presume-se que o agente adota uma abordagem sofisticada para problemas de decisão sequencial. Hammond mostra que apenas um agente totalmente bayesiano pode planejar seguir qualquer caminho em uma árvore de decisão sequencial que seja considerado ótimo a partir do nó de escolha inicial. Isso torna o agente bayesiano único, pois nunca fará “escolhas autodestrutivas” por conta de suas preferências e de suas normas para alterações de preferência. Nunca escolherá uma estratégia que é pior, a partir de seu ponto de vista, do que outra estratégia que poderia ter escolhido, se suas preferências fossem tais que teria escolhido de forma diferente em um ou mais nós de decisões futuras.

O argumento de Hammond para a teoria da UE, e a noção de consistência dinâmica que ele invoca, foi criticado em diferentes lugares, tanto por aqueles que defendem teorias que violam o axioma da Independência, mas mantêm os axiomas de Completude e Transitividade (ou seja, que defendem uma ordenação de preferências) da teoria da UE, quanto por aqueles que defendem teorias que violam Completude e Transitividade. Para uma discussão a esse respeito, confira Steele (2010). A abordagem adotada por alguns defensores das teorias que violam a Independência (MACHINA, 1989; MCCLENNEN, 1990) já foi mencionada: eles rejeitam a suposição de escolha sofisticada que sustenta os argumentos de consistência dinâmica. Seidenfeld (1988a, 1988b, 1994, 2000a, 2000b), ao invés disso, rejeita a noção de Hammond de consistência dinâmica em favor de uma noção mais sutil que discrimina entre as teorias que violam a Ordenação e aquelas

que violam apenas a Independência; os primeiros, ao contrário dos últimos, passam no teste de Seidenfeld, que se refere aos nós de decisões futuras em que o agente é indiferente entre as melhores opções. Este argumento também tem seus críticos (vide MCCLENNEN, 1988; HAMMOND, 1988a; RABINOWICZ, 2000).

Observe que os custos de qualquer desvio da teoria da UE são bem destacados por Al-Najjar e Weinstein (2009), em particular a possibilidade de aversão à informação gratuita e de aversão a oportunidades de mais escolhas no futuro. Kadane et al. (2008) e Bradley e Steele (2016) focam na perda certa que está associada ao pagamento para evitar evidências gratuitas. Mas, veja Buchak (2010, 2013) para uma discussão matizada desta questão em relação à racionalidade epistêmica versus a instrumental.

7. Observações finais

Vamos concluir resumindo as principais razões pelas quais a teoria da decisão, como descrita acima, é de interesse filosófico. Primeiro, a teoria da decisão normativa é claramente uma teoria (mínima) da racionalidade prática. O objetivo é caracterizar as atitudes de agentes que são praticamente racionais, e vários argumentos (estáticos e sequenciais) são tipicamente feitos para mostrar que certas “catástrofes” práticas acontecem a agentes que não satisfazem as restrições da teoria da decisão padrão. Em segundo lugar, muitas dessas restrições dizem respeito às crenças dos agentes. Em particular, a teoria da decisão normativa requer que os graus de crenças dos agentes satisfaçam os axiomas de probabilidade e que eles respondam a novas informações por condicionalização. Portanto, a teoria da decisão tem grandes implicações para os debates em epistemologia e filosofia da ciência; isto é, para teorias de racionalidade epistêmica.

Finalmente, a teoria da decisão deve ser de grande interesse para os filósofos da mente e da psicologia, e outros que estão interessados em como as pessoas podem compreender o comportamento e as intenções dos demais; e, de forma mais geral, como podemos interpretar o que se passa na mente de outras pessoas. Os teóricos da decisão normalmente assumem que o comportamento de uma pessoa pode ser totalmente explicado em termos de suas crenças e desejos. Mas, talvez mais interessante, alguns dos resultados mais importantes da teoria da decisão – os vários teoremas de representação, alguns dos quais discutidos aqui – sugerem que se uma pessoa satisfaz certos requisitos de racionalidade, então

podemos inferir suas crenças e desejos, e quão forte essas crenças e desejos são, a partir de suas disposições de escolha (ou preferências). Conforme discutido acima, o quanto esses teoremas realmente nos dizem é uma questão de debate. Mas, em uma leitura otimista desses resultados, eles nos asseguram que podemos falar de maneira significativa sobre o que se passa na mente de outras pessoas sem muito mais evidência além da informação sobre sua disposição para escolhas.

Referência bibliográfica

Al-NAJJAR, N. I.; WEINSTEIN, J. The Ambiguity Aversion Literature: A Critical

Assessment. Economics and Philosophy, v. 25, p. 249-284, 2009. ALLAIS, M. Le Comportement de l’Homme Rationnel devant le Risque: Critique des

Postulats et Axiomes de l’Ecole Américaine. Econometrica, v. 21, p. 503- 546, 1953. ALT, F. Über die Meßbarkeit des Nutzens. Zeitschrift für Nationalökonomie, v. 7,

p. 161-169, 1936. BEN-HAIM, Y. Information-Gap Theory: Decisions Under Severe Uncertainty.

London: Academic Press, 2001. BERMÚDEZ, J. L. Challenges to Decision Theory. Oxford: Oxford University Press,

2009. BINMORE, K. Rational Decisions. Princeton: Princeton University Press, 2009. BOLKER, E. D. Functions Resembling Quotients of Measures. Transactions of the

American Mathematical Society, v. 124, p. 292-312, 1966. BOLKER, E. D. A Simultaneous Axiomatisation of Utility and Subjective Probability.

Philosophy of Science, v. 34, p. 333-340, 1967. BRADLEY, R. A Representation Theorem for a Decision Theory with Conditionals.

Synthese, v. 116, p. 187-222, 1998. BRADLEY, R. Ramsey’s Representation Theorem. Dialectica, v. 4, p. 484-497, 2004. BRADLEY, R. A Unified Bayesian Decision Theory. Theory and Decision, v. 63, p.

233-263, 2007. BRADLEY, R. Decision Theory with a Human Face. Cambridge: Cambridge

University Press, 2017. BRADLEY, R.; STEFÁNSSON, H. O. Counterfactual Desirability. British Journal

for the Philosophy of Science, v. 68, p. 485-533, 2017.

BRADLEY, R.; STEFÁNSSON, H. O. Desire, Expectation and Invariance. Mind, v.

125, p. 691-725, 2016. BRADLEY, S.; STEELE, K. Can Free Evidence be Bad? Value of Information for the

Imprecise Probabilist. Philosophy of Science, v. 83, p. 1-28, 2016. BROOME, J. Weighing Goods: Equality, Uncertainty and Time. Oxford: Blackwell, 1991a. BROOME, J. The Structure of Good: Decision Theory and Ethics. In: BACHARACH,

M.; HURLEY, S. (ed.). Foundations of Decision Theory. Oxford: Blackwell, 1991b, p. 123-146. BROOME, J. Desire, Belief and Expectation. Mind, v. 100, p. 265-267, 1991c. BROOME, J. Can a Humean be moderate? In: FREY, G. R.; MORRIS, C. W. (ed.).

Value, Welfare and Morality. Cambridge: Cambridge University Press, 1993, p. 51-73. BROWN, C. Consequentialize This. Ethics, v. 121, p. 749-771, 2011. BUCHAK, L. Instrumental rationality, epistemic rationality, and evidence-gathering.

Philosophical Perspectives, v. 24, p. 85-120, 2010. BUCHAK, L. Risk and Rationality. Oxford: Oxford University Press, 2013. BUCHAK, L. Decision Theory. In: HITCHCOCK, C.; HÁJEK, A. (ed.). Oxford

Handbook of Probability and Philosophy. Oxford: Oxford University Press, 2016, p. 789-814. BYRNE, A.; HÁJEK, A. David Hume, David Lewis, and Decision Theory. Mind, v.

106, p. 411-728, 1997. CHANG, R. The Possibility of Parity. Ethics, v. 112, p. 659-688, 2002. COLYVAN, M.; COX, D.; STEELE, K. Modelling the Moral Dimension of Decisions.

Noûs, v. 44, p. 503-529, 2010. DAVIDSON, D.; MCKINSEY, J. C. C.; SUPPES, P. Outlines of a Formal Theory of

Value, I. Philosophy of Science, v. 22, p. 140-160, 1955. DIETRICH, F.; LIST, C. A Reason-Based Theory of Rational Choice. Noûs, v. 47,

p. 104-134, 2013. DIETRICH, F.; LIST, C. Reason-Based Choice and Context Dependence: An

Explanatory Framework. Economics and Philosophy, v. 32, p. 175-229, 2016a. DIETRICH, F.; LIST, C. Mentalism Versus Behaviourism in Economics: a Philosophy-

of-Science Perspective. Economics and Philosophy, v. 32, p. 249-281, 2016b. DIETRICH, F.; LIST, C. What Matters and How it Matters: A Choice-Theoretic

Representation of Moral Theories. The Philosophical Review, v. 126, p. 421-479, 2017.

DREIER, J. Rational Preference: Decision Theory as a Theory of Practical Rationality.

Theory and Decision, v. 40, p. 249-276, 1996. DREIER, J. Structures of Normative Theories. The Monist, v. 76, p. 22-40, 1993. ELSTER, J.; ROEMER, J. E. (ed.). Interpersonal Comparisons of Well-Being.

Cambridge: Cambridge University Press, 1993. ERIKSSON, L.; HÁJEK, A. What are Degrees of Belief. Studia Logica, v. 86, p.

183-213, 2007. GÄRDENFORS, P.; SAHLIN. N. E. Unreliability Probabilities, Risk Taking, and

Decision Making. In: GÄRDENFORS, P.; SAHLIN, N. E. (ed.). Decision, Probability and Utility. Cambridge: Cambridge University Press, 1982, p. 313-334. GAIFMAN, H.; LIU, Y. A Simpler and more Realistic Subjective Decision Theory.

Synthese, v. 195, p. 4205-4241, 2018. GILBOA, I.; SCHMEIDLER, D. Maxmin Expected Utility With Non-Unique Prior.

Journal of Mathematical Economics, v. 18, p. 141-153, 1989. GOOD, I.J. On the Principle of Total Evidence. British Journal for the Philosophy

of Science, v. 17, p. 319-321, 1967. GRANT, S.; QUIGGIN, J. Bounded Awareness, Heuristics and the Precautionary

Principle. Journal of Economic Behavior & Organization, v. 93, p. 17- 31, 2013a. GRANT, S.; QUIGGIN, J. Inductive Reasoning about Unawareness. Economic

Theory, v. 54, p. 717-755, 2013b. GUALA, F. Has Game Theory Been Refuted? Journal of Philosophy, v. 103, p.

239-263, 2006. GUSTAFSSON, J. E. A Money-Pump for Acyclic Intransitive Preferences. Dialectica,

v. 64, p. 251-257, 2010. GUSTAFSSON, J. E. The Irrelevance of the Diachronic Money-Pump Argument for

Acyclicity. The Journal of Philosophy, v. 110, p. 460-464, 2013. HÁJEK, A.; PETTIT, P. Desire Beyond Belief. Australasian Journal of Philosophy,

v. 82, p. 77-92, 2004. HALPERN, J. Y. Reasoning About Uncertainty. Cambridge: MIT Press, 2003. HAMMOND, P. J. Changing Tastes and Coherent Dynamic Choice. The Review of

Economic Studies, v. 43, p. 159-173, 1976. HAMMOND, P. J. Dynamic Restrictions on Metastatic Choice. Economica, v. 44,

p. 337-350, 1977.

HAMMOND, P. J. Orderly Decision Theory: A Comment on Professor Seidenfeld.

Economics and Philosophy, v. 4, p. 292-297, 1988a. HAMMOND, P. J. Consequentialism and the Independence Axiom. In: MUNIER, R.

B. (ed.). Risk, Decision and Rationality. Dordrecht: D. Reidel, 1988b, p. 503-516. HAMMOND, P. J. Consequentialist Foundations for Expected Utility Theory. Theory

and Decision, v. 25, p. 25-78, 1988c. HANSSON, B. Risk Aversion as a Problem of Conjoint Measurement. In: P.

GÄRDENFORS, P.; SAHLIN, N. E. (ed.). Decision, Probability and Utility. Cambridge: Cambridge University Press, 1988, p. 136-158. HAUSMAN, D. M. Mistakes about Preferences in the Social Sciences. Philosophy

of the Social Sciences, v. 41, p. 3-25, 2011a. HAUSMAN, D. M. Preference, Value, Choice, and Welfare. Cambridge: Cambridge

University Press, 2011b. HEAP, S. H.; HOLLIS, M.; LYONS, B.; SUGDEN, R.; WEALE, A. The Theory of

Choice: A Critical Introduction. Oxford: Blackwell Publishers, 1992. HILL, B. Confidence and Decision. Games and Economic Behaviour, v. 82, p.

675-692, 2013. JACKSON, F.; SMITH, M. Absolutist Moral Theories and Uncertainty. The Journal

of Philosophy, v. 103, p. 267-283, 2006. JEFFREY, R. C. The Logic of Decision. New York: McGraw-Hill, 1965. JEFFREY, R. C. Preferences Among Preferences. The Journal of Philosophy, v.

71, p. 377-391, 1974. JEFFREY, R. C. Bayesianism With a Human Face. In: EARMAN, J. (ed.). Testing

Scientific Theories. Minneapolis: University of Minnesota Press, 1983, p. 133-156. JOYCE, J. M. A Non-Pragmatic Vindication of Probabilism. Philosophy of Science,

v. 65, p. 575-603, 1998. JOYCE, J. M. The Foundations of Causal Decision Theory. New York: Cambridge

University Press, 1999. JOYCE, J. M. Levi on Causal Decision Theory and the Possibility of Predicting one’s

Own Actions. Philosophical Studies, v. 110, p. 69-102, 2002. JOYCE, J. M. A Defense of Imprecise Credences in Inference and Decision Making.

Philosophical Perspectives, v. 24, p. 281-323, 2010. KADANE, J. B.; SCHERVISH, M. J.; SEIDENFELD, T. Is Ignorance Bliss? The

Journal of Philosophy, v. 105, p. 5-36, 2008.

KARNI, E.; VIERØ, M. L. Reverse Bayesianism: A Choice-Based Theory of Growing

Awareness. American Economic Review, v. 103, p. 2790-2810, 2013. KARNI, E.; VIERØ, M. L. Probabilistic Sophistication and Reverse Bayesianism.

Journal of Risk and Uncertainty, v. 50, p. 189-208, 2015. KARNI, E.; VIERØ, M. L. Awareness of Unawareness: A Theory of Decision Making

in the Face of Ignorance. Journal of Economic Theory, v. 168, p. 301- 325, 2017. KEENEY, R. L.; RAIFFA, H. Decisions with Multiple Objectives: Preferences and

Value Tradeoffs. Cambridge: Cambridge University Press, 1993. KLIBANOFF, P.; MARINACCI, M.; MUKERJI, S. A Smooth Model of Decision Making

Under Ambiguity. Econometrica, v. 73, p. 1849-1892, 2005. KNIGHT, F. Risk, Uncertainty, and Profit. Boston: Houghton Mifflin Company, 1921. KOOPMANS, T. C. Stationary Ordinal Utility and Impatience. Econometrica, v. 28,

p. 287-309, 1960. KREPS, D. M. Notes on the Theory of Choice. Boulder: Westview Press, 1988. LAZAR, S. Deontological Decision Theory and Agent-Centred Options. Ethics, v.

127, p. 579-609, 2017. LEVI, I. Hard Choices: Decision Making Under Unresolved Conflict. Cambridge:

Cambridge University Press, 1986. LEVI, I. Consequentialism and Sequential Choice. In: BACHARACH, M.; HURLEY,

S. (ed.). Foundations of Decision Theory. Oxford: Basil Blackwell, 1991, p. 70-101. LEWIS, D. Desire as Belief. Mind, v. 97, p. 323-332, 1988. LEWIS, D. Desire as Belief II. Mind, v. 105, p. 303-313, 1996. LOOMES, G.; SUGDEN, R. Regret Theory: An Alternative Theory of Rational Choice

Under Uncertainty. The Economic Journal, v. 92, p. 805-824, 1982. LOUISE, J. Relativity of Value and the Consequentialist Umbrella. Philosophical

Quarterly, v. 4, p. 518-536, 2004. MACHINA, M. J. Dynamic Consistency and Non-Expected Utility Models of Choice

Under Uncertainty. Journal of Economic Literature, v. 27, p. 1622-1668, 1989. MAHER, P. Diachronic Rationality. Philosophy of Science, v. 59, p. 120-141, 1992. MAHTANI, A. Awareness growth and dispositional attitudes. Synthese, 2020.

DOI:10.1007/s11229-020-02611-5. MANDLER, M. A Difficult Choice in Preference Theory: Rationality Implies Completeness

or Transitivity but Not Both. In: MILLGRAM, E. (ed.). Varieties of Practical Reasoning. Cambridge: MIT Press, 2001, p. 373-402, 2001.

MCCLENNEN, E. F. Ordering and Independence: A Comment on Professor Seidenfeld.

Economics and Philosophy, v. 4, p. 298-308, 1988. MCCLENNEN, E. F. Rationality and Dynamic Choice: Foundational Explorations.

Cambridge: Cambridge University Press, 1990. MEACHAM, P.; CHRISTOPHER, J. G.; Weisberg, J. Representation Theorems and

the Foundations of Decision Theory. Australasian Journal of Philosophy, v. 89, p. 641-663, 2011 PETERSON, M. An Introduction to Decision Theory. Cambridge: Cambridge

University Press, 2009. PETTIT, P. Decision Theory and Folk Psychology. In: BACHARACH, M.; HURLEY,

S. (ed.). Foundations of Decision Theory: Issues and Advances. Oxford: Blackwell, 1993, p. 147-175. PIERMONT, E. Introspective Unawareness and Observable Choice. Games and

Economic Behavior, v. 106, p. 134-152, 2017. PORTMORE, D. W. Consequentializing Moral Theories. Pacific Philosophical

Quarterly, v. 88, p. 39-73, 2007. RABIN, M. Risk Aversion and Expected-Utility Theory: A Calibration Theorem.

Econometrica, v. 68, p. 1281-1292, 2000. RABINOWICZ, W. To Have one’s Cake and Eat it, Too: Sequential Choice and

Expected-Utility Violations. Journal of Philosophy, v. 92, p. 586-620, 1995. RABINOWICZ, W. Preference Stability and Substitution of Indifferents: A rejoinder

to Seidenfeld. Theory and Decision, v. 48, p. 311-318, 2000. RABINOWICZ, W. Does Practical Deliberation Crowd out Self-Prediction? Erkenntnis,

v. 57, p. 91-122, 2002. RAMSEY, F. P. Truth and Probability. In: BRAITHWAITE, R. B. (ed.). The Foundations

of Mathematics and other Logical Essays. London: Trubner & Co., 1931, p. 156-198. RAMSEY, F. P. A Mathematical Theory of Saving. The Economic Journal, v. 38, p.

543-559, 1928. RAMSEY, F. P. Weight of the Value of Knowledge. British Journal for the Philosophy

of Science, v. 41, p. 1-4, 1990. RESNIK, M. D. Choices: An Introduction to Decision Theory. Minneapolis: University

of Minnesota Press, 1987. RINARD, S. No Exception for Belief. Philosophy and Phenomenological Research,

v. 94, p. 121-143, 2017.

ROUSSOS, J. Policymaking Under Scientific Uncertainty. London: London School

of Economics and Political Science, 2020. SAVAGE, L. J. The Foundations of Statistics. New York: John Wiley and Sons, 1954. SCHERVISH, M. J.; SEIDENFELD, T.; KADANE, J. B.; LEVI, I. Extensions of

Expected Utility Theory and Some Limitations of Pairwise Comparisons. Proceedings of the Third ISIPTA (JM), p. 496-510, 2003. SEIDENFELD, T. Decision Theory Without ‘Independence’ or Without ‘Ordering’.

Economics and Philosophy, v. 4, p. 309-315, 1988a. SEIDENFELD, T. Rejoinder [to Hammond and McClennen. Economics and

Philosophy, v. 4, p. 309-315, 1988b. SEIDENFELD, T. When Normal and Extensive Form Decisions Differ. Logic,

Methodology and Philosophy of Science, v. IX, p. 451-463, 1994. SEIDENFELD, T. Substitution of Indifferent Options at Choice Nodes and Admissibility:

A Reply to Rabinowicz. Theory and Decision, v. 48, p. 305-310, 2000a. SEIDENFELD, T. The Independence Postulate, Hypothetical and Called-off Acts: A

Further Reply to Rabinowicz. Theory and Decision, v. 48, p. 319-322, 2000b. SEN, A. Behaviour and the Concept of Preference. Economica, v. 40, p. 241-259, 1973. SEN, A. Rational Fools: A Critique of the Behavioural Foundations of Economic

Theory. Philosophy and Public Affairs, v. 6, p. 317-344, 1977. SEN, A. Rights and Agency. Philosophy and Public Affairs, v. 11, p. 3-39, 1982. SKYRMS, B. A Mistake in Dynamic Coherence Arguments? Philosophy of Science,

v. 60, p. 320-328, 1993. STALNAKER, R. C. Inquiry. Cambridge: MIT Press, 1987. STEELE, K. S. What are the Minimal Requirements of Rational Choice?: Arguments

from the Sequential-Decision Setting. Theory and Decision, v. 68, p. 463- 487, 2010. STEELE, K.; STEFÁNSSON, H. O. Belief Revision for Growing Awareness. Mind,

jan., 2020. DOI: 10.1093/mind/fzaa056. 2020. STEELE, K.; STEFÁNSSON, H. O. Beyond Uncertainty: Reasoning with Unknown

Possibilities. Cambridge University Press. 2021, STEFÁNSSON, H. O. Desires, Beliefs and Conditional Desirability. Synthese, v.

191, p. 4019-4035, 2014. STEFÁNSSON, H. O.; BRADLEY, R. What is Risk Aversion? British Journal for

the Philosophy of Science, v. 70, p. 77-102, 2019. SUPPES, P. Representation and Invariance of Scientific Structures. Stanford:

CSLI Publications, 2002.

TEMKIN, L. Rethinking the Good: Moral Ideals and the Nature of Practical Reasoning.

Oxford: Oxford University Press, 2012. THOMA, J. Instrumental Rationality Without Separability. Erkenntnis, v. 85, p. 1219-

1240, 2020a. DOI:10.1007/s10670-018-0074-9. THOMA, J. In Defense of Revealed Preference Theory. Economics and Philosophy,

v. 1-25, 2020b. DOI:10.1017/s0266267120000073. TVERSKY, A. A Critique of Expected Utility Theory: Descriptive and Normative

Considerations. Erkenntnis, v. 9, p.163-173, 1975. VILLEGAS, C. On Qualitative Probability \(\sigma\)-Algebras. Annals of Mathematical

Statistics, v. 35: p. 1787-1796, 1964. VALLENTYNE, P. Gimmicky Representations of Moral Theories. Metaphilosophy,

v. 19, p. 253-263, 1988. VREDENBURGH, K. A Unificationist Defence of Revealed Preferences. Economics

and Philosophy, v. 36, n. 1, p. 149-169, 2020. DOI:10.1017/ s0266267118000524. VON NEUMANN, J.; MORGENSTERN, O. Theory of Games and Economic

Behavior. Princeton: Princeton University Press, 1944. WALLEY, P. Statistical Reasoning with Imprecise Probabilities. New York:

Chapman and Hall, 1991. WALKER, O.; DIETZ, S. A Representation Result for Choice Under Conscious

Unawareness. Grantham Research Institute on Climate Change and the Environment. Working Paper, n. 59, 2011. ZYNDA, L. Representation Theorems and Realism about Degrees of Belief.

Philosophy of Science, v. 67, n. 4, 2000.
