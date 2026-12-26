<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15701043__set-theory", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "set-theory", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Teoria dos Conjuntos

Teoria dos Conjuntos*

Autoria: Joan Bagaria Tradução: Sérgio R. N. Miranda Revisão: Guilherme A. Cardoso

A teoria dos conjuntos é uma teoria matemática sobre coleções bem definidas, denominadas conjuntos, de objetos, denominados membros ou elementos do conjunto. A teoria dos conjuntos pura lida exclusivamente com conjuntos, portanto os únicos conjuntos sob consideração são aqueles cujos membros são também conjuntos. A teoria dos conjuntos finitos hereditários, que são conjuntos finitos cujos elementos são conjuntos finitos, os elementos dos quais são também finitos e assim sucessivamente, é formalmente equivalente à aritmética. Desse modo, a essência da teoria dos conjuntos é o estudo dos conjuntos infinitos e ela pode, portanto, ser definida como uma teoria matemática do infinito atual - em oposição ao infinito potencial.

*BAGARIA, J. Set Theory, In: ZALTA, E. N. (ed.) Stanford Encyclopedia of Philosophy. Winter Edition. Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/set-theory/>. Acesso em: 20 jan. 2022.

The following is the translation of the entry on Set Theory by Joan Bagaria in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/set-theory/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

A noção de conjunto é tão simples que ela é comumente introduzida de modo informal e encarada como auto-evidente. No entanto, na teoria dos conjuntos, como é comum na matemática, conjuntos são definidos axiomaticamente, portanto a existência dos conjuntos e das suas propriedades básicas são postuladas por axiomas formais apropriados. Os axiomas da teoria dos conjuntos implicam a existência de um universo teórico de conjuntos tão rico que todos os objetos matemáticos podem ser construídos como conjuntos. Além disso, a linguagem formal da teoria dos conjuntos permite a formalização de todas as noções e argumentos matemáticos. Desse modo, a teoria dos conjuntos se tornou a fundamentação padrão da matemática, à medida que todo objeto matemático pode ser encarado como um conjunto e todo teorema da matemática pode ser logicamente deduzido no Cálculo de Predicados a partir dos axiomas da teoria dos conjuntos.

Ambos os aspectos da teoria dos conjuntos, como ciência matemática do infinito e como a fundamentação da matemática, têm grande importância filosófica.

1. As Origens

A teoria dos conjuntos, como uma disciplina matemática independente, começa com a obra de Georg Cantor. Podemos dizer que a teoria dos conjuntos nasceu no final de 1873, quando Cantor fez a descoberta surpreendente de que o contínuo, isto é, a reta numérica dos números reais, não é contável, o que quer dizer que os seus pontos não podem ser contados por meio dos números naturais. Desse modo, mesmo que o conjunto dos números naturais e o conjunto dos números reais sejam ambos infinitos, há mais números reais do que há números naturais, o que abre a porta para a investigação sobre os diferentes tamanhos do infinito. Consulte o verbete Early Development of Set theory1 na SEP para uma discussão sobre a origem das ideias teóricas sobre conjuntos e o uso dessas ideias por diferentes matemáticos e filósofos anteriores e contemporâneos de Cantor.

De acordo com Cantor, dois conjuntos A e B têm o mesmo tamanho, ou a mesma cardinalidade, se são bijetáveis, isto é, se os elementos de A podem ser colocados em correspondência um-para-um com os elementos de B. Desse

1N. T.: Disponível em: <https://plato.stanford.edu/entries/settheory-early/>. Acesso em 20 jan. 2022.

modo, o conjunto N de números naturais e o conjunto R dos números reais têm cardinalidades diferentes. Em 1878, Cantor formulou a famosa Hipótese do Contínuo (HC), que afirma que todo conjunto infinito de números reais é ou contável, isto é, tem a mesma cardinalidade de N, ou tem a mesma cardinalidade de R. Em outros termos, há somente dois tamanhos possíveis de conjuntos infinitos de números reais. HC é o problema mais famoso da teoria dos conjuntos. O próprio Cantor dedicou muito tempo a essa hipótese, como o fizeram muitos outros matemáticos de destaque na primeira metade do século XX, entre os quais Hilbert, que listou HC como o primeiro problema em sua celebrada lista dos 23 problemas matemáticos não resolvidos apresentada em 1900 no Segundo Congresso Internacional de Matemática, realizado em Paris. As tentativas de provar HC levaram às maiores descobertas na teoria dos conjuntos, como a teoria dos conjuntos construtíveis e a técnica de forcing, que mostrou que HC não pode ser provada e nem refutada a partir dos axiomas usuais da teoria dos conjuntos. Até hoje HC permanece em aberto.

Logo no começo, algumas inconsistências, ou paradoxos, surgiram do uso ingênuo da noção de conjunto. Tais inconsistências surgem especificamente da suposição natural enganadora de que qualquer propriedade define um conjunto, que seria justamente o conjunto dos objetos que têm a propriedade em questão. Um exemplo disso é o famoso Paradoxo de Russell, também conhecido de Zermelo:

considere a propriedade de conjuntos de não ser membro de si mesmo. Se essa propriedade define um conjunto, chame-o de A, então A é um membro de si mesmo se e somente se não é um membro de si mesmo.

Assim, algumas coleções, como a coleção de todos os conjuntos, a coleção de todos os números ordinais, ou a coleção de todos os números cardinais, não são conjuntos. Tais coleções são chamadas de classes próprias.

Para evitar os paradoxos e colocá-la sobre bases firmes, a teoria dos conjuntos tinha de ser axiomatizada. A primeira axiomatização foi devida a Zermelo (1908) e resultou da necessidade de esclarecer os princípios da teoria dos conjuntos subjacentes à sua prova do Princípio da Boa Ordenação de Cantor. A axiomatização de Zermelo evita o paradoxo de Russell por meio do axioma da

Separação, que é formulado como quantificando sobre propriedades de conjuntos e, portanto, é uma asserção de segunda ordem. Trabalhos complementares de Skolem e Fraenkel levaram à formalização do axioma da Separação em termos de fórmulas de primeira ordem, em vez da noção informal de propriedade, como também à introdução do axioma da Substituição, que é também formulado como um esquema de axiomas para fórmulas de primeira ordem (vide a próxima seção). O axioma da Substituição é necessário para um desenvolvimento adequado da teoria dos ordinais e cardinais transfinitos usando a recursão transfinita (vide Seção 3). Esse axioma é também necessário para provar a existência de conjuntos simples, como o conjunto de conjuntos finitos hereditários, isto é, conjuntos finitos cujos elementos são finitos, os elementos dos quais são finitos e assim por diante; ou para provar fatos básicos da teoria dos conjuntos, como o fato de que todo conjunto é contido em um conjunto transitivo, isto é, um conjunto que contém todos os elementos de seus elementos (para uma discussão dos pontos fracos da teoria de Zermelo, vide MATHIAS, 2001). Uma adição a mais, devida a von Neumann, do axioma da Fundação, levou ao sistema axiomático padrão da teoria dos conjuntos, conhecido como axiomas de Zermelo-Fraenkel mais o axioma da Escolha [Choice], ou ZFC.

Axiomatizações da teoria dos conjuntos como as de Neumann-Bernays- Gödel (NBG) ou de Morse-Kelley (MK) permitem também um tratamento formal das classes próprias.

2. Os Axiomas da Teoria dos Conjuntos

ZFC é um sistema de axiomas formulado na lógica de primeira ordem com identidade e com só um símbolo de relação binária ∈para a pertinência. Assim, escrevemos A ∈B para exprimir que A é um membro do conjunto B. Para mais detalhes, vide o complemento A Teoria Básica dos Conjuntos. Para uma versão formalizada dos axiomas e comentários adicionais, vide o complemento A Teoria dos Conjuntos de Zermelo- Fraenkel. Os axiomas de ZFC são informalmente apresentados abaixo.

2.1. Os Axiomas de ZFC

• Extensionalidade: Se dois conjuntos A e B têm os mesmos elementos, então eles são iguais. • Conjunto Vazio: Há um conjunto, denotado por ∅e chamado de conjunto vazio, que não tem elementos. • Paridade: Dados quaisquer conjuntos A e B, há um conjunto, denotado por {A, B}, que contém A e B como os seus únicos elementos. Em particular, existe o conjunto {A} que tem A como o seu único elemento. • Conjunto Potência: Para todo conjunto A, existe um conjunto, denotado por P(A) e chamado de conjunto potência de A, cujos elementos são todos os subconjuntos de A. • União: Para todo conjunto A, existe um conjunto, denotado por S A e chamado de união de A, cujos elementos são todos os elementos dos elementos de A. • Infinito: Existe um conjunto infinito. Em particular, existe um conjunto Z que contém ∅e tal que se A ∈Z, então S{A, {A}} ∈Z. • Separação: Para todo conjunto A e toda propriedade dada, há um conjunto que contém exatamente os elementos de A com essa propriedade. Uma propriedade é dada por uma fórmula φ da linguagem de primeira ordem da teoria dos conjuntos. Assim, Separação não é um único axioma, mas um esquema de axiomas, ou seja, uma lista infinita de axiomas, um para cada fórmula φ. • Substituição: Para toda função definida dada que tem como domínio um conjunto A, há um conjunto cujos elementos são todos os valores da função. Substituição é também um esquema de axiomas, à medida que funções definíveis são dadas por fórmulas. • Fundação: Todo conjunto não vazio A contém um elemento ∈-minimal, isto é, um elemento tal que nenhum elemento de A pertence a ele.

Esses são os axiomas da teoria dos conjuntos de Zermelo-Fraenkel, ou ZF. Os axiomas do Conjunto Vazio e Paridade se seguem dos outros axiomas de ZF e, portanto, podem ser omitidos. Da mesma forma, Substituição implica Separação.

Finalmente, há o Axioma da Escolha (AE):

• Escolha: Para todo conjunto A de conjuntos não vazios e disjuntos entre si, há um conjunto que contém exatamente um elemento de cada conjunto em A.

O AE foi durante muito tempo um axioma controverso. Por um lado, ele é muito útil e de uso amplo na matemática. Por outro, ele tem consequências bastante contra-intuitivas, tais como o paradoxo de Banach-Tarski, que afirma que uma unidade esférica pode ser dividida finitamente em muitas partes que podem então ser rearranjadas para formar duas unidades esféricas. As objeções ao axioma surgem do fato de que ele afirma a existência de conjuntos que não podem ser explicitamente definidos. Mas a prova da sua consistência oferecida por Gödel em 1938, relativa à consistência de ZF, afastou qualquer suspeita a respeito desse axioma.

O Axioma da Escolha é equivalente, com referência a ZF, ao Princípio da Boa Ordenação, que afirma que todo conjunto pode ser bem ordenado, isto é, ele pode ser linearmente ordenado de tal forma que todo subconjunto não vazio tenha um elemento minimal.

Embora não seja formalmente necessário, ao lado do símbolo ∅, normalmente se usa por conveniência outros símbolos auxiliares definidos. Por exemplo, A ⊆B exprime que A é um subconjunto de B, isto é, todo membro de A é um membro de B. Outros símbolos são usados para denotar conjuntos obtidos pela realização de operações básicas, tais como A ∪B, que denota a união de A e B, isto é, o conjunto cujos elementos são aqueles de A e de B; ou A ∩B, que denota a interseção de A e de B, isto é, o conjunto cujos elementos são comuns a A e a B. O par ordenado ⟨A, B⟩é definido como o conjunto {{A}, {A, B}}. Assim, dois pares ordenados ⟨A, B⟩e ⟨C, D⟩são iguais se e somente se A = C e B = D. E o produto cartesiano A × B é definido como o conjunto dos pares ordenados ⟨C, D⟩tais que C ∈A e D ∈B. Dada a fórmula φ(x, y1, ..., yn), e os conjuntos A, B1, ..., Bn, pode-se formar o conjunto de todos aqueles elementos de A que satisfazem a fórmula φ(x, B1, ..., Bn). Esse conjunto é denotado por {a ∈A|φ(a, B1, ..., Bn)}. Em ZF, pode-se facilmente provar que todos esses conjuntos existem. Para mais discussões, vide o complemento A Teoria Básica dos Conjuntos.

3. A Teoria dos ordinais e cardinais transfinitos

Em ZFC, podemos desenvolver a teoria cantoriana dos números ordinais e cardinais transfinitos (isto é, infinitos). Seguindo a definição dada por Von Neumann no início da década de 1920, os números ordinais, ou ordinais, para abreviar, são obtidos a partir do conjunto vazio e a realização de duas operações: tomar o sucessor imediato e passar ao limite. Assim, o primeiro número ordinal é ∅. Dado um ordinal α, o seu sucessor imediato, denotado por α + 1, é o conjunto α ∪{α}. E dado um conjunto não vazio X de ordinais tais que para todo α ∈X o sucessor α + 1 está também em X, pode-se obter o ordinal limite S X. Pode-se mostrar que todo ordinal é (estritamente) bem ordenado por ∈, ou seja, ele é linearmente ordenado por ∈e não há uma sequência infinita ∈-descendente. Além disso, todo conjunto bem ordenado é isomórfico a um único ordinal, chamado de tipo de ordem.

Todo ordinal é o conjunto dos seus predecessores. No entanto, a classe ON de todos os ordinais não é um conjunto. Do contrário, ON seria um ordinal maior do que todos os ordinais, o que é impossível. O primeiro ordinal infinito, que é o conjunto de todos os ordinais finitos, é denotado pela letra grega ômega (ω). Em ZFC, os ordinais finitos são identificados com os números naturais. Desse modo, ∅= 0, {∅} = 1, {∅, {∅}} = 2 e assim sucessivamente, e ω é justamente o conjunto N dos números naturais.

Pode-se estender as operações de adição e multiplicação dos números naturais a todos os ordinais. Por exemplo, o ordinal α + β é o tipo de ordem da boa ordenação obtida pela concatenação de um conjunto bem ordenado do tipo de ordem α e um conjunto bem ordenado do tipo de ordem β. A sequência de ordinais, bem ordenada por ∈, começa como se segue:

0, 1, 2, ..., n, ..., ω, ω+1, ω+2, ..., ω+ω, ..., ω·n, ..., ω·ω, ..., ωn, ..., ωω, ...

Os ordinais satisfazem o princípio de indução transfinita: suponha que C é a classe dos ordinais tais que sempre que C contiver todos os ordinais β menores do que algum ordinal α, então α estará também em C. Assim, a classe C contém todos os ordinais. Usando a indução transfinita, pode-se provar em ZFC (e aqui o axioma da Substituição se faz necessário) o importante princípio de recursão

transfinita, segundo o qual dada qualquer função de classe definível G : V −→ V , pode-se definir a função de classe F : ON −→V tal que F(α) é o valor da função G aplicada à função F restrita a α. Usa-se a recursão transfinita, por exemplo, para definir apropriadamente as operações aritméticas de adição, produto e exponenciação nos ordinais.

Lembre-se de que um conjunto infinito é contável se ele é bijetável com ω, isto é, se ele pode ser colocado em uma correspondência um-para-um com ω. Todos os ordinais apresentados acima são ou finitos ou contáveis. Mas o conjunto de todos os ordinais finitos e contáveis é também um ordinal, chamado de ω1, e não é contável. Similarmente, o conjunto de todos os ordinais que são bijetáveis com algum ordinal menor ou igual a ω1 é também um ordinal, chamado de ω2, e não é bijetável com ω1, e assim por diante.

3.1. Cardinais

Um cardinal é um ordinal que não é bijetável com qualquer ordinal menor. Assim, todo ordinal finito é um cardinal e ω, ω1, ω2, etc. são também cardinais. Os cardinais infinitos são representados pela letra aleph (ℵ) do alfabeto hebráico, e a sua sequência é indexada por ordinais. Ela começa assim:

ℵ0, ℵ1, ℵ2, ..., ℵω, ℵω+1, ..., ℵω+ω, ...ℵω2, ..., ℵωω, ..., ℵω1, ...ℵω2, ...

Assim, ω = ℵ0, ω1 = ℵ1, ω2 = ℵ2, etc. Para cada cardinal há um maior e o limite de uma sequência crescente de cardinais é também um cardinal. Portanto, a classe de todos os cardinais não é um conjunto, mas uma classe própria.

Um cardinal infinito κ é chamado de regular se não é a união de cardinais menores do que κ. Assim, ℵ0 é regular, e também o são todos os cardinais infinitos sucessores, tais como ℵ1. Cardinais infinitos não regulares são chamados de singulares. O primeiro cardinal singular é ℵω, visto que é a união de muitos cardinais menores contáveis, isto é, ℵω = S

n<ω ℵn. A cofinalidade de um cardinal κ, denotada por cf(κ), é o menor cardinal λ tal que κ é a união de λ-muitos ordinais menores. Assim, cf(ℵω) = ℵ0.

Pelo AE (na forma do Princípio da Boa Ordenação), todo conjunto A pode ser bem ordenado, por isso ele é bijetável com um único cardinal, chamado de

cardinalidade de A. Dados dois cardinais κ e λ, a adição κ + λ é definida como a cardinalidade do conjunto que consiste na união de quaisquer dois conjuntos disjuntos, um da cardinalidade κ e o outro de cardinalidade λ. E a multiplicação κ·λ é definido como a cardinalidade do produto cartesiano κ×λ. As operações de adição e multiplicação de cardinais infinitos são triviais, pois se κ e λ são cardinais infinitos, então κ + λ = κ · λ = maximum{κ, λ}.

Contrariamente, a exponenciação cardinal é altamente não trivial, pois mesmo o valor do mais simples exponencial infinito não trivial 2ℵ0 não é conhecida e não se pode determinar em ZFC (vide abaixo). O cardinal κλ é definido como a cardinalidade do produto cartesiano de λ cópias de κ; de forma equivalente, como a cardinalidade do conjunto de todas as funções de λ em κ. O teorema de König assevera que κcf(κ) > κ, o que implica que a cofinalidde do cardinal 2ℵ0, seja qual for esse cardinal, tem de ser incontável. Mas isso é essencialmente tudo o que ZFC pode provar sobre o valor do exponencial 2ℵ0.

No caso da exponenciação de cardinais singulares, ZFC tem muito mais a dizer. Em 1989, Shelah provou o resultado notável que se ℵω é um limite forte, ou seja, 2ℵn < ℵω, para todo n < ω, então 2ℵω < ℵω4 (vide SHELAH, 1994). A técnica desenvolvida por Shelah para provar esse teorema e outros teoremas similares em ZFC é chamada de teoria pcf (de possiveis cofinalidades) e teve muitas aplicações em outras áreas da matemática.

4. O Universo V de Todos os Conjuntos

Os axiomas de ZF além do axioma da Extensionalidade - que não precisa de justificação porque apenas declara uma propriedade definidora de conjuntos - podem ser justificados a posteriori pelo uso na construção de uma hierarquia cumulativa de conjuntos. De fato, em ZF definimos, por meio de recursão transfinita, a função de classe que atribui a cada ordinal α o conjunto Vα, dado do seguinte modo:

• V0 = ∅ • Vα+1 = P(Vα) • Vα = S β<α Vβ, sempre que α é um ordinal limite.

O axioma do Conjunto Potência é usado para se obter Vα+1 de Vα. Substituição e União permitem formar Vα para um ordinal limite α . De fato, considere a função que atribui a cada β < α o conjunto Vβ. Por Substituição, a coleção de todos os Vβ, para β < α, é um conjunto, por isso o axioma da União aplicado a esse conjunto gera Vα. O axioma do Infinito é necessário para provar a existência de ω e, portanto, da sequência transfinita de ordinais. Finalmente, o axioma da Fundação é equivalente, assumindo os demais axiomas, à afirmação de que todo conjunto pertence a algum Vα, para algum ordinal α. Assim, ZF prova que o universo da teoria dos conjuntos, denotado por V , é a união de todos os Vα, α sendo um ordinal.

A classe própria V, junto com a relação ∈, satisfaz todos os axiomas de ZFC e é assim um modelo de ZFC. Ela é um modelo pretendido de ZFC e pode-se pensar em ZFC como oferecendo uma descrição de V , uma descrição, no entanto, que é altamente incompleta, como veremos adiante.

Uma propriedade importante de V é o assim chamado Princípio de Reflexão: para cada fórmula φ(x1, ..., xn), ZFC prova que há algum Vα que a reflete, ou seja, para todo a1, ..., an ∈Vα,

φ(a1, ..., an) vale em V se e somente se φ(a1, ..., an) vale em Vα.

Assim, V não pode ser caracterizado por uma sentença, visto que qualquer sentença que é verdadeira em V tem também de ser verdadeira em algum segmento inicial Vα. Em particular, ZFC não é finitamente axiomatizável, pois de outro modo ZFC provaria que, para ilimitadamente muitos ordinais α, Vα é um modelo de ZFC, contradizendo o segundo teorema da incompletude de Gödel (vide Seção 5.2).

O Princípio de reflexão encapsula a essência da teoria ZF de conjuntos, pois, como mostrado por Levy (1960), os axiomas da Extensionalidade, Separação e Fundação, juntamente com o Princípio de Reflexão, formulado como um esquema de axiomas asseverando que toda fórmula é refletida por algum conjunto que contém todos os elementos e todos os subconjuntos dos seus elementos (note que Vα é assim), é equivaente a ZF.

5. A Teoria dos Conjuntos como Fundamento da Matemática

Todo objeto matemático pode ser encarado como um conjunto. Por exemplo, os números naturais são identificados com os ordinais finitos, portanto N = ω. O conjunto de inteiros Z pode ser definido como o conjunto de classes equivalentes de pares de números naturais sob a relação de equivalência (n, m) ≡(n′, m′) se e somente se n + m′ = m + n′. Identificando todo número natural n com a classe equivalente do par (n, 0), pode-se estender naturalmente as operações de adição e multiplicação dos números naturais a Z (para mais detalhes, vide ENDERTON, 1977, e para uma construção diferente, vide LEVY, 1979). Além disso, pode-se definir os números racionais Q como o conjunto de classes equivalentes dos pares (n, m) de inteiros, em que m̸ = 0, sob a relação de equivalência (n, m) ≡ (n′, m′) se e somente se n · m′ = m · n′. Novamente, as operações + e · em Z podem ser naturalmente estendidas a Q. Além disso, a ordenação ≤Q nos racionais é dada por: r ≤Q s se, e somente se, existe t ∈Q tal que s = r + t. Os números reais podem ser definidos como cortes de Dedekind de Q, ou seja, um número real é dado pelo par (A, B) de conjuntos não vazios disjuntos tais que A ∪B = Q, e a ≤Q b para todo a ∈A e b ∈B. Pode-se então estender novamente as operações + e · em Q, como também a ordenação ≤Q, ao conjunto dos números reais R. Vale enfatizar, que não se afirma aqui que, por exemplo, os números reais são cortes de Dedekind de racionais, visto que eles poderiam também ser definidos por sequências de Cauchy ou de modos diferentes. O que é importante, de um ponto de vista fundacional, é que a versão conjuntista de R, junto com as operações algébricas usuais, satisfazem os axiomas categóricos que os números reais satisfazem, a saber, aqueles de um campo ordenado completo. A questão metafísica sobre o que são realmente os números naturais é aqui irrelevante.

Estruturas algébricas podem ser igualmente encaradas como conjuntos, à medida que qualquer relação n-ária entre os elementos de um conjunto A pode ser encarada como um conjunto de n-uplas (a1, ..., an) de elementos de A. E qualquer função n-ária f em A, com valores em algum conjunto B, pode ser encarada como o conjunto de n+1-uplas ((a1, ..., an), b) tal que b é o valor de f em (a1, ..., am). Assim, por exemplo, um grupo é uma tripla (A, +, 0), em que A é um conjunto

não vazio, + é uma função binária em A que é associativa, 0 é um elemento de A tal que a + 0 = 0 + a = a, para todo a ∈A, e para todo a ∈A há um elemento de A, denotado por −a, tal que a+(−a) = (−a)+a = 0. Da mesma forma, um espaço topológico é um conjunto X junto com uma topologia τ, isto é, τ é um subconjunto do P(X) contendo X e ∅, e fechada sob uniões arbitrárias e interseções finitas. Qualquer objeto matemático pode sempre ser encarado como um conjunto ou como uma classe própria. As propriedades de um objeto podem ser então exprimidas na linguagem da teorias dos conjuntos. Qualquer afirmação matemática pode ser formalizada na linguagem da teoria dos conjuntos, e qualquer teorema matemático pode ser derivado, usando o cálculo da lógica de primeira ordem, a partir de axiomas de ZFC, ou de alguma extensão de ZFC. É nesse sentido que a teoria dos conjuntos fornece uma fundamentação para a matemática.

O papel fundacional da teoria dos conjuntos para a matemática, embora significativo, não é a única justificativa para o seu estudo. As ideias e técnicas desenvolvidas na teoria dos conjuntos, tais como combinatória infinita, forcing ou a teoria dos grandes cardinais, tornaram-na uma teoria matemática profunda e interessante, digna de estudo em si mesma, e com aplicações importantes em praticamente todas as áreas da matemática.

5.1. Metamatemática

O fato notável de que virtualmente toda a matemática pode ser formalizada em ZFC torna possível um estudo matemático da própria matemática. Desse modo, a qualquer questão sobre a existência de algum objeto matemático, ou a qualquer questão sobre a demonstrabilidadede uma conjectura ou hipótese, pode ser dada uma formulação matematicamente precisa. Isso torna a metamatemática possível, quer dizer, torna possível o estudo matemático da própria matemática. Portanto, a questão sobre a demonstrabilidade ou indemonstrabilidade de qualquer afirmação matemática torna-se uma questão matemática razoável. Frente a um problema ou conjectura matemática em aberto, faz sentido perguntar sobre a sua demonstrabilidade ou indemonstrabilidade no sistema formal de ZFC. Infelizmente, a resposta pode ser nem demonstrável nem indemonstrável, porque ZFC, se consistente, é incompleta.

5.2. O Fenômeno da Incompletude

O teorema da completude de Gödel para a lógica de primeira ordem implica que ZFC é consistente - isto é, nenhuma contradição pode ser aí derivada - se e somente se ZFC tem um modelo. Um modelo de ZFC é um par (M,E), em que M é um conjunto não vazio e E é uma relação binária em M tal que todos os axiomas de ZFC são verdadeiros quando interpretados em (M,E), ou seja, quando as variáveis que aparecem nos axiomas percorrem os elementos de M e ∈é interpretado como E. Desse modo, se φ é uma sentença da linguagem da teoria dos conjuntos e é possível encontrar um modelo de ZFC no qual φ é verdadeira, então a sua negação ¬φ não pode ser demonstrada em ZFC. Por essa razão, se é possível encontrar um modelo de φ e também um modelo de ¬φ, então φ não é demonstrável e nem indemonstrável em ZFC, e nesse caso diremos que φ é indecidível em, ou independente de, ZFC.

Em 1931, Gödel anunciou os seus impactantes teoremas da incompletude, que afirmam que qualquer sistema formal razoável para a matemática é necessariamente incompleto. Em particular, se ZFC é consistente, então há proposições indecidíveis em ZFC. Além disso, o segundo teorema da incompletude de Gödel implica que a sentença formal (aritmética) CON(ZFC), que afirma que ZFC é consistente, mesmo que verdadeira, não pode ser demonstrada em ZFC, assim como a sua negação não pode ser demonstrada. Portanto, CON(ZFC) é indecidível em ZFC.

Se ZFC é consistente, então não pode provar a existência de um modelo de ZFC, pois, de outro modo, ZFC provaria a sua própria consistência. Assim, uma prova de consistência ou de indecidibilidade de uma dada sentença φ é sempre uma prova de consistência relativa. Quer dizer, assume-se em primeiro lugar que ZFC é consistente e que portanto tem um modelo, e em seguida se constrói outro modelo de ZFC em que a sentença φ é verdadeira. Veremos muitos exemplos nas próximas seções.

6. A Teoria do Contínuo

Desde Cantor, até cerca de 1940, a teoria dos conjuntos se desenvolveu principalmente em torno do estudo do contínuo, isto é, da linha real R. O principal tópico era o estudo das assim chamadas “propriedades de regularidade”, como também de outras propriedades estruturais, de conjuntos simplesmente definíveis de números reais, uma área da matemática que é conhecida como Teoria Descritiva dos Conjuntos.

6.1. A Teoria Descritiva dos Conjuntos

A Teoria Descritiva dos Conjuntos é o estudo de propriedades e estruturas de conjuntos de números reais definíveis, de modo mais geral, de subconjuntos definíveis de Rn e outros Espaços Polonêses (i.e, espaços topológicos que são homeomórficos a um espaço métrico completo separável), tais como o espaço de Baire N de todas as funções f : N −→N, o espaço dos números complexos, o espaço de Hilbert e os espaços separáveis de Banach. Os conjuntos mais simples de números reais são os conjuntos abertos básicos (isto é, os intervalos abertos com extremidades racionais), e seus complementos. Os conjuntos que são obtidos em um número contável de passos começando com os conjuntos abertos básicos e então aplicando as operações de tomar o complemento e formar uma união contável de conjuntos previamente obtidos são chamados de conjuntos borelianos. Todos os conjuntos borelianos são regulares, isto é, eles gozam das propriedades de regularidade clássicas. Um exemplo de uma propriedade de regularidade é a medida de Lebesgue: um conjunto de reais é Lebesgue mensurável se difere de um conjunto boreliano por um conjunto vazio, mais especificamente, por um conjunto que pode ser coberto por conjutos de intervalos abertos básicos de comprimento total arbitrariamente pequeno. Assim, trivialmente, todo conjunto boreliano é Lebesgue mensurável, porém conjuntos mais complicados do que os conjuntos borelianos podem não o ser. Outras propriedades de regularidade clássicas são a propriedade Baire (um conjunto de reais tem a propriedade Baire se ele difere de um conjunto aberto por um conjunto escasso, isto é, por um conjunto que é uma união de conjuntos

contáveis que não são densos em quaquer intervalo), e a propriedade de conjunto perfeito (um conjunto de reais tem a propriedade de conjunto perfeito se ele é ou contável ou contém um conjunto perfeito, qual seja, um conjunto fechado não vazio sem pontos isolados). Em ZFC, pode-se provar que existem conjuntos não regulares de reais, mas o AE é necessário para essa prova (SOLOVAY, 1970).

Os conjuntos analíticos, também denotados por Σ1

1, são as imagens contínuas dos conjuntos borelianos. E os conjuntos co-analíticos, ou Π1

1, são os complementos dos conjuntos analíticos.

Começando com os conjuntos analíticos (ou com os co-analíticos) e aplicando as operações de projeção (do produto R × N a R) e complementação, obtemos os conjuntos projetivos. Os conjuntos projetivos formam uma hierarquia de complexidade crescente. Por exemplo, se A ⊆ R × N é co-analítico, então a projeção {x ∈R | ∃y ∈N((x, y) ∈A)} é um conjunto projetivo no nível seguinte de complexidade acima dos conjuntos co-analíticos. Esses conjuntos são chamados Σ1

2 e os seus complementos são chamados Π1 2. Os conjuntos projetivos surgem muito naturalmente na prática matemática, pois se constata que um conjunto A de reais é projetivo se e somente se ele é definível na estrutura:

R = (R, +, ·, Z).

Ou seja, há uma fórmula de primeira ordem φ(x, y1, ..., yn) na linguagem para a estrutura tal que para alguns r1, ..., rn ∈R,

A = {x ∈R | R |= φ(x, r1, ..., rn)}.

ZFC prova que todo conjutno analítico, e portanto todo conjunto co-analítico, é Lebesgue mensurável e tem a propriedade Baire. Ela também prova que todo conjunto analítico tem a propriedade de conjunto perfeito. Mas a propriedade de conjunto perfeito para conjuntos co-analíticos implica que o primeiro cardinal incontável, ℵ1, é um grande cardinal no universo construtível L (Seção 7), precisamente um cardinal inacessível (Seção 10), o que implica que não se pode provar em ZFC que todo conjunto co-analítico tem a propriedade de conjunto perfeito.

A teoria dos conjuntos projetivos de complexidade maior do que co-analítica é completamente subdeterminada por ZFC. Por exemplo, em L há um conjunto Σ1

2 que não é Lebesgue mensurável e não tem a propriedade Baire, ao passo que se o axioma de Martin é válido (Seção 11), todo conjunto assim tem aquelas propriedades de regularidade. No entanto, há um axioma, chamado de “Projeção de Determinação”, ou PD, que é consistente com ZFC, com referência à consistência de alguns grandes cardinais (de fato, ele se segue da existência de alguns grandes cardinais), e implica que todos os conjuntos projetivos são regulares. Além disso, PD decide essencialmente todas as questões sobre os conjuntos projetivos. Consulte o verbete Large Cardnals and Determinacy2 da SEP para mais detalhes.

6.2. Determinação

Uma propriedade de regularidade de conjuntos que inclui todas as outras propriedades de regularidade é a propriedade de ser determinado. Para simplificar, trabalhemos com o espaço de Baire N. Lembre-se de que os elementos de N são funções f : N −→N, ou seja, sequências de números naturais de comprimento ω. O espaço N é topologicamente equivalente (i.e, homeomórfico) ao conjunto de pontos irracionais de R. Portanto, visto que estamos interessados nas propriedades de regularidade de subconjuntos de R, e visto que conjuntos contáveis, como o conjunto dos racionais, são insignificantes em termos dessas propriedades, podemos muito bem trabalhar com N em vez de R.

Dado A ⊆N, o jogo associado a A, denotado por GA, tem dois jogadores, I e II, que jogam alternativamente ni ∈N: I joga n0, então II joga n1, então I joga n2, e assim por diante. Desse modo, no estágio 2k, o jogador I joga n2k e no estágio 2k + 1, o jogador II joga n2k+1. Podemos visualizar uma sequência do jogo assim:

Depois de infinitamente muitos movimentos, os dois jogadores produzem uma sequência infinita n0, n1, n2, · · · de números naturais. O jogador I ganha o

2N.T.: Disponível em: <https://plato.stanford.edu/entries/large-cardinals-determinacy/>. Acesso em: 20 jan. 2022.

I n0 n2 n4 · · · n2k · · · II n1 n3 · · · · · · n2k+1 · · ·

jogo se a sequência pertence a A. De outro modo, ganha o jogador II.

O jogo GA é determinado se há uma estratégia vencedora para um dos jogadores. Uma estratégia vencedora para um dos jogadores, digamos, para o jogador II, é uma função σ do conjunto de sequências finitas dos números naturais em N, tal que se o jogador joga de acordo com a função, isto é, se joga σ(n0, ..., n2k) no k-ésimo lance, ele sempre ganhará o jogo, não importa o que faça o outro jogador.

Dizemos que um subconjunto A de N é determinado se e somente se o jogo GA é determinado.

Pode-se provar em ZFC - e o uso de AE é necessário - que existem conjuntos não determinados. Assim, o Axioma da Determinação (AD), que afirma que todos os subconjuntos de N são determinados, é incompatível com AE. Mas Donald Martin provou, em ZFC, que todo conjunto boreliano é determinado. Além disso, ele mostrou que se existe um grande cardinal mensurável (Seção 10), então mesmo os conjuntos analíticos são determinados. O axioma da Determinação Projetiva (DP) assevera que todo conjunto projetivo é determinado. Verificou-se que DP implica que todos os conjuntos projetivos de reais são regulares, e Woodin mostrou que, em certo sentido, DP resolve essencialmente todas as questões sobre os conjuntos projetivos. Além disso, DP parece ser necessário para tanto. Outro axioma, ADL(R), assevera que AD vale em L(R), que é a menor classe transitiva que contém todos os ordinais e todos os números reais, e satisfaz os axiomas de ZF (Seção 7). Assim, ADL(R)

implica que todo conjunto que pertence a L(R) é regular. Portanto, visto que L(R) contém todos os conjuntos projetivos, ADL(R) implica DP.

6.3. A Hipótese do Contínuo

A Hipótese do Contínuo (HC), formulada por Cantor em 1878, assevera que todo conjunto infinito de números reais tem a cardinalidade de ℵ0 ou tem a mesma cardinalidade de R. Assim, HC é equivalente a 2ℵ0 = ℵ1.

Cantor provou, em 1883, que conjuntos fechado de números reais têm a propriedade de conjunto perfeito, do que se segue que todo conjunto fechado incontável de números reais tem a mesma cardinalidade de R. Assim, HC vale para conjuntos fechados. Mais de trinta anos depois, Pavel Aleksandrov estendeu o resultado para todos os conjuntos borelianos, e Mikhail Suslin, para todos os conjuntos analíticos. Portanto, todos os conjuntos analíticos satisfazem HC. No entanto, os esforços para provar que todos os conjuntos co-analíticos satisfazem HC não seriam bem sucedidos, à medida que tal coisa não é provável em ZFC.

Em 1938, Gödel provou a consistência de HC em ZFC. Assumindo que ZF é consistente, ele construiu um modelo de ZFC, conhecido como universo construtível, em que vale HC. Portanto, a prova mostra que se ZF é consistente, então ZF junto com AE e HC é consistente. Por essa razão, assumindo que ZF é consistente, o AE não pode ser refutado em ZF e a HC não pode ser refutada em ZFC.

Para o estado corrente do problema, incluindo os últimos resultados de Woodin, vide o verbete Continuum Hypothesis3 da SEP.

7. O Universo Construtível de Gödel

O universo construtível de Gödel, denotado por L, é definido por recursão transfinita nos ordinais, similarmente a V, mas, em passos sucessivos, em vez de tomar o conjunto potência de Vα para obter Vα+1, toma-se apenas aqueles subconjuntos de Lα que são definíveis em Lα, usando os elementos de Lα como parâmetros. Desse modo, sendo PDef(X) a denotação do conjunto de todos os subconjuntos de X que são definíveis na estrutura (X, ∈) por uma fórmula da linguagem da teoria dos conjuntos, e usando os elementos de X como parâmetros da definição, supomos:

• L0 = ∅ • Lα+1 = PDef(Lα) • Lλ = S α<λ Lα, sempre que λ é um ordinal limite.

3N.T.: Disponível em: <https://plato.stanford.edu/entries/continuum-hypothesis/>. Acesso em 20 jan. 2022.

Então L é a união de todo Lα, sendo α um ordinal, isto é, L = S

α∈ON Lα. Gödel mostrou que L satisfaz todos os axiomas de ZFC e também a HC. De fato, ele satisfaz a Hipótese Generalizada do Contínuo (HGC), qual seja, 2ℵα = ℵα+1, para todo ordinal α.

A afirmação de que V = L, chamada de Axioma da Construtibilidade, assevera que todo conjunto pertence a L. Ela vale em L, por isso é consistente com ZFC, e implica tanto AE quanto HGC.

A classe própria L, junto com a relação ∈restrita a L, é um modelo interno de ZFC, ou seja, é uma classe transitiva (isto é, contém todos os elementos de seus elementos) que contém todos os ordinais e satisfaz todos os axiomas de ZFC. Ela é de fato o menor modelo interno de ZFC, à medida que está contida em todos os outros modelos.

De modo mais geral, dado algum conjunto A, pode-se construir o menor modelo transitivo de ZF que contenha A e todos os ordinais de maneira similar a L, mas então começando com o fechamento transitivo de {A}, isto é, o menor conjunto transitivo que contém A, em vez de ∅. O modelo resultante, L(A), não precisa ser, no entanto, um modelo do AE. Um modelo desses muito importante é L(R), o menor modelo transitivo de ZF que contém todos os ordinais e todos os números reais.

A teoria dos conjujntos construtíveis deve muito ao trabalho de Ronald Jansen. Ele desenvolveu a teoria da estrutura fina de L e isolou alguns princípios combinatórios, tais como o diamante (♢) e o quadrado (□), que podem ser usados para realizar construções complicadas de objetos matemáticos incontáveis. A teoria das estruturas finas tem também um papel importante na análise de modelos maiores similares a L, tais como L(R) ou os modelos internos para grandes cardinais (Seção 10.1).

8. Forcing

Em 1963, vinte e cinco anos depois da prova de Gödel da consistência de HC e do AE, relativa à consistência de ZF, Paul Cohen (1966) provou a consistência da negação da HC, e também da negação do AE, relativa à consistência de ZF. Assim, se ZF é consistente, então HC é indecidível em ZFC, e o AE é indecidível em

ZF. Para chegar a isso, Cohen criou uma técnica nova e extremamente poderosa, chamada de forcing, para expandir modelos transitivos contáveis de ZF.

Visto que o axioma V = L implica AE e HC, qualquer modelo da negação de AE ou de HC tem de violar V = L. Desse modo, ilustremos a ideia de forcing no caso da construção de um modelo para a negação de V = L. Começamos com um modelo transitivo M de ZFC, que podemos assumir, sem perda de generalidade, como sendo um modelo de V = L. Para violar V = L, temos de expandir M acrescentando um novo conjunto r tal que, no modelo expandido, r será não construtível. Visto que todos os conjuntos herediatariamente finitos são construtíveis, visamos acrescentar um conjunto infinito de números naturais. O primeiro problema que encontramos é que M pode já conter todos os subconjuntos de ω. Felizmente, pelo teorema de Löwenheim-Skolem para a lógica de primeira ordem, M tem um submodelo elementar contável N. Desse modo, visto que estamos interessados apenas nas afirmações que valem em M e não no próprio modelo M, podemos também trabalhar com N em vez de M, e assim podemos assumir que o próprio M é contável. Portanto, visto que P(ω) é incontável, há muitos subconjuntos de ω que não pertencem a M. A razão é que r pode codificar um bocado de informação, de tal forma que quando acrescentado a M, M não é mais um modelo de ZFC ou é ainda um modelo de V = L. Para evitar isso, temos de selecionar r com muito cuidado. A ideia é selecionar r genérico em relação a M, querendo dizer com isso que r será construído a partir de suas aproximações finitas de tal modo que ele não tenha qualquer propriedade que seja definível em M e possa ser evitada. Por exemplo, encarando r como uma sequência infinita de números naturais em ordem crescente, a propriedade de r de só conter finitamente muitos números pares pode ser evitada, porque dada qualquer aproximação finita de r, isto é, qualquer sequência crescente finita de números naturais, pode-se sempre estendê-la pelo acréscimo de mais números pares, de tal modo que no final da construção r conterá infinitamente muitos números pares; enquanto a propriedade de conter o número 7 não pode ser evitada, porque quando uma aproximação finita de r contiver o número 7, então ele permanecerá aí não importa como a construção de r siga adiante. Visto que M é contável, existe um tal r genérico. Assim, o modelo expandido M[r], que inclui M e contém o novo conjunto r, é

chamado de extensão genérica de M. Visto que assumimos que M é um modelo transtivo de V = L, o modelo M[r] é exatamente Lα(r), em que α é o supremo dos ordinais de M. Assim, pode-se mostrar, usando a relação de forcing entre aproximações finitas de r e fórmulas na linguagem da teoria dos conjuntos expandida com os assim chamados nomes para conjuntos na extensão genérica, que M[r] é um modelo de ZFC e r não é construtível em M[r], portanto o axioma da construtibilidade V = L falha.

De modo geral, uma extensão forcing de um modelo M é obtida pelo acréscimo a M de um subconjunto genérico G de algum conjunto parcialmente ordenado P que pertence a M. No exemplo acima, P seria o conjunto de todas as sequência crescentes finitas dos números naturais, vistas como aproximações finitas da sequência infinita r, ordenadas por ⊆; e G seria o conjunto de todos os segmentos iniciais finitos de r.

No caso da prova de consistência da negação de HC, começamos com o modelo M e acrescentamos ℵ2 novos subconjuntos de ω, de tal modo que na extensão genérica a HC falha. Nesse caso, precisamos usar uma ordenação parcial apropriada P de tal modo que ℵ2 de M não seja colapsado, isto é, seja o mesmo que ℵ2 da extensão genérica, e assim a extensão genérica M[G] satisfará a sentença que afirma que há ℵ2 números reais.

8.1. Outras Aplicações de Forcing

Além da HC, muitas outras conjecturas e problemas matemáticos sobre o contínuo, e outros objetos matemáticos infinitos, mostraram-se indecidíveis em ZFC usando-se a técnica de forcing.

Um importante exemplo é a Hipótese de Suslin (HS). Cantor mostrou que todo conjunto linearmente ordenado S sem extremidades que seja denso (isto é, entre dois elementos diferentes de S há outro elemento), completo (isto é, todo subconjunto de S que é limitado superiormente tem um supremo), e com um subconjunto denso contável é isomórfico à reta real. Suslin conjecturou que isso é verdadeiro ainda se a exigência de conter um subconjunto denso contável para ser ccc for relaxada, isto é, toda coleção de intervalos pares disjuntos é contável. No início da década de 1970, Thomas Jech produziu um contraexemplo

consistente usando forcing, e Ronald Jensen mostrou que um contraexemplo existe em L. Na mesma época, Robert Solovay e Stanley Tennenbaum (1971) desenvolveram e usaram pela primeira vez a técnica iterada de forcing para produzir um modelo em que vale HS, assim mostrando a sua independência de ZFC. A fim de tornar seguro que HS vale na extensão genérica, precisa-se destruir todos os contraexemplos, mas ao destruir um contraexemplo particular pode-se inadvertidamente criar novos contraexemplos, e assim precisa-se de aplicar forcing mais uma vez e assim sucessivamente; de fato, precisa-se seguir adiante ao menos ω2 vezes. Essa é a razão por que uma iteração de forcing é requerida.

Entre os problemas matemáticos famosos que se mostraram indecidíveis em ZFC graças à técnica de forcing, especialmente pelo uso da iteração de forcing, algumas vezes combinada com os grandes cardinais, podemos mencionar o Problema da Medida e a Conjectura de Borel na teoria da medida, a Conjectura de Kaplansky sobre as álgebras de Banach e o Problema de Whitehead na teoria dos grupos.

9. A Busca por Novos Axiomas

Como resultado de 50 anos de desenvolvimento da técnica de forcing e da sua aplicação a muitos problemas em aberto na matemática, há agora literalmente milhares de questões, praticamente em todas as áreas da matemática, que se mostraram independentes de ZFC. Entre elas estão incluídas quase todas as questões sobre a estrutura dos conjuntos incontáveis. Pode-se dizer que o fenômeno da indecidibilidade é impregnante, ao ponto da investigação do incontável ter se tornado quase impossível apenas em ZFC (no entanto, para exceções notáveis, vide SHELAH, 1994).

Isso levanta a questão sobre o valor de verdade das afirmações que são indecidíveis por ZFC. Devemos nos contentar com a ideia de que elas são indecidíveis? Afinal, faz sentido perguntar sobre o valor de verdade dessas afirmações? Há muitas reações possíveis a tal questão. Uma é a posição cética: as afirmações que são indecidíveis em ZFC não têm uma resposta definida; e elas podem mesmo ser inerentemente vagas. Outra, a resposta comum entre os

matemáticos, é a posição de Gödel: a indecidibilidade só mostra que o sistema ZFC é muito fraco para responder a essas questões e, portanto, deve-se buscar novos axiomas que, uma vez acrescentados a ZFC, poderiam respondê-las. A busca por novos axiomas é conhecida como Programa de Gödel. Para uma discussão filosófica minuciosa desse programa, vide HAUSER, 2006, e para considerações filosóficas sobre a justificação de novos axiomas para a teoria dos conjuntos, vide o verbete Large Cardinal and Determinacy4 da SEP.

Um tema central da teoria dos conjuntos é assim a busca e classificação de novos axiomas. Esses axiomas caem atualmente em dois grandes tipos: os axiomas dos grandes cardinais e os axiomas de forcing.

10. Grandes Cardinais

Em ZFC não se pode provar que existe um cardinal limite regular κ, pois se κ é um tal cardinal, então Lκ é um modelo de ZFC, e assim ZFC provaria a sua própria consistência, contradizendo o segundo teorema da incompletude de Gödel. Desse modo, a existência de um cardinal limite regular tem de ser postulada como um novo axioma. Esse cardinal é chamado de fracamente inacessível. Se, além disso, κ é um limite forte, isto é, 2λ < κ, para todo cardinal λ < κ, então κ é chamado de fortemente inacessível. Um cardinal κ é fortemente inacessível se e somente se ele é regular e Vκ é um modelo de ZFC. Se HGC vale, então todo cardinal fracamente inacessível é fortemente inacessível.

Grandes cardinais são cardinais incontáveis satisfazendo algumas propriedades que os tornam muito grandes; a existência desses cardinais não pode ser provada em ZFC. O primeiro cardinal fracamente inacessível é exatamente o menor de todos os grandes cardinais. Além dos cardinais inacessíveis há uma variedade rica e complexa de grandes cardinais, que formam uma hierarquia em termos de força de consistência, e em muitos casos também em termos de implicações óbvias. Para mais detalhes, vide o verbete

4N.T.: Disponível em: <https://plato.stanford.edu/entries/large-cardinals-determinacy/>. Acesso em 20 jan. 2022

Independence and Large Cardinals5da SEP.

Para formular a próxima noção de grande cardinal mais forte, vamos dizer que um subconjunto C de um cardinal infinito κ é fechado se todo limite de elementos de C está também em C; e é ilimitado se para todo α < κ existe β ∈C maior do que α. Por exemplo, o conjunto de ordinais limite menores que κ é fechado e ilimitado. Assim, um subconjunto S de κ é chamado de estacionário se intersecta todo conjunto fechado ilimitado de κ. Se κ é regular e incontável, então o conjunto de todos os ordinais menores do que κ de cofinalidade ω é um exemplo de conjunto estacionário. Desse modo, o primeiro cardinal Mahlo é muito maior que o primeiro cardinal fortemente inacessível, à medida que há muitos κ cardinais fortemente inacessíveis menores que κ.

Noções de grandes cardinais mais fortes surgem de considerações sobre as propriedades fortes de reflexão. Relembre que o Princípio de Reflexão (Seção 4), que é provável em ZFC, assevera que toda sentença verdadeira (isto é, toda sentença que vale em V) é verdadeira em alguma Vα. Uma fortificação desse princípio para sentenças de segunda ordem gera grandes cardinais. Por exemplo, κ é fortemente inacessível se e somente se toda sentença Σ1

1 (isto é, uma sentença existêncial de segunda ordem na linguagem da teoria dos conjuntos com um símbolo de predicado adicional) verdadeira em alguma estrutura da forma (Vκ, ∈, A), em que A ⊆Vκ, é verdadeira em alguma (Vα, ∈, A ∩Vα), com α < κ. O mesmo tipo de raciocínio, mas agora para sentenças Π1

1 (isto é, sentenças universais de segunda ordem), gera uma propriedade de κ de grande cardinal mais forte, chamada de compacidade fraca. Todo cardinal κ fracamente compacto é Mahlo, e o conjunto de cardinais Mahlo menores do que κ é estacionário. Ao permitir a reflexão para sentenças mais complexas de segunda ordem, ou mesmo de ordens superiores, obtemos noções de grande cardinal mais forte do que a compacidade fraca.

O mais famoso grande cardinal, chamado de mensurável, foi descoberto por Stanislaw Ulam em 1930 como um resultado da sua solução do Problema da Medida. Uma medida de dois valores, ou ultrafiltro, em um cardinal κ é um subconjunto U do P(κ) que tem as seguintes propriedades: (i) a

5N.T.: Disponível em: <https://plato.stanford.edu/entries/independence-large-cardinals/>. Acesso em 20 jan. 2022.

interseção de quaisquer dois elementos de U está em U; (ii) se X ∈U e Y é um subconjunto de κ tal que X ⊆Y , então Y ∈U; e (iii) para todo X ⊆κ, ou X ∈U ou κ −X ∈U, mas não ambos. Uma medida U é chamada de κ-completa se toda interseção de menos que κ elementos de U está também em U. Uma medida é chamada de não principal se não há α < κ que pertence a todos os elementos de U. Um cardinal κ é chamado de mensurável se existe uma medida de κ que é κ-completa e não principal.

Cardinais mensuráveis podem ser caracterizados por imersões elementares do universo V em alguma classe transtiva M. Que uma tal imersão j : V −→M seja elementar significa que j preserva a verdade, ou seja, para toda fórmula φ(x1, ..., xn) da linguagem da teoria dos conjuntos, e todo a1, ..., an, a sentença φ(a1, ..., an) vale em V se e somente se φ(j(a1)..., j(an)) vale em M. Constatou-se que um cardinal κ é mensurável se e somente se existe uma imersão elementar j : V −→M, com M transitivo, de tal modo que κ é o primeiro ordinal movido por j, isto é, o primeiro ordinal tal que j(κ)̸ = κ. Dizemos que κ é o ponto crítico de j, e escrevemos crit(j) = κ. A imersão j é definível de uma medida não principal κ-completa, usando a assim chamada construção ultrapower. Contrariamente, se j : V −→M é uma imersão elementar, com M transitivo e κ = crit(j), então o conjunto U = {X ⊆κ | κ ∈j(X)} é um ultrafiltro não principal κ-completo de κ. Uma medida U obtida desse modo a partir de j é chamada normal.

Todo cardinal mensurável κ é fracamente compacto, e há muitos cardinais fracamente compactos menores que κ. De fato, abaixo de κ há muitos cardinais que são totalmente indescritíveis, isto é, eles refletem todas as sentenças, de qualquer complexidade, e em qualquer linguagem de ordem superior.

Se κ é mensurável e j : V −→M é dado pela construção ultrapower, então Vκ ⊆M, e toda sequência de comprimento menor ou igual a κ de elementos de M pertence a M. Assim, M é bastante similar a V, mas não pode ser o próprio V. De fato, um famoso teorema de Kenneth Kunen mostra que não pode haver qualquer imersão elementar j : V −→V , outra que uma imersão trivial, isto é, a identidade. Todas as provas conhecidas desse resultado usam o Axioma da Escolha e é uma questão excepcionalmente importante se o axioma é mesmo necessário. O Teorema de Kunen abre a porta para formular noções de grande

cardinal mais fortes que a mensurabilidade por meio da exigência de que M seja mais próximo de V.

Por exemplo, κ é chamado de forte se para todo ordinal α existe uma imersão elementar j : V −→M, para algum M transitivo, tal que κ = crit(j) e Vα ⊆M.

Outra noção de grande cardinal importante, e muito mais forte, é a supercompactação. Um cardinal κ é supercompacto se para todo α existe uma imersão elementar: j = V −→M, com M transitivo e ponto crítico κ, de tal modo que j(κ) > α e toda sequência de elementos de M de comprimento α pertence a M.

Os cardinais de Woodin ficam entre os fortes e os supercompactos. Todo cardinal supercompacto é Woodin, e se δ é Woodin, então Vδ é um modelo de ZFC em que há uma classe própria de cardinais fortes. Assim, enquanto um cardinal Woodin δ não precisa ser ele mesmo muito forte - o primeiro não é nem mesmo compacto -, ele implica a existência de muitos grandes cardinais em Vδ.

Além dos cardinais supercompactos, temos os cardinais extensíveis, os enormes, os superenormes, etc.

O teorema de Kunen sobre a inexistência de uma imersão elementar não trivial j : V −→V realmente mostra que não pode haver uma imersão elementar j : Vλ+2 −→Vλ+2 diferente da identidade, para qualquer λ.

As noções de grandes cardinais mais fortes que não se sabe serem inconsistentes, com referência a ZFC, são as seguintes:

• Existe uma imersão elementar j : Vλ+1 −→Vλ+1 diferente da identidade. • Existe uma imersão elementar L(Vλ+1) −→L(Vλ+1) diferente da identidade.

Os grandes cardinais formam uma hierarquia de crescente força de consistência. De fato, eles são o ponto de partida da hierarquia de interpretabilidade de teorias matemáticas. Para mais detalhes, vide o verbete Independence and Large Cardinals6 da SEP. Dada qualquer sentença φ, ocorre exatamente uma de três possibilidades sobre a teoria ZFC mais φ:

6N.T.: Disponível em: <https://plato.stanford.edu/entries/independence-large-cardinals/>. Acesso em 20 jan. 2022.

• ZFC mais φ é inconsistente. • ZFC mais φ é equiconsistente com ZFC. • ZFC mais φ é equiconsistente com ZFC mais a existência de algum grande cardinal.

Portanto, grandes cardinais podem ser usados para provar que uma dada sentença φ não implica outra sentença ψ, com referência a ZFC, mostrando que ZFC mais ψ implica a consistência de algum grande cardinal, enquanto ZFC mais φ é consistente com a suposição da existência de um grande cardinal menor, ou só com a suposição da consistência de ZFC. Em outros termos, ψ tem uma consistência maior do que φ, com referência a ZFC. Assim, pelo segundo teorema da incompletude de Gödel, ZFC mais φ não pode provar ψ, assumindo que ZFC mais φ é consistente.

Como já foi observado, não se pode provar em ZFC que grandes cardinais existem. Mas tudo indica que a existência desses cardinais não só não pode ser refutada, mas na verdade a suposição da existência desses cardinais é um axioma muito razoável da teoria dos conjuntos. A princípio, há muita evidência para as suas consistências, especialmente para aqueles grandes cardinais para os quais é possível construir um modelo interno.

10.1. Modelos Internos dos Grandes Cardinais

Um modelo interno de ZFC é uma classe própria transitiva que contém todos os ordinais e satisfaz todos os axiomas de ZFC. Assim, L é o menor modelo interno, enquanto V é o maior. Alguns grandes cardinais, como o inacessível, Mahlo, ou fracamente compacto, podem existir em L. Quer dizer, se κ tem um dessas propriedades de grandes cardinais, então também tem a propriedade em L. Mas alguns grandes cardinais não podem existir em L. De fato, Scott (1961) mostrou que, se existe um cardinal mensurável κ em L, então V̸ = L. É importante notar que κ pertence a L, visto que L contém todos os ordinais, mas ele não é mensurável em L, porque uma medida não principal κ-completa de κ não pode aí existir.

Se κ é um cardinal mensurável, então é possível construir um modelo como de L em que κ é mensurável assumindo uma medida não principal

κ-completa e normal U de κ, e procedendo como na definição de L, mas agora mostrando U como um predicado adicional. O modelo resultante, chamado de L[U], é um modelo interno de ZFC no qual κ é mensurável, e de fato κ é o único cardinal mensurável. O modelo é canônico, no sentido de que qualquer outra medida normal atestando a mensurabilidade de κ produziria o mesmo modelo, e tem muitas das propriedade de L. Por exemplo, ele tem uma boa ordenação projetiva dos reais, e satisfaz HGC.

Construindo modelos similares como de L para grandes cardinais, como o forte, ou de Woodin, é bem mais difícil. Tais modelos são da forma L[E], em que E é uma sequência de extensores, cada extensor sendo um sistema de medidas, que codifica as imersões elementares relevantes.

O maior modelo interno como L para grandes cardinais que se obteve até agora pode conter os limites de Woodin de cardinais de Woodin (NEEMAN, 2002). No entanto, construir um modelo como L para um cardinal supercompacto é ainda um desafio. A barreira supercompacta parece ser crucial, pois Woodin mostrou que para um tipo de modelo interno como L para um cardinal supercompacto, que ele chama de Ultimate-L, todos os cardinais mais fortes que podem existir em V, como extensível, enorme, I1, etc., também existiriam no modelo. A construção do Ultimate-L é ainda incompleta, e não é claro ainda que ela ocorrerá, pois ela se baseia sobre algumas hipóteses técnicas que precisam de ser confirmadas.

10.2. Consequências de Grandes Cardinais

A existência de grandes cardinais tem consequências dramáticas, mesmo para os pequenos conjuntos definíveis de modo simples, como os conjuntos projetivos de números reais. Por exemplo, Solovay (1970) provou, assumindo que existe um cardinal mensurável, que todos os conjuntos Σ1

2 de reais são Legesgue mensuráveis e têm a propriedade Baire, o que não pode ser provado em ZFC apenas. Shelah e Woodin (1990) mostraram que a existência de uma classe própria de cardinais de Woodin implica que a teoria de L(R), mesmo com números reais como parâmetros, não pode ser alterada por forcing, o que implica que todos os conjuntos de números reais que pertencem a L(R) são regulares. Além disso, sob a hipótese mais fraca de grandes cardinais,

particularmente a existência de infinitamente muitos cardinais de Woodin, Martin e Steel (1989) provaram que todo conjunto projetivo de números reais é determinada, isto é, vale o exioma de DP, e por isso todos os conjuntos projetivos são regulares. Além disso, Woodin mostrou que a existência de infinitamente muitos cardinais de Woodin, mais o cardinal mensurável acima de todos eles, implica que todo conjunto de reais em L(R) é determinado, isto é, vale o axioma ADL(R), por isso todos os conjuntos de números reais que pertencem a L(R), e, portanto, todos os conjuntos projetivos, são regulares. Woodin mostrou, também, que os cardinais de Woodin oferecem as pressuposições ideais dos grandes cardinais provando que as duas seguintes afirmações:

1 Há infinitamente muitos cardinais de Woodin. 2 ADL(R).

são equiconsistentes, isto é, ZFC mais 1 é consistente se e somente se ZFC mais 2 é consistente. Para mais detalhes e resultados relacionados, vide o verbete Large Cardinals and Determinacy7 da SEP.

Outra área em que os grandes cardinais desempenham um papel importante é a exponenciação de cardinais singulares. A Hipótese do Cardinal Singular (HCS) completamente determina o comportamento da exponenciação para cardinais singulares, com referência à exponenciação para cardinais regulares. HCS se segue de HGC e, portanto, vale em L. Uma consequência de HCS é que, se 2ℵn < ℵω, para todo n finito, então 2ℵω = ℵω+1. Portanto, se a HCS vale para cardinais menores do que ℵω, então também vale para ℵω. HCS vale acima do primeiro cardinal supercompacto (Solovay), mas Magiro (1977) mostrou que, surpreendentemente, assumindo a existência de grandes cardinais, é possível construir um modelo de ZFC que em que HGC primeiramente falha em ℵω e, por isso, HCS também falha. Grandes cardinais mais fortes que mensuráveis são realmente necessários para tanto. Contrariamente, no entanto, ZFC sozinha é suficiente para provar que se HCS vale para todos os cardinais menores que ℵω1, então também vale para ℵω1. Além disso, se a HCS vale para todos os cardinais singulares de cofinalidade contável, então vale para todos os

7N.T.: Disponível em: <https://plato.stanford.edu/entries/large-cardinals-determinacy/>. Acesso em: 20 jan. 2022

cardinais singulares (Silver).

11. Axiomas de Forcing

Os axiomas de forcing são axiomas da teorias dos conjuntos que asseveram que acertas afirmações existenciais são absolutas entre o universo V de todos os conjuntos e as suas extensões forcing (ideais), ou seja, algumas afirmações existenciais que valem em algumas extensões forcing de V são já verdadeiras em V. O primeiro axioma de forcing foi formulado por Donald Martin, estimulado pela prova de Solovay-Tennenbaum da consistência da Hipótese de Suslim, e é bem conhecido como Axioma de Martin (AM). Antes de apresentá-lo, notemos que uma ordem parcial é um conjunto não vazio P junto com uma relação binária ≤em P que é reflexiva e transitiva. Dois elementos, p e q, de P são chamados de compatíveis se existe um r ∈P tal que r ≤p e r ≤q. Uma anti-cadeia de P é um subconjunto de P cujos elementos são pareadamente incompatíveis. Uma ordem parcial P é chamada de ccc se toda anti-cadeia de P é contável. Um subconjunto não vazio G de P é chamado de filtro se (i) todo pareamento de elementos de G são compatíveis, e (ii) se p ∈G e p ≤q, então também q ∈G. Finalmente, um subconjunto D de P é chamado de denso se para todo p ∈P existe q ∈D tal que q ≤p.

AM assevera o seguinte:

Para toda ordem parcial ccc P e todo conjunto {Dα | α < ω1} de subconjuntos densos de P, existe um filtro G ⊆P que é genérico para o conjunto, ou seja, G ∩Dα̸ = ∅, para todo α < ω1.

Martin e Solovay (1970) provaram que AM é consistente com ZFC usando a iteração de forcing com a propriedade ccc. À primeira vista, AM pode não parecer um axioma, ou seja, uma asserção óbvia, ou ao menos uma asserção razoável, sobre conjuntos, mas sim uma afirmação técnica sobre as ordens parciais ccc. No entanto, ele parece mais natural quando exprimido em termos topológicos, pois é simplesmente uma generalização do bem conhecido Teorema da Categoria de Baire, que afirma que em cada espaço topológico compacto Hausdorff a interação de contavelmente muitos conjuntos abertos densos é não vazia. De

fato, AM é equivalente a:

Em todo espaço topológico ccc Hausdorf compacto, a interseção de ℵ1- muitos conjuntos abertos densos é não vazia.

AM tem muitas formulações diferentes equivalentes e tem sido usado com muito sucesso para decidir um grande números de problemas em aberto em outras áreas da matemática. Por exemplo, ele implica a Hipótese de Suslin e que todo conjunto de reais Σ1

2 é Leguesgue mensurável e tem a propriedade Baire. Ele também implica a negação da HC e que 2ℵ0 é um cardinal regular, mas não decide qual cardinal. Para muitas outras consequências de AM e outras formulações equivalentes, vide FREMLIN, 1984. A despeito disso, o status de AM como axioma da teoria dos conjuntos é ainda incerto. Talvez a formulação mais natural de AM, de um ponto de vista fundacional, é em termos de reflexão. Escrevendo Hec para o conjunto de conjuntos hereditariamente contáveis (isto é, conjuntos contáveis cujos elementos são contáveis, os elementos dos quais são também contáveis e assim por diante), AM é equivalente a:

Para toda ordem parcial ccc P, se uma afirmação existencial sobre Hec vale em uma extensão genérica (ideal) de V obtida por forcing com P, então a afirmação é verdadeira, ou seja, ela vale em V. Em outros termos, se um conjunto tendo uma propriedade que depende somente dos conjuntos em Hec existe um alguma extensão genérica (ideal) de V obtida por forcing com uma ordem parcial ccc, então um conjunto com tal propriedade já existe em V.

A noção de uma extensão genérica ideal de V pode ser tornada precisa em termos dos assim chamados modelos Boole-valorados, que fornece uma versão alternativa de forcing.

Axiomas de forcing mais fortes foram introduzidos na década de 1980, como o Axioma de Forcing Apropriado (AFA) de J. Baumgartner, e o mais forte Máximo de Martin (MM) de Foreman, Magidor e Shelah (1988), que é o axioma de forcing mais forte possível. Tanto AFA quanto MM são consistentes reletivamente à existência de um cardinal supercompacto. AFA assevera o mesmo que AM, mas para ordens parciais que têm uma propriedade mais fraca do que ccc, chamada de

adequatibilidade, introduzida por Shelah. E MM assevera o mesmo para a classe ampla de ordens parciais que, quando forcing é aplicadas a elas, os subconjuntos estacionários de ω1 não são destruídos.

Axiomas de forcing fortes, como AFA e MM, implicam que todos os conjuntos projetivos de reais são determinados (DP), e têm muitas outras consequências fortes em combinatória infinita. Notavelmente, eles implicam que a cardinalidade do contínuo é ℵ2.

Bibliografia

BAGARIA, J. “Set Theory”, in: The Princeton Companion to Mathematics,

editor Timothy GOWERS; editores associados June BARROW-GREEN e Imre LEADER. Princeton: Princeton University Press, 2008. COHEN, P.J. Set Theory and the Continuum Hypothesis, Nova York: W. A.

Benjamin, Inc. 1966. ENDERTON, H.B. Elements of Set Theory, Nova York: Academic Press, 1977. FERREIRÓS, J. Labyrinth of Thought: A History of Set Theory and its Role in

Modern Mathematics, 2ª Edição Revisada, Basel: Birkhäuser, 2007. FOREMAN, M., M. MAGIDOR, e S. SHELAH “Martin’s maximum, saturated ideals and non-regular ultrafilters”, Parte I, Annals of Mathematics, 127: 1–47,1988. FREMLIN, D.H. “Consequences of Martin’s Axiom”, Cambridge tracts in Mathematics 84. Cambridge: Cambridge University Press, 1984. GÖDEL, K. 1931, “Über formal unentscheidbare Sätze der Principia Mathematica

und verwandter Systeme I,” Monatshefte für Mathematik Physik, 38: 173– 198, 1931. GÖDEL, K. “The consistency of the axiom of choice and of the generalized

continuum hypothesis”, Proceedings of the National Academy of Sciences, U.S.A. 24: 556–557, 1938. GÖDEL, K. Collected Works I. Publications 1929–1936, S. FEFERMAN et al.

(eds.), Oxford: Oxford University Press, 1986. HAUSER, K. “Gödel’s program revisited, Part I: The turn to phenomenology”,

Bulletin of Symbolic Logic, 12(4): 529–590, 2006.

JECH, T. Set theory, 3ª Edição, Nova York: Springer, 2003. JENSEN, R.B. “The fine structure of the constructible hierarchy”, Annals of

Mathematical Logic, 4(3): 229–308, 1972. KANAMORI, A. The Higher Infinite, 2ª Edição, Springer Monographs in

Mathematics, Nova York: Springer, 2003. KECHRIS, A.S. Classical Descriptive Set Theory, Graduate Texts in Mathematics,

Nova York: Springer Verlag, 1995. KUNEN, K. Set Theory, An Introduction to Independence Proofs, Amsterdam:

North-Holland, 1980. LEVY, A. “Axiom schemata of strong infinity in axiomatic set theory”, Pacific

Journal of Mathematics, 10: 223–238, 1960. LEVY, A. Basic Set Theory, Nova York: Springer, 1979. MAGIDOR, M. “On the singular cardinals problem, II”, Annals of Mathematics,

106: 514–547, 1977. MARTIN, D.A. e R. SOLOVAY “Internal Cohen Extensions”, Annals of Mathematical Logic, 2: 143–178, 1970. MARTIN, D.A. e J.R. STEEL “A proof of projective determinacy”, Journal of the

American Mathematical Society, 2(1): 71–125, 1989. MATHIS, A.R.D. “Slim models of Zermelo Set Theory”, Journal of Symbolic

Logic, 66: 487–496, 2001. NEEMAN, I. “Inner models in the region of a Woodin limit of Woodin cardinals”,

Annals of Pure and Applied Logic, 116: 67–155, 2002. SCOTT, D. “Measurable cardinals and constructible sets”, Bulletin de l’Académie Polonaise des Sciences. Série des Sciences Mathématiques, Astronomiques et Physiques, 9: 521–524, 1961. SHELAH, S. “Cardinal Arithmetic”, Oxford Logic Guides, 29, Nova York: The

Clarendon Press, Oxford University Press, 1994. SHELAH, S. Proper and improper forcing, 2ª Edição, Nova York: Springer-Verlag, 1998. SHELAH, S. e W.H. WOODIN , “Large cardinals imply that every reasonably

definable set of reals is Lebesgue measurable”, Israel Journal of Mathematics, 70(3): 381–394, 1990. SOLOVAY, R. “A model of set theory in which every set of reals is Lebesgue

measurable”, Annals of Mathematics, 92: 1–56, 1970. SOLOVAY, R. e S. TENNENBAUM “Iterated Cohen extensions and Souslin’s

problem”, Annals of Mathematics (2), 94: 201–245, 1971. TODORCEVIC, S. “Partition Problems in Topology”, Contemporary Mathematics, Volume 84. American Mathematical Society, 1989. ULAM, S. “Zur Masstheorie in der allgemeinen Mengenlehre”, Fundamenta

Mathematicae, 16: 140 – 150, 1930. WOODIN, W.H. The Axiom of Determinacy, Forcing Axioms, and the

Nonstationary Ideal, De Gruyter Series in Logic and Its Applications 1, Berlin-Nova York: Walter de Gruyter, 1999. WOODIN, W.H. 2001, “The Continuum Hypothesis, Part I”, Notices of the AMS,

48(6): 567–576, e “The Continuum Hypothesis, Part II”, Notices of the AMS 48(7): 681–690, 2001. ZEMAN, M. “Inner Models and Large Cardinals”, De Gruyter Series in Logic and

Its Applications 5, Berlin-Nova York: Walter de Gruyter, 2001. ZERMELO, E. “Untersuchungen über die Grundlagen der Mengenlehre, I”,

Mathematische Annalen 65: 261–281, 1908. Publicado em Zermelo 2010: 189–228, com introdução de Ulrich Felgner (2010).

Complemento 1 - A Teoria Básica

dos Conjuntos*

Autoria: Joan Bagaria Tradução: Sérgio R. N. Miranda Revisão: Guilherme A. Cardoso

Conjuntos são coleções bem definidas que são completamente caracterizadas por seus elementos. Assim, dois conjuntos são iguais se e somente se eles têm exatamente os mesmos elementos. A relação básica na teoria dos conjuntos é a de pertinência ou pertencimento. Escrevemos a ∈A para indicar que o objeto a é um elemento ou um membro do conjunto A. Também dizemos que a pertence a A. Assim, um conjunto A é igual ao conjunto

*BAGARIA, J. ”Set Theory”, In: ZALTA, E. N. (ed.) The Stanford Encyclopedia of Philosophy, Winter 2021 Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em <https://plato.stanford.edu/archives/win2021/entries/set-theory/basic-set-theory.html>. Acesso em 20 jan. 2022

The following is the translation of the supplement to Set Theory by Joan Bagaria in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/set-theory/basic-set-theory.html>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry. Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

B se e somente se para todo a, a ∈A se e somente se a ∈B. Em particular, há só um conjunto que não tem elementos. Essa conjunto é chamado, obviamente, de conjunto vazio, e é representado pelo símbolo ∅.

Dizemos que A é um subconjunto de B, escrito A ⊆B, se e somente se todo elemento de A é também um elemento de B. Assim, A = B se e somente se A ⊆B e B ⊆A. Note que ∅⊆A, para qualquer A.

Dados os conjuntos A e B, pode-se realizar algumas operações básicas com eles gerando os seguintes conjuntos:

• O conjunto A ∪B, chamado de união de A e B, cujos elementos são os elementos de A e os elementos de B. • O conjunto A ∩B, chamado de interseção de A e B, cujos elementos são os elementos comuns a A e a B. • O conjunto A −B, chamado de diferença de A e B, cujos elementos são todos os elementos de A que não são membros de B.

É rotina checar que essas operações satisfazem as seguintes propriedades:

• Associatividade A ∪(B ∪C) = (A ∪B) ∪C A ∩(B ∩C) = (A ∩B) ∩C • Comutatividade A ∪B = B ∪A A ∩B = B ∩A • Distributividade A ∪(B ∩C) = (A ∪B) ∩(A ∪C) A ∩(B ∪C) = (A ∩B) ∪(A ∩C) • Idempotência A ∪A = A A ∩A = A A ∪∅= A A ∩∅= ∅ A −A = ∅ • Se A ⊆B, então A ∪B = A ∪(B −A) = B

A ∩B = A

Dado um objeto a, podemos formar o conjunto que tem a como o seu único elemento. Esse conjunto é denotado por {a}. De modo mais geral, dados a, b, c, ..., podemos formar o conjunto que tem a, b, c, ... como seus elementos, que denotamos por {a, b, c, ...}. Podemos realmente anotar todos os elementos do conjunto quando eles não são em grande número. No caso de conjuntos infinitos, isso claramente não é possível.

Se a = b, então {a, b} = {a}. Além disso, para qualquer a e b, o par {a, b} é o mesmo que o par {b, a}. Portanto, se queremos levar em conta a ordem na qual os dois elementos do par são dados, precisamos encontrar outro modo de representar o par. Assim, definimos um par ordenado ⟨a, b⟩como o conjunto {{a}, {a, b}}. Pode-se facilmente checar que dois pares ordenados ⟨a, b⟩e ⟨c, d⟩são iguais se e somente se a = c e b = d. A ordem é agora importante, pois se a̸ = b, então ⟨a, b⟩̸ = ⟨b, a⟩.

O produto cartesiano A × B de dois conjuntos, A e B, é definido como o conjunto de todos os pares ordenados ⟨a, b⟩tal que a ∈A e b ∈B.

O produto cartesiano A1 × ... × An, dos conjuntos A1, ..., An, é o conjunto de todas as n-uplas (a1, ..., an) tal que ai ∈Ai para todo 1 ≤i ≤n. Em particular, para n ≥2, o produto cartesiano de um conjunto multiplicado n vezes, denotado por An, é a soma de todas as n-uplas de elementos de A.

Relações

Uma relação binária em um conjunto A é um conjunto de pares ordenados dos elementos de A, quer dizer, um subconjunto de A×A. Em geral, uma relação n-ária em um conjunto A é um subconjunto de An.

Uma relação binária R no conjunto A é chamada de reflexiva se ⟨a, a⟩∈R para todo a ∈A. Ela é chamada de simétrica se ⟨b, a⟩sempre que ⟨a, b⟩∈R. E é chamada de transitiva se ⟨a, c⟩∈R sempre que ⟨a, b⟩∈R e ⟨b, c⟩∈R. Uma relação que é reflexiva, simétrica e transitiva é chamada de relação de equivalência. A relação de identidade em um conjunto A é o exemplo paradigmático de uma relação de equivalência. Outro exemplo é a relação no conjunto de todos os conjuntos finitos de números naturais que consiste de todos

os pares ⟨a, b⟩tais que a e b têm o mesmo número de elementos.

Se R é uma relação de equivalência em um conjunto A, e ⟨a, b⟩∈R, então dizemos que a e b são R-equivalentes. Para todo a ∈A, a classe de equivalência de a, usualmente denotada por [a]R, é o conjunto de todos os elementos de A que são R-equivalentes a a. O conjunto de todas as classes R-equivalentes é chamado de conjunto quociente e é denotado por A/R. Pode-se facilmente checar que A/R é uma partição de A, ou seja, nenhum elemento de A/R é vazio, e quaisquer dois elementos de A/R são disjuntos, e todo a ∈A pertence a (examente) um elemento de A/R, exatamente a classe [a]R.

Se R é uma relação binária, então usualmente se escreve aRb em vez de ⟨a, b⟩∈R.

Uma relação binária R em um conjunto A é chamada de antissimétrica se a = b sempre que aRb e bRa. Uma relação R em um conjunto A que é reflexiva, antissimétrica e transtiva é chamada de ordem parcial (reflexiva). Se removemos de R todos os pares ⟨a, a⟩, para todo a ∈A, então temos uma ordem parcial estrita. A relação ⊆em algum conjunto de conjuntos é um exemplo de ordem parcial. Uma ordem parcial em um dado conjunto A é usualmente representada pelo símbolo ≤, e a ordenção parcial estrita correspondente por <. Uma ordem parcial ≤em um conjunto A com a propriedade adicional que ou a ≤b ou b ≤a, para todos os elementos a e b de A, é chamada de ordem total ou ordem linear. As ordenações usuais do conjunto N de números naturais, do conjunto Z de inteiros, do conjunto Q de números racionais, ou do conjunto R e números reais, são ordens lineares.

Note que se ≤é uma ordem linear no conjunto A, e B ⊆A, então ≤ ∩B2 é também uma ordem linear de B. Se ≤é uma ordem linear do conjunto A, então dizemos que a ∈A é o ≤-menor elemento de A se não há um b ∈A distinto de a tal que b ≤a. O número 0 é o menor elemento de N, mas Z não tem o menor elemento.

Uma ordem linear ≤no conjunto A é uma boa ordem se todo subconjunto não vazio de A tem um ≤-menor elemento. De forma equivalente, se não há uma sequência estritamente descendente

... < a2 < a1 < a0

de elementos de A. Desse modo, a ordenação usual de N é uma boa ordem. Mas a ordenação usual de Z não é uma boa ordem, porque ela não tem um menor elemento.

2 Funções

Uma função (1-ária) em um conjunto A é uma relação binária F em A tal que para todo a ∈A há exatamente um par ⟨a, b⟩∈F. O elemento b é chamado de valor de F em a, e é denotado por F(a). E o conjunto A é chamado de domínio de F. A notação F : A −→B indica que F é uma função com domíno A e valores no conjunto B. Para n ≥2, uma função n-ária em A é uma função F : An −→B para algum B.

Uma função F : A −→B é injetora se para todos os elementos a e b de A, se a̸ = b, então F(a)̸ = F(b). E ela é sobrejetora se para todo b ∈B há algum a ∈A tal que F(a) = b. Finalmente, F é bijetora se ela é injetora e sobrejetora. Assim, uma bijeção F : A −→B estabelece uma correspondência um-para-um entre os elementos de A e aqueles de B, e A é bijetável com B se há tal bijeção. A função de identidade no conjunto A, denotada por Id : A −→A, e que consiste nos pares ⟨a, a⟩, com a ∈A, é trivialmente uma bijeção.

Dadas as funções F : A −→B e G : B −→C, a composição de F e G, escrita G ◦F, é uma função G ◦F : A −→C cujos elementos são todos os pares ⟨a, G(F(a)⟩, em que a ∈A. Se F e G são bijeções, então G ◦F é também uma bijeção.

3 Conjuntos e Fórmulas

A linguagem formal da teoria dos conjuntos é a linguagem de primeira ordem cujo único símbolo não lógico é o símbolo da relação binária ∈.

Dada qualquer fórmula ϕ(x, y1, ..., yn) da linguagem da teoria dos conjuntos, e os conjuntos A, B1, ...Bn, pode-se formar o conjunto de todos os elementos de A que satisfazem a fórmula ϕ(x, B1, ..., Bn). Esse conjunto é denotado por {a ∈A|ϕ(a, B1, ..., B2)}. Eis alguns exemplos:

• ∅= {a ∈A|a̸ = a}

• A = {a ∈A|a = a} • A −B = {a ∈A|a /∈B}. • A ∩B = {a ∈A|a ∈B}.

E se A e C são subconjuntos de A, então

• B ∪C = {a ∈A|a ∈B ∨a ∈C}.

Dado um subconjunto C ⊆A×B, a projeção de C (sobre a primeira coordenada) é o conjunto

• {a ∈A|∃b ∈B(⟨a, b⟩∈C)}.

Não é o caso, no entanto, que dada alguma fórmula ϕ(x, y1, ..., y2), e os conjuntos B1, ..., Bn, pode-se formar o conjunto de todos aqueles conjuntos que satisfazem a fórmula ϕ(x, B1, ..., B2). A razão é a seguinte. Seja ϕ(x) a fórmula x /∈x. Se A fosse o conjunto de todos os conjuntos que satisfazem a fórmula, então A ∈A se e somente se A /∈A. Uma contradição! Essa contradição é conhecida como Paradoxo de Russell, em homenagem a Bertrand Russell, que o descobriu em 1901 (vide o verbete Russell’s Paradox 8 da SEP).

4 Ordinais

O primeiro número ordinal é ∅. Dado um ordinal α, o próximo ordinal maior, chamado de sucessor (imediato) de α, é o conjunto a ∪{a}. Portanto, o sucessor de α é o conjunto α junto com um elemento a mais, justamente o próprio α.

Na teoria dos conjuntos, os números naturais são definidos como ordinais finitos. Assim:

• 0 = ∅ • 1 = ∅∪{∅} = {∅} • 2 = {∅} ∪{{∅}} = {∅, {∅}}

8N.T.: Disponível em: <https://plato.stanford.edu/entries/russell-paradox/>. Acesso em: 20 jan. 2022

• 3 = {∅, {∅}} ∪{{∅, {∅}}} = {∅, {∅}, {∅, {∅}}} ...

Note que 1 = {0}, 2 = {0, 1}, 3 = {0, 1, 2}, e em geral temos n = {0, 1, 2, ..., n −1}. Assim, todo número natural n é exatamente o conjuntos de seus predecessores.

Um conjunto A é finito se não há uma correspondência um-para-um entre algum número natural n e os elementos de A, ou seja, uma bijeção F : n −→A, caso no qual dizemos que A tem n elementos. Um conjunto é infinito se ele não é finito.

O conjunto de todos os ordinais finitos é denotado pela letra grega ômega (ω). Assim, ω é o conjunto N de números naturais. ω é também um ordinal, o primeiro ordinal infinito. Note que ω não é o sucessor de algum ordinal, e assim é chamado de ordinal limite. Agora que temos ω, podemos continuar gerando mais ordinais produzindo o seu sucessor ω ∪{ω}, então o seu sucessor (ω ∪ {ω}) ∪{ω ∪{ω}}, e assim por diante. Todos os números ordinais maiores do que 0 são produzidos deste modo: ou produzindo o sucessor do último ordinal produzido ou, se não há esse último ordinal, produzindo o conjunto de todos os ordinais até então produzidos, como no caso de ω que gera um novo ordinal limite. Note, no entanto, que não se pode produzir o conjunto de todos os ordinais, pois, então, esse conjunto seria um novo ordinal limite, o que é impossível, visto que já teríamos todos eles.

Como no caso dos ordinais finitos, todo ordinal infinito é o conjunto dos seus predecessores. Uma consequência disso é que a relação ∈é uma boa ordem estrita em qualquer conjunto de ordinais. Portanto, para quaisquer ordinais α e β, definimos α < β se e somente se α ∈β. Assim, a boa ordem reflexiva associada é definida como α ≤β se e somente se α < β ou α = β. Observe agora que α ⊆β se e somente se α ≤β.

5 Conjuntos Contáveis e Incontáveis

Se A é um conjunto finito, há uma bijeção F : n −→A entre um número natural n e A. Qualquer bijeção dessas oferece uma contagem dos

elementos de A, a saber, F(0) é o primeiro elemento de A, F(1) é o segundo, e assim por diante. Portanto, todos os conjuntos finitos são contáveis. Um conjunto infinito A é chamado de contável se há uma bijeção F : ω −→A entre o conjunto dos números naturais e A. O conjunto N dos números naturais é (trivialmente) contável. Se A é um subconjunto infinito de ω, então A é também contável: pois seja F : ω −→A tal que F(n) é o menor elemento de A que não está no conjunto {F(m) ∈A|m < n}. Então F é uma bijeção.

Todo subconjunto infinito de uma conjunto contável é também contável: pois suponha que F : ω −→A é uma bijeção e B ⊂A é infinito. Então o conjunto {n ∈ω|F(n) ∈B} é um subconjunto infinito de ω, por isso contável, e assim há uma bijeção G : ω −→{n ∈ω|F(n) ∈B}. Então a função composta F ◦G : ω −→B é uma bijeção.

A união de um conjunto contável e um conjunto finito é também contável. Pois dados os conjuntos A e B, que, sem perda de generalidade, podemos assumir como disjuntos, e dadas as bijeções F : ω −→A e G : n −→B, para algum n < ω, seja H : ω −→A ∪B a bijeção dada por: H(m) = G(m), para todo m < n, e H(m) = F(m −n), para todo n ≤m.

Além disso, a união de dois conjuntos contáveis é também contável: visto que já mostramos que a união de um conjunto contável e um conjujnto finito é contável, é suficiente ver que a união de dois conjuntos contáveis disjuntos é também contável. Desse modo, suponha que A e B são conjuntos contáveis e F : ω −→A e G : ω −→B são bijeções, então a função H : ω −→A ∪B, consistindo de todos os pares ⟨2n, F(n)⟩, mais todos os pares ⟨2n + 1, G(n)⟩ é uma bijeção.

Assim, o conjunto Z, sendo a união de dois conjuntos contáveis, qual seja,

N ∪{−1, −2, −3, −4, ...}

é também contável.

O produto cartesiano de dois conjuntos infinitos contáveis é também contável. Pois suponha que F : ω −→A e G : ω −→B são bijeções. Assim, usando o fato de que a função J : ω × ω −→ ω dada por J(⟨m, n⟩) = 2m(2n + 1) −1 é uma bijeção, temos a função H : ω −→A × B dada por H(2m(2n + 1) −1) = ⟨F(m), G(n)⟩é

também uma bijeção.

Visto que qualquer número racional é dado por um par de inteiros, ou seja, o quociente m

n , em que m, n ∈Z e n̸ = 0, o conjunto Q dos números racionais é também contável.

No entanto, Georg Cantor descobriu que o conjunto R dos números reais não é contável. Pois suponha, visando uma contradição, que F : ω −→R é uma bijeção. Seja a0 = F(0). Escolha o menor k tal que a0 < F(k) e coloque b0 = F(k). Dados an e bn, escolha o menor l tal que an < F(l) < bn, e coloque an+1 = F(l). E escolha o menor m tal que an+1 < F(m) < bn, e bn+1 = F(m). Desse modo, temos a0 < a1 < a2 < ... < b2 < b1 < b0. Agora, seja a o limite de an. Então a é um número real diferente de F(n), para todo n, o que é impossível porque F é uma bijeção.

A existência de conjuntos incontáveis se segue de um fato muito mais geral, também descoberto por Cantor. O fato é o seguinte: dado qualquer conjunto A, o conjunto de todos os subconjuntos, chamado de conjunto potência de A, e denotado por P(A), não é bijetável com A: pois suponha que F : A −→P(A) é uma bijeção. Então o subconjunto {a ∈A|a /∈F(a)} de A é o valor de F(a) para algum a ∈A. Mas então a ∈F(a) se e somente se a /∈F(a). Portanto, se A é um conjunto infinito qualquer, então P(A) é incontável.

Há também ordinais incontáveis. O conjunto de todos os ordinais finitos e contáveis é também um ordinal, chamado de ω1, que é o primeiro ordinal incontável. Similarmente, o conjunto de todos os ordinais que são bijetáveis com algum ordinal menor ou igual a ω1 é também um ordinal, chamado de ω2, que não é bijetável com ω1, e assim por diante.

5.1 Cardinais

A cardinalidade, ou tamanho, de um conjunto finito A é o único número natural n tal que há uma bijeção F : n −→A.

No caso dos conjuntos finitos, a cardinalidade é dada, não por um número natural, mas por um ordinal infinito. No entanto, contrariamente aos conjuntos finitos, um conjunto infinito A é bijetável com muitos números ordinais diferentes. Por exemplo, o conjunto N é bijetável com ω, mas também com seu

sucessor ω ∪{ω}: atribuindo 0 a ω e n + 1 a n, para todo n ∈ω, obtemos uma bijeção entre ω ∪{ω} e ω. Mas visto que os ordinais são bem ordenados, podemos definir a cardinalidde de um conjunto infinito como o menor ordinal que é bijetável com ele.

Em particular, a cardinalidade de um número ordinal α é o menor ordinal κ que é bijetável com ele. Note que κ não é bijetável com qualquer ordinal menor, pois, de outro modo, ele seria α. Os números ordinais que não são bijetáveis com algum ordinal menor são chamados de números cardinais. Assim, todos os números naturais são cardinais, e da mesma forma ω, ω1, ω2, e assim por diante. Em geral, dado algum cardinal κ, o conjunto de todos os ordinais que são bijetáveis com algum ordinal ≤κ é também um cardinal; ele é o menor cardinal maior do que κ.

Os cardinais infinitos são representados pela letra grega aleph (ℵ) do alfabeto hebraico. Assim, o menor cardinal infinito é ω = ℵ0, o próximo é ω1 = ℵ1, que é o primeiro cardinal incontável, então vem ω2 = ℵ2, etc.

A cardinalidade de qualquer conjunto, denotada por |A|, é o número cardinal único que é bijetável com A. Vimos que |R| é incontável, por isso maior do que ℵ0, mas não se sabe qual número cardinal ele é. A conjectura que |R| = ℵ1, formulada por Cantor em 1878, é a famosa Hipótese do Contínuo.

Leituras Recomendadas

DEVLIN, K. The Joy of Sets: Fundamentals of Contemporary Set Theory.

Undergraduate Texts in Mathematics, Nova York: Springer, 1993. ENDERTON, H.B. Elements of Set Theory, Nova York: Academic Press, 1977. JECH, T. e K. HRBAČEK Introduction to set theory, Nova York: Marcel Dekker,

3ª Edição, 1999 [1978].

Complemento 2 - A Teoria dos Conjuntos de Zermelo-Fraenkel*

Autoria: Joan Bagaria Tradução: Sérgio R. N. Miranda Revisão: Guilherme A. Cardoso

Axiomas de ZF

Extensionalidade ∀x∀y[∀z(z ∈x ↔z ∈y) →x = y]

Esse axioma assevera que quando os conjuntos x e y têm os mesmos

*BAGARIA, J. ”Set Theory”, In: ZALTA, E. N. (ed.) The Stanford Encyclopedia of Philosophy, Winter Edition, Stanford, CA: The Metaphysics Research Lab, 2021. Disponível em: <https://plato.stanford.edu/archives/win2021/entries/set-theory/ZF.html>. Acesso em: 20 jan. 2022.

The following is the translation of the supplement entry on Zermelo Fraenkel Set Theory by Joan Bagaria in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2021/entries/set-theory/ZF.html>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.Finally, we would like to thank to John Templeton Foundation for financially supporting this project.

membros, eles são o mesmo conjunto.

O próximo axioma assevera a existência do conjunto vazio:

Conjunto Vazio ∃x¬∃y(y ∈x)

Visto que é demonstrável, a partir desse axioma e do anterior, que há um único conjunto vazio, podemos itnroduzir a notação ∅para denotá-lo.

O próximo axioma assevera que se dados dois conjuntos quaisquer x e y, existe um conjunto par de x e y, ou seja, um conjunto que tem apenas x e y como membros:

Paridade: ∀x∀y∃z∀w(w ∈z ↔w = x ∨w = y)

Visto que é provável que há apenas um conjunto par para cada x e y dados, introduzimos a notação {x, y} para denotá-lo.

O próximo axioma assevera que para qualquer conjunto x, há um conjunto y que contém como membros todos aqueles conjuntos cujos membros são também elementos de x, ou seja, y contém todos os subconjujntos de x:

Conjunto Potência: ∀x∃y∀z[z ∈y ↔∀w(w ∈z →w ∈x)]

Visto que todo conjunto provavelmente tem um único “conjunto potência”, introduzimos a notação P(x) para denotá-lo. Note também que podemos definir a noção de é um subconjunto de y (x ≤y) como: ∀z(z ∈x →z ∈y). Assim, podemos simplificar a apresentação do conjunto potência deste modo:

∀x∃y∀z(z ∈y ↔z ≤x)

O próximo axioma assevera que para um dado conjunto x, há um conjunto y que tem como membro todos os membros de todos os membros de x:

Uniões: ∀x∃y∀z[z ∈y ↔∃w(w ∈x ∧z ∈w)].

Visto que é provável que há uma única “união” de qualquer conjunto x, introduzimos a notação S x para denotá-lo.

O próximo axioma assevera a existência de um conjunto infinito, ou seja, um conjunto que tem um número infinito de membros:

Infinitude: ∃x[∅∈x ∧∀y(y ∈x →S{y, {y}} ∈x)].

Podemos entendê-lo nestes termos. Vamos definir a união de x e y (x ∪y) como a união do conjunto par de x e y, ou seja, como S{x, y}. Então o axioma da Infinitude assevera que há um conjunto x que contém ∅como membro e que é tal que sempre que um conjunto y é membro de x, então y ∪{y} é membro de x. Consequentemente, esse axioma garante a existência de um conjunto da seguinte forma:

{∅, {∅}, {∅, {∅}}, {∅, {∅}, {∅, {∅}}}, ...}

Note que o segundo elemento, {∅}, está nesse conjunto porque (1) o fato de que ∅está no conjunto implica que ∅∪{∅} está no conjunto e (2) ∅∪{∅} é examente {∅}. Similarmente, o terceiro elemento, {∅, {∅}}, está nesse conjunto porque (1) o fato de que {∅} está no conjunto implica que {∅} ∪{{∅}} está no conjunto e (2) {∅} ∪{{∅}} é examente {∅, {∅}}. E assim por diante.

O próximo axioma é o Esquema de Separação, que assevera que a existência de um conjunto que contém os elementos de um dado conjunto w que satisfaz uma certa condição ψ. Quer dizer, suponha que ψ(x, ˆu) tenha x livre e pode ou não ter u1, ..., uk livre. Seja ψx,ˆu[r, ˆu] o resultado de substituir r por x em ψ(x, ˆu). Então o Esquema de Separação assevera:

Esquema de Separação

∀u1...∀uk[∀w∃v∀r(r ∈v ↔r ∈w ∧ψx,ˆu[r, ˆu])]

Em outros termos, se dada uma fórmula ψ e um conjunto w, existe um conjunto v que tem como membros exatamente os membros de w que satisfazem a fórmula ψ.

O próximo axioma de ZF é o Esquema de Substituição. Suponha que ϕ(x, y, ˆu) é uma fórmula com x e y livres, e seja ˆu a representação das variáveis u1, ..., uk, que podem ou não ser livres em ϕ. Além disso, seja ϕx,y,ˆu[s, r, ˆu] o resultado de substituir s e r por x e y, respectivamente, em ϕ(x, y, ˆu). Assim, toda instância do seguinte axioma é um axioma:

Esquema de Substituição: ∀u1...∀uk[∀x∃!yϕ(x, y, ˆu) →∀w∃v∀r(r ∈v ↔∃s(s ∈w ∧ϕx,y,ˆu[s, r, ˆu]))]

Em outros termos, se sabemos que ϕ é uma fórmula funcional (que relaciona cada conjunto x a um único conjunto y), então se nos é dado um conjunto w, podemos formar um novo conjunto v do seguinte modo: junte todos os conjuntos aos quais os membros de w são exclusivamente relacionados por ϕ.

Note que o Esquema de Substituição pode levar você para fora do conjunto w quando formar o conjunto v. Os elementos de v não precisam ser elementos de w. Contrariamente, o Esquema de Separação de Zermele produz somente conjunto de um dado conjunto w.

O último axioma assevera que todos conjunto é “bem-fundado”:

Regularidade: ∀x[x̸ = ∅→∃y(y ∈x ∧∀z(z ∈x →¬(z ∈y)))]

Um membro de y de um conjunto x com essa propriedade é chamado de elemento “mínimo”. Essa axioma exclui a existência de cadeias circulares de conjuntos (tais como x ∈y∧y ∈z∧z ∈x), como também cadeias infinitamente descendentes de conjuntos (tais como ...x3 ∈x2 ∈x1 ∈x0).
