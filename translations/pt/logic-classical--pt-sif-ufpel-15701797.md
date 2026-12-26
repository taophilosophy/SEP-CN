<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701797__logic-classical", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "logic-classical", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Lógica Clássica

(II) Lógica Clássica*

Autor: Stewart Shapiro e Teresa Kouri Kissel Tradução: Danilo Jose Ribeiro de Oliveira (UNIFAP) e Rodrigo Reis Lastra Cid (UNIFAP)

Revisão: Danilo Fraga Dantas (UFSM)

Tipicamente, uma lógica consiste em uma linguagem formal ou informal junto com um sistema dedutivo e uma semântica formal. A linguagem tem componentes que correspondem a uma parte de uma língua natural como o português ou o grego. O sistema dedutivo busca capturar, codificar ou simplesmente registrar argumentos que são válidos para tal linguagem, e a semântica busca capturar, codificar ou registrar os significados, ou condições de verdade para ao menos parte da linguagem.

A seção a seguir fornece a base de uma lógica típica, às vezes chamada ‘’lógica clássica elementar’’ ou ‘’lógica clássica de primeira-ordem’’. A seção 2 desenvolve uma linguagem formal, com uma sintaxe e gramática rigorosa. Uma linguagem formal é uma sequência ou cadeia de caracteres definida recursivamente a partir de um alfabeto. Como tal, ela não tem significado, ou melhor, o significado de suas fórmulas é dado pelo sistema dedutivo e pela semântica. Alguns dos símbolos possuem contrapartes na linguagem comum. Nós definimos um argumento como sendo uma coleção não-vazia de sentenças em

*Tradução do verbete ‘’Classical Logic’’ de Stewart Shapiro and Kouri Kissel, Teresa publicado pela Stanford Encyclopedia of Philosophy (Edição da Primavera de 2018), edição de Edward N. Zalta, publicado com a autorização do editor Prof. Dr. Edward Zalta. URL = <https://plato.stanford.edu/archives/spr2018/entries/logic-classical/>. The following is the translation of the entry on Classical Logic by Stewart Shapiro and Teresa Kouri Kissel, in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. The current version is located at <https://plato.stanford.edu/entries/logic-classical/>. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. <https://plato.stanford.edu/archives/spr2018/entries/logic-classical/>

linguagem formal, uma das quais é designada para ser a conclusão. As outras sentenças (se houver) em um argumento são suas premissas. A seção 3 busca configurar um sistema dedutivo para a linguagem, no espírito da dedução natural. Um argumento é derivável se houver uma dedução de algumas ou de todas as suas premissas para sua conclusão. A Seção 4 oferece uma semântica de modelos. Um argumento é válido se não houver interpretação (na semântica) em que suas premissas são todas verdadeiras e sua conclusão falsa. Isso reflete a visão de longa data de que um argumento válido preserva a verdade.

Na seção 5, vamos ver a relação entre o sistema dedutivo e a semântica, e em particular, a relação entre a derivação e a validade. Nós mostraremos que um argumento é derivável apenas se este é válido. Esta agradável característica, chamada correção, implica que nenhuma dedução leva de premissas verdadeiras para uma conclusão falsa. Portanto, a dedução preserva a verdade. Então, nós estabelecemos a tese a conversa, chamada de completude, de que um argumento é válido apenas se este for derivável. Isto estabelece que o sistema dedutivo é rico o suficiente para fornecer uma dedução para todo argumento válido. Assim, há deduções o suficiente: todos e somente os argumentos válidos são deriváveis. Nós brevemente indicamos outras características da lógica, algumas (características) das quais são corolários da correção e da completude.

A seção final, seção 6, é dedicada a um exame breve da posição filosófica de que a lógica clássica é ‘’a única lógica certa’’.

1. Introdução Atualmente, a lógica é um ramo da matemática e um ramo da filosofia. Na maioria das grandes universidades, ambos os departamentos oferecem cursos de lógica, e geralmente há muita sobreposição entre eles. Linguagem formal, sistemas dedutivos, e semântica formal são objetos matemáticos e, como tal, o lógico está interessado em suas propriedades e relações matemáticas. Correção, completude, e a maioria dos outros resultados relatados abaixo são exemplos típicos. Filosoficamente, a lógica é no mínimo fortemente relacionada ao estudo do raciocínio correto. O raciocínio é uma atividade epistêmica, mental. Desta forma, a lógica é, no mínimo, aliada com a epistemologia. A Lógica, além disso, é

um ramo central da ciência da computação, devido, às relações computacionais interessantes em sistemas lógicos, e, em parte, à estreita conexão entre argumentação dedutiva formal e raciocínio (veja os verbetes sobre funções recursivas, computabilidade e complexidade, e filosofia da ciência da computação).

Isso levanta questões referentes à relevância filosófica dos vários aspectos matemáticos da lógica. Como dedutibilidade e validade, como propriedades de linguagens formais – conjuntos de sequências de caracteres sobre um alfabeto fixo – se relacionam com um raciocínio correto? O que os resultados matemáticos relatados abaixo possuem em comum com as questões filosóficas relativas ao raciocínio válido? Esta é uma instancia do problema filosófico de explicar como a matemática se aplica à realidade não-matemática.

Tipicamente, um raciocínio dedutivo comum tem um lugar numa linguagem natural, ou possivelmente numa mesma linguagem natural expandida com alguns símbolos matemáticos. Desta forma, nossa questão começa com a relação entre uma linguagem natural e uma linguagem formal. Sem tentar ser exaustivo, pode ajudar esboçar várias opções sobre este assunto.

Um ponto de vista é a de que as linguagens formais exibem acuradamente características de certos fragmentos de uma linguagem natural. Alguns filósofos afirmam que sentenças declarativas da linguagem natural possuem formas lógicas subjacentes e que essas formas são expressas por fórmulas de uma linguagem formal. Outros escritores sustentam que sentenças declarativas (bem-sucedidas) expressam proposições; e que as fórmulas de linguagens formais, de alguma forma, exibem as formas dessas proposições. Em uma visão como essa, os componentes de uma lógica oferecem as estruturas profundas subjacentes do raciocínio correto. Um ‘’pedaço’’ de ‘um raciocínio’ em linguagem natural é correto se a formas subjacentes às sentenças constituem um argumento válido ou dedutível. Veja, por exemplo, Montague [1974], Davidson [1984], Lycan [1984] (e o verbete sobre forma lógica).

Outro ponto de vista, mantido, ao menos em parte, por Gottlob Frege e Wilhelm Leibniz, é o de que porque as línguas naturais são carregadas de imprecisão e ambiguidade, estas deveriam ser substituídas pelas linguagens formais. Uma visão semelhante, sustentada por W. V. O. Quine (ex, [1960], [1986]), é que uma linguagem natural deveria ser arregimentada, limpa, para um trabalho cientifico e metafísico sério. Um desiderato desse empreendimento é que

as estruturas lógicas na linguagem arregimentada devem ser transparentes. Deve ser fácil ‘’apreender’’ as propriedades lógicas de cada sentença. Uma linguagem arregimentada é semelhante a uma linguagem formal em relação, por exemplo, ao rigor explicitamente apresentado em sua sintaxe e suas condições de verdade.

Em uma visão como esta, a dedução e a validade representam idealizações do raciocínio correto na linguagem natural. Um raciocínio é correto na medida em que corresponde ou pode ser arregimentado por um argumento válido ou dedutivo em uma linguagem formal.

Quando matemáticos e outros filósofos se engajam no raciocínio dedutivo, eles ocasionalmente invocam fórmulas em uma linguagem formal para ajudar a desambiguar ou, de outra forma, clarificar o que eles querem dizer. Em outras palavras, algumas vezes, fórmulas em uma linguagem formal são usadas no raciocínio comum. Isto sugere que alguém poderia pensar uma linguagem formal como um adendo à linguagem natural. Então nossa presente questão passa a ser relativa à relação entre este adendo e a linguagem original. O que a dedutibilidade e a validade, conforme bem definidas no adendo, nos dizem sobre o raciocínio dedutivo correto em geral?

Outro ponto de vista é que uma linguagem formal é um modelo matemático de uma linguagem natural, mais ou menos no mesmo sentido que, digamos, uma coleção de massas pontuais é um modelo de um sistema de objetos físicos, e que a construção de Bohr é um modelo de um átomo. Em outras palavras, uma linguagem formal apresenta certas características de uma linguagem natural, ou idealizações dela, ignorando ou simplificando outras características. O objetivo dos modelos matemáticos é lançar luz sobre o que eles modelam, sem afirmar que o modelo é acurado em todos os aspectos ou que deva substituir aquilo que é modelado. Em uma visão como essa, a dedutibilidade e a validade representam modelos matemáticos de (talvez diferentes aspectos do) raciocínio correto em linguagens naturais. Raciocínios dedutivos correspondem, aproximadamente, a argumentos válidos ou dedutíveis; Raciocínios incorretos correspondem, aproximadamente, a argumentos inválidos ou não dedutíveis. Veja por exemplo, Corcoran [1973], Shapiro [1998] e Cook [2002].

Não há necessidade de julgar este assunto aqui. Talvez a verdade esteja em uma combinação das opções acima, ou talvez alguma outra opção seja a correta, ou mais esclarecedora. Nós levantamos a questão apenas para emprestar alguma perspectiva filosófica para o tratamento formal que se segue.

2. Linguagem Aqui nós desenvolvemos o básico de uma linguagem formal, ou para ser preciso, de uma classe de linguagens formais. Como dito, uma linguagem formal é definida como um conjunto recursivamente definido de sequências de caracteres a partir de um alfabeto fixo. Alguns aspectos das línguas formais correspondem a, ou têm contrapartes em línguas naturais, como o português. Tecnicamente, essa ‘’relação de contraparte’’ não faz parte do desenvolvimento formal, mas a mencionaremos em certos momentos, para motivar algumas das características e dos resultados.

2.1. Blocos Constitutivos Começamos com análogos dos termos singulares, itens linguísticos cuja função é denotar uma pessoa ou objeto. Nós os chamamos termos. Assumimos um estoque de constantes individuais. Estas estão em letras minúsculas, perto do começo do alfabeto, com ou sem subscritos numéricos: a, a1 , b23 , c , d22 ,etc.

Nós consideramos um número potencialmente infinito de constantes individuais. Dentro do sistema presente, cada constante é um único caractere, e desta forma, as constantes individuais não possuem sintaxe interna. Assim, temos um alfabeto infinito. Isto poderia ser evitado tomando uma constante, como d22, por exemplo, como consistindo de três caracteres, um ‘’d’’ seguido por um par de ‘’2’’ subscrito.

Também assumimos um estoque de variáveis individuais. Estas são representadas pelas letras minúsculas, próximas ao final do alfabeto, com ou sem subscritos numéricos:

w, x, y12 , z , z4, etc. Em raciocínio matemático comum, há duas funções que termos precisam ser cumprir. Precisamos ser capazes de denotar objetos específicos, porém não especificados (ou arbitrários) e, às vezes, precisamos expressar a generalidade. Em nosso sistema, usamos constantes para o papel de referência não especificada e variáveis para expressar generalidade. Ambos os usos são recapitulados no tratamento formal abaixo. Alguns lógicos empregam símbolos

diferentes para objetos não especificados (às vezes, chamada, ‘’parâmetros individuais’’) e usam variáveis para expressar generalidade.

Constantes e variáveis são os únicos termos em nossa linguagem formal, portanto todos os nossos termos são simples, correspondendo a nomes próprios e a alguns usos de pronomes. Nós chamamos um termo de fechado se ele não contém variáveis. Em geral, nós usamos v para representar variáveis e t para representar um termo fechado. Alguns autores também introduzem letras funcionais, que permitem termos complexos que correspondem a: ‘’7+4’’ e ‘’a esposa de Bill Clinton’’, ou a termos complexos contendo variáveis, como ‘’o pai de x’’ e ‘’x/y’’. Os livros de lógica voltados para matemáticos provavelmente contêm letras funcionais devido a centralidade das funções em um discurso matemático. Livros destinados a um público mais geral (ou a estudantes de filosofia) podem deixar de lado as letras funcionais, pois simplificam a sintaxe e a teoria. Nós seguimos a última rota aqui. Este é um exemplo de escolha de apresentar um sistema com recursos expressivos maiores, ao custo de tornar seu tratamento formal mais complexo.

Para cada número natural n, introduzimos um estoque de letras predicativas de n-posições. São letras maiúsculas do começo ou do meio do alfabeto. Um sobrescrito indica o número de posições, e pode ou não pode haver um índice subscrito. Por exemplo,

A3, B32, P3, etc. são letras predicativas de três posições. Nós frequentemente omitimos o sobrescrito, quando nenhuma confusão resulta. Também adicionamos um símbolo de predicado especial de duas posições ‘‘=’’para a identidade.

Às vezes, as letras predicativas de zero posições são chamadas de ‘’letras sentenciais’’. Elas correspondem a sentenças independentes das quais a estrutura interna não importa. Letras predicativas de uma posição, chamadas ‘’letras predicativas monádicas’’, correspondem a itens linguísticos que denotam propriedades, como ‘’ser um homem’’, ‘’ser vermelho’’ ou ‘’ser um número primo’’. As letras predicativas de duas posições, chamadas de ‘’letras predicativas binárias’’, correspondem a itens linguísticos que denotam relações binárias, como ‘’ser um pai de’’ ou ‘’ser maior que’’. As letras predicativas de três posições correspondem a relações de três posições, como ‘’ficar em linha reta entre’’. E assim por diante.

A terminologia não lógica da linguagem consiste em suas constantes

individuas e letras predicativas. O símbolo ‘’=’’, para identidade, não é um símbolo não lógico. Ao considerar a identidade como lógica, nós fornecemos um tratamento explicito para ela no sistema dedutivo e na semântica formal. A maioria dos autores faz o mesmo, mas há alguma controvérsia sobre o assunto (Quine [1986, capítulo 5]). Se K é um conjunto de constantes e letras predicativas, então damos os fundamentos de uma linguagem L1K= construída sobre este conjunto de terminologia não lógica. Pode ser chamada de linguagem de primeira ordem com identidade em K. Uma linguagem similar que não possui o símbolo para identidade (ou que toma a identidade como não lógica) pode ser chamada de L1K, a linguagem de primeira ordem sem identidade em K.

2.2. Fórmulas Atômicas Se V é uma letra predicativa de n-posições em K, e t1, …, tn são termos de K, então Vt1 … tn é uma fórmula atômica de L1K=. Observe que os termos t1, …, tn não precisam ser distintos. Exemplos de fórmulas atômicas incluem:

4xaab, C1x, C1a, D0, A3abc. O último é um análogo de uma declaração de que uma certa relação (A) se mantém entre três objetos (a, b, c). Se t1 e t2 são termos, então t1 = t2 é também uma fórmula atômica de L1K=. Ela corresponde a uma afirmação de que t1 é idêntico a t2.

P

Se uma fórmula atômica não possui variáveis, então esta é chamada de sentença atômica. Se tiver variáveis, ela é chamada aberta. Na lista de exemplos acima, a primeira e a segunda estão abertas; as demais são sentenças.

2.3. Fórmulas Compostas Agora apresentamos os itens finais do léxico: ¬, &, ∨, →, ∀, ∃, ( , ) Damos uma definição recursiva de uma fórmula de L1K=:

1. Todas fórmulas atômicas de L1K= são fórmulas de L1K=. 2. Se θ é uma fórmula de L1K=, então ¬θ também o é. Uma fórmula correspondente a ¬θ diz que não é o caso que θ. O símbolo ‘’¬’’ é chamado ‘’negação’’, e é um conectivo unário.

3. Se θ e ψ são fórmulas de L1K=, então também o é (θ & ψ). O símbolo ‘’&’’ corresponde ao português ‘’e’’ (quando ‘’e’’ é usado para conectar as sentenças). Então (θ & ψ) pode ser lido como ‘’ θ e ψ’’. A fórmula (θ & ψ) é chamada de ‘’conjunção’’ de θ e ψ.

4. Se θ e ψ são formulas de L1K=, então (θ ∨ ψ) também é. A cunha ‘’V’’ corresponde a ‘’ou ... ou um... ou ambos’’, então (θ ∨ ψ) pode ser lido ‘’ θ ou ψ’’. A fórmula (θ ∨ ψ) é chamada de ‘’disjunção’’ de θ e ψ.

5. 5. Se θ e ψ são fórmulas de L1K=, então também o é (θ → ψ). A seta ‘’ →’’ corresponde aproximadamente a ‘’ se … então ...’’, então (θ → ψ) pode ser lido como ‘’se θ, então ψ’’, ou ‘’ θ somente se ψ’’.

Os símbolos ‘’&’’, ‘’V’’ e ‘’ →” são chamados de ‘’conectivos binários’’, já que eles servem para ‘’conectar’’ duas fórmulas em uma. Alguns autores introduzem (θ ↔ ψ) como uma abreviação de ((θ → ψ) & (ψ → θ)). O símbolo ‘’ ↔’’ é um análogo da locução ‘’se e somente se’’.

6. Se θ é uma fórmula de L1K= e v é uma variável, então ∀vθ é uma fórmula de L1K=.

O símbolo ‘’∀” é chamado de quantificador universal e é um análogo de ‘’para todos’’; então ∀vθ pode ser lido como ‘’para todos os v, θ’’.

7. Se θ é uma fórmula de L1K= e v é uma variável, então ∃vθ é uma formula de L1K=

O símbolo ‘’∃’’ é chamado de quantificador existencial, e é um análogo de ‘’existe’’ ou ‘’há’’, então ∃vθ pode ser lido como ‘’existe um v, tal que θ’’.

8. Isso é tudo, pessoal. Ou seja, todas as fórmulas são construídas de acordo com as regras (1)-(7).

A cláusula (8) nos permite fazer induções sobre a complexidade das fórmulas. Se uma certa propriedade se mantém nas fórmulas atômicas e é fechada sob as operações apresentadas nas cláusulas (2) – (7), então a propriedade se mantem para todas as fórmulas. Aqui está um exemplo simples:

Teorema 1. Cada fórmula de L1K= tem o mesmo número de parênteses esquerdo e direito. Além disso, cada parêntese à esquerda corresponde a um

parêntese à direita único, que ocorre à direita do parêntese à esquerda. Da mesma forma que cada parêntese direito corresponde a um parêntese esquerdo único, que ocorre à esquerda do dado parêntese direito. Se um parêntese ocorrer entre um par combinado de parênteses, então o posicionamento do seu par também ocorrerá dentro desse par correspondente. Em outras palavras, parênteses que ocorrem dentro de um par combinado são eles mesmos combinados.

Prova: pela cláusula (8), toda fórmula é construída a partir de fórmulas atômicas usando as cláusulas (2)-(7). As fórmulas atômicas não possuem parênteses. Os parênteses são introduzidos apenas nas cláusulas (3)-(5) e, a cada vez, são introduzidos como um conjunto combinado. Então, em qualquer estágio da construção de uma fórmula, os parênteses são pareados.

Em seguida, definimos a noção de uma variável ocorrer livre ou vinculada em uma fórmula. Uma variável que segue imediatamente um quantificador (como em “∀x’’ e ‘’ ∃y’’) não é livre nem vinculada. Nós não pensamos nisso como ocorrências da variável. Todas as variáveis que ocorrem numa fórmula atômica são livres. Se uma variável ocorre livre (ou ligada) em θ ou em ψ, então essa mesma ocorrência é livre (ou ligada) em ¬θ, (θ & ψ), (θ ∨ ψ) e (θ → ψ). Ou seja, os conectivos (unários e binários) não alteram o status das variáveis que ocorrem neles. Todas as ocorrências da variável v em θ estão ligadas em ∀vθ e ∃vθ. Qualquer ocorrência livre de v em θ está ligada pelo quantificador inicial. Todas as outras variáveis que ocorrem em θ são livres ou ligadas em ∀vθ e ∃vθ, como em θ.

Por exemplo, na fórmula (∀x(Axy ∨Bx) & Bx), as ocorrências de ‘’x’’ em Axy e no primeiro Bx são ligadas pelo quantificador. A ocorrência de ‘’y’’ e a última ocorrência de ‘’x’’ são livres. Em ∀x(Ax → ∃ xBx), o ‘’x’’ em Ax é ligado pelo quantificador universal inicial, enquanto a outra ocorrência de x é ligada pelo quantificador existencial. A sintaxe acima permite essa ‘’ligação-dupla’’. Embora não criem quaisquer ambiguidades (ver abaixo), nós vamos evitar tais fórmulas, por uma questão de gosto e clareza.

A sintaxe também permite a chamada vinculação vácua, como em ∀xBc. Estes também serão evitados no que se segue. Alguns tratamentos da lógica excluem a ligação vácua e a dupla ligação como uma questão de sintaxe. Isso simplifica alguns dos tratamentos abaixo, e complica outros.

Variáveis livres correspondem à guardadores de posição [place- holders], enquanto variáveis ligadas são usadas para expressar generalidade.

Se uma fórmula não tiver variáveis, ela será chamada de sentença. Se uma fórmula contiver variáveis livres, ela será chamada de aberta.

2.4. Características da Sintaxe Antes de voltarmos para o sistema dedutivo e para a semântica, mencionamos algumas características da linguagem, conforme desenvolvidas até agora. Isso ajuda a apresentar o contraste entre linguagens formais e linguagens naturais, como o português.

Nós assumimos desde o início que todas as categorias são disjuntas. Por exemplo, nenhum conectivo é também um quantificador ou uma variável, e os termos não lógicos também não são parênteses ou conectivos. Também, os itens dentro de cada categoria são distintos. Por exemplo, o sinal para a disjunção não faz dupla função, tal como o símbolo da negação e, talvez mais significativamente, nenhum predicado de duas posições é também um predicado de uma posição.

Uma diferença entre linguagens naturais como o português e as linguagens formais, como L1K= é que as últimas não devem ter ambiguidades. A política de que as diferentes categorias de símbolos não se sobrepõem, e que nenhum símbolo realiza dupla função, evita o tipo de ambiguidade, às vezes chamado de ‘’equívoco’’, que ocorre quando uma única palavra tem dois significados: ‘’encontro você no banco’’. Mas há outros tipos de ambiguidade. Considere a frase em português:

John é casado e Mary é solteira ou Joe é louco. Isso pode significar que John é casado e ou Mary é solteira ou Joe é louco, ou então pode significar que tanto John é casado quanto Mary é solteira ou então Joe é louco. Uma ambiguidade como esta, devido a diferentes maneiras de analisar a mesma sentença, é chamada por vezes de ‘’anfibologia’’. Se nossa linguagem formal não tivesse parênteses, ela conterá anfibologia Por exemplo, haveria uma ‘’fórmula’’ A & B ∨ C. Essa fórmula seria ((A & B) ∨ C) ou (A & (B ∨ C))? Os parênteses resolvem o que seria uma anfibologia.

Podemos ter certeza de que não existem outras anfibologias em nossa linguagem? Ou seja, podemos ter certeza de que cada fórmula de L1K=

pode ser expressa de apenas uma maneira? Nossa próxima tarefa é responder a essa pergunta.

Vamos usar temporariamente o termo ‘’marcador unário’’ para o símbolo de negação (¬) ou um quantificador seguido por uma variável (por exemplo ∀x, ∃z).

Lema 2. Cada fórmula consiste em uma cadeia de caracteres de zero ou mais marcadores unários seguidos por uma fórmula atômica ou uma fórmula produzida usando um conectivo binário, através de uma das cláusulas (3)-(5).

Prova: Nós procederemos por indução sobre a complexidade da fórmula ou, em outras palavras, sobre o número de regras de formação que são aplicadas. O Lema claramente se aplica a fórmulas atômicas. Seja n um número natural, e supunha que o Lema seja válido para qualquer fórmula construída a partir de n ou menos instâncias das cláusulas (2) – (7). Tomemos θ como uma fórmula construída para n + 1 instâncias. O Lema se sustenta se a última cláusula usada para construir θ for (3), (4), ou (5). Se a última cláusula usada para construir θ foi (2), então θ é ¬ψ. Como ψ foi construído com n instâncias da regra, o Lema se mantém para ψ (pela hipótese de indução) e, assim, vale para θ. Um raciocínio semelhante mostra que o Lema é válido para θ, se a última cláusula usada foi (6) ou (7). Pela cláusula (8), isso exaure todos os casos e, portanto, o Lema vale para θ por indução.

Lema 3. Se uma fórmula θ contiver um parêntese à esquerda, então ela também tem um parêntese à direita, que pareia com o parêntese mais à esquerda em θ.

Prova: Aqui também procedemos por indução no número de instâncias de (2) – (7) usadas para construir a fórmula. Claramente, o Lema vale para fórmulas atômicas, já que elas não têm parênteses. Suponha, então, que o Lema se aplica a fórmulas construídas com n ou menos instâncias de (2) – (7) e que seja θ construída com n + 1 instâncias. Se a última cláusula aplicada foi (3) – (5), então o Lema se mantém, dado que θ começa com um parêntese esquerdo e termina com o parêntese direito correspondente. Se a última cláusula aplicada foi (2), então θ é ¬ψ, e a hipótese de indução se aplica a ψ. Similarmente, se a última cláusula aplicada foi (6) ou (7), então θ consiste em um quantificador, uma variável, e uma fórmula aos quais podemos aplicar a hipótese de indução. Segue- se que o Lema vale para θ.

Lema 4. Cada fórmula contém pelo menos uma fórmula atômica. A prova procede por indução no número de instâncias de (2) – (7) usadas para construir a fórmula, e nós deixamo-la a como um exercício.

Teorema 5. Sejam α, β sequências não vazias de caracteres em nosso alfabeto, de modo que αβ (isto é, α seguida por β) seja uma fórmula. Então α não é uma fórmula.

Prova: Pelo Teorema 1 e Lema 3, se α contém um parêntese à esquerda, então o parêntese à direita que corresponde ao parêntese à esquerda em αβ vem no final de αβ, e assim o parêntese à direita correspondente está em β. Então, α tem mais parênteses à esquerda do que parênteses à direita. Pelo Teorema 1, α não é uma fórmula. Então agora suponha que α não contém nenhum parêntese à esquerda. No Lema 2, αβ consiste de uma cadeia de zero ou mais marcadores unários seguidos por uma fórmula atômica ou uma fórmula produzida usando um conectivo binário, via uma das cláusulas (3) – (5). Se a última fórmula foi produzida através de uma das cláusulas (3) – (5), então ela começa com um parêntese à esquerda. Como α não contem parênteses, deve ser uma cadeia de marcadores unários. Mas então α não contém nenhuma fórmula atômica, e então pelo Lema 4, α não é uma fórmula. O único caso restante é onde αβ consiste em uma cadeia de marcadores unários seguidos por uma fórmula atômica, seja na forma t1 = t2 ou Pt1 ... tn. Novamente, se α consistisse apenas de marcadores unários, não seria uma fórmula, e assim α deve consistir dos marcadores unários que iniciam αβ, seguidos ou por t1, t1 =, ou pela letra predicativa P, e talvez, alguns (mas não todos) termos t1,..., tn. Nos dois primeiros casos, α não possui uma fórmula atômica, pela política de que as categorias não se sobrepõem. Como P é uma letra predicativa de n-posições, pela política de que as letras predicativas são distintas, P não é uma letra predicativa de M-posições para qualquer m ≠ n. Portanto, a parte de α que consiste em P seguida pelos termos não é uma fórmula atômica. Em todos esses casos, então, α não contém uma fórmula atômica. Pelo Lema 4, α não é uma fórmula.

Estamos finalmente em posição de mostrar que não há anfibologias em nossa linguagem.

Teorema 6. Seja θ qualquer fórmula de L1K=. Se θ não é atômica, então há um e apenas um entre (2) – (6) que foi a última cláusula aplicada para

construir θ. Ou seja, θ não poderia ser produzida por duas clausulas diferentes. Além disso, nenhuma fórmula produzida pelas cláusulas (2) – (7) é atômica.

Prova: Pela Cláusula (8), ou θ é atômica ou foi produzida por uma das cláusulas (2) – (7). Assim, o primeiro símbolo em θ deve ser uma letra predicativa, um termo, um marcador unário, ou um parêntese à esquerda. Se o primeiro símbolo em θ é uma letra ou termo de predicado, então θ é atômica. Nesse caso, θ não foi produzida por nenhuma das cláusulas (2) – (7), pois todas essas fórmulas começam com algo diferente de uma letra ou termo de predicado. Se o primeiro símbolo em θ é um sinal de negação ‘’¬’’, então θ foi produzida pela cláusula (2), e não por qualquer outra cláusula (dado que as outras cláusulas produzem fórmulas que começam com um quantificador ou um parêntese esquerdo). Similarmente, se θ começa com um quantificador universal, então ela foi produzida pela cláusula (6), e não por qualquer outra cláusula, e se θ começa com um quantificador existencial, então foi produzida pela cláusula (7), e não por qualquer outra cláusula. O único caso que resta é aquele em que θ começa com um parêntese à esquerda. Neste caso, esta deve ter sido produzida por uma das cláusulas de (3) – (5), e não por qualquer outra. Nós só precisamos descartar a possibilidade de que θ tenha sido produzido por mais de uma dentre (3) – (5), e não por qualquer outra cláusula. Para usarmos um exemplo, suponha que θ foi produzida por (3) – (4). Então θ é (ψ1 & ψ2) e θ também é (ψ3 ∨ ψ4), em que ψ1, ψ2, ψ3, e ψ4 são elas mesmas fórmulas. Ou seja, (ψ1 & ψ2) é a mesma fórmula que (ψ3 ∨ ψ4). Pelo Teorema 5, ψ1 não pode ser uma parte própria de ψ3, nem ψ3 pode ser uma parte própria de ψ1. Então, ψ1 deve ser a mesma fórmula que ψ3. Mas então ‘’&’’ deve ser o mesmo símbolo que ‘’V’’, e isso contradiz a política de que todos os símbolos são diferentes. Então, θ não foi produzido pelas cláusulas (3) e (4). Raciocínio semelhante dá conta das outras combinações.

Este resultado é às vezes chamado de ‘’legibilidade única’’. Isso mostra que cada fórmula é produzida a partir das fórmulas atômicas, através das várias cláusulas, de exatamente uma maneira. Se θ foi produzida pela cláusula (2), então seu conectivo principal é o ‘‘¬’’ inicial. Se θ foi produzida pelas cláusulas (3), (4) ou (5), então seu conectivo principal é o ‘’&’’, ‘’v’’ ou ‘’→’’, introduzido respectivamente. Se θ foi produzida pelas cláusulas (6) ou (7), então seu conectivo principal é o quantificador inicial. Pedimos desculpas

pelos detalhes tediosos. Nós os incluímos para indicar o nível de precisão e rigor da sintaxe.

3. Dedução Nós introduzimos agora um sistema dedutivo, D, para nossas linguagens. Como acima, definimos um argumento como uma coleção não vazia de sentenças em uma linguagem formal, dentre as quais uma é designada como a conclusão. Se existem outras frases no argumento, elas são suas premissas. Por convenção, usamos “Γ”, “Γ’ ”, “ Γ1”, etc, para versar sobre os conjuntos de fórmulas, e usamos as letras “ϕ”, “ψ”, “θ”, maiúsculas ou minúsculas, com ou sem subscritos, para variar sobre fórmulas singulares. Escrevemos “Γ, Γ’ ” para a união entre Γ e Γ’ , e “Γ, ϕ” para a união entre Γ e {ϕ}.

Escrevemos um argumento na forma ⟨Γ, ϕ⟩, onde Γ é um conjunto de sentenças, as premissas, e ϕ é uma única sentença, a conclusão. Lembre-se que Γ pode ser vazio. Escrevemos Γ ⊢ ϕ para indicar que ϕ é dedutível de Γ, ou, em ouras palavras, que o argumento ⟨Γ, ϕ⟩ é dedutível em D. Podemos escrever Γ ⊢D ϕ para enfatizar o sistema dedutivo D. Escrevemos ⊢ ϕ ou ⊢D ϕ para indicar que ϕ pode ser deduzido (em D) do conjunto vazio de premissas.

As regras em D são escolhidas para combinar relações lógicas relativas aos análogos portugueses da terminologia lógica na linguagem. Novamente, definimos a relação de dedutibilidade por recursão. Começamos com a regra de premissas:

(Pre) Se ϕ é um membro de Γ, então Γ ⊢ ϕ. Portanto, temos assim que {ϕ} ⊢ ϕ; cada premissa se segue de si mesma. Em seguida, apresentamos duas cláusulas para cada conectivo e quantificador. As cláusulas indicam como introduzir e eliminar frases nas quais cada símbolo é o principal conectivo.

Primeiro, lembre-se que ‘’&’’ é um análogo do conectivo português ‘’e’’. Intuitivamente, pode-se deduzir uma sentença da forma (θ & ψ) se θ já foi deduzido e se ψ já foi deduzido. Conversamente, pode-se deduzir θ de (θ & ψ) e pode-se deduzir ψ de (θ & ψ):

(&I) Se Γ1 ⊢ θ e Γ2 ⊢ ψ, então Γ1, Γ2 ⊢ (θ & ψ). (&E) Se Γ ⊢ (θ & ψ), então Γ ⊢ θ; e se Γ ⊢ (θ & ψ) então Γ ⊢ ψ. O nome “&I” significa “&-introdução”; “&E” significa “&-eliminação”. Como o símbolo ‘’V’’ corresponde ao português ‘’ou’’, (θ ∨ ψ) deve ser dedutível de θ e (θ ∨ ψ) também deve ser dedutível de ψ (θ ∨ ψ):

(∨I) Se Γ ⊢ θ, então Γ ⊢ (θ ∨ ψ) ; se Γ ⊢ ψ então Γ ⊢ (θ ∨ ψ). A regra de eliminação é um pouco mais complicada. Suponha que é verdade que ‘’θ ou ψ”. Suponha também que ϕ segue de θ e que ϕ segue de ψ. Pode-se raciocinar que se θ é verdadeiro, então ϕ é verdadeiro. Se, em vez disso, ψ for verdadeiro, ainda temos que ϕ é verdadeiro. Então, de qualquer forma, ϕ deve ser verdadeiro.

(∨E) Se Γ1 ⊢ (θ ∨ ψ), Γ2, θ ⊢ ϕ e Γ3, ψ ⊢ ϕ, então Γ1, Γ2, Γ3 ⊢ ϕ. Para as próximas cláusulas, lembre-se de que o símbolo, “→”, é um análogo da construção ‘’se... então...’’ em português. Se alguém sabe, ou assume (θ → ψ) e também sabe, ou assume θ, então pode-se concluir ψ. Conversamente, se deduzirmos ψ de uma suposição θ, então podemos concluir que (θ → ψ).

(→I) Se Γ, θ ⊢ ψ , então Γ ⊢ (θ → ψ) . (→E) Se Γ1 ⊢ (θ → ψ) e Γ2 ⊢ θ , então Γ1, Γ2 ⊢ ψ . Esta regra de eliminação é as vezes chamada de ‘’modus ponens’’. Em alguns textos lógicos, a regra é provada como um ‘’teorema de dedução’’.

Nossas próximas cláusulas são para o sinal de negação ‘’¬’’. A ideia subjacente é que uma sentença ψ é inconsistente com a negação ¬ψ. Ambas não podem ser verdadeiras. Chamamos um par de sentenças ψ, ¬ψ contraditórias. Se podemos deduzir tal par de uma suposição θ, então podemos concluir que θ é falso, ou, em outras palavras, podemos concluir que ¬θ.

(¬I) Se Γ1, θ ⊢ ψ e Γ2, θ ⊢ ¬ψ , então Γ1, Γ2 ⊢ ¬θ . Por (Pre), temos que {A, ¬A} ⊢ A e {A,¬A} ⊢ ¬A. Então, por ¬I eu tenho que {A} ⊢ ¬¬A. No entanto, ainda não temos a conversa. Intuitivamente, ¬¬θ corresponde a ‘’não é o caso que não é o caso que’’. Alguém poderia pensar que este último é equivalente a θ, e nós temos uma regra para esse efeito:

(EDN) Se Γ ⊢ ¬¬θ, então Γ ⊢ θ. O nome EDN significa ‘’eliminação de dupla negação’’. Há alguma controvérsia sobre esta inferência. Ela é rejeitada por filósofos e matemáticos

que não sustentam que toda sentença significativa seja ou verdadeira ou não verdadeira. A lógica intuicionista não sanciona a inferência em questão (ver, por exemplo Dummett [2000], ou o verbete sobre a lógica intuicionista, ou a sobre a história da lógica intuicionista), mas, novamente, a lógica clássica sanciona.

Para ilustrar as partes do sistema dedutivo D apresentadas até agora, mostramos que ⊢ (A ∨ ¬A):

i. {¬(A ∨ ¬A), A} ⊢ ¬(A ∨ ¬A), por (Pre). ii. {¬(A ∨ ¬A), A} ⊢ A , por (Pre). iii. {¬(A ∨ ¬A), A} ⊢ (A ∨ ¬A), por (∨I), de (ii). iv. {¬(A ∨ ¬A)} ⊢ ¬A , por (¬I), de (i) e (iii). v. {¬(A ∨ ¬A), ¬A} ⊢ ¬(A ∨ ¬A), por (Pre). vi. {¬(A ∨ ¬A), ¬A} ⊢ ¬A , por (Pre). vii. {¬(A ∨ ¬A), ¬A} ⊢ (A ∨ ¬A), por (∨I), de (vi). viii. {¬(A ∨ ¬A)} ⊢ ¬¬A , por (¬I), de (v) e (vii). ix. ⊢ ¬¬(A ∨ ¬A), por (¬I), de (iv) e (viii). x. ⊢ (A ∨ ¬A), por (EDN), de (ix). O princípio (θ ∨ ¬θ) é as vezes chamado de lei do terceiro excluído. Este não é válido na lógica intuicionista.

Seja θ, ¬θ um par de contraditórias, e ψ seja qualquer sentença. Por (Pre) temos {θ, ¬θ, ¬ψ} ⊢ θ e {θ, ¬θ, ¬ψ} ⊢ ¬θ. Então por (¬I), {θ, ¬θ} ⊢ ¬¬ψ. Então, por (EDN) temos {θ, ¬θ} ⊢ ψ.

Isto é, tudo segue de um par de contraditórias opostas. Alguns lógicos introduzem uma regra para codificar uma inferência similar:

Se Γ1 ⊢ θ e Γ2 ⊢ ¬θ, então para qualquer sentença ψ, Γ1, Γ2 ⊢ ψ. A inferência é algumas vezes chamada de ex falso quodlibet ou, de modo mais colorido, explosão. Alguns chamam isso “¬-eliminação’’, mas talvez isso amplie um pouco a noção de ‘’eliminação’’. Nós não incluímos oficialmente o ex falso quodlibet como uma regra separada em D, mas como será mostrado abaixo (Teorema 10), cada instancia dele é derivável em seu novo sistema D.

Alguns lógicos objetam ao ex falso quodlibet, alegando que a sentença ψ pode ser irrelevante para qualquer das premissas em Γ. Suponha, por exemplo, que alguém comece com algumas premissas Γ sobre a natureza humana e fatos sobre certas pessoas, e então deduza tanto a sentença ‘’Clinton teve relações sexuais extraconjugais’’ quanto ‘’Clinton não teve relações sexuais

extraconjugais’’. Pode-se talvez concluir que há alguma coisa errada com as premissas Γ. Mas devemos ser autorizados a deduzir qualquer coisa de Γ? Deveríamos estar autorizados a deduzir ‘’A economia é correta’’?

Uma pequena minoria de lógicos, chamados dialeteístas, sustentam que algumas contradições são atualmente verdadeiras. Para eles, o ex falso quodlibet não preserva a verdade.

Sistemas dedutivos que respeitam o ex falso quodlibet são chamados paraconsistentes. A maior parte das lógicas relevantes (um tipo de lógica) são paraconsistentes. Veja os verbetes sobre lógica da relevância, lógica paraconsistente, e dialeteísmo. Ou veja Anderson e Belnap [1975], Anderson, Belnap, e Dunn [1992], e Tennant [1997] para visões gerais mais completas da lógica da relevância; e Priest [2006], [2006a] para o dialeteísmo. Questões filosóficas profundas sobre a natureza da consequência lógica são complexas. Longe de ser um artigo em uma enciclopédia de filosofia que evita problemas filosóficos, mas considerações de espaço impedem um tratamento mais completo desta questão aqui. Nos basta notar que a inferência ex falso quodlibet é sancionada nos sistemas da lógica clássica, objeto deste artigo. É essencial estabelecer o equilíbrio entre o sistema dedutivo e a semântica (ver §5 abaixo).

As próximas partes de D são as cláusulas para os quantificadores. Seja θ uma fórmula, v uma variável e t um termo (i.e. ou seja, uma variável ou uma constante). Então, definimos θ(v|t) como sendo o resultado da substituição de t em cada ocorrência livre de v em θ. Então, se θ é (Qx & ∃ xPxy), então θ(x|c) é (Qc & ∃ xPxy). A última ocorrência de x não é livre.

Uma sentença da forma ∀vθ é um análogo do português ‘’para todo v, θ se mantém’’. Então, deve-se ser capaz de inferir θ(v|t) de ∀vθ para qualquer termo fechado t. Lembre-se de que os únicos termos fechados em nosso sistema são constantes.

(∀E) Se Γ ⊢ ∀vθ, então Γ ⊢ θ(v|t), para qualquer termo fechado t. A ideia aqui é que, se ∀vθ é verdade, então θ deve se manter com t, não importa o que t seja.

A cláusula de introdução para o quantificador universal é um pouco mais complicada. Suponha que uma sentença θ contém um termo fechado t, e que θ tenha sido deduzida de um conjunto de premissas Γ. Se o termo fechado t não ocorrer em nenhum membro de Γ, então θ se manterá não importando a qual

objeto t denota. Isto é, ∀vθ se segue.

(∀I) Para qualquer termo fechado t, se Γ ⊢ θ(v|t), então Γ ⊢ ∀vθ, dado que t não esteja em Γ ou θ.

Essa regra (∀I) corresponde a uma inferência comum em matemática. Suponha que um matemático diga ‘‘seja n um número natural’’ e prossiga mostrando que tem n uma certa propriedade P, sem assumir nada sobre n (exceto que é um número natural). Ele então lembra ao leitor que n é ‘’arbitrário’’ e conclui que P é válido para todos os números naturais. A condição de que o termo não ocorra em nenhuma premissa é o que garante que é de fato ‘’arbitrário’’. Poderia ser qualquer objeto, e então qualquer coisa que concluíssemos sobre isso vale para todos os objetos.

O quantificador existencial é um análogo da expressão portuguesa ‘’existe’’, ou talvez ‘’há’’. Se tivermos estabelecido (ou assumido) que um determinado objeto t tem uma dada propriedade, então segue-se que há alguma coisa que tem essa propriedade.

(∃I) Para qualquer termo fechado t, se Γ ⊢ θ(v|t) então Γ ⊢ ∃vθ . A regra de eliminação para ∃ não é tão simples: (∃E) Para qualquer termo fechado t, se Γ1 ⊢ ∃vθ e Γ2, θ(v|t) ⊢ ϕ , então Γ1, Γ2 ⊢ ϕ, desde que não t não ocorra em ϕ, Γ2 ou θ.

Essa regra de eliminação também corresponde a uma inferência comum. Suponha que um matemático assuma ou, de alguma forma, conclua que existe um número natural com uma dada propriedade P. Ele então diz ‘’seja n tal número natural, de modo que Pn’’, e prossiga para estabelecer uma sentença ϕ, que não menciona o número n. Se a derivação de ϕ não invocar nada sobre n (exceto a suposição de que ele possui a propriedade P dada), então n poderia ter sido qualquer número que possuísse a propriedade P. Ou seja, n é um número arbitrário com propriedade P (aqui é onde invocamos constantes que ‘’denotam’’ objetos arbitrários). Não importa qual o número n é. Como ϕ não menciona n, segue-se da afirmação de que algo tem a propriedade P. As condições adicionadas a (∃E) são para garantir que t é ‘’arbitrário’’.

Os itens finais são as regras para o sinal de identidade ‘’=’’. A regra de introdução é bastante simples:

(=I) Γ ⊢ t = t , onde t é qualquer termo fechado. Essa ‘’inferência’’ corresponde ao truísmo de que tudo é idêntico a si

mesmo. A regra de eliminação corresponde a um princípio de que se a é idêntico a b, então qualquer coisa verdadeira de a é também verdadeira de b.

(=E) Para qualquer termo fechado t1 e t2 , se Γ1 ⊢ t1 = t2 e Γ2 ⊢ θ , então Γ1, Γ2 ⊢ θ′ , onde θ′ é obtido de θ substituindo uma ou mais ocorrências de t1 por t2 .

A regra (=E) indica uma certa restrição nos recursos expressivos de nossa linguagem. Suponha, por exemplo, que Harry seja idêntico a Donald (já que seus pais travessos lhe deram dois nomes). De acordo com as intuições da maioria das pessoas, não se segue disso e ‘’Dick sabe que Harry é mau’’ que ‘’Dick sabe que Donald é mau’’, porque Dick talvez não saiba que Harry é idêntico a Donald. Contextos como esse, nos quais os idênticos não podem ser substituídos com segurança uns pelos outros, são chamados de ‘’opacos’’. Assumimos que nossa linguagem L1K= não possui contextos opacos.

Uma cláusula final completa a descrição do sistema dedutivo D: (*) Isso é tudo pessoal, Γ ⊢ θ somente se θ segue dos membros de Γ

pelas regras acima. Novamente, esta cláusula permite provas por indução nas regras usadas para estabelecer um argumento. Se uma propriedade de argumentos se mantém em todas as instâncias de (Pre) e de (=I), e se as outras regras preservam a propriedade, então cada argumento que é dedutível em D tem a propriedade em questão.

Antes de passarmos para a teoria dos modelos de L1K=, nós faremos uma pausa para observar algumas características do sistema dedutivo. Para ilustrar o nível de rigor, começamos com um lema de que, se uma sentença não contém um termo fechado particular, podemos fazer pequenas alterações no conjunto de sentenças de onde o provamos sem problemas. Nós nos permitimos a liberdade aqui de estender uma noção anterior: para qualquer termo t e t’, e qualquer fórmula θ, nós falamos que θ (t|t’) é o resultado da substituição de todas as ocorrências livres de t em θ por t’.

Lema 7. Se Γ1 e Γ2 diferem apenas em que Γ1 contém θ, Γ2 contem θ (t|t’), então, para qualquer sentença ϕ não contendo t ou t’, se Γ1 ⊢ ϕ então Γ2 ⊢ ϕ.

Prova: A prova procede por indução sobre o número de passos na prova

de ϕ. Crucial para esta prova é o fato de que θ = θ (t|t’) sempre que θ não contém t ou t’. Quando o número de etapas na prova de ϕ é um, isso significa que a última (e única) regra é aplicada (Pre) ou (=I). Então, como ϕ não contém t ou t’, se Γ1 ⊢ ϕ, nós simplesmente aplicamos a mesma regra ((Pre) ou (=I)) a Γ2 para obter Γ2 ⊢ ϕ. Suponha que existam n > 1 passos na prova de ϕ, e que o Lema 8 vale para qualquer prova com menos de n passos. Suponha que a enésima regra aplicada Γ1 seja (&I ). Então ϕ é ψ & χ , e Γ1 ⊢ ϕ & χ . Mas sabemos que as etapas anteriores da prova incluem Γ1 ⊢ ψ e Γ1 ⊢ χ, e por indução, temos Γ2 ⊢ ψ e Γ2 ⊢ χ, já que nem ψ nem χ contém t ou t’. Então, simplesmente aplicamos (&I) a Γ2 para obter Γ2 ⊢ ψ & χ conforme necessário. Suponha agora que o último passo aplicado na prova de Γ1 ⊢ ϕ seja (&E). Então, em um passo anterior, na prova de ϕ, sabemos que Γ1 ⊢ ϕ & ψ para alguma sentença ψ. Se ψ não contém t, então simplesmente aplicamos (&E) a Γ2 para obter o resultado desejado. A única complicação é se ψ contiver t. Então nós teríamos que Γ2 ⊢ (ϕ & ψ)(t|t’). Mas, já que (ϕ & ψ)(t|t’) é ϕ(t|t’) & ψ(t|t’) , e ϕ(t|t’) é apenas ϕ, podemos apenas aplicar (&E) para obter Γ2 ⊢ ϕ, como requerido. Os casos para as outras regras são semelhantes.

Teorema 8. A regra do enfraquecimento. Se Γ1 ⊢ ϕ e Γ1 ⊆ Γ2 , então Γ2 ⊢ ϕ.

Prova: De novo, procedemos por indução sobre o número de regras que foram usadas para chegar a Γ1 ⊢ ϕ. Suponha que n > 0 seja um número natural, e que o teorema seja válido para qualquer argumento derivado usando menos que n regras. Suponha que Γ1 ⊢ ϕ usando exatamente n regras. Se n = 1, então a regra é (Pre) ou (=I). Nesses casos, Γ2 ⊢ ϕ pela mesma regra. Se a última regra aplicada foi (&I), então ϕ tem a forma (θ & ψ), e temos Γ3 ⊢ θ e Γ4 ⊢ ψ, com Γ1 = Γ3, Γ4. Aplicamos a hipótese de indução às deduções de θ e ψ, para obter Γ2 ⊢ θ e Γ2 ⊢ ψ. E então aplique (&I) ao resultado para obter Γ2 ⊢ ϕ. A maioria dos outros casos é exatamente como este. Ligeiras complicações surgem apenas nas regras (∀I) e (∃E), porque nelas temos de prestar atenção às condições para as regras.

Suponha que a última regra aplicada para obter Γ1 ⊢ ϕ seja (∀I). Então ϕ é uma sentença de forma ∀vθ, e nós temos que Γ1 ⊢ θ(v|t) e t ocorre em qualquer membro Γ1 ou em θ. O problema é que t pode ocorrer em um membro

de Γ2, e, portanto, não podemos simplesmente invocar a hipótese de indução e aplicar (∀I) ao resultado. Então, seja t’ um termo que não ocorre em nenhuma sentença em Γ2. Seja Γ′ o resultado de substituir por t’ todo t em Γ2. Então, já que t não ocorre em Γ1, Γ1 ⊆ Γ’. Desta forma, a hipótese de indução nos dá Γ′ ⊢ θ(v|t) , e sabemos que Γ′ não contém t, de modo que podemos aplicar (∀I) para obter Γ’ ⊢ ∀vθ . Mas ∀vθ não contem t ou t’, logo Γ2 ⊢ ∀vθ pelo lema 7.

Suponha que a última regra aplicada tenha sido (∃E), e que temos Γ3⊢ ∃vθ e Γ4, θ(v|t) ⊢ ϕ , com Γ1 sendo Γ3, Γ4 , e com t não estando em ϕ, Γ4 ou θ. Se t não ocorrer livre em Γ2, aplicamos a hipótese de indução para obter Γ2 ⊢ ∃vθ, e então (∃E), para terminar com Γ2⊢ ϕ . Se t ocorrer livre em Γ2, então seguimos um procedimento semelhante ao ∀I, usando o Lema 7.

Teorema 8 nos permite adicionar as premissas à vontade. Segue-se que Γ ⊢ ϕ se e somente se houver um subconjunto Γ’ ⊆ Γ tal que Γ’ ⊢ ϕ. Alguns sistemas de lógica relevante não tem enfraquecimento, o mesmo vale para lógica sub-estrutural. (veja os verbetes sobre lógica da relevância, lógica sub-estrutural e lógica linear).

Pela cláusula (*), todas as derivações são estabelecidas em um número finito de etapas. Então nós temos

Teorema 9. Γ ⊢ ϕ se e somente se houver um Γ′ ⊆ Γ finito, tal que Γ′ ⊢ ϕ.

Teorema 10. A regra do ex falso quodlibet é uma ‘’regra derivada’’ de D: se Γ1 ⊢ θ e Γ2 ⊢ ¬θ, então Γ1, Γ2 ⊢ ψ, para qualquer sentença ψ.

Prova: suponha que Γ1 ⊢ θ e Γ2 ⊢ ¬θ. Então pelo teorema 8 Γ1, ¬ψ ⊢ θ, e Γ2, ¬ψ ⊢ ¬θ . Então por (¬I), Γ1, Γ2 ⊢ ¬¬ψ. Por (EDN), Γ1, Γ2 ⊢ ψ.

Teorema 11. A regra do Corte. Se Γ1 ⊢ ψ e Γ2, ψ ⊢ θ, então Γ1, Γ2 ⊢ θ.

Prova: Suponha Γ1 ⊢ ψ e Γ2, ψ ⊢ θ. Procedemos pela indução sobre o número de regras usadas para estabelecer Γ2, ψ ⊢ θ. Suponha que n é um número natural, e que o teorema seja válido para qualquer argumento derivado usando menos de n regras. Suponha que Γ2, ψ ⊢ θ foi derivado usando exatamente n regras. Se a última regra usada foi (=I), então Γ1, Γ2 ⊢ θ é também uma instancia de (=I). Se Γ2, ψ ⊢ θ é uma instância de (Pre), então ou θ é ψ, ou θ é um membro de Γ2. No primeiro caso, temos Γ1 ⊢ θ por suposição, e obtemos Γ1, Γ2 ⊢ θ por enfraquecimento (Teorema 8). No último

caso, Γ1, Γ2 ⊢ θ é em si uma instancia de (Pre). Suponha que Γ2, ψ ⊢ θ foi obtido usando (&E). Então nós temos Γ2, ψ ⊢ (θ & ϕ). A hipótese de indução nos da Γ1, Γ2 ⊢ (θ & ϕ), e (&E) produz Γ1, Γ2 ⊢ θ. Os casos restantes são semelhantes.

O Teorema 11 nos permite encadear inferências. Isso se encaixa na prática de estabelecer teoremas e lemas e depois usar esses teoremas e lemas mais tarde, à vontade. O princípio do corte, segundo alguns, é essencial para o raciocínio. Em alguns sistemas lógicos, o princípio do corte é um teorema profundo; em outros é inválido. O sistema aqui foi projetado, em parte, para tornar clara a prova do Teorema 11.

Se Γ ⊢D θ, então dizemos que a sentença θ é uma consequência dedutiva do conjunto de sentenças Γ, e que o argumento ⟨Γ, θ⟩ é dedutivamente válido. Uma sentença θ é um teorema lógico, ou uma verdade lógica dedutiva, se ⊢D θ. Isto é, θ é um teorema lógico, se é uma consequência dedutiva do conjunto vazio. Um conjunto Γ de sentenças é consistente, se não houver sentença θ tal que Γ ⊢D θ e Γ ⊢D ¬θ. Isto é, um conjunto é consistente se não implicar um par de sentença contraditórias.

Teorema 12. Um conjunto Γ é consistente se e somente se houver uma sentença θ tal que não seja o caso de Γ ⊢ θ.

Prova: Suponha que Γ seja consistente e seja θ qualquer sentença. Então ou não é o caso que Γ ⊢ θ ou não é o caso que Γ ⊢ ¬θ. Para a conversa, suponha que Γ é inconsistente e seja ψ qualquer sentença. Temos que há uma sentença tal que ambos Γ ⊢ θ e Γ ⊢ ¬θ. Pelo ex falso quodlibet (Teorema 10), Γ ⊢ ψ. Defina um conjunto Γ de sentenças da linguagem L1K= como sendo maximamente consistente, se Γ for consistente e, para cada sentença θ de L1K=, se θ não estiver em Γ, então Γ, θ é inconsistente. Em outras palavras, Γ é maximamente consistente se Γ é consistente, e adicionar qualquer sentença na linguagem que ainda não esteja em Γ o torna inconsistente. Note que se Γ é maximamente consistente, então Γ ⊢ θ se e somente se θ está em Γ.

Teorema 13. O Lema de Lindenbaum. Seja Γ qualquer conjunto consistente de sentenças de L1K=. Então há um conjunto Γ′ de sentenças de L1K= tal que Γ ⊆ Γ′ e Γ′ é maximamente consistente.

Prova: Embora esse teorema seja válido em geral, assumimos aqui

que o conjunto K da terminologia não lógica é ou finito ou enumeravelmente infinito (isto é, o tamanho dos números naturais, geralmente chamados ℵ0). Segue-se que há uma enumeração θ0, θ1, … das sentenças de L1K=, de modo que cada sentença de L1K= eventualmente ocorre na lista. Defina uma sequência de conjuntos de sentenças, por recursão, da seguinte maneira: Γ0 é Γ; para cada número natural n, se Γn, θn é consistente, então tome Γn+1 = Γn, θn. Caso contrário, deixe Γn+1 = Γn. Seja Γ′ a união de todos os conjuntos Γn. Intuitivamente, a ideia é passar pelas sentenças de L1K=, jogando cada uma em Γ′, se isso produzir um conjunto consistente. Observe que cada Γn é consistente. Suponha que Γ′ é inconsistente. Então há uma sentença θ tal que Γ′ ⊢ θ e Γ′ ⊢ ¬θ. Pelo Teorema 9 e pelo Enfraquecimento (teorema 8), existe um subconjunto finito Γ′′ de Γ′ tal que Γ′′ ⊢ θ e Γ′′ ⊢ ¬θ. Como Γ′′ é finito, existe um número natural n tal que todo membro de Γ′′ está em Γn. Então, pelo Enfraquecimento novamente, Γn ⊢ θ e Γn ⊢ ¬θ. Então Γn é inconsistente, o que contradiz a construção. Então Γ′ é consistente. Agora suponha que uma sentença θ não esteja em Γ′. Temos que mostrar que Γ′, θ é inconsistente. A sentença θ deve ocorrer na lista de sentenças mencionada anteriormente; diga que θ é θm. Como θm não está em Γ′, então não está em Γm+1. Isso acontece apenas se Γm, θm é inconsistente. Assim um par de contraditórias pode ser deduzido de Γm, θm. Pelo Enfraquecimento, um par de contraditórias pode ser deduzido de Γ′, θm. Então Γ′, θm é inconsistente. Assim Γ′ é maximamente consistente.

Observe que esta prova usa um princípio correspondendo à lei do terceiro excluído. Na construção de Γ′, assumimos que, em cada estágio, ou Γn é consistente ou não é. Os intuicionistas, que se opõe ao terceiro excluído, não aceitam o lema de Lindenbaum.

4. Semântica Seja K um conjunto de terminologia não lógica. Uma interpretação para a linguagem L1K= é a estrutura M = ⟨d, I⟩, onde d é um conjunto não vazio, chamado de domínio-do-discurso, ou simplesmente domínio, da interpretação, e I é uma função de interpretação. Informalmente, o domínio é aquilo sobre o qual

interpretamos que a linguagem L1K= fala. É aquilo sobre o qual as variáveis versam. A função de interpretação atribui extensões apropriadas aos termos não lógicos. Em particular,

Se c é uma constante em K, então l(c) é um membro do domínio d. Assim, assumimos que toda constante denota algo. Sistemas onde isso não é assumido são chamados lógicas livres (veja o verbete sobre lógica- livre). Continuando,

0 é uma letra predicativa de zero posições em K, então l(P) é um valor de verdade, a verdade ou a falsidade.

Se P

Se Q1 é uma letra predicativa de uma posição em K, então l(Q) é um subconjunto de d. Intuitivamente, l(Q) é o conjunto de membros do domínio do qual o predicado Q é válido. Se Q representa ‘’vermelho’’, então l(Q) é o conjunto de membros vermelhos do domínio.

Se R2 é uma letra predicativa de duas posições em K, então l(R) é um conjunto de pares ordenados de membros de d. Intuitivamente, l(R) é o conjunto de pares de membros do domínio que a relação R mantém. Se R representa ‘’amor’’, então l(R) é um conjunto de pares ordenados ⟨a, b⟩ tal que a e b são os membros do domínio para o qual a ama b.

Em geral, se Sn é uma letra predicativa de n-posições em K, então l(S) é um conjunto de ênuplas ordenadas de membros de d.

Defina s como sendo uma atribuição de variável, ou simplesmente uma atribuição, em uma interpretação M, se s é uma função das variáveis para o domínio d de M. O papel da atribuição de variáveis é atribuir denotações às variáveis livres de fórmulas abertas. (Num certo sentido, os quantificadores determinam ‘’significado’’ das variáveis ligadas.)

Seja t um termo de L1K=. Definimos a denotação de t em M sob s, em termos da função de interpretação e atribuição de variáveis:

Se t é uma constante, então DM,s (t) é l(t), e se t é uma variável, então DM,s (t) é s(t)

Ou seja, a interpretação M atribui denotações às constantes, enquanto a atribuição de variáveis atribui denotações às variáveis (livres). Se a linguagem contiver símbolos funcionais, a função de denotação seria definida por recursão.

Nós agora definimos a relação de satisfação entre interpretações, atribuições de variáveis e fórmulas de L1K=. Se ϕ é uma fórmula de L1K=, M

é uma interpretação para L1K=, e s é uma atribuição de variável em M, então escrevemos M, s ⊨ ϕ para M satisfaz ϕ sob a atribuição s. A ideia é que M, s ⊨ ϕ é um análogo de ‘’ϕ é verdadeiro quando interpretado como M via s’’.

Nós procedemos por recursão na complexidade das fórmulas de L1K=.

Se t1 e t2 são termos, então M, s ⊨ t1 = t2 se e somente se DM,s (t1) é o mesmo que DM,s (t2).

Isso é tão simples quanto parece. Uma identidade t1 = t2 é verdadeira se e somente os termos t1 e t2 denotam a mesma coisa.

Se P0 é uma letra predicativa de zero posições em K, então M, s ⊨ P se e somente se l(P) for verdade.

n é uma letra predicativa de n-posições em K e t1, …, tn são termos, então M, s ⊨ St1 … tn se e somente se a ênupla ⟨DM,s (t1), …, DM,s (tn )⟩ está em l(S).

Se S

Isso dá conta das fórmulas atômicas. Passamos agora para as fórmulas compostas da linguagem, seguindo mais ou menos os significados das contrapartes portuguesas da terminologia lógica.

M, s ⊨ ¬θ se e somente se não for o caso que M, s ⊨ θ. M, s ⊨ (θ & ψ) se e somente ambos M, s ⊨ θ e M, s ⊨ ψ. M, s ⊨ (θ ∨ ψ) se e somente se ou M, s ⊨ θ ou M, s ⊨ ψ. M, s ⊨ (θ → ψ) se e somente se ou não é o caso que M, s ⊨ θ, ou M, s ⊨ ψ.

M, s ⊨ ∀vθ se e somente se M, s′ ⊨ θ, para cada atribuição s’ que concorda com s, exceto possivelmente na variável v.

A ideia aqui é que ∀vθ é verdadeiro se e somente se θ for verdadeiro, não importando o que for atribuído à variável v. A cláusula final é semelhante.

M, s ⊨ ∃vθ se e somente se M, s′ ⊨ θ, para alguma atribuição s′ que esteja de acordo com s, exceto possivelmente na variável v.

Então ∃vθ sai verdadeiro se houver uma atribuição a v que torne θ verdadeiro.

O teorema 6, a legibilidade única, nos assegura que essa definição é coerente. Em cada estágio da quebra de uma fórmula, há exatamente uma cláusula a ser aplicada, e assim nunca obtemos veredictos contraditórios

sobre a satisfação.

Como indicado, o papel das atribuições de variáveis é dar denotações às variáveis livres. Mostraremos que as atribuições de variáveis não desempenham outro papel.

Teorema 14. Para qualquer fórmula θ, se s1 e s2 concordarem nas variáveis livres em θ, então M, s1 ⊨ θ se e somente se M, s2 ⊨ θ.

Prova: Procederemos por indução na complexidade da fórmula θ. O teorema se mantém claramente se θ é atômico, pois nesses casos apenas os valores das atribuições de variáveis nas variáveis em θ figuram na definição. Suponha, então, que o teorema se mantenha para todas as fórmulas menos complexas que θ. E suponha que s1 e s2 concorda nas variáveis livres de θ. Suponha, primeiro, que θ é uma negação ¬ψ. Então, pela hipótese de indução, M, s1 ⊨ ψ se e somente se M, s2 ⊨ ψ. Então, pela cláusula da negação, M, s1 ⊨ ¬ψ se e somente se M, s2 ⊨ ¬ψ. Os casos em que o conectivo principal θ é binário também são claros. Suponha que θ é ∃vψ, e que M,s1 ⊨ ∃vψ. Então há uma atribuição s′1 que concorda com s1 exceto possivelmente em v tal que M,s′1 ⊨ ψ. Seja s′2 a atribuição que concorda com s2 nas variáveis livres não presentes em ψ e concorda com s′1 nas outras. Então, pela hipótese de indução, M, s′2 ⊨ ψ. Observe que s′2 concorda com s2 em cada variável exceto possivelmente v. Então M,s2 ⊨ ∃vψ. A conversa é a mesma coisa, e o caso em que θ começa com um quantificador universal é semelhante.

Pelo Teorema 14, se θ é uma sentença, e s1, s2, são quaisquer duas atribuições de variáveis, então M, s1 ⊨ θ se e somente se M, s2 ⊨ θ. Então, podemos apenas escrever M ⊨ θ se M, s ⊨ θ para algumas ou todas, atribuições de variáveis s. Então definimos

M ⊨ θ onde θ é uma sentença apenas no caso de M, s ⊨ θ para todas as atribuições de variáveis s.

Neste caso, chamamos M um modelo de θ. Suponha que K′ ⊆ K são dois conjuntos de termos não lógicos. Se M = ⟨d, I⟩ é uma interpretação de L1K=, então nós definimos a restrição de M para L1K′ como sendo a interpretação M ′ = ⟨d, I′⟩ tal que I′ seja a restrição de I para K’. Ou seja, M e M’ têm o mesmo domínio e concordam na terminologia não lógica em K’. Uma indução direta estabelece o seguinte:

Teorema 15. Se M’ é a restrição de M a L1K’, então para toda sentença θ de L1K’, M ⊨ θ se e somente se M’ ⊨ θ.

Teorema 16. Se duas interpretações M1 e M2 tiverem o mesmo domínio e concordarem com toda a terminologia não lógica de uma sentença θ, então M1 ⊨ θ se e somente se M2 ⊨ θ.

Em suma, a satisfação de uma sentença θ apenas depende do domínio do discurso e da interpretação da terminologia não lógica em θ.

Dizemos que um argumento ⟨Γ, θ⟩ é semanticamente válido, ou apenas válido, escrito Γ ⊨ θ , se para toda interpretação M da linguagem, se M ⊨ ψ, para todo membro ψ de Γ, então M ⊨ θ . Se Γ ⊨ θ, também dizemos que θ é uma consequência lógica, ou consequência semântica, ou consequência na semântica de modelos de Γ. A definição corresponde à ideia informal de que um argumento é válido se não for possível que todas as suas premissas sejam verdadeiras e sua conclusão seja falsa. Nossa definição de consequência lógica também sanciona a tese comum de que um argumento válido preserva a verdade – na medida em que a satisfação representa a verdade. Oficialmente, um argumento em L1K= é válido se sua conclusão der verdadeira sob toda interpretação da linguagem em que as premissas são verdadeiras. A validade é a contraparte semântica da dedutibilidade.

Uma sentença θ é logicamente verdadeira, ou válida, se M⊨ θ para toda interpretação M. Uma sentença é logicamente verdadeira se e somente se for uma consequência do conjunto vazio. Se θ é logicamente verdadeiro, então para qualquer conjunto Γ de sentenças, Γ ⊨ θ. A verdade lógica é a contraparte formal de o que é ser um teorema.

Uma sentença θ é satisfatível se houver uma interpretação M tal que M ⊨ θ. Isto é, θ é satisfatível se houver uma interpretação que a satisfaça. Um conjunto Γ de sentenças é satisfatível se houver uma interpretação M, tal que M ⊨ θ, para toda sentença θ em Γ. Se Γ é um conjunto de sentenças e se M ⊨ θ para cada sentença θ em Γ, então dizemos que M é um modelo de Γ. Portanto, um conjunto de sentenças é satisfatível se ele tiver um modelo. A satisfatibilidade é a contraparte da semântica da consistência.

Note que Γ ⊨ θ se e somente se o conjunto Γ, ¬θ não é satisfatível. Segue-se que se um conjunto Γ não é satisfatível, então se θ é qualquer sentença, Γ ⊨ θ. Esta é uma contraparte semântica do modelo ex falso quodlibet (ver

teorema 10). Temos o seguinte, como um análogo ao teorema 12:

Teorema 17. Seja Γ um conjunto de sentenças. As seguintes afirmações são equivalentes: (a) Γ é satisfatível; (b) não há sentença θ tal que ambos Γ ⊨ θ e Γ ⊨ ¬θ; (c) há alguma sentença ψ tal que não é o caso que Γ ⊨ ψ.

Prova: (a)⇒(b): suponha que Γ é satisfatível e seja θ qualquer sentença. Há uma interpretação M, tal que M⊨ ψ para cada membro ψ de Γ. Pela cláusula para as negações, não podemos ter ambos M ⊨ θ e M ⊨ ¬θ. Então, ou ⟨Γ, θ⟩ não é valido ou então ⟨Γ, ¬θ⟩ não é válido. (b)⇒(c): Isso é imediato. (c)⇒(a): Suponha que não é o caso que Γ ⊨ ψ . Então há uma interpretação M tal que M ⊨ θ , para toda sentença θ em Γ, e não é o caso que M ⊨ ψ. A fortiori, M satisfaz todos os membros de Γ, e, portanto, Γ é satisfatível.

5. Meta-Teoria Apresentamos agora alguns resultados que relacionam as noções dedutivas às suas contrapartes semânticas. O primeiro é provavelmente o mais simples. Nós motivamos as várias regras do sistema dedutivo D e as várias cláusulas na definição de satisfação em termos do significado das contrapartes portuguesas à terminologia lógica (mais ou menos, com as mesmas simplificações em ambos os casos). Assim, seria de se esperar que um argumento seja dedutível, ou dedutivamente válido, somente se for semanticamente válido.

Teorema 18. Correção. Para qualquer sentença θ e conjunto Γ de sentenças, se Γ ⊢D θ, então Γ ⊨ θ.

Prova: Procedemos por indução no número de cláusulas usadas para estabelecer Γ ⊢ θ. Portanto, seja n um número natural e assuma que o teorema vale para qualquer argumento estabelecido como dedutivamente válido com menos n passos. E suponha que Γ ⊢ θ tenha sido estabelecido usando exatamente n passos. Se a última regra aplicada foi (=I), então θ é uma sentença da forma t = t, e assim θ é logicamente verdadeira. A fortiori, Γ ⊨ θ. Se a última regra aplicada foi (Pre), então θ é um membro de Γ, e então é claro que qualquer interpretação que satisfaça cada membro de Γ também satisfaz θ. Suponha que a última regra aplicada foi (&I). Então θ tem a forma (ϕ & ψ), e

nós temos Γ1 ⊢ ϕ e Γ2 ⊢ ψ, com Γ = Γ1, Γ2. A hipótese de indução nos dá Γ1 ⊨ ϕ e Γ2 ⊨ ψ. Suponha que M satisfaz todo membro de Γ. Então M satisfaz todo membro de Γ1, e assim M satisfaz ϕ. Da mesma forma. M satisfaz todos os membros de Γ2 e, portanto, M satisfaz ψ. Assim, pela cláusula de ‘’&’’ na definição de satisfação, M satisfaz θ. Então Γ ⊨ θ.

Suponha que a última cláusula aplicada seja (∃E). Então nós temos Γ1 ⊢ ∃vϕ e Γ2, ϕ (v | t) ⊢ θ, onde Γ = Γ1, Γ2, e t não ocorre em ϕ, θ, ou em qualquer membro de Γ2.

Precisamos mostrar que Γ ⊨ θ. Pela hipótese de indução, temos que Γ1 ⊨ ∃vϕ e Γ2, ϕ (v|t) ⊨ θ. Seja M uma interpretação, tal que M torne cada membro de Γ verdadeiro. Então, M faz com que todos os membros de Γ1 e Γ2 sejam verdadeiros. Então M, s ⊨ ∃vϕ, para todas as atribuições de variáveis s, de modo que exista um s′, tal que M, s′ ⊨ ϕ. Seja M’ diferente de M apenas nesse IM’ (t) = s’ (v). Então, M’, s’ ⊨ ϕ(v|t) e M’ , s’ ⊨ Γ2, dado que t não ocorre em ϕ ou Γ2. Então, M’, s′ ⊨ θ. Como t não ocorre em θ e M’ difere de M apenas em relação a IM’ (t), M, s’ ⊨ θ. Como θ é uma sentença, s’ não importa, e então M ⊨ θ, conforme desejado. Observe aqui o papel das restrições sobre (∃E). Os outros casos são tão diretos quanto.

Corolário 19. Seja Γ um conjunto de sentenças. Se Γ é satisfatível, então Γ é consistente.

Prova: Suponha que Γ é satisfatível. Então seja M uma interpretação tal que M satisfaz todos os membros de Γ. Suponha que Γ é inconsistente. Então há uma sentença θ, tal que Γ ⊢ θ e Γ ⊢ ¬θ. Pela correção (Teorema 18), Γ ⊨ θ e Γ ⊨ ¬θ. Então nós temos que M ⊨ θ e M ⊨ ¬θ. Mas isso é impossível, dada a cláusula da negação na definição de satisfação.

Mesmo que o sistema dedutivo D e a semântica formal de modelos tenham sido desenvolvidos com os significados da terminologia lógica em mente, não se deve esperar automaticamente que a conversa da correção (ou Corolário 19) se sustente. Por tudo que sabemos até agora, podemos não ter incluído regras de inferência suficientes para deduzimos todos os argumentos válidos. As conversas à correção e ao Corolário 19 estão entre os resultados mais importantes e influentes da lógica matemática. Nós começamos com o último.

Teorema 20. Completude. Gödel [1930]. Seja Γ um conjunto de sentenças. Se Γ é consistente, então Γ é satisfatível.

Prova: A prova de completude é um tanto complexa. Nós apenas a esboçamos aqui. Seja Γ um conjunto consistente de sentenças de L1K=. Novamente, assumimos por simplicidade que o conjunto K da terminologia não lógica é ou finito ou contavelmente infinito (embora o teorema seja válido mesmo se K for incontável). A tarefa é encontrar uma interpretação M, tal que M satisfaça todos os membros de Γ. Considere a linguagem obtida de L1K= adicionando um estoque enumeravelmente infinito de novas constantes individuais c0 , c1, … Nós estipulamos que as constantes, c0, c1 , …, são todas diferentes umas das outras e nenhuma delas ocorre em K. Uma característica interessante desta construção, devida a Leon Henkin, é que nós construímos uma interpretação da linguagem a partir da própria linguagem, usando algumas das constantes como membros do domínio de discurso. Seja θ0(x), θ1(x), …uma enumeração das fórmulas da linguagem expandida com, no máximo, uma variável livre, de modo que cada fórmula com, no máximo, uma variável livre ocorra na lista eventualmente. Defina uma sequencia Γ0, Γ1, … de conjuntos de sentenças (da linguagem expandida) por recursão da seguinte forma: Γ0 = Γ; e Γn+1 = Γn, (∃xθn → θn(x|ci )) , onde cj é a primeira constante na lista acima que não ocorre em θn ou em qualquer membro de Γn. A ideia subjacente aqui é que se ∃xθn é verdadeiro, então ci será um tal x. Seja Γ a união dos conjuntos Γn.

Nós esboçamos uma prova de que Γ′ é consistente. Suponha que Γ′ seja inconsistente. Pelo teorema 9, há um subconjunto finito de Γ que é inconsistente, e portanto, um dos conjuntos Γm é inconsistente. Por hipótese, Γ0 = Γ é consistente. Seja n o menor número tal que Γn é inconsistente, mas Γn+1 = Γn, (∃xθn → θn(x|ci)) é consistente. Por (¬I), temos que (1) Γn ⊢ ¬(∃xθn → θn(x|ci)). Por ex falso quodlibet (Teorema 10), Γn, ¬∃xθn, ∃xθn ⊢ θn(x|ci) . Então por (→I), Γn, ¬∃xθn ⊢ (∃xθn → θn(x|ci)) . A partir disso e (1), temos Γn ⊢ ¬¬∃xθn, por (¬I), e por (EDN) temos (2) Γn ⊢ ∃xθn.

Por (Pre), Γn, θn(x|ci ), ∃xθn ⊢ θn(x|ci ) . Então por (→I), Γn, θn(x|ci ) ⊢ (∃xθn → θn(x|ci)). A partir disso e (1), temos Γn ⊢ ¬θn(x|ci ), por (¬I). Seja t um termo que não ocorra em θn ou em qualquer membro de Γn. Pela substituição

uniforme de t por ci , podemos transformar a derivação de Γn ⊢ ¬θn(x|ci ) em Γn ⊢ ¬θn(x|t). Por (∀I), temos (3) Γn ⊢ ∀v¬θn(x|v).

Por (Pre) temos {∀v¬θn(x|v), θn} ⊢ θn e por (∀E) temos {∀v¬θn(x|v), θn} ⊢¬θn. Assim, {∀v¬θn(x|v), θn} é inconsistente. Seja ϕ qualquer frase da linguagem. Por ex falso quodlibet (Teorema 10), temos que {∀v¬θn(x|v), θn} ⊢ ϕ e {∀v¬θn(x|v), θn} ⊢ ¬ϕ. Então com (2), temos que Γn, ∀v¬θn(x|v) ⊢ ϕ e Γn, ∀v¬θn(x|v) ⊢ ¬ϕ , by (∃E). Pelo Corte (Teorema 11), Γn ⊢ ϕ e Γn ⊢ ¬ϕ. Então Γn é inconsistente, contradizendo a suposição. Então Γ′ é consistente.

Aplicando o Lema de Lindenbaum (Teorema 13), seja Γ′′ um conjunto de sentenças maximamente consistente (da linguagem expandida) que contenha Γ ′. Então, é claro, Γ′’ contém Γ. Podemos agora definir uma interpretação M, tal que M satisfaz todos os membros de Γ ′’.

Se não tivéssemos um sinal para a identidade na linguagem, deixaríamos o domínio de M ser a coleção de novas constantes {c0, c1 , …}. Mas como tal é, pode haver uma sentença da forma ci = cj, com i ≠ j, em Γ′′. Se for assim, não podemos ter ambos ci e cj no domínio da interpretação (por elas são constantes distintas). Então definimos o domínio d de M como sendo o conjunto {ci | não há j < i tal que ci = cj está em Γ′′}. Em outras palavras, uma constante ci está no domínio de M, se Γ ′′não a declara como idêntica a uma constante anterior da lista. Note que para cada nova constante ci, existe exatamente um j ≤ i tal que cj está em d e a sentença ci = cj está em Γ′′.

Nós agora definimos uma função de interpretação. Seja a uma constante na linguagem expandida. Pelo (=I) e (∃I), Γ′′ ⊢ ∃x x = a, e assim ∃x x = a ∈ Γ′′. Pela construção de Γ′, há uma sentença da forma. (∃xx = a → ci = a) em Γ′′. Temos que ci = a está em Γ′′. Como acima, há exatamente um ci em d tal que ci = cj está em Γ′′. Seja I(a) = cj. Note que se ci é uma constante no domínio d, então I (ci) = ci. Isto é, cada ci em d denota a si mesmo.

Seja P uma letra predicativa de zero posições em K. Então I(P) é verdade se P está em Γ’’ e I(P) é uma falsidade de qualquer outra forma. Seja Q uma letra predicativa de uma posição em K. Então I(Q) é o conjunto de constantes {ci |cj está em d e a sentença Qc é em Γ’’}. Seja R uma letra predicativa binária em K. Então I(R) é o conjunto de pares de constantes {⟨ci , cj ⟩|ci está em d, cj está em d, e a sentença Rci cj é em Γ’’}. Predicados de três posições, etc. são interpretados de forma semelhante. Com efeito, I interpreta

a terminologia não tal lógica como elas estão em Γ’’.

As atribuições de variáveis são semelhantes. Se v é uma variável, então s(v)=cj, onde cj é a primeira constante em d, tal que cj = v está em Γ’’.

O item final nesta prova é um lema que para cada fórmula θ na linguagem expandida, M ⊨ θ se e somente se θ está em Γ’’. Isto prossegue por indução na complexidade de θ. O caso em que θ é atômico decorre das definições de M (isto é, o domínio d e a função de interpretação I, e a atribuição de variável s). Os outros casos decorrem das várias cláusulas na definição de satisfação.

Dado que Γ ⊆ Γ’’, temos que M satisfaz todos os membros de Γ. Pelo Teorema 15, a restrição de M à língua original L1K= e s também satisfaz todo membro de Γ. Assim, Γ é satisfatível.

Uma conversa da Correção (Teorema 18) é um colorário direto: Teorema 21. Para qualquer sentença θ e conjunto Γ de sentenças, se Γ ⊨ θ, então Γ ⊢D θ.

Prova: Suponha que Γ ⊨ θ. Então não há interpretação M tal que M satisfaça todo membro de Γ mas não satisfaça θ. Então o conjunto Γ, ¬θ não é satisfatível. Por Completitude (Teorema 20), Γ, ¬θ é inconsistente. Portanto, há uma sentença ϕ tal que Γ, ¬θ ⊢ ϕ e Γ, ¬θ ⊢ ¬ϕ. Por (¬I), Γ ⊢ ¬¬θ, e por (EDN) Γ ⊢ θ.

Nosso próximo item é um corolário do Teorema 9, Correção (Teorema 18) e Completude: Corolário 22. Compacidade [compactness]: Um conjunto Γ de sentenças é satisfatível se e somente se todo subconjunto finito de Γ for satisfatível.

Prova: Se M satisfizer todos os membros de Γ, então, M satisfaz todos membros de cada subconjunto finito de Γ. Pela conversa, suponha que Γ não seja satisfatível. Então mostramos que alguns subconjuntos finitos de Γ não são satisfatíveis. Pela completude (Teorema 20), Γ é inconsistente. Pelo Teorema 9 (e Enfraquecimento), existe um subconjunto finito Γ′ ⊆ Γ tal que Γ′ é inconsistente. Pelo corolário 19, Γ′ não é satisfatível.

Correção e Completude juntos implicam que um argumento é dedutível se e somente se for válido, e um conjunto de sentenças é consistente se e somente for satisfatível. Assim podemos ir e voltar entre noções de teoria

dos modelos e de teoria da prova, transferindo propriedades de uma para a outra. A Compactação [ou Compacidade] se mantém na teoria dos modelos, porque todas as derivações usam apenas um número finito de premissas.

Lembre-se de que, na prova de Completude (Teorema 20), fizemos a suposição simplificadora de que o conjunto K de constantes não lógicas é ou finito ou enumeravelmente infinito. A interpretação que produzimos foi ela mesma ou finita ou enumeravelmente infinita. Assim nós temos o seguinte:

Corolário 23. Teorema de Löwenheim-Skolem. Seja Γ um conjunto satisfatível de sentenças da linguagem L1K=. Se Γ é finito ou enumeravelmente infinito, então Γ tem um modelo cujo domínio é ou finito ou enumeravelmente infinito.

Em geral, seja Γ um conjunto satisfatível de sentenças de L1K=, e seja K o maior tamanho de Γ e enumeravelmente infinito. Então Γ tem um modelo cujo domínio é em grande parte K.

Há uma versão mais forte do Corolário 23. Seja M1 = ⟨d1,I1⟩ e M2 = ⟨d2, I2⟩ interpretações da linguagem L1K=. Defina M1 como um submodelo de M2 se d1 ⊆ d2, I 1 (c) = I2 (c), para cada constante c, e I1 é a restrição de I2 para d1. Por exemplo, se R é uma letra de relação binária em K, então para todos a, b em d1, o par ⟨a, b⟩ está em I1 (R) se e somente se ⟨a, b⟩ está em I2 (R). Se tivéssemos incluído letras funcionais entre a terminologia não lógica, também exigiríamos que d1 fosse fechado sob suas interpretações em M 2. Observe que se M 1 é um submodelo de M2, então qualquer atribuição de variável em M 1 é também uma atribuição de variável em M2.

Digamos que duas interpretações M 1 = ⟨d1, I1⟩, M2 = ⟨d2, I2⟩ são equivalentes se uma delas é submodelo de outra, e para qualquer fórmula da linguagem e qualquer atribuição de variável s no submodelo, M1, s ⊨ θ se e somente se M 2 , s ⊨ θ. Observe que se as duas interpretações são equivalentes, elas satisfazem as mesmas sentenças.

Teorema 25. Teorema de Löwenheim-Skolem. Descendente. Seja M = ⟨d, I⟩ uma interpretação da linguagem L1K=. Seja d1 qualquer subconjunto de d, e seja K o tamanho máximo de K, o tamanho de d1, e enumeravelmente infinito. Então há um submodelo M’ = ⟨d’, I1’⟩ de M tal que (1) d’ não é maior que K e (2) M e M’ são equivalentes. Em particular, se o conjunto K da terminologia não lógica

for ou finito ou enumeravelmente infinito. Então, qualquer interpretação tem um submodelo equivalente cujo domínio é ou finito ou enumeravelmente infinito.

Prova: Como a completude, essa prova é complexa, e nos resta nos contentarmos com um esboço. O teorema descendente de Löwenheim-Skolem invoca o axioma da escolha e, de fato, é equivalente ao axioma da escolha (veja o verbete sobre axioma da escolha). Então seja C uma função de escolha sobre o conjunto potência de d, de modo que para cada subconjunto não vazio e ⊆ d, C(e) é um membro de e. Estipulamos que se e é o conjunto vazio, então C(e) é C(d).

Seja s ser uma atribuição variável em M, seja θ uma fórmula de L1K=, e seja v uma variável. Defina a v-testemunha de θ sobre s, escrito wv(θ, s), como se segue: Seja q o conjunto de todos os elementos c ∈ d, tal que exista uma atribuição de variável s’ em M que concorda com s em cada variável exceto possivelmente v, tal que M, s′ ⊨ θ , e s′ (v) = c. Então wv(θ, s) = C(q). Observe que se M, s ⊨ ∃vθ, então q é o conjunto de elementos do domínio que podem substituir v em θ. De fato, M, s ⊨ ∃vθ se e somente se q for não vazio. Então se M, s ⊨ ∃vθ, então wv(θ, s) (isto é, C(q)) é um elemento escolhido do domínio que pode substituir v em θ. Em certo sentido, é uma ‘’testemunha’’ que verifica M, s ⊨ ∃vθ.

Se e é um subconjunto não vazio do domínio d, então defina uma atribuição de variável s como sendo uma e-atribuição, se para todas as variáveis u, s(u) está em e. Isto é, s é uma e-atribuição se s atribui um elemento de e para cada variável. Defina sk(e), o Envoltória de Skolem [Skolem-hull] de e, como sendo o conjunto:

e ∪ {wv(θ, s)| θ é uma fórmula em L1K=, v é uma variável, e s é uma e-atribuição}. Isto é, o Envoltória de Skolem-Hull de e é o conjunto e junto com todo v-testemunha de cada fórmula sobre cada e-atribuição. A grosso modo, a ideia é começar com e e, em seguida, incluir elementos suficientes para tornar cada fórmula quantificada existencialmente verdadeira. Mas não podemos nos contentar com o Envoltória de Skolem-Hull. Uma vez que lançamos as ‘’testemunhas’’ no domínio, precisamos lidar com as atribuições sk(e). De fato, precisamos de um conjunto que seja seu próprio Envoltória de Skolem-Hull, e

também contenha o dado subconjunto d1.

Definimos uma sequência de conjuntos não vazios e0, e1, ... como se segue: se o dado subconjunto d1 de d for vazio e não houver constantes em K, então tome e0 como sendo C(d), a função de escolha aplicada a todo domínio; De outro modo, seja e0 a união de d1 com as denotações sob I das constantes em K. Para cada número natural n,en +1 é sk(en). Finalmente, seja d’ a união dos conjuntos en, e seja I’ a restrição de I para d’. Nossa interpretação é M’ = ⟨d’, I’⟩.

Claramente, d1 é um subconjunto de d’, e então M’ é um submodelo de M. Seja K o tamanho máximo de K, o tamanho de d1, e enumeravelmente infinito. Um cálculo revela que o tamanho de d’ é, no máximo, K, baseado no fato de que existem, no máximo, número K de fórmulas e, portanto, no máximo o número K de testemunhas em cada estágio. Observe, incidentemente, que este cálculo se baseia no fato de que uma união enumerável de conjuntos de tamanho no máximo K é, ela mesma no máximo, K. Isso também depende do axioma da escolha.

O item final é mostrar que M’ é equivalente a M: para cada fórmula θ e cada atribuição de variável s em M’,

M, s ⊨ θ se e somente se M’, s ⊨ θ. A prova procede por indução na complexidade de θ. Infelizmente, as restrições do espaço exigem que deixemos este passo como um exercício.

Outro corolário da Compacidade (Corolário 22) é o oposto do teorema de Löwenheim-Skolem:

Teorema 26. Teorema Löwenheim-Skolem Ascendente. Seja Γ qualquer conjunto de sentenças de L1K=, tal que para cada número natural n, há uma interpretação Mn = ⟨dn, In⟩, e uma atribuição sn em Mn, tal que dn tenha pelo menos n elementos, e Mn , sn satisfaz todos os membros de Γ. Em outras palavras, Γ é satisfatível e não há um limite superior finito para o tamanho das interpretações que satisfazem todo membro de Γ. Então para qualquer cardinal infinito K, há uma interpretação M = ⟨d, I⟩ e atribuição s em M, tal que o tamanho de d é pelo menos κ, e M, s satisfaz todo membro de Γ. Em particular, se Γ é um conjunto de sentenças, então ele possui modelos arbitrariamente grandes.

Prova: Adicione uma coleção de novas constantes {cα| α < κ} de

tamanho κ, à linguagem, de modo que se c é uma constante em K, então cα é diferente de c, e se α < β < K, então cα é uma constante diferente de cβ. Considere o conjunto de fórmulas Γ′ consistindo de Γ juntamente com o conjunto {¬cα = cβ |α ≠ β}. Isto é, Γ′ consiste em Γ junto com declarações no sentido de que quaisquer duas novas constantes diferentes denotam objetos diferentes. Seja Γ′′ qualquer subconjunto finito de Γ′, e seja m o número de novas constantes que ocorrem em Γ′′. Em seguida, expanda a interpretação Mm para uma interpretação M’m da nova linguagem, ao interpretar cada uma das novas constantes em Γ′′ como um membro diferente do domínio dm. Por hipótese, há membros suficientes de dm para fazer isso. Pode-se interpretar as outras novas constantes à vontade. Então Mm é uma restrição de M’m. Por hipótese (e pelo Teorema 15), M′m, sm satisfaz todo membro de Γ. Também M′m, sm satisfaz os membros de {¬ cα = cβ |α ≠ β} que estão em Γ′′. Então M′m, sm satisfaz todos os membros de Γ′′. Pela Compactação, há uma interpretação M = ⟨d, I⟩ e uma atribuição s em M, tal que M, s satisfaz cada membro de Γ′. Como Γ′ contém todos os membros de {¬ cα = cβ |α ≠ β}, o domínio d de M deve ser o tamanho pelo menos de K, uma vez que cada uma das novas constantes deve ter uma denotação diferente. Pelo Teorema 15, a restrição de M à linguagem original L1K= satisfaz todos os membros de Γ, com a atribuição de variável s.

Combinadas, as provas dos teoremas de Löwenheim-Skolem descendente e ascendente mostram que, para qualquer conjunto Γ satisfatível de sentenças, se não há um limite finito nos modelos de Γ, então para qualquer cardinal infinito, há um modelo cujo domínio tem exatamente o tamanho de K. Além disso, se M é qualquer interpretação cujo domínio é infinito, então para qualquer cardinal infinito K, há uma interpretação M’ cujo domínio tem exatamente o tamanho de K, tal que M e M’ são equivalentes.

Estes resultados indicam uma fraqueza nos recursos expressivos de linguagens de primeira ordem como L1K=. Nenhum conjunto satisfatível de sentenças pode garantir que seus modelos sejam todos enumeravelmente infinitos, nem qualquer conjunto satisfatível de sentenças pode garantir que seus modelos sejam incontáveis. Então, em certo sentido, as linguagens de primeira ordem não podem expressar a noção de ‘’enumeravelmente infinito’’ pelo menos não na semântica dos modelos. (Veja o verbete sobre lógica de segunda ordem e

sobre lógica de ordem superior.)

Seja A qualquer conjunto de sentenças em uma linguagem de primeira ordem L1K=, onde K inclui a terminologia para aritmética, e assuma que todo membro de A é verdadeiro para os números naturais. Podemos até tomar A como sendo o conjunto de todas as sentenças em L1K= que são verdadeiras sobre os números naturais. Então A tem incontáveis modelos, na verdade modelos de qualquer cardinalidade infinita. Tais interpretações estão entre aqueles que às vezes são chamados modelos aritméticos não pretendidos ou não clássicos. Seja B qualquer conjunto de sentenças de primeira ordem que sejam verdadeiras para os números reais, e seja C qualquer axiomatização de primeira ordem da teoria dos conjuntos. Então, se B e C são satisfatíveis (em infinitas interpretações), então cada um deles tem modelos enumeravelmente infinitos. Ou seja, qualquer teoria dos conjuntos dos números reais ou teoria de primeira ordem satisfatível tem modelos (não pretendidos), na quantidade dos números naturais. Isso ocorre apesar do fato de que uma sentença que (aparentemente) afirma que o universo é incontável e demonstrável na maioria das teorias de conjuntos. Essa situação, conhecida como paradoxo de Skolem-Hull, gerou muita discussão, mas devemos remeter o leitor a outro lugar, para uma introdução sobre ele (veja o verbete sobre o paradoxo de Skolem-Hull e Shapiro, 1996).

6. A Única Lógica Certa? Lógica e raciocínio andam de mãos dadas. Dizemos que alguém raciocinou pobremente sobre algo, se não raciocinou logicamente, ou que um argumento é ruim porque ele não é logicamente válido. Até hoje, pesquisa tem sido dedicada exatamente a quais tipos de sistemas lógicos são apropriados para orientar nosso raciocínio. Tradicionalmente, a lógica clássica tem sido a lógica sugerida como a ideal para guiar o raciocínio (por exemplo, veja Quine [1986], Resnik [1996] ou Rumfitt [2015]). Por esta razão, a lógica clássica tem sido frequentemente chamada de ‘’a lógica certa’’. Veja Priest [2006a] para uma descrição de como ser a melhor lógica para guiar o raciocínio poder fazer de uma lógica a lógica certa.

Que a lógica clássica tem sido dada como a resposta para qual lógica deve guiar o raciocínio, isso não é inesperado. Ela tem regras que são mais ou

menos intuitivas, e é surpreendentemente simples pelo quão forte ela é. Além disso, ela é ao mesmo tempo correta e completa, o que é um bônus adicional. Existem alguns problemas, no entanto. Conforme indicado na seção 5, existem certas limitações expressivas à lógica clássica. Assim, muita literatura foi escrita desafiando este status quo. Esta literatura em geral deriva de três posições. A primeira é que a lógica não é orientadora de raciocínio, porque alguma outra lógica específica o é. Exemplos desse tipo de argumento podem ser encontrados em Brouwer [1949], Heyting [1956] e Dummett [2000], que argumentam que a lógica intuicionista é correta, e Abderson e Belnap [1975], que argumentam que a lógica da relevância é correta, entre muitos outros. Além disso, algumas pessoas propõem uma extensão da lógica clássica que possa expressar a noção de ‘’enumeravelmente infinito’’ (veja Shapiro [1991]). A segunda objeção à afirmação de que a lógica clássica é a lógica certa vem de uma perspectiva diferente: os pluralistas lógicos afirmam que a lógica clássica não é a única lógica certa, porque há mais de uma lógica certa. Veja Beall e Restall [2006] e Shapiro [2014] para exemplos desse tipo de visão (veja também o verbete sobre pluralismo lógico). Finalmente, a última objeção à alegação de que a lógica clássica é a lógica certa é que a(s) lógica(s) não é um guia para o raciocínio, e portanto, não há uma lógica certa.

É suficiente dizer que, embora a lógica clássica tenha sido tradicionalmente considerada ‘’a lógica certa’’, isso não é aceito por todos. Uma característica interessante desses debates, porém, é que eles demostram claramente os pontos fortes e fracos de várias lógicas (incluindo a lógica clássica) quando se trata de capturar o raciocínio.

Referências Anderson, A. & N. Belnap [1975]. Entailment: The logic of relevance and necessity

I. Princeton: Princeton University Press. Anderson, A. & N. Belnap, & M. Dunn [1992]. Entailment: The logic of relevance

and necessity II. Princeton: Princeton University Press. Beall, Jc and G. Restall [2006]. Logical Pluralism. Oxford: Oxford University Press.

Brouwer, L.E.J. [1949], “Consciousness, Philosophy and Mathematics”. Journal of

Symbolic Logic, 14(2): 132–133. Cook, R. [2002]. “Vagueness and mathematical precision”. Mind, 111: 227–247. Corcoran, J. [1973]. “Gaps between logical theory and mathematical practice”. The

methodological unity of Science. Ed. M. Bunge, Dordrecht: D. Reidel, 23–50. Davidson, D. [1984]. Inquiries into truth and interpretation, Oxford: Clarendon

Press. Dummett, M. [2000]. Elements of intuitionism. 2a Ed., Oxford: Oxford University

Press. Gödel, K. [1930], “Die Vollständigkeit der Axiome des logischen Funktionenkalkuls”. Montatshefte für Mathematik und Physik 37, 349–360; traduzido como “The completeness of the axioms of the functional calculus of logic”. In van Heijenoort [1967], 582–591. Heyting, A. [1956]. Intuitionism. Amsterdam: North-Holland Publishing. Lycan, W. [1984]. Logical form in natural language. Cambridge, MA: The MIT

Press. Montague, R. [1974]. Formal philosophy. Ed. R. Thomason. New Haven: Yale

University Press. Priest, G. [2006]. In contradiction, a study of the transconsistent. 2a Ed. rev.

Oxford: Clarendon Press. ––– [2006a], Doubt truth to be a liar, Oxford: Clarendon Press. Quine, W. V. O. [1960], Word and object, Cambridge, MA: The MIT Press. ––– [1986], Philosophy of logic, 2a Ed, Englewood Cliffs: Prentice-Hall. Resnik, M. [1996], “Ought there to be but one true logic”, sobre Logic and Reality:

Essays on the Legacy of Arthur Prior, J. Copeland (ed.), Oxford: Oxford University Press, 489-517. Rumfitt, I. [2015], The Boundary Stones of Thought: An Essay in the Philosophy of

Logic, Oxford: Oxford University Press. Shapiro, S. [1991], Foundations without Foundationalism, Oxford: Clarendon

Press. ––– [1996], The limits of logic: Second-order logic and the Skolem paradox, The

international research library of philosophy, Dartmouth Publishing Company, 1996. (Uma antologia contendo muitos dos documentos posteriores significativos sobre o paradoxo de Skolem.)

––– [1998], “Logical consequence: models and modality”, sobre The philosophy of

mathematics today, editado por M. Schirn, Oxford: Oxford University Press, 131-156. ––– [2014], Varieties of Logic, Oxford: Oxford University Press. Tennant, N. [1997], The taming of the true, Oxford: Clarendon Press. Van Heijenoort, J [1967], From Frege to Gödel, Cambridge, Massachusetts:

Harvard University Press. Uma antologia contendo muitos dos principais documentos históricos sobre lógica matemática nas primeiras décadas do século XX. Leitura Adicional Há muitos livros didáticos bons sobre lógica matemática. A seguir, uma amostra. Boolos, G., J. P. Burgess, e R. Jeffrey [2007], Computability and logic, 5a Edição,

Cambridge, England: Cambridge University Press. Nível elementar e intermediário. Bergmann, M., J. Moor and J. Nelson [2013], The logic book, 6a Ed., New York:

McGraw-Hill. Nível elementar e intermediário. Church, A. [1956], Introduction to mathematical logic, Princeton: Princeton

University Press. Livro Clássico. Enderton, H. [1972], A mathematical introduction to logic, New York: Academic

Press. Livro didático sobre lógica matemática, destinada a um público matemático. Forbes, G. [1994], Modern Logic, Oxford: Oxford University Press. Livro didático

elementar. Mendelson, E. [1987], Introduction to mathematical logic, 3a Ed., Princeton: van

Nostrand. Intermediário.
