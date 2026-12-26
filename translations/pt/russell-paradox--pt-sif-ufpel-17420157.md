<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-17420157__russell-paradox", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "russell-paradox", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Paradoxo de Russell

(IV) Paradoxo de Russell1

Título Original: Russell’s Paradox Autor: Andrew David Irvine e Harry Deutsch

Tradução: Paloma de Souza Xavier

Revisão: Ederson Safra Melo

O paradoxo de Russell é o mais famoso dos paradoxos lógicos ou paradoxos da teoria dos conjuntos. Também conhecido como paradoxo de Russell-Zermelo, ele surge na teoria ingênua dos conjuntos ao se considerar o conjunto de todos os conjuntos que não são mem- bros de si mesmos. Esse conjunto parece ser membro de si mesmo se, e somente se, não for membro de si mesmo. Daí o paradoxo.

Alguns conjuntos, como o conjunto de todas as xícaras de chá, não são membros de si mesmos. Outros conjuntos, como o conjunto de todos os não xícaras de chá, são membros de si mesmos. Chamemos de ’𝑅’ o conjunto de todos os conjuntos que não são membros de si mesmos. Se 𝑅é membro de si mesmo, então, por definição, não deve ser membro de si mesmo. Da mesma forma, se 𝑅não é membro de si mesmo, então, por definição, deve ser membro de si mesmo.

Embora também tenha sido notada por Ernst Zermelo, a contradição não foi considerada importante até ser descoberta de forma independente por Bertrand Russell na primavera de 1901. Desde então, o paradoxo tem motivado um grande volume de trabalho em lógica,

1IRVINE, Andrew David; DEUTSCH, Harry, “Russell’s Paradox”, In: ZALTA, E. N. (ed.). The Stanford Encyclo- pedia of Philosophy (Spring 2021 Edition). Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/spr2021/entries/russell-paradox/>. A seguir está a tradução da entrada sobre o Paradoxo de Russell de Andrew David Irvine e Harry Deutsch na Stanford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em <https://plato.stanford.edu/archives/spr2021/entries/russell-paradox/>. Esta versão traduzida pode diferir da ver- são atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está loca- lizada em <https://plato.stanford.edu/entries/russell-paradox/>. Agradecemos ao Prof. Dr. Edward N. Zalta pela permissão para traduzir e publicar esta entrada.

teoria dos conjuntos, e na filosofia e fundamentos da matemática.

1. O paradoxo

Indispensável a qualquer teoria de conjuntos é a formulação das condições sob as quais os conjuntos são formados. Além da simples listagem dos membros de um conjunto, assumiu-se inicialmente que qualquer condição bem definida (ou propriedade precisamente especificada) poderia ser utilizada para determinar um conjunto. Por exemplo, se 𝑇é a propriedade de ser uma xícara de chá, então o conjunto S de todas as xícaras de chá pode ser definido como 𝑆= {𝑥∶𝑇(𝑥)}, ou seja, o conjunto de todos os indivíduos 𝑥tal que 𝑥possui a propriedade 𝑇. Mesmo uma propriedade contraditória pode ser utilizada para determinar um conjunto. Por exemplo, a propriedade de ser simultaneamente 𝑇e não 𝑇 determinaria o conjunto vazio, ou seja, o conjunto que não possui membros.

Mais precisamente, a teoria ingênua dos conjuntos assume o chamado Axioma da Com- preensão ingênua ou irrestrita, que estabelece que, para qualquer fórmula 𝜙(𝑥) que con- tenha 𝑥como variável livre, existirá o conjunto 𝑥∶𝜙(𝑥) cujos membros são exatamente os objetos que satisfazem 𝜙(𝑥). Assim, se a fórmula 𝜙(𝑥) representa “x é primo”, então {𝑥∶𝜙(𝑥)} será o conjunto dos números primos. Se 𝜙(𝑥) representar “∼(𝑥= 𝑥)”, então {𝑥∶𝜙(𝑥)} será o conjunto vazio.

Mas, a partir da suposição deste axioma, segue-se a contradição de Russell. Por exem- plo, se considerarmos que 𝜙(𝑥) representa 𝑥∈𝑥e definirmos 𝑅= {𝑥∶∼𝜙(𝑥)}, então 𝑅é o conjunto cujos membros são exatamente os objetos que não são membros de si mesmos.

𝑅é um membro de si mesmo? Se for, então tem de satisfazer a condição de não ser membro de si mesmo e, portanto, não é membro de si mesmo. Se não for, então não deve satisfazer a condição de não ser membro de si mesmo e, portanto, tem de ser membro de si mesmo. Uma vez que, pela lógica clássica, um dos dois casos deve ser válido — ou 𝑅é um membro de si mesmo, ou não é —, segue-se que a teoria implica uma contradição.

Como Russell nos diz, foi depois de aplicar o mesmo tipo de raciocínio encontrado no argumento diagonal de Cantor a uma “suposta classe de todos os objetos imagináveis” que ele foi conduzido à contradição:

A classe abrangente que estamos considerando, que deve englobar tudo, tem de englobar a si mesmo como um dos seus membros. Em outras palavras,

se existe algo como “tudo”, então, “tudo” é algo e é um membro da classe “tudo”. Mas, normalmente, uma classe não é um membro de si mesmo. A humanidade, por exemplo, não é um homem. Agora, forme o conjunto de todas as classes que não são membros de si mesmas. Esta é uma classe: é membro de si mesma ou não? Se for, então pertence ao grupo das classes que não são membros de si mesmas, ou seja, não é membro de si mesma. Se não for, então não pertence a esse grupo, ou seja, é membro de si mesmo. Assim, das duas hipóteses — ser ou não ser membro de si mesmo — cada uma implica sua contraditória. Isso é uma contradição. (Russell, 1919, p. 136)

As respostas padrão ao paradoxo tentam limitar, de alguma forma, as condições sob as quais os conjuntos são formados. O objetivo é, normalmente, eliminar 𝑅(e conjuntos contraditórios semelhantes) e, ao mesmo tempo, manter todos os outros conjuntos neces- sários para a matemática. Isto é frequentemente feito substituindo o Axioma da Compre- ensão irrestrito pelo Axioma da Separação, mais restritivo, ou seja, o axioma que, dado qualquer conjunto (consistente) 𝑆e qualquer fórmula 𝜙(𝑥) com 𝑥livre, haverá um conjunto {𝑥∈𝑆∶𝜙(𝑥)} cujos membros são exatamente os membros de 𝑆que satisfazem 𝜙(𝑥). Se agora deixarmos 𝜙(𝑥) representar a fórmula 𝑥∉𝑥, verifica-se que o conjunto corres- pondente, 𝑥∈𝑆∶𝑥∉𝑥não será contraditório, uma vez que é constituído apenas pelos membros encontrados em 𝑆que não são membros de si mesmos. Portanto, o conjunto falha em incluir a si mesmo.

2. História do Paradoxo

Russell parece ter descoberto seu paradoxo no final da primavera de 1901, enquanto trabalhava em seus The Principles of Mathematics (1903). A data exata da descoberta não é clara. Russell afirma inicialmente que se deparou com o paradoxo “em junho de 1901” (1944, 13). Mais tarde, ele relata que a descoberta ocorreu “na primavera de 1901” (1959, 75). Ainda mais tarde, ele relata que se deparou com o paradoxo, não em junho, mas em maio daquele ano (1969, 221). Cesare Burali-Forti, um assistente de Giuseppe Peano, ha- via descoberto uma antinomia semelhante em 1897, quando reparou que, uma vez que o conjunto dos ordinais é bem ordenado, ele também deve ter um ordinal. No entanto, este ordinal tem de ser simultaneamente um elemento do conjunto de todos os ordinais e, ainda assim, maior do que todos esses elementos.

Ao contrário do paradoxo de Burali-Forti, o paradoxo de Russell não envolve ordinais nem cardinais, baseando-se, ao invés disso, apenas nas noções primitivas de conjunto e inclusão de conjuntos. Zermelo percebeu uma contradição semelhante entre 1897 e 1902, possivelmente antecipando Russell em alguns anos (Ebbinghaus e Peckhaus 2007, 43-48; Tappenden 2013, 336), embora Kanamori conclua que a descoberta poderia muito bem ter ocorrido já em 1902 (Kanamori 2009, 411). Como destaca Linsky, o argumento de Zermelo, embora semelhante ao de Russell, é melhor entendido como um dos vários argumentos de Zermelo, Schröder e Cantor que “de fato anteciparam” o argumento matemático desen- volvido por Russell, mas que acabaram sendo diferentes em pequenos, mas significativos, aspectos do argumento de Russell (Linsky 2013, 11). Em todo o caso, os argumentos fo- ram considerados de menor importância até se perceber como eram prejudiciais para os fundamentos da aritmética de Gottlob Frege.

Russell escreveu a Frege com notícias sobre seu paradoxo em 16 de junho de 1902. (Para a relevante correspondência, ver Russell (1902) e Frege (1902) em van Heijenoort (1967). O paradoxo foi significativo para o trabalho lógico de Frege, pois, na prática, mostrou que os axiomas que ele estava usando para formalizar a sua lógica eram inconsistentes. Es- pecificamente, o Axioma V de Frege exige que uma expressão como 𝜙(𝑥) seja considerada tanto uma função do argumento x como uma função do argumento 𝜙. (Mais precisamente, a Lei de Frege afirma que o curso de valores de um conceito f é idêntico ao de valores de um conceito g se, e somente se, 𝑓e 𝑔concordam no valor de cada argumento, isto é, se, e somente se, para cada objeto 𝑥, 𝑓(𝑥) = 𝑔(𝑥). De fato, foi esta ambiguidade que permitiu a Russell construir 𝑅de modo que pudesse ser e não ser membro de si mesmo.

A carta de Russell chegou justamente quando o segundo volume dos Grundgesetze der Arithmetik (As Leis Básicas da Aritmética), 1893, 1903) de Frege estava sendo im- presso. Percebendo de imediato a dificuldade que o paradoxo colocava, Frege acrescentou ao Grundgesetze um apêndice escrito às pressas discutindo a descoberta de Russell. No apêndice, Frege observa que as consequências do paradoxo de Russell não são imedia- tamente claras. Por exemplo, “É sempre permitido falar da extensão de um conceito, de uma classe? E, se não for, como reconhecemos os casos excepcionais? Podemos sempre inferir que, se a extensão de um conceito coincide com a de outro, então todos os objetos que se enquadram no primeiro conceito também se enquadram no segundo? Estas são as questões”, observa Frege, “levantadas pela comunicação do Sr. Russell” (1903, p. 127). Devido a essas preocupações, Frege acabou se sentindo forçado a abandonar muitos dos

seus pontos de vista sobre lógica e matemática.

Mesmo assim, como Russell salienta, Frege enfrentou a notícia do paradoxo com uma firmeza notável:

Quando penso em atos de integridade e virtude, percebo, que não há nada em meu conhecimento que se compare à dedicação de Frege à verdade. A obra de toda a sua vida estava prestes a ser concluída, grande parte do seu trabalho havia sido ignorado em benefício de homens infinitamente menos ca- pazes, seu segundo volume estava prestes a ser publicado e, ao descobrir que a sua suposição fundamental estava errada, ele reagiu com um prazer intelectual que claramente sobrepujou qualquer sentimento de desilusão pes- soal. Foi algo quase sobre-humano e uma poderosa demonstração do que as pessoas são capazes quando sua dedicação está voltada para o trabalho cria- tivo e para o conhecimento, em vez de esforços mais grosseiros para dominar e ser reconhecidas. (van Heijenoort, 1967, p. 127)

É claro que Russell também estava preocupado com as consequências da contradição. Ao saber que Frege concordava com ele sobre o significado do resultado, começou imedi- atamente a escrever um apêndice para sua obra The Principles of Mathematics, que seria lançada em breve. Intitulado “Apêndice B: A Doutrina dos Tipos”, o apêndice representa a primeira tentativa de Russell de apresentar um método fundamentado para evitar o que depois se tornaria conhecido como “o paradoxo de Russell”.

3. Primeiras respostas ao paradoxo

O significado do paradoxo de Russell pode ser compreendido quando se percebe que, usando a lógica clássica, qualquer proposição pode ser derivada a partir de uma contradição. Por exemplo, assumindo 𝑃e ∼𝑃, qualquer proposição arbitrária, 𝑄, pode ser provada da seguinte forma: a partir de 𝑃obtemos 𝑃∨𝑄pela regra da Adição; depois, a partir de 𝑃∨𝑄 e ∼𝑃obtemos 𝑄pela regra do Silogismo Disjuntivo. Como a teoria dos conjuntos serve de base para todos os ramos da matemática, muitas pessoas começaram a se preocupar com o fato de que a inconsistência da teoria dos conjuntos poderia significar que nenhuma prova matemática seria completamente confiável. Somente ao eliminar o paradoxo de Russell é que a matemática como um todo poderia recuperar a sua consistência.

O paradoxo de Russell deriva, em última análise, da ideia de que qualquer condição ou propriedade pode ser usada para definir um conjunto. Por exemplo, a propriedade de ser divisível apenas por si mesmo e pelo número um distingue o conjunto dos números primos do conjunto dos números inteiros. A propriedade de possuir glândulas mamárias distingue o conjunto dos mamíferos dos répteis, aves e outros organismos vivos. A propriedade de ser simultaneamente quadrado e não quadrado (ou qualquer outra conjunção de propriedades contraditórias) define o conjunto vazio, e assim por diante.

Georg Cantor, o criador da teoria moderna dos conjuntos, foi um dos primeiros céticos em relação a um axioma de Compreensão (ou Abstração) irrestrita. Mesmo antes da descoberta de Russell, Cantor já havia rejeitado a Compreensão irrestrita a favor do que era, de fato, uma distinção entre conjuntos e classes, reconhecendo que algumas propriedades (como a propriedade de ser um ordinal) produziam coleções que eram simplesmente grandes demais para serem conjuntos, e que qualquer suposição contrária levaria à inconsistência. (Detalhes podem ser encontrados em Moore (1982), Hallett (1984) e Menzel (1984)).

A resposta de Russell ao paradoxo veio com a sua teoria dos tipos, neomeada de forma bastante apropriada. Acreditando que a autoaplicação estava no cerne do paradoxo, a ideia básica de Russell era que poderíamos evitar o compromisso com 𝑅(o conjunto de todos os conjuntos que não são membros de si mesmos) organizando todas as proposições (ou, mais precisamente, todas as funções proposicionais, funções que atribuem proposições como valores) em uma hierarquia. Assim, só seria possível referir-se a todos os objetos para os quais uma determinada condição (ou predicado) se aplica se eles estiverem no mesmo nível ou pertencerem ao mesmo “tipo”.

Esta solução para o paradoxo de Russell é motivada, em grande parte, pela adoção do chamado princípio do círculo vicioso. O princípio afirma, de fato, que nenhuma função proposicional pode ser definida antes que se verifique o seu âmbito de aplicação. Em outras palavras, antes que uma função possa ser definida, é necessário primeiro determinar exata- mente quais objetos pertencem ao seu domínio. Por exemplo, antes de definir o predicado “é um número primo”, é preciso primeiro definir o conjunto de objetos que podem satisfa- zer este predicado, ou seja, o conjunto dos números naturais. Como explicam Whitehead e Russell,

Uma análise dos paradoxos a serem evitados mostra que todos eles resultam de uma espécie de círculo vicioso. Esses círculos viciosos decorrem da supo- sição de que uma coleção de objetos pode conter membros que só podem ser

definidos por meio da coleção como um todo. Assim, por exemplo, supõe-se que a coleção de proposições contenha uma proposição que afirma que “to- das as proposições são ou verdadeiras ou falsas”. Parece, no entanto, que tal afirmação só poderia ser legítima se “todas as proposições” se referisse a alguma coleção já definida, o que não é possível se novas proposições forem criadas por afirmações sobre “todas as proposições”. Teremos, portanto, de afirmar que tais afirmações são destituídas de sentido. (...) O princípio que nos permite evitar totalidades ilegítimas pode ser formulado da seguinte maneira: “Tudo o que envolve a totalidade de uma coleção não deve ser um de seus membros”; ou, de forma equivalente: “Se, supondo que uma certa coleção ti- vesse um todo, ela tivesse membros apenas definíveis em termos desse todo, então essa coleção não possui um todo.” Chamaremos isso de “princípio do círculo vicioso”, pois ele nos permite evitar os círculos viciosos implicados na suposição de totalidades ilegítimas. (1910, 2ª ed. 37)

Se Whitehead e Russell estiverem certos, segue-se que o âmbito de aplicação de uma função jamais poderá incluir qualquer objeto que pressuponha a própria função. Como resul- tado, as funções proposicionais (juntamente com suas proposições correspondentes) aca- barão sendo organizadas em uma hierarquia, tal como propõe Russell.

Embora Russell tenha apresentado pela primeira vez sua teoria dos tipos em The Prin- ciples of Mathematics (1903), reconheceu de imediato que seria necessário aprofundá-la, já que sua formulação inicial parecia resolver apenas alguns dos paradoxos. Entre as al- ternativas que considerou, estava a chamada teoria da substituição (Galaugher 2013). Isso levou, por sua vez, a uma formulação mais madura da teoria dos tipos, cinco anos depois, no artigo de 1908, Lógica Matemática Baseada na Teoria dos Tipos, e na obra monumental que coescreveu com Alfred North Whitehead, Principia Mathematica (1910, 1912, 1913). A teoria dos tipos de Russell aparece, assim, em duas versões: a “teoria simples”, de 1903, e a “teoria ramificada”, de 1908. Ambas foram criticadas por serem excessivamente ad hoc, não conseguindo eliminar o paradoxo de forma satisfatória.

Em resposta ao paradoxo de Russell, David Hilbert também ampliou seu programa de construção de uma base consistente e axiomática para a matemática, de modo a incluir uma fundamentação axiomática para a lógica e a teoria dos conjuntos (Peckhaus 2004). Subjacente a essa abordagem formalista estava a ideia de permitir apenas o uso de objetos finitos, bem definidos e construtíveis, juntamente com regras de inferência consideradas

absolutamente certas.

Por fim, Luitzen Brouwer desenvolveu o intuicionismo, cuja ideia básica era que não se pode afirmar a existência de um objeto matemático a menos que se possa definir um procedimento para construí-lo.

Em conjunto, todas essas respostas ajudaram a concentrar a atenção nas conexões entre lógica, linguagem e matemática. Também auxiliaram os lógicos a desenvolver uma consciência explícita da natureza dos sistemas formais e dos tipos de resultados metalógicos e metamatemáticos que se revelaram centrais para a pesquisa nos fundamentos da lógica e da matemática ao longo dos últimos cem anos.

4. O Paradoxo de Russell na lógica contemporânea

O paradoxo de Russell é, às vezes, visto como um desenvolvimento negativo – como a ruína do Grundgesetze de Frege e como um dos pecados conceituais originais que leva- ram à nossa expulsão do paraíso de Cantor. W. V. Quine descreve o paradoxo como uma “antinomia” que “traz uma surpresa que só pode ser acomodada por nada menos que um repúdio à nossa herança conceitual” (1966, p. 11). Quine está se referindo ao princípio da Compreensão Ingênua mencionado anteriormente. Em símbolos, o princípio afirma que:

(CI) ∃𝐴∀𝑥(𝑥∈𝐴≡𝜙)

Onde 𝐴não ocorre livre na fórmula 𝜙. Isso quer dizer: “Existe um conjunto A tal que, para qualquer objeto 𝑥, 𝑥é um elemento de 𝐴se, e somente se, a condição expressa por 𝜙for satisfeita.” O paradoxo de Russell surge ao se tomar 𝜙como a fórmula: 𝑥∉𝑥.

Apesar do comentário de Quine, é possível ver o paradoxo de Russell sob uma luz mais positiva. Por um lado, embora o assunto ainda seja controverso, pesquisas posteriores reve- laram que o paradoxo não prejudica necessariamente a derivação da aritmética de Frege a partir da lógica. A versão de Frege do princípio de Compreensão (seu Axioma V) pode sim- plesmente ser abandonada. Por outro lado, Church apresenta uma formulação elegante da teoria simples dos tipos, que se mostrou frutífera até mesmo em áreas distantes dos funda- mentos da matemática. Além disso, o desenvolvimento de teorias axiomáticas de conjuntos (em oposição às ingênuas), que apresentam várias maneiras engenhosas, e significativas tanto do ponto de vista filosófico quanto matemático, de lidar com o paradoxo de Russell,

preparou o terreno para resultados impressionantes na metamatemática da teoria dos con- juntos. Esses resultados incluíram os teoremas de Gödel e Cohen sobre a independência do axioma da escolha e a hipótese do continuum de Cantor. Então, vamos ver, grosso modo, como alguns desses métodos – especificamente, os chamados métodos ’não tipados’ – li- dam com o paradoxo de Russell.

Zermelo substitui CI pelo seguinte esquema axiomático de Separação (ou axioma de Ausência):

(ZA) ∀𝐴∃𝐵∀𝑥(𝑥∈𝐵≡(𝑥∈𝐴∧𝜙))

Novamente, para evitar circularidade, 𝐵não pode ser livre em 𝜙. Isso exige que, para ser membro de 𝐵, 𝑥deve ser um elemento de um conjunto existente 𝐴. Como se pode prever, isso requer uma série de axiomas adicionais de existência de conjuntos, nenhum dos quais seria necessário se NC tivesse sido mantido.

Como a ZA evita o paradoxo de Russell? A princípio, pode-se pensar que não. Afinal, se tomarmos A como V – o universo completo dos conjuntos – e 𝜙como 𝑥∉𝑥, parece surgir uma contradição novamente. Mas, nesse caso, tudo o que a contradição demonstra é que V não é um conjunto. Tudo o que a contradição demonstra é que “V” é um nome vazio (ou seja, que não tem referência, que V não existe), já que a ontologia do sistema de Zermelo consiste exclusivamente em conjuntos.

Esse mesmo ponto pode ser apresentado de outra maneira, envolvendo uma forma rela- tivizada do argumento de Russell. Seja 𝐵um conjunto qualquer. Pelo axioma de separação (ZA), o conjunto 𝑅𝑏= 𝑥∈𝐵∶𝑥∉𝑥existe, mas ele não pode ser um elemento de 𝐵. Pois, se for um elemento de 𝐵, então podemos perguntar se ele pertence ou não a 𝑅𝑏; e ele pertence se, e somente se, não pertencer. Assim, algo, a saber, 𝑅𝑏, está “faltando” em cada conjunto 𝐵. Logo, novamente, V não é um conjunto, já que nada pode estar faltando em V. Mas observe a seguinte sutileza: ao contrário do argumento anterior, que envolve a aplicação direta do axioma de separação a V, o argumento em questão sugere a ideia de que, embora V não seja um conjunto, “V” não é um nome vazio. A próxima estratégia para lidar com o paradoxo de Russell explora essa sugestão.

O método não tipado de John von Neumann (1925) para lidar com paradoxos — em particular, com o paradoxo de Russell — é simples e engenhoso. Von Neumann introduz uma distinção entre pertencimento e não pertencimento e, com base nisso, traça uma distinção entre conjuntos e classes. Um objeto é um membro (simpliciter) se for membro de alguma

classe; e é um não-membro se não for membro de nenhuma classe. (Na verdade, von Neumann desenvolve uma teoria de funções — tomadas como primitivas — em vez de uma teoria de classes, na qual a distinção membro/não-membro corresponde à distinção entre um objeto que pode ser argumento de alguma função e um que não pode. Em sua forma moderna, devida a Bernays e Gödel, trata-se de uma teoria de classes de tipo único.)

Os conjuntos são então definidos como membros, e os não membros são rotulados como “classes próprias”. Assim, por exemplo, a classe de Russell, 𝑅, não pode ser membro de nenhuma classe e, portanto, deve ser uma classe própria. Se 𝑅for considerado um elemento de alguma classe 𝐴, então decorre de um dos axiomas de von Neumann que 𝑅 não é equivalente a V. Mas 𝑅é equivalente a V e, portanto, não pode ser um elemento de 𝐴. Dessa forma, o método de von Neumann está intimamente relacionado ao resultado mencionado anteriormente sobre o conjunto 𝑅𝐵𝑅𝐵𝑅𝐵, para um 𝐵arbitrário. O método de von Neumann, embora admirado por nomes como Gödel e Bernays, tem sido subestimado nos últimos anos.

De maneira semelhante, Quine (1937) e (1967) oferecem outro método não tipado (em letra, senão em espírito) para bloquear o paradoxo de Russell — um método repleto de anomalias interessantes. A ideia básica de Quine é introduzir um axioma de compreensão estratificada. Esse axioma evita a circularidade ao introduzir uma hierarquia (ou estratifica- ção) que é semelhante à teoria dos tipos em certos aspectos, e distinta dela em outros.

Em contraste com as estratégias de Zermelo, von Neumann e Quine, que são, de certo modo, puramente conjuntista, também houve tentativas de evitar o paradoxo de Russell por meio da alteração da lógica subjacente. Houve muitas tentativas desse tipo, e não analisa- remos todas, mas uma se destaca por ser, no momento, ao mesmo tempo radical e relati- vamente popular (embora não entre os teóricos de conjuntos propriamente ditos): trata-se da abordagem paraconsistente, que limita o efeito geral de uma contradição isolada sobre toda uma teoria. A lógica clássica exige que qualquer contradição trivialize uma teoria, tor- nando todas as sentenças da teoria demonstráveis. Isso ocorre porque, na lógica clássica, o seguinte é um teorema:

(Princípio de explosão) 𝐴→(∼𝐴→𝐵).

Agora, praticamente a única maneira de evitar o Princípio de Explosão (PE) é abando- nar o modus ponens, dadas as definições usuais dos conectivos. Assim, alterar a lógica sentencial básica dessa maneira é, de fato, radical — mas possível. Infelizmente, mesmo

renunciando ao PE, isso não é suficiente para preservar alguma forma do princípio de Com- preensão Ingênua (CI). Também é necessário abrir mão do seguinte teorema adicional da lógica sentencial básica:

(Contração) (𝐴→(𝐴→𝐵)) →(𝐴→𝐵).

Pode-se então argumentar que o princípio de Compreensão Ingênua leva diretamente, não apenas a uma contradição isolada, mas à trivialidade. (no paradoxo de Curry observe- se também que não é suficiente apenas manter o nome “modus ponens”; é a própria regra que se modifica nas lógicas não tradicionais). Assim, parece que os problemas da CI não se limitam ao paradoxo de Russell, mas também incluem um paradoxo sem negação, devido a Curry.

Outra sugestão poderia ser concluir que o paradoxo depende de uma instância do prin- cípio do terceiro excluído, ou seja, ou R é um membro de 𝑅, ou não é. Esse é um princípio rejeitado por algumas abordagens não clássicas da lógica, incluindo o intuicionismo. No en- tanto, é possível formular o paradoxo sem apelar para o terceiro excluído, com base na lei da não contradição. Fazemos isso da seguinte forma: Dada a definição de 𝑅, segue-se que 𝑅∈𝑅≡∼(𝑅∈𝑅). Portanto, 𝑅∈𝑅→∼(𝑅∈𝑅). dada a definição de 𝑅, segue- se que 𝑅∈𝑅≡∼(𝑅∈𝑅). Portanto, 𝑅∈𝑅→∼(𝑅∈𝑅). Mas, também sabemos que 𝑅∈𝑅→(𝑅∈𝑅∧∼(𝑅∈𝑅)). Mas, pela lei da não contradição, sabemos que ∼(𝑅∈𝑅∧∼(𝑅∈𝑅)). Assim, por modus tollens, concluímos que ∼(𝑅∈𝑅). Ao mesmo tempo, também sabemos que, uma vez que 𝑅∈𝑅≡∼(𝑅∈𝑅), segue-se que ∼(𝑅∈𝑅) →𝑅∈𝑅, e, portanto, que 𝑅∈𝑅. Assim, podemos deduzir tanto 𝑅∈𝑅 quanto sua negação, usando apenas métodos intuicionisticamente aceitáveis.

Parece, portanto, que os proponentes de lógicas não clássicas não podem reinvindicar que preservaram a CI em qualquer sentido significativo, além da preservação da forma pura- mente sintática do princípio, e tampouco o intuicionismo ou a paraconsistência, somados ao abandono da contração, oferecerão uma vantagem sobre as soluções não tipificadas de Zer- melo, von Neumann ou Quine. (Discussões adicionais podem ser encontradas em Meyer, Routley e Dunn (1979), Irvine (1992), Priest (2006, cap. 18), Weber (2010), Weber (2012), e nas entradas sobre o paradoxo de Curry (seção 2.2) e lógica paraconsistente (seção 2.3).)

Também vale a pena observar que o paradoxo de Russell não foi o único paradoxo que o preocupou e, portanto, não foi a única motivação para as restrições tipológicas encontra- das no Principia Mathematica. Em sua obra anterior, The Principles of Mathematics, Russell

dedica um capítulo à “Contradição” (o paradoxo de Russell), apresentando-a em várias for- mas e descartando várias respostas que ele considera inválidas desde o início. Em seguida, sinaliza que discutirá “em breve” a doutrina dos tipos. Isso só ocorre várias centenas de páginas depois, no final do livro, no Apêndice B! Ali, Russell apresenta uma teoria incipiente e simplificada dos tipos — não a teoria dos tipos que encontramos no Principia Mathematica.

Por que a teoria posterior era necessária? A razão é que, no Apêndice B, Russell tam- bém apresenta outro paradoxo que, segundo ele, não poderia ser resolvido por meio da teoria simples dos tipos. Esse novo paradoxo diz respeito a proposições, e não a classes, e, juntamente com os paradoxos semânticos, levou Russell a formular sua versão ramificada da teoria dos tipos.

A nova versão proposicional do paradoxo não teve grande destaque no desenvolvimento subsequente da lógica e da teoria dos conjuntos, mas causou grande perplexidade em Rus- sell. Por um lado, parece contradizer o teorema de Cantor. Russell escreve: ’Não podemos admitir que existam mais classes [ou domínios] de proposições do que proposições’ (1903, 527). A razão é que parece haver correlações fáceis, um a um, entre classes de proposições e proposições. Por exemplo, a classe 𝑚de proposições pode ser correlacionada com a pro- posição de que toda proposição em 𝑚é verdadeira. Isso, junto a um princípio detalhado de individuação para proposições (que afirma, por exemplo, que, se as classes 𝑚e 𝑛de proposições diferem, qualquer proposição sobre 𝑚será diferente de qualquer proposição sobre 𝑛), leva a uma contradição.

Essa discussão sobre o paradoxo tem sido relativamente pouca, embora tenha desem- penhado um papel fundamental no desenvolvimento da lógica de sentido e denotação de Church. Embora tenhamos várias teorias de conjuntos para escolher, não temos algo como uma teoria bem desenvolvida das proposições russellianas, embora tais proposições sejam centrais para os pontos de vista dos millianistas e dos teóricos da referência direta. Esperava- se que essa teoria fosse necessária para os fundamentos da semântica, se não para os fundamentos da matemática. Assim, embora um dos paradoxos de Russell tenha levado ao desenvolvimento frutífero dos fundamentos da matemática, seu ’outro’ paradoxo ainda não resultou em nada remotamente semelhante nos fundamentos da semântica. Sem dúvida, Church (1974a) e Anderson (1989) tentaram desenvolver uma lógica intensional russelliana com base na teoria ramificada dos tipos, mas pode-se argumentar que a teoria ramificada é muito restritiva para servir de base à semântica da linguagem natural. Também houve algumas tentativas recentes de obter os primórdios de uma lógica intensional russelliana

com base em teorias de conjuntos não tipificados (Cantini 2004; Deutsch 2014). É bastante irônico que, embora as proposições russellianas de granulação fina sejam favorecidas na filosofia da linguagem, o desenvolvimento formal da lógica intensional seja dominado pela gramática de Montague, com sua teoria de proposições de pouco refinada.

Também vale a pena observar que vários princípios que parecem pertencer puramente à teoria dos conjuntos são, na verdade, instâncias aplicadas de teoremas da lógica pura (isto é, da teoria da quantificação de primeira ordem com identidade). Há uma lista parcial desses exemplos em Kalish, Montague e Mar (2000). O paradoxo de Russell é uma instância do T269 nessa lista:

(T269) ∼∃𝑦∀𝑥(𝐹𝑥𝑦≡∼𝐹𝑥𝑥).

Lendo a letra do predicado diádico “𝐹” como “é membro de”, isso expressa que não existe um 𝑦tal que, para qualquer 𝑥, 𝑥é membro de 𝑦se e somente se 𝑥não for membro de 𝑥. Isso significa que o paradoxo de Russell se reduz ao T269?

Sem dúvida, a demonstração do T269 condensa a essência do argumento de Russell, seu padrão de raciocínio. Mas esse mesmo padrão também fundamenta uma lista inter- minável de “paradoxos” aparentemente frívolos, como o célebre paradoxo do barbeiro que barbeia todos e apenas aqueles que não se barbeiam, ou, de modo semelhante, o paradoxo do Deus benevolente mas eficiente que ajuda todos e apenas aqueles que não se ajudam.

Como esses “pseudoparadoxos”, como às vezes são chamados, diferem, se é que di- ferem, do paradoxo de Russell? O esquema argumentativo é o mesmo e a conclusão – que não há tal barbeiro, nem tal Deus eficiente, nem tal conjunto de conjuntos que não são membros de si mesmos – também é a mesma: tais entidades simplesmente não existem. (No entanto, como mostrou von Neumann, não é necessário ir tão longe. O método de von Neumann nos instrui não que tais entidades como 𝑅não existam, mas apenas que não po- demos dizer muito sobre elas, já que 𝑅e semelhantes não podem pertencer à extensão de nenhum predicado que se qualifique como uma classe.)

A resposta padrão a essa pergunta é que a diferença reside no objeto do discurso. Quine pergunta: “Por que ele [o paradoxo de Russell] conta como uma antinomia e o paradoxo do barbeiro não?”; e responde: “A razão é que existe, em nossos hábitos de pensamento, uma presunção avassaladora de que exista tal classe, mas nenhuma presunção de que exista tal barbeiro” (1966, p. 14). Ainda assim, a linguagem psicológica dos “hábitos de pensamento” não é particularmente esclarecedora. Mais especificamente, o paradoxo de

Russell dá origem, de modo significativo, à questão sobre quais conjuntos existem; mas é um contrassenso perguntar, com base no T269, quais barbeiros ou deuses existem.

Esse veredicto, entretanto, não é totalmente justo com os defensores do paradoxo do Barbeiro ou do T269 em geral. Eles insistirão que a questão levantada pelo T269 não é sobre quais barbeiros ou deuses existem, mas sim sobre quais objetos não paradoxais existem. Essa questão é praticamente a mesma levantada pelo próprio paradoxo de Russell. Assim, a partir dessa perspectiva, a relação entre o paradoxo do Barbeiro e o paradoxo de Russell é muito mais próxima do que muitos (seguindo Quine) estão dispostos a admitir (Salmon 2013). Observamos que há uma fórmula lógica de primeira ordem que guarda com o princípio sobre os 𝑅𝐵𝑠a mesma relação que o T269 guarda com o paradoxo de Russell. Ela é a seguinte:

(T273) ∀𝑧∀𝑦(∀𝑥[𝐹𝑥𝑦≡(𝐹𝑥𝑧∧∼𝐹𝑥𝑥)] →∼𝐹𝑦𝑧).

(Tomamos a liberdade de estender a numeração usada em Kalish, Montague e Mar (2000) até o T273.) Mas nem todos os paradoxos da teoria dos conjuntos estão relacionados de forma semelhante a teoremas da lógica de primeira ordem. O paradoxo de Burali-Forti é um exemplo, já que a noção de uma boa ordenação não é elementar, ou seja, não é definível em primeira ordem.

O paradoxo de Russell nunca foi superado, mas recentemente houve uma explosão de interesse por ele por parte de acadêmicos envolvidos em pesquisas de lógica matemática e em estudos filosóficos e históricos da lógica moderna. Um exame do conteúdo do volume One Hundred Years of Russell’s Paradox (Cem anos do paradoxo de Russell), de 2004, re- vela lógicos matemáticos e filosóficos proeminentes, além de historiadores da lógica, debru- çados sobre o paradoxo, propondo novos caminhos de volta ao paraíso de Cantor ou outras formas de resolver a questão. Suas investigações incluem modos radicalmente novos de es- capar do dilema apresentado pelo paradoxo, novos estudos das teorias dos tipos (simples, ramificada e suas extensões), novas interpretações do paradoxo de Russell e das teorias construtivas, do paradoxo russelliano das proposições e da tentativa do próprio Russell de formular uma teoria sem tipos (a teoria da substituição), entre outros temas.

Tudo isso nos lembra que observações improváveis podem dar origem a trabalhos ex- tremamente frutíferos. Como expressou Dana Scott: “Deve-se entender desde o início que o

paradoxo de Russell não deve ser considerado um desastre. Ele e os paradoxos relaciona- dos mostram que a noção ingênua de coleções totalizantes é insustentável. Isso realmente é um resultado interessante, sem dúvida” (1974, p. 207).

Referências Bibliográficas

C. Anthony Anderson. Russellian intensional logic. In Joseph Almog, John Perry, and Howard

Wettstein, editors, Themes from Kaplan, pages 67–103. Oxford University Press, Oxford, 1989. Jon Barwise. Admissible Sets and Structures. Springer-Verlag, Berlin, 1975. Jon Barwise and John Etchemendy. The Liar: An Essay on Truth and Circularity. Oxford

University Press, Oxford, 1987. Jon Barwise and Lawrence Moss. Vicious Circles. CSLI Publications, Stanford, 1996. George Bealer. Quality and Concept. Oxford University Press, New York, 1982. Michael Beaney. Russell and frege. In Nicholas Griffin, editor, The Cambridge Companion

to Bertrand Russell, pages 128–170. Cambridge University Press, Cambridge, 2003. Andrea Cantini. On a russellian paradox about propositions and truth. In Godehard Link,

editor, One Hundred Years of Russell’s Paradox, pages 259–284. Walter de Gruyter, Berlin and New York, 2004. Andrea Cantini. Paradoxes, self-reference and truth in the 20th century. In Dov M. Gabbay

and John Woods, editors, Handbook of the History of Logic: Volume 5 – Logic From Russell to Church, pages 875–1013. Elsevier/North Holland, Amsterdam, 2009. Alonzo Church. Russellian simple type theory. Proceedings and Addresses of the American

Philosophical Association, 47:21–33, 1974a. Alonzo Church. Set theory with a universal set. In Proceedings of the Tarski Symposium,

pages 297–308. 1974b. Repr. in International Logic Review, 15: 11–23. Alonzo Church. A comparison of russell’s resolution of the semantical antinomies with that of

tarski. Journal of Symbolic Logic, 41:747–760, 1978. Repr. in A.D. Irvine (ed.), Bertrand Russell: Critical Assessments, vol. 2, Routledge, 1999, pp. 96–112. Alberto Coffa. The humble origins of russell’s paradox. Russell, 33–34:31–37, 1979. Irving Copi. The Theory of Logical Types. Routledge and Kegan Paul, London, 1971. William Demopoulos and Peter Clark. The logicism of frege, dedekind and russell. In Stewart

Shapiro, editor, The Oxford Handbook of Philosophy of Mathematics and Logic, pages

129–165. Oxford University Press, Oxford, 2005. Harry Deutsch. Resolution of some paradoxes of propositions. Analysis, 74:26–34, 2014. Heinz-Dieter Ebbinghaus and Volker Peckhaus. Ernst Zermelo: An Approach to His Life and

Work. Springer-Verlag, Berlin, 2007. T. E. Forster. Set Theory with a Universal Set. Clarendon Press, Oxford, 2nd edition, 1995. Gottlob Frege. The russell paradox. In The Basic Laws of Arithmetic, pages 127–143. Uni-

versity of California Press, Berkeley, 1964. Originally 1903; abridged and repr. in A.D. Irvine, Bertrand Russell: Critical Assessments, vol. 2, Routledge, 1999, pp. 1–3. Gottlob Frege. Letter to russell. In Jean van Heijenoort, editor, From Frege to Gödel, pages

126–128. Harvard University Press, Cambridge, Mass., 1967. Originally 1902. Dov M. Gabbay and John Woods, editors. Handbook of the History of Logic: Volume 5 –

Logic From Russell to Church. Elsevier/North Holland, Amsterdam, 2009. J. B. Galaugher. Substitution’s unsolved ’insolubilia’. Russell, 33:5–30, 2013. A. Garciadiego. Bertrand Russell and the Origins of the Set-theoretic “Paradoxes”. Birkhäu-

ser, Boston, 1992. I. Grattan-Guinness. How bertrand russell discovered his paradox. Historia Mathematica, 5:

127–137, 1978. I. Grattan-Guinness. The Search for Mathematical Roots: 1870–1940. Princeton University

Press, Princeton and Oxford, 2000. Nicholas Griffin, editor. The Cambridge Companion to Bertrand Russell. Cambridge Univer-

sity Press, Cambridge, 2003. Nicholas Griffin. The prehistory of russell’s paradox. In Godehard Link, editor, One Hundred

Years of Russell’s Paradox, pages 349–371. Walter de Gruyter, Berlin and New York, 2004. Nicholas Griffin, Bernard Linsky, and Kenneth Blackwell, editors. Principia Mathematica at

100. Bertrand Russell Research Centre, Hamilton, ON, 2011. Also published as Special Issue, Volume 31, Number 1 of Russell. Michael Hallett. Cantorian Set Theory and Limitation of Size. Clarendon Press, Oxford, 1984. Paul R. Halmos. Naive Set Theory. D. van Nostrand, Princeton, 1960. A. D. Irvine. Gaps, gluts and paradox. Canadian Journal of Philosophy (Supplementary

Volume), 18:273–299, 1992. A. D. Irvine, editor. Philosophy of Mathematics. Elsevier/North Holland, Amsterdam, 2009. Donald Kalish, Richard Montague, and Gary Mar. Logic: Techniques of Formal Reasoning.

Oxford University Press, New York, 2nd edition, 2000.

Akihiro Kanamori. Zermelo and set theory. The Bulletin of Symbolic Logic, 10:487–553, 2004. Akihiro Kanamori. Set theory from cantor to cohen. In A. D. Irvine, editor, Philosophy of

Mathematics, pages 395–459. Elsevier/North Holland, Amsterdam, 2009. Kevin Klement. The origins of the propositional functions version of russell’s paradox. Russell,

24:101–132, 2005. Kevin Klement. The paradoxes and russell’s theory of incomplete symbols. Philosophical

Studies, 169:183–207, 2014. Gregory Landini. The ins and outs of frege’s way out. Philosophia Mathematica, 14:1–25,

2006. Gregory Landini. Zermelo ‘and’ russell’s paradox: Is there a universal set? Philosophia Mathematica, 21:180–199, 2013. Azriel Levy. Basic Set Theory. Springer-Verlag and Heidelberg, Berlin and New York, 1979. Godehard Link, editor. One Hundred Years of Russell’s Paradox. Walter de Gruyter, Berlin

and New York, 2004. Bernard Linsky. Was the axiom of reducibility a principle of logic? Russell, 10:125–140, 1990. Repr. in A.D. Irvine (ed.), Bertrand Russell: Critical Assessments, vol. 2, Routledge, 1999, pp. 150–264. Bernard Linsky. The resolution of russell’s paradox in principia mathematica. Philosophical

Perspectives, 16:395–417, 2002. Bernard Linsky. Ernst schroeder and zermelo’s anticipation of russell’s paradox. In Karine

Fradet and François Lepage, editors, La crise des fondements : quelle crise?, pages 7–23. Les Cahiers d’Ithaque, Montréal, 2013. Edwin Mares. The fact semantics for ramified type theory and the axiom of reducibility. Notre

Dame Journal of Formal Logic, 48:237–251, 2007. Christopher Menzel. Cantor and the burali-forti paradox. Monist, 67:92–107, 1984. Robert K. Meyer, Richard Routley, and Michael Dunn. Curry’s paradox. Analysis, 39:124–

128, 1979. Gregory H. Moore. Zermelo’s Axiom of Choice. Springer, New York, 1982. Gregory H. Moore. The roots of russell’s paradox. Russell, 8:46–56, 1988. Roman Murawski. On chwistek’s philosophy of mathematics. In Nicholas Griffin, Bernard

Linsky, and Kenneth Blackwell, editors, Principia Mathematica at 100, pages 121–130. Bertrand Russell Research Centre, Hamilton, ON, 2011. Also in Russell (Special Issue), 31(1).

Volker Peckhaus. Paradoxes in göttingen. In Godehard Link, editor, One Hundred Years of

Russell’s Paradox, pages 501–515. Walter de Gruyter, Berlin and New York, 2004. Graham Priest. In Contradiction. Oxford University Press, New York, 2nd edition, 2006. W. V. O. Quine. New foundations for mathematical logic. American Mathematical Monthly,

44:70–80, 1937. Repr. in Quine, From a Logical Point of View, Harper & Row, 1953. W. V. O. Quine. The Ways of Paradox and Other Essays. Random House, New York, 1966. W. V. O. Quine. Set Theory and Its Logic. Belknap Press, Harvard, 1967. Bertrand Russell. Appendix b: The doctrine of types. In The Principles of Mathematics, pages

523–528. Cambridge University Press, Cambridge, 1903. Bertrand Russell. Mathematical logic as based on the theory of types. American Journal of

Mathematics, 30:222–262, 1908. Repr. in Russell, Logic and Knowledge, Allen & Unwin, 1956, pp. 59–102; also in van Heijenoort (ed.), From Frege to Gödel, Harvard, 1967, pp. 152–182. Bertrand Russell. Introduction to Mathematical Philosophy. George Allen and Unwin Ltd,

London, 1919. Also published in New York by The Macmillan Co. Bertrand Russell. My mental development. In Paul Arthur Schilpp, editor, The Philosophy of

Bertrand Russell, pages 3–20. Tudor, New York, 3rd edition, 1951. Bertrand Russell. My Philosophical Development. George Allen and Unwin, London, 1959.

Also published by Simon & Schuster, New York. Bertrand Russell. Letter to frege. In Jean van Heijenoort, editor, From Frege to Gödel, pages

124–125. Harvard University Press, Cambridge, Mass., 1967a. Originally 1902. Bertrand Russell. The Autobiography of Bertrand Russell, volume 1. George Allen and

Unwin, London, 1967b. 3 vols, 1967–1969; Vols 1 and 2: Boston: Little Brown and Co.; Vol. 3: Simon and Schuster, New York. Nathan Salmon. A note on kripke’s paradox about time and thought. Journal of Philosophy,

110:213–220, 2013. Dana Scott. Axiomatizing set theory. In T. J. Jech, editor, Proceedings of Symposia in Pure

Mathematics, volume 13, part 2, pages 207–214. American Mathematical Society, 1974. Stewart Shapiro, editor. The Oxford Handbook of Philosophy of Mathematics and Logic.

Oxford University Press, Oxford, 2005. Keith Simmons. Sets, classes and extensions: A singularity approach to russell’s paradox.

Philosophical Studies, 100:109–149, 2000. Keith Simmons. A berry and a russell without self-reference. Philosophical Studies, 126:

253–261, 2005. Roy A. Sorensen. Philosophical implications of logical paradoxes. In Dale Jacquette, editor,

A Companion to Philosophical Logic, pages 131–142. Oxford University Press, New York, 2002. Roy A. Sorensen. Russell’s set. In A Brief History of the Paradox, pages 316–332. Oxford

University Press, New York, 2003. Graham Stevens. From russell’s paradox to the theory of judgement: Wittgenstein and russell

on the unity of the proposition. Theoria, 70:28–61, 2004. Graham Stevens. The Russellian Origins of Analytical Philosophy. Routledge, London and

New York, 2005. Jamie Tappenden. The mathematical and logical background to analytic philosophy. In

Michael Beaney, editor, The Oxford Handbook of the History of Analytic Philosophy, pages 318–354. Oxford University Press, Oxford, 2013. Alasdair Urquhart. Russell’s zig-zag path to the ramified theory of types. Russell, 8:82–91,

1988. Alasdair Urquhart. The theory of types. In Nicholas Griffin, editor, The Cambridge Companion

to Bertrand Russell, pages 286–309. Cambridge University Press, Cambridge, 2003. Jean van Heijenoort, editor. From Frege to Gödel: A Source Book in Mathematical Logic,

1879–1931. Harvard University Press, Cambridge and London, 1967. John von Neumann. An axiomatization of set theory. In Jean van Heijenoort, editor, From

Frege to Gödel, pages 393–413. Harvard University Press, Cambridge and London, 1967. Originally 1925. Russell Wahl. The axiom of reducibility. In Nicholas Griffin, Bernard Linsky, and Kenneth

Blackwell, editors, Principia Mathematica at 100, pages 45–62. Bertrand Russell Research Centre, 2011. Also in Russell (Special Issue), 31(1). Zach Weber. Transfinite numbers in paraconsistent set theory. Review of Symbolic Logic, 3:

71–92, 2010. Zach Weber. Transfinite cardinals in paraconsistent set theory. Review of Symbolic Logic, 5:

269–293, 2012. Alfred North Whitehead and Bertrand Russell. Principia Mathematica. Cambridge University

Press, Cambridge, 1910. 3 vols, 1910–1913; 2nd edn: 1925 (Vol. 1), 1927 (Vols 2–3); abridged as Principia Mathematica to *56, Cambridge University Press, 1962.
