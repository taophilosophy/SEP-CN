<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15717786__logic-temporal", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "logic-temporal", "sep_edition": "unknown", "retrieved": "2026-12-22"} -->

# Lógica Temporal

(III) Lógica Temporal1

Título Original: Temporal Logic Autores: Valentin Goranko e Antje Rumberg

Tradução: Vítor M. Costa Revisão: Raoni A. Wohnrath

O termo Lógica Temporal2 tem sido amplamente utilizado para cobrir todas as abor- dagens ao raciocínio sobre informação temporal e do tempo, bem como sua representação formal em uma estrutura lógica3, e também mais estritamente para se referir especificamente ao tipo4 de abordagem lógico-modal introduzida por volta de 1960 por Arthur Prior sob o nome de Lógica de Tempo Verbal5 e posteriormente mais desenvolvida por muitos lógicos e cien- tistas da computação. Aplicações da Lógica Temporal incluem seu uso como um formalismo para esclarecer questões filosóficas sobre o tempo, como uma estrutura6 na qual se define a semântica de expressões temporais em linguagem natural, como uma linguagem para co- dificar conhecimento temporal em inteligência artificial, e também como ferramenta para a

1GORANKO, Valentin; RUMBERG, Antje. “Temporal Logic”, In: ZALTA, E. N. (ed.). Stanford Encyclopedia of Philosophy. Summer Edition. Stanford, CA: The Metaphysics Research Lab, 2019. Edward N. Zalta (ed.), Dis- ponível em: <https://plato.stanford.edu/archives/sum2019/entries/logic-temporal/>. Acesso em: 21 de mar. 2022. A seguir está a tradução da entrada sobre Lógica Temporal de Valentin Goranko e Antje Rumberg na Stan- ford Encyclopedia of Philosophy. A tradução segue a versão da entrada nos arquivos da SEP em https: //plato.stanford.edu/archives/sum2019/entries/logic-temporal/. Esta versão traduzida pode diferir da versão atual da entrada, que pode ter sido atualizada desde o momento desta tradução. A versão atual está localizada em <https://plato.stanford.edu/entries/logic-temporal/>. Gostaríamos de agradecer aos editores da Stanford Encyclo- pedia of Philosophy, principalmente o Prof. Dr. Edward Zalta, por concederem permissão para traduzir e publicar esta entrada. 2Nota do Tradutor (N.T.): “Temporal Logic”. 3N.T.: “logical framework”. 4N.T.: “type”. Doravante também traduziremos ‘kind’ pelo mesmo termo em português, ‘tipo’. 5N.T.: “Tense Logic”, daí de posteriormente tal lógica ser abreviada por ‘TL’. 6N.T.: “framework”. Onde, no lugar de framework, aparecer structure ou frame, receberá o mesmo termo em português (‘estrutura’) sem menção em nota.

especificação, a análise formal e a verificação das execuções de programas e sistemas de computador.

Aqui forneceremos um panorama amplamente representativo, porém conciso e inevi- tavelmente incompleto, da rica variedade de modelos e lógicas temporais introduzidos e estudados nos últimos 50 anos.

1. O raciocínio temporal da antiguidade aos dias modernos

Discussões sobre a temporalidade e o raciocínio sobre o tempo remontam a antiguidade, e exemplos podem ser encontrados mesmo na Bíblia (Boyd, 2004). O famoso paradoxo da flecha voadora de Zenão refere-se à natureza do tempo e aborda a noção correspondente de mudança. Grande parte da discussão temporal inicial, contudo, circundou o problema dos futuros contingentes, ou seja, a questão de se saber enunciados7 sobre eventos futuros que não são necessários nem impossíveis e podem ter valores de verdade definidos. O exemplo mais amplamente conhecido e provavelmente mais citado é o cenário do combate marítimo discutido por Aristóteles em Sobre Interpretação (Capítulo 9). Aristóteles argumentou que enunciados tais como ”Haverá uma batalha naval amanhã”, bem como a predição contrária ”Não haverá uma batalha naval amanhã”, não são necessários e, portanto, carecem de um valor de verdade definido no presente, isso admitindo-se que é necessário que ou haverá uma batalha naval amanhã ou não. Umas poucas décadas mais tarde, o filósofo Diodoro Crono demonstrou o problema dos futuros contingentes em seu famoso Argumento do Domi- nador, o qual levou-o a definir o possível enquanto ”o que é ou será o caso”. Uma discussão detalhada do argumento de Diodoro é fornecida em e.g. Rescher e Urquhart (1971, Capítulo XVII) e o verbete8 sobre futuros contingentes.

Discussões filosóficas sobre o tempo e o futuro contingente continuaram na Idade Média, onde o tema foi retomado por escritores tais como Peter Aureole, William de Ockham, e Luis Molina. No centro do foco estava a questão de como reconciliar a presciência de Deus com a ideia da liberdade humana. Ockham, por exemplo, adotou a ideia de um futuro verdadeiro ou atual/real, sustentando que enunciados de futuro contingente são ou verdadeiros ou falsos mesmo que apenas Deus saiba seus valores de verdade. De acordo com Ockham, isso não

7N.T.: “statements”. 8N.T.: “entry”. O autor se refere nesta indicação (como em outras posteriormente neste texto) a outros verbetes da Stanford Encyclopedia of Philosophy.

significa dizer, contudo, que contingentes futuros são necessários, significando que existem possibilidades alternativas para, a partir delas, os humanos escolherem. Mais tarde, vários filósofos e lógicos engajaram-se no problema de relacionar a temporalidade com o livre- arbítrio, o indeterminismo, e o futuro aberto, propondo várias soluções diferentes. C. S. Peirce opôs-se à ideia de que futuros contingentes podem ter valores de verdade definidos. Avançou na visão de que somente o presente e o passado são atuais/reais enquanto o futuro é o reino da possibilidade e da necessidade. Em um espírito similar, J. Łukasiewicz concebeu uma lógica trivalorada/trivalente, tratando os valores de verdade dos enunciados de futuro contingente como indeterminados. Para uma discussão filosófica mais recente sobre livre- arbítrio, indeterminismo e futuro aberto, ver e.g. Belnap et al. (2001) e Müller (2014).

A era moderna da lógica temporal formal foi iniciada pelo trabalho seminal de Arthur N. Prior, com precursores importantes tais como H. Reichenbach, J. Findlay, J. Łukasiewicz e J. Łoś.9 Desde o início dos anos 1950, Prior introduziu e analisou em detalhes ao longo de mais de uma década várias diferentes versões de Lógica de Tempo Verbal, muitas das quais são discutidas abaixo. A invenção de Prior da Lógica de Tempo Verbal foi, em grande parte, movida por considerações filosóficas. Em particular, o Argumento do Dominador de Diodoro Crono e a intrincada relação entre tempo, o (in)determinismo, a presciência de Deus e a liberdade humana desempenharam um papel central em sua obra. Prior estava convencido de que uma abordagem lógica apropriada poderia ajudar a clarificar e resolver tais proble- mas filosóficos. Introduziu operadores temporais, estudou a lógica de tempo verbal métrica, foi um pioneiro em lógica temporal híbrida, desenvolveu duas versões de lógica temporal de tempo ramificado, as quais adotou para refletir sobre as visões de Ockham e Peirce, res- pectivamente, etc. Seu trabalho pavimentou o caminho para o desenvolvimento do vasto e diverso campo da lógica temporal, com numerosas aplicações importantes não somente em filosofia, mas também em ciência da computação, inteligência artificial e linguística. Para mais sobre as visões e os trabalhos de Prior, ver Hasle et al. (2017); Blackburn et al. (2019); e o verbete sobre Arthur Prior. Um panorama abrangente da história do raciocínio temporal e das lógicas é fornecido em Øhrstrøm e Hasle (1995) e Dyke e Bardon (2013, Parte I).

9Tkaczyk e Jarmużek (2019) enfatizaram recentemente a contribuição de Łoś para o surgimento da lógica tem- poral. O artigo deles foi seguido por uma resposta a Øhrstrøm e Hasle (2019), clarificando a influência de Łoś sobre Prior.

2. Modelos formais de tempo

A natureza ontológica e as propriedades do tempo dão origem a questões filosóficas fundamentais, as quais encontram sua expressão na rica variedade de modelos formais de tempo empregados em lógicas temporais. Por exemplo, o tempo é baseado em instantes ou em intervalos? É ele discreto, denso ou contínuo? Tem o tempo um começo ou um fim? É linear, ramificado ou circular? Antes de nos voltarmos para a linguagem formal das lógicas temporais e suas semânticas, introduziremos brevemente abaixo os dois tipos mais básicos de modelos formais de tempo juntamente com algumas de suas propriedades pertinentes: modelos baseados em instantes e modelos baseados em intervalos.

2.1 Modelos de tempo baseados em instantes

Em modelos baseados em instantes as entidades temporais primitivas são pontos no tempo, a saber10, instantes de tempo, e as relações básicas entre elas (além da igualdade) é a precedência temporal. Assim, o fluxo do tempo é representado por um conjunto não-vazio de instante de tempo 𝑇com uma relação binária ≺de precedência sobre ele: 𝒯= ⟨𝑇, ≺⟩.

Há algumas propriedades básicas que, naturalmente, podem ser impostas sobre o fluxo do tempo baseado em instantes. É geralmente exigido à relação de precedência temporal ser uma ordenação estrita parcial, isso é, uma relação irreflexiva, transitiva e, portanto, assimé- trica. Algumas vezes, contudo, é assumida como reflexiva, e então a condição antissimétrica é adicionada. As propriedades relevantes estão listadas abaixo.

Uma distinção fundamental no reino dos modelos baseados em instantes de tempo é a distinção entre modelos lineares, onde o fluxo de tempo é retratado como uma linha, e modelos lineares-para-trás11, os quais permitem uma representação como que em árvore 12, suportando a visão de que o passado está fixado (e portanto linear) enquanto o futuro pode estar aberto (ramificado em múltiplos futuros possíveis). Nesse caso, a ordenação temporal pode ou não conter elementos minimais ou maximais, correspondendo aos primeiros ou últimos instantes no tempo, respectivamente.

10N.T.: no texto original, o autor utiliza a expressão latina “viz.” que abrevia a contração ’vidēlicet’ (a saber) de ’vidē licet’ (é permitido ver); expressão latina pouco usual no português (mesmo em âmbito formal). Doravante a expressão será traduzida igualmente. 11N.T.: “backward-linear models”. 12N.T.: “tree-like representation”.

Uma outra distinção importante é a entre modelos discretos de tempo, que prevalecem na ciência da computação, e aqueles densos ou contínuos, que são mais comuns nas ci- ências naturais e na filosofia. Em modelos discretos-para-frente (discretos-para-trás), cada instante de tempo que tem um sucessor (predecessor) sempre tem um correspondente su- cessor imediato (predecessor imediato). Em modelos densos, por contraste, entre quaisquer dois instantes de tempo subsequentes, existe um outro instante.

Muitas, mas não todas, as propriedades possíveis que um modelo de tempo baseado em instantes 𝒯= ⟨𝑇, ≺⟩pode ter podem ser expressas em sentenças de primeira-ordem como se segue (onde ⪯é uma abreviação de 𝑥≺𝑦∨𝑥= 𝑦):

• reflexividade: ∀𝑥(𝑥≺𝑥);

• irreflexividade: ∀𝑥¬(𝑥≺𝑥);

• transitividade: ∀𝑥∀𝑦∀𝑧(𝑥≺𝑦∧𝑦≺𝑧→𝑥≺𝑧);

• assimetria: ∀𝑥∀𝑦¬(𝑥≺𝑦∧𝑦≺𝑥);

• antissimetria: ∀𝑥∀𝑦(𝑥≺𝑦∧𝑦≺𝑥→𝑥= 𝑦);

• linearidade (tricotomia, conectividade): ∀𝑥∀𝑦(𝑥= 𝑦∨𝑥≺𝑦∨𝑦≺𝑥);

• linearidade-para-frente: ∀𝑥∀𝑦∀𝑧(𝑧≺𝑥∧𝑧≺𝑦→(𝑥= 𝑦∨𝑥≺𝑦∨𝑦≺𝑥));

• linearidade-para-trás: ∀𝑥∀𝑦∀𝑧(𝑥≺𝑧∧𝑦≺𝑧→(𝑥= 𝑦∨𝑥≺𝑦∨𝑦≺𝑥));

• começo: ∃𝑥¬∃𝑦(𝑦≺𝑥);

• fim: ∃𝑥¬∃𝑦(𝑥≺𝑦);

• sem começo: ∀𝑥∃𝑦(𝑦≺𝑥);

• sem fim (ilimitabilidade): ∀𝑥∃𝑦(𝑥≺𝑦);

• densidade: ∀𝑥∀𝑦(𝑥≺𝑦→∃𝑧(𝑥≺𝑧∧𝑧≺𝑦));

• discretização-para-frente: ∀𝑥∀𝑦(𝑥≺𝑦→∃𝑧(𝑥≺𝑧∧𝑧⪯𝑦∧¬∃𝑢(𝑥≺ 𝑢∧𝑢≺𝑧)));

• discretização-para-trás: ∀𝑥∀𝑦(𝑦≺𝑥→∃𝑧(𝑧≺𝑥∧𝑦⪯𝑧∧¬∃𝑢(𝑧≺𝑢∧𝑢≺ 𝑥))).

Note que, em modelos lineares, as duas condições de discretização simplificam

• ∀𝑥∀𝑦(𝑥≺𝑦→∃𝑧(𝑥≺𝑧∧∀𝑢(𝑥≺𝑢→𝑧⪯𝑢))) e

• ∀𝑥∀𝑦(𝑦≺𝑥→∃𝑧(𝑧≺𝑥∧∀𝑢(𝑢≺𝑥→𝑢⪯𝑧))), respectivamente.

Exemplos-chave de propriedades de modelos baseados em instantes de tempo que não podem ser expressas por sentenças de primeira-ordem, mas requerem uma linguagem de segunda-ordem com quantificação sobre conjuntos, são a continuidade, a boa-ordenação, e a propriedade finita intervalar13. A continuidade exige que não haja lacunas 14 na ordem tem- poral. Não somente deve a ordem temporal ser densa, mas também ser Dedekind-completa, i.e., todo conjunto de instantes de tempo não-vazio que tenha um limite superior tem um limite inferior. Um exemplo é o conjunto ordenado dos números reais, enquanto um não-exemplo é a ordenação dos números racionais: considere e.g. o conjunto de todos os números ra- cionais cujo quadrado é menor que 2. Um modelo baseado em instantes é bem-ordenado se todo conjunto de instantes de tempo não-vazio e linear tem um elemento mínimo e tem a propriedade finita intervalar se entre quaisquer dois subsequentes instantes de tempo exis- tem ao menos finitamente muitos instantes. Os números naturais são bem-ordenados e têm a propriedade finita intervalar, os inteiros negativos não são bem-ordenados mas ainda têm a propriedade finita intervalar, e os positivos racionais ou reais não são nem bem-ordenados nem têm a propriedade finita intervalar. Como nós veremos na Seção 3.6, essas proprieda- des de segunda-ordem podem ser expressas em linguagens proposicionais temporais.

2.2 Modelos de tempo baseados em intervalos

Modelos baseados em instantes de tempo geralmente não são adequados para o ra- ciocínio sobre eventos com duração, que são melhor modelados se a ontologia temporal subjacente usa intervalos temporais, i.e. períodos, em vez de instantes, como entidades primitivas. As raízes do raciocínio temporal baseado em intervalos podem ser traçadas até

13N.T.: “the finite interval property”. 14N.T.: “gaps”.

Zenão e Aristóteles (Øhrstrøm e Hasle, 1995). Em um cenário baseado em intervalos, o famoso paradoxo da flecha voadora de Zenão (”Se a cada instante a flecha voadora para, como o movimento é possível?”) não ocorre. Outros exemplos que exigem naturalmente raciocínio baseado em intervalos são: ”Na noite passada Alice chorou muito enquanto es- crevia a carta, e então ela se acalmou” e ”Bill estava bebendo seu chá enquanto o carteiro chegou”.

Modelos baseados em intervalos geralmente pressupõem tempo linear. Ainda assim, eles são ontologicamente mais ricos que modelos baseados em instantes, pois há muito mais relacionamentos possíveis entre intervalos de tempo que entre instantes de tempo. Um modelo baseado em intervalos de tempo pode, por exemplo, incluir as relações de pre- cedência temporal ≺, inclusão ⊑, e sobreposição 𝑂sobre um conjunto de intervalos de tempo 𝑇: formalmente 𝒯= ⟨𝑇, ≺, ⊑, 𝑂⟩. Algumas propriedades naturais de tais rela- ções e modelos baseadas em intervalos incluem:

• reflexividade de ⊑: ∀𝑥(𝑥⊑𝑥);

• antissimetria de ⊑: ∀𝑥∀𝑦(𝑥⊑𝑦∧𝑦⊑𝑥→𝑥= 𝑦);

• atomicidade de ⊑(para tempo discreto): ∀𝑥∃𝑦(𝑦⊑𝑥∧∀𝑧(𝑧⊑𝑦→𝑧= 𝑦));

• monotonicidade descendente de ≺w.r.t: ∀𝑥∀𝑦∀𝑧(𝑥≺𝑦∧𝑧⊑𝑥→𝑧≺𝑦);

• simetria de 𝑂: ∀𝑥∀𝑦(𝑥𝑂𝑦→𝑦𝑂𝑥);

• intervalos sobrepostos se intersectam em um subintervalo: ∀𝑥∀𝑦(𝑥𝑂𝑦→∃𝑧(𝑧⊑ 𝑥∧𝑧⊑𝑦∧∀𝑢(𝑢⊑𝑥∧𝑢⊑𝑦→𝑢⊑𝑧)));

• monotonicidade de ⊑w.r.t 𝑂: ∀𝑥∀𝑦∀𝑧(𝑥⊑𝑦∧𝑥𝑂𝑧→𝑧⊑𝑦∨𝑧𝑂𝑦).

Em um influente trabalho pioneiro sobre o estudo formal da ontologia temporal baseada em intervalos e o raciocínio em IA, Allen (1983) considerou a família de todas as relações binárias que podem ocorrer entre dois intervalos em uma ordem linear, posteriormente de- nominadas relações de Allen. Essas 13 relações, exibidas na Tabela 1, são mutuamente exclusivas em conjunto, i.e., exatamente uma delas vale entre quaisquer pares dados de

intervalos estritos (excluindo intervalos-pontos). Ademais, tornam-se definíveis em termos de somente dois deles, a saber, em termos de ‘recebe’ e ‘recebido-por’ 15 (Allen, 1983).

Dada uma estrutura abstrata definida por um certo conjunto de relações intervalares de aridade arbitrária que são exigidos para satisfazer certas propriedades, surge a questão de se ela pode ser representada por meio de um modelo concreto baseado em intervalos em tempo linear. Respostas são fornecidas por vários teoremas de representação, ver e.g. van Benthem (1983); Ladkin (1987); e Venema (1990).

2.3 Modelos de tempo baseados em instantes versus baseados em intervalos

A escolha entre instantes e intervalos enquanto objetos primários da ontologia temporal tem sido um tema filosófico altamente debatido desde os tempos de Zenão e Aristóteles. Tecnicamente, os dois tipos de ontologias temporais estão intimamente relacionados, e eles são redutíveis um ao outro: por um lado, intervalos de tempo podem ser definíveis por pares de instantes de tempo (começo e fim); por outro lado, um instante de tempo pode ser cons- truído como um intervalo degenerado, a saber, como um intervalo-ponto cujo começo e fim coincidem.

Ainda assim, as reduções técnicas não resolvem a questão semântica de se as sen- tenças devem ser avaliadas com respeito aos instantes ou com respeito aos intervalos, e pode-se argumentar que ambos, instantes e intervalos, são necessários como mutuamente complementares. Modelos pontuais intervalares de duas ordenadas16 foram estudados em

15N.T.: Originalmente “‘meets’ and ‘met-by’”. 16N.T.: “Two-sorted point-interval models”.

e.g. Balbiani et al. (2001), e mais modelos complexos de tempo também foram investiga- dos, incluindo modelos de granularidade de tempo (Euzenat and Montanari, 2005), os quais permitem diferentes níveis de resolução de intervalos temporais (e.g. minutos, horas, dias, anos, etc.), modelos temporais métricos e em camadas (Montanari, 1996), etc.

Aqui discutimos ambas, lógicas temporais baseadas em instantes e baseadas em in- tervalos. Para uma discussão mais aprofundada sobre a primazia ontológica de instantes versus intervalos em lógicas temporais, ver Hamblin (1972); Kamp (1979); Humberstone (1979); Galton (1996); bem como van Benthem (1983) para uma exploração comparativa detalhada de ambas abordagens. Um panorama mais filosófico e histórico é fornecido em e.g. Øhrstrøm e Hasle (1995; 2006); Dyke e Bardon (2013); e Meyer (2013).

3. A lógica básica de tempo verbal TL de Prior

Nessa seção, discutiremos a linguagem, a semântica e a axiomatização da lógica de tempo verbal TL introduzida por Prior (1957; 1967; 1968), o pai fundador da lógica tem- poral. A motivação de Prior para inventar a lógica de tempo verbal foi, em grande parte, filosófica, e suas ideias foram fortemente inspiradas no uso do tempo verbal em linguagem natural. O recurso inovador da abordagem de Prior estava no fato de tratar proposições como verbalmente temporalizadas ou não. Tecnicamente, isso foi alcançado pela introdução de operadores temporais na linguagem, aos quais foi dado um tipo de semântica lógico-modal. Tendo em vista o papel principal que o tempo verbal está desempenhando em sua estrutura 17, Prior por sua conta referiu-se a ela como Lógica de Tempo Verbal, enquanto hoje em dia prevalece a expressão mais geral Lógica Temporal.

3.1 Operadores de tempo verbal de Prior

A linguagem básica da Lógica de Tempo Verbal TL de Prior estende a linguagem propo- sicional padrão (com proposições atômicas e conectivos verifuncionais) com quatro opera- dores temporais com os seguintes significados pretendidos:

17N.T.: “framework”.

𝑃: “Em algum momento foi o caso que …” 𝐹: “Será em algum momento o caso que …” 𝐻: “Sempre foi o caso que …” 𝐺: “Sempre será o caso que …”

Por exemplo, “Sempre será o caso que Prior inventou a Lógica de Tempo Verbal” traduz- se em TL como 𝐺𝑃(Prior inventa TL) e tem a leitura formal “Será sempre o caso que em algum momento foi o caso que Prior inventa a Lógica de Tempo Verbal”.

TL compreende um par de operadores temporais para o passado, 𝑃e 𝐻, e um par de operadores temporais para o futuro, 𝐹e 𝐺. Os operadores 𝑃e 𝐹são geralmente mencionados como os operadores temporais ‘fracos’, enquanto 𝐻e 𝐺são conhecidos como operadores ‘fortes’. Os respectivos operadores de passado e futuro são duais um do outro, i.e., são interdefiníveis por meio das seguintes equivalências:

𝑃𝜑≡¬𝐻¬𝜑, 𝐻𝜑≡¬𝑃¬𝜑e 𝐹𝜑≡¬𝐺¬𝜑, 𝐺𝜑≡¬𝐹¬𝜑.

À luz dessas equivalências, o conjunto de fórmulas de TL pode ser recursivamente de- finido da seguinte forma, sobre um dado conjunto de proposições atômicas 𝑃𝑅𝑂𝑃:

𝜑∶= 𝑝∈𝑃𝑅𝑂𝑃∣⊥∣¬𝜑∣(𝜑∧𝜑) ∣𝑃𝜑∣𝐹𝜑.

Os conectivos verifuncionais ∨, →, e ↔são definíveis em termos de ¬ e ∧como de costume. Além disso, podemos definir 𝐴𝜑= 𝐻𝜑∧𝜑∧𝐺𝜑e, dualmente, 𝐸𝜑= 𝑃𝜑∨𝜑∨𝐹𝜑, que, em fluxos lineares de tempo, significam ”sempre” e ”alguma vez”, respectivamente.

Como dito, a introdução de Prior dos operadores temporais foi inicialmente motivada pelo uso do tempo verbal em linguagem temporal, e vários tempos verbais em linguagem natural podem, ao menos aproximadamente, ser capturadas em TL. Por exemplo:

𝑃𝜑 corresponde a “𝜑foi o caso” ou “foi o caso que 𝜑”. 𝐹𝜑 corresponde a “𝜑será o caso”. 𝑃𝑃𝜑 corresponde a “fora o caso que 𝜑”. 𝐹𝑃𝜑 corresponde a “terá sido o caso que 𝜑”. 𝑃𝐹𝜑 corresponde a “seria o caso que 𝜑” ou “ia ser o caso que 𝜑”.

Hamblin e Prior mostraram que, em modelos de tempo linear, qualquer sequência de operadores temporais se reduz a uma sequência de no máximo dois operadores. No total, eles identificaram 15 diferentes combinações — ou tempos verbais, como os chamam — que podem ser expressas em TL em fluxo linear do tempo (ver Prior 1967, Capítulo III.5). Mesmo que essas combinações pareçam superar o número de tempos verbais em e.g. Inglês, tam- bém existem propriedades temporais da linguagem natural que não podem ser capturadas em TL: operadores temporais de Prior, tendo como exemplo, não são muito bem adequados para modelar distinções de aspecto (e.g. a distinção entre “Eu escrevi a carta” e “Eu estava escrevendo a carta”), enquanto são debatidas de maneira mais adequada em uma estru- tura18 baseada em intervalos. Para detalhes, ver Kuhn e Portner (2006) e o verbete sobre tempo verbal e aspecto.

3.2 A semântica de TL

A semântica padrão de TL é essencialmente uma semântica à maneira de Kripke, co- nhecida da lógica modal. Em lógica modal, sentenças são valoradas sobre as chamadas estruturas de Kripke19 consistindo de um conjunto não-vazio de mundos possíveis e uma re- lação de acessibilidade entre eles. Em lógica temporal, os mundos possíveis são instantes de tempo, e a relação de acessibilidade tem uma interpretação concreta em termos de pre- cedência temporal. Em outras palavras, sentenças são valoradas sobre modelos baseados em instantes de tempo, modelos esses da forma 𝒯= ⟨𝑇, ≺⟩, doravante chamadas es- truturas temporais20. Observe que até o momento nenhuma condição, como transitividade, irreflexividade, etc., está imposta à relação de precedência ≺.

Dado um conjunto de proposições atômicas 𝑃𝑅𝑂𝑃, um modelo temporal para TL é uma tripla ℳ= ⟨𝑇, ≺, 𝑉⟩onde 𝒯= ⟨𝑇, ≺⟩é uma estrutura temporal e 𝑉é uma valoração atribuindo para cada proposição atômica 𝑝∈𝑃𝑅𝑂𝑃o conjunto de instantes de tempo 𝑉(𝑝) ⊆𝑇no qual 𝑝é considerado verdadeiro. (Equivalentemente, a valoração pode ser dada por uma função 𝐼∶𝑇× 𝑃𝑅𝑂𝑃→{true, false}, a qual atribui um valor de verdade para cada proposição atômica em cada instante de tempo na estrutura temporal, ou para uma descrição de rotulação ou estado 𝐿∶𝑇→𝒫(𝑃𝑅𝑂𝑃), o qual atribui para cada

18N.T.: “framework”. 19N.T.: “Kripke frames”. 20N.T.: “temporal frames”.

instante de tempo o conjunto das proposições atômicas que são consideradas verdadeiras naquele instante.)

A verdade de uma fórmula arbitrária de TL em um dado instante de tempo 𝑡em um dado modelo temporal 𝑀(denotado por ℳ, 𝑡⊧𝜑) é então definido indutivamente como se segue:

• ℳ, 𝑡⊧𝑝sse 𝑡∈𝑉(𝑝), para 𝑝∈𝑃𝑅𝑂𝑃;

• ℳ, 𝑡̸⊧⊥(i.e., não é o caso que ℳ, 𝑡⊧⊥);

• ℳ, 𝑡⊧¬𝜑sse ℳ, 𝑡̸⊧𝜑;

• ℳ, 𝑡⊧𝜑∧𝜓sse ℳ, 𝑡⊧𝜑e ℳ, 𝑡⊧𝜓;

• ℳ, 𝑡⊧𝑃𝜑sse ℳ, 𝑡′ ⊧𝜑para algum instante de tempo 𝑡′ tal que 𝑡′ ≺𝑡;

• ℳ, 𝑡⊧𝐹𝜑sse ℳ, 𝑡′ ⊧𝜑para algum instante de tempo 𝑡′ tal que 𝑡≺𝑡′.

Ou seja, dado um modelo temporal ℳ, uma fórmula da forma 𝑃𝜑é verdadeira em um instante 𝑡sse 𝜑é verdadeiro em algum instante anterior 𝑡′, e 𝐹𝜑é verdadeiro em 𝑡sse 𝜑é verdadeiro em algum instante posterior 𝑡′. Consequentemente, para os duais 𝐻e 𝐺, sustenta-se que 𝐻𝜑é verdadeiro em 𝑡sse 𝜑é verdadeiro em todos os instantes anterio- res 𝑡′, e 𝐺𝜑é verdadeiro em 𝑡sse 𝜑é verdadeiro em todos os instantes posteriores 𝑡′. Note que, do ponto de vista da lógica modal, existem, formalmente falando, duas diferen- tes relações de acessibilidade envolvidas aqui: uma ‘relação-de-anterioridade’ no caso dos operadores de passado e uma ‘relação-de-posterioridade’ no caso dos operadores de futuro. Em lógica temporal, essas duas relações são uniformemente capturadas por uma relação de precedência singular; afinal, ‘anterior’ e ‘posterior’ são apenas conversas entre si (i.e., 𝑡 é anterior a 𝑡′ sse 𝑡′ é posterior a 𝑡).

Uma fórmula 𝜑de TL é válida em um modelo temporal ℳ(denotado por ℳ⊧𝜑) sse é verdadeira em todo instante de tempo no modelo. Ademais, dizemos que 𝜑é válido em uma estrutura temporal 𝒯(denotada por 𝒯⊧𝜑) sse é válida em todo modelo sobre essa estrutura. Por conseguinte, uma fórmula 𝜑é válida (denotada por ⊧𝜑) sse é válida em todas as estruturas temporais, i.e. verdadeira em todos os instantes de tempo em todos os modelos temporais. Uma fórmula 𝜑é satisfazível sse sua negação não é válida, i.e. se 𝜑é verdadeira em algum instante de tempo em algum modelo de tempo.

3.3 A tradução padrão de TL em lógica de primeira-ordem

Como no caso da lógica modal, a linguagem e a semântica de TL pode ser traduzida em lógica clássica de primeira-ordem (ver e.g. van Benthem, 1983).

Suponha que o conjunto das proposições atômicas de TL é 𝑃𝑅𝑂𝑃= {𝑝0, 𝑝1, … }, e deixe 𝐿1 ser uma linguagem de primeira-ordem com =, um símbolo de predicado binário 𝑅, e um conjunto enumerável de símbolos de predicados unários 𝒫= {𝑃0, 𝑃1, … }, um para cada proposição atômica de TL. A tradução padrão21 𝑆𝑇de TL em 𝐿1 é definida como se segue, onde 𝜃[𝑦/𝑥] resulta da substituição de 𝑦por todas as ocorrências livres de 𝑥em 𝜃:

• 𝑆𝑇(𝑝𝑖) = 𝑃𝑖(𝑥);

• 𝑆𝑇(⊥) = ⊥;

• 𝑆𝑇(¬𝜑) = ¬𝑆𝑇(𝜑);

• 𝑆𝑇(𝜑∧𝜓) = 𝑆𝑇(𝜑) ∧𝑆𝑇(𝜓);

• 𝑆𝑇(𝑃𝜑) = ∃𝑦(𝑦𝑅𝑥→𝑆𝑇(𝜑)[𝑦/𝑥]), onde 𝑦é uma variável nova

• 𝑆𝑇(𝐹𝜑) = ∃𝑦(𝑥𝑅𝑦→𝑆𝑇(𝜑)[𝑦/𝑥]), onde 𝑦é uma variável nova

Por exemplo:

𝑆𝑇(𝐺𝑝1 ∨𝐹𝐻𝑝2) = ∀𝑦(𝑥𝑅𝑦→𝑃1𝑦) ∨∃𝑦(𝑥𝑅𝑦∧∀𝑧(𝑧𝑅𝑦→𝑃2𝑧)).

Nem toda fórmula de primeira-ordem tem um correspondente em TL. Atualmente, com um pequeno cuidado extra para reutilizar variáveis individuais, TL pode ser traduzida no fragmento de duas variáveis FO2 da lógica de primeira-ordem, que eventualmente implica a decidibilidade da validade em TL (pois a validade em FO2 é decidível, como mostrado por Grädel e Otto, 1999). tendo como exemplo, o exemplo acima pode ser reescrito como

𝑆𝑇(𝐺𝑝1 ∨𝐹𝐻𝑝2) = ∀𝑦(𝑥𝑅𝑦→𝑃1𝑦) ∨∃𝑦(𝑥𝑅𝑦∧∀𝑥(𝑥𝑅𝑦→𝑃2𝑥)).

21N.T.: “standard translation”, daí 𝑆𝑇.

Dada a tradução padrão, todo modelo temporal ℳ= ⟨𝑇, ≺, 𝑉⟩pode ser considerado um modelo-𝐿1 interpretando 𝑅como ≺e cada 𝑃𝑖como 𝑉(𝑝𝑖). Então:

ℳ, 𝑡⊧𝜑sse ℳ⊧𝑆𝑇(𝜑)[𝑥∶= 𝑡],

ℳ⊧𝜑sse ℳ⊧∀𝑥𝑆𝑇(𝜑).

Assim, a validade de uma fórmula de TL em um modelo temporal é uma propriedade de primeira-ordem. Validade em uma estrutura temporal, por outro lado, acaba sendo uma pro- priedade de segunda-ordem, já que envolve quantização sobre valorações. Se tratarmos os predicados unários de 𝒫como variáveis predicadas de uma linguagem de segunda-ordem 𝐿2, toda estrutura temporal 𝒯= ⟨𝑇, ≺⟩pode ser considerada um modelo-𝐿2, onde as va- riáveis predicadas representam as valorações das respectivas proposições atômicas. Deixe ∀𝑃𝜑denotar o fechamento universal de uma fórmula-𝐿2 𝜑sobre todas as variáveis predi- cadas que ocorrem nele. Então:

𝒯⊧𝜑sse 𝒯⊧∀𝑃∀𝑥𝑆𝑇(𝜑),

⊧𝜑sse ⊧∀𝑃∀𝑥𝑆𝑇(𝜑).

A tradução padrão de TL em lógica de primeira-ordem permite um tratamento sistemá- tico de vários aspectos da lógica temporal com as ferramentas e técnicas da lógica clássica (ver e.g. Blackburn et al., 2006). Como veremos na Seção 3.6, contudo, nem todas as propri- edades de primeira-ordem das estruturas temporais são definíveis por fórmulas temporais; e vice-versa, nem todas as propriedades de estruturas temporais que podem ser expressas por fórmulas de TL são definíveis em primeira-ordem. Surge uma correspondência não- trivial entre lógica temporal e lógica de primeira-ordem como linguagens alternativas para descrever propriedades do tempo.

3.4 Lógica de tempo verbal, lógica de primeira-ordem, e séries de tempo de McTaggart

A tradução padrão discutida na seção anterior vincula a semântica da lógica básica de tempo verbal de Prior à lógica de primeira-ordem. Porém, existem diferenças cruciais entre

as duas abordagens para formalização da lógica do tempo. De fato, na gênese da lógica temporal, a abordagem de Prior era percebida como rival de abordagens mais convencionais usando lógica de primeira-ordem. A rivalidade entre lógica de tempo verbal e lógica de primeira-ordem pode ser vista como refletindo uma distinção fundamental concernente à natureza do tempo, a saber, a distinção entre a série-A e a série-B do tempo introduzida por McTaggart (1908).

Existe uma estreita correspondência entre a série-A de tempo e a lógica de tempo verbal, por um lado, e entre a série-B e a lógica de primeira-ordem, de outro, como já foi observado pelo próprio Prior (1967, Capítulo 1). Considere, por exemplo, a sentença “Escurece, cla- reou, e clareará novamente”. Essa sentença pode ser formalizada em TL como

escurece ∧𝑃(clareia) ∧𝐹(clareia)

enquanto sua formulação em primeira-ordem lê-se

escure(𝑡1) ∧∃𝑡0(𝑡0 ≺𝑡1 ∧clareia(𝑡0)) ∧∃𝑡2(𝑡1 ≺𝑡2 ∧clareia(𝑡2)).

A fórmula de TL consiste em proposições verbalmente temporalizadas (proposições que não contêm operadores temporais estão verbalmente temporalizadas no presente22), e in- voca a perspectiva local do presente. Na fórmula de primeira-ordem, em contraste, as pro- posições são intemporais23 ou sem temporalidade verbal24. Aqui nos são fornecidos predi- cados de instantes de tempo em vez de tempos verbais, e a perspectiva envolvida é uma perspectiva global de fora do tempo. Prior sentiu que nem tudo que pode ser expresso em uma linguagem de tempo verbal pode, da mesma forma, ser expresso em uma sem tempo- ralidade verbal, sendo seu clássico exemplo: “Graças a Deus, acabou!” (Prior, 1959).

3.5 O sistema axiomático K𝑡para TL

Como todo sistema de lógica formal, a lógica temporal tem dois aspectos principais: o semântico e o dedutivo. Nessa seção, apresentaremos um sistema dedutivo para a validade em TL, a saber, a lógica temporal minimal K𝑡. A lógica K𝑡é um sistema axiomático, i.e., é

22N.T.:“present tensed”. 23N.T.: “untensed”. 24N.T.: “tenseless”.

dada por uma lista de axiomas e regras de inferência. O sistema foi primeiramente estudado por Lemoon, após axiomatizações anteriores propostas por Hamblin e Prior (ver Rescher e Urquhart, 1971, Capítulo VI).

A lista de axiomas da lógica temporal minimal K𝑡estende a lista da lógica proposicional clássica com os seguintes quatro esquemas de axioma:

(𝐾𝐺) 𝐺(𝜑→𝜓) →(𝐺𝜑→𝐺𝜓). (𝐾𝐻) 𝐻(𝜑→𝜓) →(𝐻𝜑→𝐻𝜓). (𝐺𝑃) 𝜑→𝐺𝑃𝜑. (𝐻𝐹) 𝜑→𝐻𝐹𝜑.

Os dois primeiros esquemas de axioma são os correspondentes temporais dos assim chamados axiomas-K de lógica modal, daí a terminologia K𝑡. O terceiro e o quarto esquemas de axioma capturam a interação dos operadores de passado e de futuro. Em um nível formal, garantem que esses operadores correspondam a relações temporais conversas, a saber, mais cedo e mais tarde, respectivamente.

As regras de inferência compreendem, além do modus ponens clássico, duas regras de necessitação para os operadores temporais (onde ⊢significa, como de costume, “decidível”):

(MP) Se ⊢𝜑e ⊢𝜑→𝜓, então ⊢𝜓. (NEC𝐺) Se 𝜑, então 𝐺𝜑. (NEC𝐻) Se 𝜑, então 𝐻𝜑.

O sistema axiomático K𝑡é correto25 e completo para a validade em TL: todas e apenas as fórmulas que são válidas em TL podem ser deduzidas a partir dos axiomas por meio das regras de inferência dadas. Para uma prova, ver e.g. Rescher e Urquhart (1971); Goldblatt (1992); e Gabbay et al. 1994).

3.6 Expressando propriedades temporais em TL e extensões de K𝑡

A lógica temporal minimal K𝑡captura aquelas validades de TL que não dependem de quaisquer suposições específicas concernentes às propriedades da relação de precedência

25N.T.: “sound”.

temporal. Porém, muitas propriedades naturais de estruturas temporais podem ser expres- sas por fórmulas temporais, e, tomadas como axiomas adicionais, essas fórmulas podem ser usadas para representar importantes suposições ontológicas a respeito da estrutura do tempo26.

Uma fórmula temporal de TL expressa (define ou corresponde a) uma propriedade de estruturas temporais se a fórmula é válida em todas e apenas nessas estruturas que tenham a propriedade. As correspondências mais importantes entre propriedades de estruturas tem- porais (ver uma lista na Seção 2.1) e TL incluem as fórmulas:

(REF) Qualquer uma entre 𝐺𝜑→𝜑, 𝐻𝜑→𝜑, 𝜑→𝐹𝜑 ou 𝜑→𝑃𝜑 (reflexividade) (TRAN) Qualquer uma entre 𝐺𝜑→𝐺𝐺𝜑, 𝐻𝜑→𝐻𝐻𝜑, 𝐹𝜑→𝐹𝐹𝜑 ou 𝑃𝜑→𝑃𝑃𝜑 (transitividade) (LIN-F) 𝑃𝐹𝜑→(𝑃𝜑∨𝜑∨𝐹𝜑) (linearidade-para-frente) (LIN-P) 𝐹𝑃𝜑→(𝑃𝜑∨𝜑∨𝐹𝜑) (linearidade-para-trás) (LIN) (𝑃𝐹𝜑∨𝐹𝑃𝜑) →(𝑃𝜑∨𝜑∨𝐹𝜑) (linearidade) (BEG) 𝐻⊥∨𝑃𝐻⊥ (o tempo tem um começo (assumindo reflexividade)) (END) 𝐺⊥∨𝐹𝐺⊥ (o tempo tem um fim (assumindo reflexividade)) (NOBEG) 𝑃⊤ou 𝐻𝜑→𝑃𝜑 (o tempo não tem começo)

26N.T.: Nessa passagem há um contraste entre dois sentidos de ‘estrutura’ correntes na filosofia em língua portuguesa, um a respeito de estrutura enquanto um ponto de vista formal ou quadro lógico sobre algo como o tempo (nesse contexto, “temporal frames”) e outro enquanto a base de propriedades sobre a qual constitui ontologicamente o que algo é; nesse caso, a base estrutural do tempo (“the structure of time”). Nesse contexto, o autor aponta que é possível capturar diferentes propriedades da estrutura do tempo enquanto tal dentro de estruturas temporais lógicas.

(NOEND) 𝐹⊤ou 𝐺𝜑→𝐹𝜑 (o tempo não tem fim) (DENSE) Qualquer um entre 𝐺𝐺𝜑→𝐺𝜑, 𝐻𝐻𝜑→𝐻𝜑, 𝐹𝜑→𝐹𝐹𝜑 ou 𝑃𝜑→𝑃𝑃𝜑 (densidade) (DISCR-F) (𝐹⊤∧𝜑∧𝐻𝜑) →𝐹𝐻𝜑 (discretude-para-frente (assumindo linearidade)) (DISCR-P) (𝑃⊤∧𝜑∧𝐺𝜑) →𝑃𝐺𝜑 (discretude-para-frente (assumindo linearidade)) (IND𝐺) 𝐹𝜑∧𝐺(𝜑→𝐹𝜑) →𝐺𝐹𝜑 (indução para frente) (IND𝐻) 𝑃𝜑∧𝐻(𝜑→𝑃𝜑) →𝐻𝑃𝜑 (indução para trás) (COMPL) 𝐴(𝐻𝜑→𝐹𝐻𝜑) →(𝐻𝜑→𝐺𝜑) (completude de Dedekind (recorde que 𝐴𝜑= 𝐻𝜑∧𝜑∧𝐺𝜑)) alternativamente, a completude de Dedekind pode ser expressa por: (𝐹𝐺¬𝜑∧𝐹𝜑) →𝐹(𝐺¬𝜑∧𝐻𝐹𝜑) (WELLORD) 𝐻(𝐻𝜑→𝜑) →𝐻𝜑 (boa-ordenação com transitividade) (FIN-INT) (𝐺(𝐺𝜑→𝜑) →(𝐹𝐺𝜑→𝐺𝜑)) ∧(𝐻(𝐻𝜑→𝜑) →(𝑃𝐻𝜑→𝐻𝜑)) (intervalos finitos) Note que essa fórmula equivale à conjunção de (ING𝐺) e (IND𝐻)

O princípio (LIN) combina linearidade-para-frente (LIN-F) e linearidade-para-trás (LIN-P) em uma condição única. A fórmula resultante não é, contudo, o suficiente para garantir a continuidade da ordem temporal. Em outras palavras, não se pode descartar linhas tem- porais disjuntas. Também vale a pena notar que (IND𝐺) implica discretude-para-trás e que (IND𝐻) implica discretude-para-frente mas não o inverso. Tendo como exemplo, um fluxo de tempo consistindo de uma cópia dos números naturais seguidos por uma cópia dos inteiros é discreto-para-trás, mas não satisfaz (IND𝐺).

Recorde que as últimas três propriedades mencionadas acima — completude de Dede- kind, boa-ordenação e a propriedade intervalar finita — não são definíveis por sentenças de primeira-ordem, mas podem ser expressas por fórmulas temporais. Por outro lado, algumas

propriedades simplíssimas de estruturas temporais que são definíveis em primeira-ordem, como irreflexividade ou anti-simetria, são inexprimíveis em TL. Para mais sobre axiomas temporais que expressam propriedades de tempo e detalhes sobre tais resultados, ver Se- gerberg (1970); Rescher e Urquhart (1971); Burgess (1979), van Benthem (1983, 1995); Goldblatt (1992); e Hodkinson e Reynolds (2006).

Ao estender a lista de axiomas de K𝑡com algum dos vários princípios acima, pode-se capturar a validade de um número de modelos naturais de tempo; isso é, existem extensões axiomáticas que são corretas e completas para as classes correspondentes de estruturas temporais. Algumas dessas extensões foram já estudadas na gênese da Lógica Temporal, e Prior (1967) discute vários sistemas obtidos por postulação de diferentes combinações de axiomas.

K4𝑡= K𝑡+ (TRAN): todas as estruturas transitivas. ((III).1)

S4𝑡= K𝑡+ (REF) + (TRAN): todas as ordenações parciais. ((III).2)

L𝑡= K𝑡+ (TRAN) +(LIN): todas as ordenações lineares estritas. ((III).3)

N𝑡= L𝑡+ (NOEND) + (IND𝐺) + (WELLORD): ⟨N, <⟩. ((III).4)

Z𝑡= L𝑡+ (NOBEG) + (NOEND) + (IND𝐺) + (IND𝐻): ⟨Z, <⟩. ((III).5)

Q𝑡= L𝑡+ (NOBEG) + (NOEND) + (DENSE): ⟨Q, <⟩. ((III).6)

R𝑡= L𝑡+ (NOBEG) + (NOEND) + (DENSE) + (COMPL): ⟨R, <⟩. ((III).7)

Como ilustram essas axiomatizações, o fato de (LIN) não ser suficiente para garantir conectividade em um sentido estrito ou o fato de que a irreflexividade não é definível em TL não constituem aqui limitações severas: conectividade e irreflexividade não produzem novas validades.

Cada uma das lógicas acima acaba sendo decidível (i.e. tem um conjunto decidível de validades), o qual é tipicamente mostrado pela comprovação da assim chamada propriedade de modelo finito (”Toda fórmula satisfatível é satisfatível em um modelo finito”), na maioria dos casos, com respeito aos modelos finitos não-padrões. Para provas detalhadas de com- pletude das variações desses sistemas axiomáticos, bem como provas de decidibilidade, ver Segerberg (1970); Rescher and Urquhart (1971); Burgess (1979); Burgess and Gurevich (1985); Goldblatt (1992); e Gabbay et al. (1994).

4. Extensões de TL em tempo linear

Uma classe muito natural de modelos baseados em instantes é a classe de modelos lineares, e logo após a invenção de Prior da Lógica de Tempo Verbal, muitas extensões de TL sobre tempo linear foram propostas. Nessa seção, discutimos duas dessas extensões da lógica temporal básica de Prior: a extensão de TL para um operador Próxima vez sobre modelos lineares discretos de tempo e a introdução dos operadores Desde que e Até que. Esses operadores também formam a base da lógica temporal de tempo linear LTL, a qual tem aplicações difundidas em ciência da computação.

4.1 Adicionando o operador Próxima Vez

Nos modelos temporais lineares, ilimitados e discretos-para-frente ℳ= ⟨𝑇, ≺, 𝑉⟩, onde todo instante 𝑡tem um único sucessor imediato 𝑠(𝑡), é natural adicionar um operador temporal 𝑋(“PróXima Vez” ou “Amanhã”)27 com semântica28:

ℳ, 𝑡⊧𝑋𝜑sse ℳ, 𝑠(𝑡) ⊧𝜑.

Isso é, 𝑋é verdade em um instante de tempo 𝑡se e somente se 𝜑é verdadeiro no imediato sucessor 𝑠(𝑡) de 𝑡. O operador Próxima Vez foi já mencionado por Prior (1967, Capítulo IV.3), mas sua importância foi primeiramente apreciada em sua totalidade no con- texto de LTL.

O operador 𝑋satisfaz o axioma K

(K𝑋) 𝑋(𝜑→𝜓) →(𝑋𝜑→𝑋𝜓);

e o axioma da funcionalidade

(FUNC) 𝑋¬𝜑↔¬𝑋𝜑.

Ele também permite uma definição recursiva de ponto fixo do 𝐺(FP𝐺), e, na ordenação dos números naturais, os operadores 𝑋e 𝐺satisfazem um princípio de indução (IND).

27N.T.: Originalmente, “NeXt Time or Tomorrow”. 28Em especial a literatura de ciência da computação inicialmente usava por vezes a notação ○em vez de 𝑋 para o operador Próxima Vez.

Assumindo que a relação de precedência temporal ≺seja reflexiva, o que é uma suposição padrão em ciência da computação, obtemos as seguintes definições:

(FP𝐺) 𝐺𝜑↔(𝜑∧𝑋𝐺𝜑); (IND) 𝜑∧𝐺(𝜑→𝑋𝜑) →𝐺𝜑.

Na linguagem com 𝐺, 𝐻e 𝑋:

L𝑡(𝑋) = L𝑡+ 𝐾𝑋+ 𝐹𝑈𝑁𝐶+ 𝐹𝑃𝐺 axiomatiza completamente a lógica temporal de ordens lineares, ilimitadas e discretas-para-frente, enquanto

N𝑡(𝑋) = N𝑡+ 𝐾𝑋+ 𝐹𝑈𝑁𝐶+ 𝐹𝑃𝐺+ 𝐼𝑁𝐷

axiomatiza comopletamente a lógica temporal de ⟨N, 𝑠, ≤⟩, onde 𝑠(𝑛) = 𝑛+ 1.

Um análogo passado de 𝑋, geralmente denotado por 𝑌(“𝑂𝑛𝑡𝑒𝑚”)29, pode ser definido e axiomatizado da mesma forma. Para mais detalhes, ver Goldblatt (1992) e Andréka et al. (1995).

4.2 Adicionando Desde que e Até que

Talvez a extensão mais importante da lógica de tempo verbal TL de Prior foi a introdução dos operadores temporais binários 𝑆(“Desde que”)30 e 𝑈(“Até que”)31 por Hans Kamp em sua dissertação doutoral (Kamp, 1968). Os significados intuitivos desses operadores são32

𝜑𝑆𝜓 “𝜑foi o caso desde que 𝜓foi o caso”. 𝜑𝑈𝜓 “𝜑será o caso até que 𝜓seja o caso”.

Tendo como exemplo, a sentença “Vou continuar tentando até ter sucesso” pode ser formalizada como tento 𝑈tenha sucesso. Como um outro exemplo, “Desde quando Mia

29N.T.: Originalmente, “Yesterday”, daí 𝑌. 30N.T.: Originalmente “Since”. 31N.T.: Originalmente “Until”. 32Na literatura lógica filosófica, frequentemente uma notação de prefixo para 𝑈e 𝑆é usada e os dois argumentos são trocados, i.e., 𝑈𝜓𝜑é usado para 𝜑𝑈𝜓.

saiu de casa, Joe ficou infeliz e bebeu até perder a consciência” pode ser formalizada usando Desde que e Até que como:

(Joe está infeliz ∧(Joe bebe 𝑈¬(Joe está consciente))) 𝑆(Mia sai).

A semântica formal de 𝑆e 𝑈em um modelo temporal ℳ= ⟨𝑀, ≺, 𝑉⟩é dada pelas duas cláusulas seguintes:

ℳ, 𝑡⊧𝜑𝑆𝜓 sse ℳ, 𝑠⊧𝜓para algum 𝑠tal que 𝑠≺𝑡

e ℳ, 𝑢⊧𝜑para todo 𝑢tal que 𝑠≺𝑢≺𝑡; ℳ, 𝑡⊧𝜑𝑈𝜓 sse ℳ, 𝑠⊧𝜓para algum 𝑠tal que 𝑡≺𝑠

e ℳ, 𝑢⊧𝜑para todo 𝑢tal que 𝑡≺𝑢≺𝑠.

Essas são as versões ‘estritas’ de 𝑆e 𝑈prevalentes na filosofia. Em ciência da com- putação, geralmente versões reflexivas das clausas semânticas são consideradas.

Os operadores temporais de Prior 𝑃e 𝐹são definíveis em termos de 𝑆e 𝑈:

𝑃𝜑∶= ⊤𝑆𝜑e 𝐹𝜑∶= ⊤𝑈𝜑.

Sobre ordens temporais lineares, irreflexivas e discretas-para-frente, 𝑆e 𝑈também permitem uma definição do operador Próxima Vez 𝑋:

𝑋𝜑∶= ⊥𝑈𝜑.

Note que essa definição falha em ordens temporais reflexivas, o que mostra que as versões irreflexivas de 𝑆e 𝑈são mais expressivas que suas contrapartes reflexivas.33 Na- turalmente outros operadores podem ser definidos em termos de 𝑆e 𝑈como, a título de exemplo, Antes34, dado por 𝜑𝐵𝜓∶= ¬((¬𝜑)𝑈𝜓) com leitura intuitiva “Se 𝜓vai ser o caso no futuro, 𝜑vai ocorrer antes que 𝜓”.

33De fato, as versões reflexivas de 𝑆e 𝑈podem ser definidas em termos daquelas irreflexivas: 𝜑𝑆ref𝜓∶= 𝜓∨(𝜑∧𝜑𝑆𝜓) e igualmente para 𝑈, mas em geral não vice versa. Ainda que, em estruturas lineares discretas, os operadores estritos sejam definíveis em termos de suas contrapartes reflexivas usando 𝑋e seu análogo passado, respectivamente: e.g. 𝜑𝑈𝜓∶= 𝑋(𝜑𝑈ref𝜓). 34N.T.: Originalmente “Before”.

Kamp (1968) provou o seguinte resultado concernente ao poder expressivo das lingua- gens temporais com “Desde que” e “Até que”:

Todo operador temporal sobre uma classe de ordenações contínuas, estritas e lineares que é definível em lógica de primeira-ordem é exprimível em termos de 𝑆e 𝑈.

Stavi posteriormente propôs mais dois operadores, 𝑆′ e 𝑈′, que, quando adicionados a 𝑆e 𝑈, fazem a linguagem temporal expressivamente completa em todas as estruturas line- ares. Porém, como mostrado por Gabby, nenhum número finito de novos operadores pode tornar uma linguagem temporal funcionalmente completa em todas as ordenações parciais. Ver Gabby et al. (1994) para um panorama desses resultados.

Burgess (1982a) forneceu um sistema axiomático completo da lógica desde-que-até- que na classe de todas as ordenações lineares com relação de precedência reflexiva, a qual foi mais simplificada por Xu (1988). Extensões dessa axiomatização para ordenações lineares estritas foram obtidas por Venema (1993) e Reynolds (1994; 1996); Para detalhes e resultados relacionados, ver Burgess (1984); Zanardo (1991); Gabby et al. (1994); Finger et al. (2002); e Hodkinson e Reynolds (2006). São apresentados o sistema axiomático Burgess-Xu e algumas de suas extensões no documento suplementar:

Sistema Axiomático de Burgess-Xu para Desde que e Até que e Algumas Ex- tensões

4.3 A lógica temporal de tempo linear LTL

A lógica temporal mais popular e conhecida usada em ciência da computação é a lógica de tempo linear LTL, a qual foi proposta no artigo seminal de Pnueli (1977), e foi inicial e explicitamente estudada e axiomatizada em Gabbay et al. (1980). Em LTL, o tempo é concebido como uma sucessão linear e discreta de instantes de tempo, e a linguagem involve os operadores 𝐺, 𝑋e 𝑈(sem operadores no passado). LTL é interpretada em ⟨N, ≤⟩, onde a ordenação temporal é assumida como reflexiva, como é comum em ciência da computação.

A lógica LTL é muito útil para expressar propriedades de computações infinitas em sis- temas reativos, como segurança, vivacidade e justiça, conforme descrito na Seção 11.1. Por exemplo, a especificação “Toda vez que uma mensagem é enviada, uma confirmação de

recebimento será retornada, e a mensagem não será marcada como ´enviada’ antes que uma confirmação de recebimento seja retornada” pode ser formalizada em LTL como:

𝐺(Enviada →(¬Marcada como Enviada 𝑈Confirmação Retornada)).

O sistema axiomático para LTL estende a lógica proposicional clássica pelo axioma-K para 𝐺, pelo axioma-K e pelos axiomas de funcionalidade para 𝑋, bem como pelos axiomas que fornecem caracterizações de ponto fixo das versões reflexivas de 𝐺e 𝑈:

(K𝐺) 𝐺(𝜑→𝜓) →(𝐺𝜑→𝐺𝜓) (K𝑋) 𝑋(𝜑→𝜓) →(𝑋𝜑→𝑋𝜓) (FUNC) 𝑋¬𝜑↔¬𝑋𝜑 (FP𝐺) 𝐺𝜑↔(𝜑∧𝑋𝐺𝜑) (GFP𝐺) 𝜓∧𝐺(𝜓→(𝜑∧𝑋𝜓)) →𝐺𝜑 (FP𝑈) 𝜑𝑈𝜓↔(𝜓∨(𝜑∧𝑋(𝜑𝑈𝜓))) (LFP𝑈) 𝐺((𝜓∨(𝜑∧𝑋𝜃)) →𝜃) →(𝜑𝑈𝜓→𝜃).

As regras de inferência envolvem somente o modus ponens clássico e a regra de neces- sitação para 𝐺. Em termos técnicos, o axioma (FP𝐺) diz que 𝐺𝜑é um ponto fixado do ope- rador Γ𝐺definido por Γ𝐺(𝜃) = 𝜑∧𝑋𝜃, onde (GFP𝐺) diz que 𝐺𝜑é (conjuntistamente,35

em termos de suas extensões) o maior ponto pós-fixado de Γ𝐺. Da mesma forma, o axioma (FP𝑈) diz que 𝜑𝑈𝜓é um ponto fixado do operador Γ𝑈definido por Γ𝑈(𝜃) = 𝜑∧𝑋𝜃, onde (LFP𝑈) diz que 𝜑𝑈𝜓é o ponto menos pré-fixado de Γ𝑈. Algumas variações desse sistema axiomático estão presentes no documento suplementar:

Algumas variações do Sistema Axiomático para LTL

Os primeiros estudos de lógicas temporais para tempo linear estão presentes em Res- cher e Urquhart (1971) e McArthur (1976). Provas de completude das variações do sistema axiomático dadas acima podem ser encontradas em Gabbay et al. (1980; 1994); Goldblatt (1992); e Finger et al. (2002). Todas as lógicas mencionadas nessa seção têm a proprie- dade de modelo finito (geralmente, com respeito aos modelos não-padrões) e, portanto, são decidíveis. Para provas de decidibilidade, ver as referências sobre completude.

35N.T.: “set-theoretically”.

5. Lógicas temporais de tempo ramificado

Grande parte dos trabalhos de Prior sobre Lógica de Tempo Verbal foi inicialmente moti- vada pelos problemas concernentes à relação entre tempo e modalidade suscitados pelo Ar- gumento do Dominador de Diodoro Crono e sua conclusão fatalista. Prior tinha um interesse genuíno em temas como o indeterminismo e o futuro em aberto. Uma de suas principais preocupações aqui era permitir a liberdade humana. Para capturar a noção de necessidade histórica subjacente ao argumento de Diodoro, ele optou por uma representação ramificada da inter-relação de tempo e modalidade, a qual foi-lhe sugerida pela primeira vez em uma carta de Kripke em 1958 (ver Ploug e Øhrstrøm, 2012). A concepção diodoreana de mo- dalidade como quantificação em tempo linear foi abandonada e substituída pela figura de uma árvore, cujos ramos representam possibilidades alternativas para o futuro. Prior (1967, Chapter 7) considerou duas diferentes versões de lógica temporal de tempo ramificado, as quais ele associou às visões históricas de Peirce e Ockham, respectivamente. Um trata- mento formal inicial dessas ideias é fornecido por Thomason (1970; 1984) e Burgess (1978). Muitos resultados técnicos e desenvolvimentos adicionais foram propostos desde então, e mencionamos os mais importantes deles abaixo. Para as visões motivacionais de Prior so- bre indeterminismo e liberdade humana, ver Øhrstrøm e Hasle (1995, Chapers 2.6 e 3.2) e Øhrstrøm (2019). Uma discussão detalhada dos aspectos filosóficos da teoria do tempo ramificado está contida em e.g. Belnap et al. (2001) e Correia e Iacona (2013).

5.1 A teoria do tempo ramificado de Prior

A imagem que está no coração da teoria de tempo ramificado de Prior é uma reminis- cência da que foi evocada em O Jardim de Caminhos de Bifurcação36 de Borges. A inter- relação de tempo e modalidade é representada como uma árvore de histórias alternativas que é linear em volta do passado e ramificada em futuros possíveis múltiplos. A linearidade- para-trás captura a ideia de que o passado está fixado; a ramificação-para-frente reflete a abertura do futuro. Em cada momento no tempo pode haver mais de um caminho levando ao futuro, e cada um desses caminhos representa uma possibilidade de futuro.

Formalmente, uma árvore (ou uma estrutura de tempo ramificado) é uma estrutura tem- poral 𝒯= ⟨𝑇, ≺⟩onde a relação de precedência temporal ≺é uma ordenação parcial

36N.T.: Originalmente “The Garden of Forking Paths”.

linear-para-trás no conjunto de instantes de tempo 𝑇, de modo que quaisquer dois instantes tem um predecessor-≺comum em 𝑇. Isso é, todo instante de tempo em uma árvore tem um conjunto ordenado linear de predecessores-≺, e quaisquer dois instantes compartilham algum passado comum. A condição preliminar exclui ramificação-para-trás, enquanto a pos- terior assegura ‘conectividade histórica’. Na literatura filosófica, a relação de precedência temporal ≺é comumente assumida como sendo irreflexiva, i.e. uma ordem parcial estrita, enquanto na ciência da computação geralmente são estudadas estruturas reflexivas.

Uma árvore 𝒯= ⟨𝑇, ≺⟩retrata alternatividades, possibilidades mutuamente incompa- tíveis para o futuro em uma estrutura unificada, e pode ser dividida em múltiplas histórias. Uma história em 𝒯é um conjunto maximal (i.e. não-extensível) de instante de tempo que é linearmente ordenada por ≺, isso é, um caminho inteiro através da árvore; e representa um curso completo possível de eventos. Denotamos o conjunto de todas as histórias em 𝒯 com ℋ(𝑇), e usamos ℋ(𝑡) para o conjunto das histórias passando através de um dado instante de tempo 𝑡em 𝒯.

Alguns filósofos têm criticado o rótulo ‘tempo ramificado’37 como um nome impróprio, argumentando que o tempo não se ramifica, mas evolui linearmente. Inicialmente o criticismo nessa linha é encontrado em Rescher e Urquhart (1971), e um ponto semelhante é levantado em Belnap et al. (2001), que sugerem, em vez daquele, o rótulo ‘histórias ramificadas’38. Esse criticismo também põe em dúvida a adequação da terminologia ‘instantes de tempo’39

usada aqui para se referir aos pontos primitivos da árvore. Aderimos à terminologia por razão de uniformidade. Na literatura de tempo ramificado, a expressão mais neutra ‘momentos’40

prevalece, e em Belnap et al. (2001) a distinção entre instantes de tempo e momentos é formalmente elaborada: estruturas de tempo ramificado são associadas ao conjunto de instantes de tempo linearmente ordenados, onde um instante é definido como o conjunto de momentos contemporâneos contidos em histórias diferentes.

5.2 A lógica temporal de tempo ramificado peirciana

A lógica básica de tempo verbal LTL de Prior é neutra quanto à estrutura do tempo. Em um cenário de tempo ramificado com possibilidades futuras alternativas, a semântica original

37N.T.: “branching time”. 38N.T.: “branching histories”. 39N.T.: “time instants”. 40N.T.: “moments”.

do operador futuro 𝐹, contudo, não é mais adequada para capturar a verdade futura. Nesse cenário, o operador de futuro 𝐹meramente lê “possivelmente será o caso que …”. Prior (1967, Capítulo 7), portanto, considerou duas semânticas alternativas para o operador de futuro em tempo ramificado, que deram origem às lógicas temporais de tempo ramificado peirciana e ockhamista, respectivamente.

Na lógica de tempo ramificado peirciana PBTL, o sentido intuitivo do operador de futuro 𝐹é “necessariamente será o caso que …”. Isso é, a verdade do futuro é concebida como verdade em todos os futuros possíveis. Nessa leitura, o operador de futuro 𝐹não é mais o dual do operador forte de futuro 𝐺, o qual agora precisa ser incluído como um operador primi- tivo adicional na linguagem. Dado um conjunto de proposições atômicas PROP, o conjunto de fórmulas de PBTL pode ser definido recursivamente como se segue:

𝜑∶= 𝑝∈𝑃𝑅𝑂𝑃∣⊥∣¬𝜑∣(𝜑∧𝜑) ∣𝑃𝜑∣𝐹𝜑∣𝐺𝜑.

As fórmulas de PBTL são valoradas em um modelo temporal ℳ= ⟨𝑇, ≺, 𝑉⟩em uma árvore 𝒯= ⟨𝑇, ≺⟩, denominada um modelo de árvore peirciana. Como de costume, 𝑉é uma valoração que atribui a toda proposição atômica 𝑝∈𝑃𝑅𝑂𝑃o conjunto de instantes de tempo 𝑉(𝑝) ⊆𝑇no qual 𝑝é considerado verdadeiro, e a verdade de uma fórmula arbitrária 𝜑de PBTL em um dado instante de tempo 𝑡em um modelo de árvore peirciano ℳ é definido indutivamente. As cláusulas para os conectivos verifuncionais e para o operador de passado 𝑃(e seu dual 𝐻) são como em TL (ver Seção 3.2), e somente forneceremos aqui as cláusulas semânticas para os operadores de futuro 𝐹e 𝐺:

ℳ, 𝑡⊧𝐹𝜑 sse para toda história ℎ∈ℋ(𝑡), existe algum instante de tempo 𝑡′ ∈ℎtal que 𝑡≺𝑡′ e ℳ, 𝑡′ ⊧𝜑; ℳ, 𝑡⊧𝐺𝜑 sse para toda história ℎ∈ℋ(𝑡) e para todo instante 𝑡′ ∈ℎtal que 𝑡≺𝑡′, ℳ, 𝑡′ ⊧𝜑.

Assim, de acordo com a semântica peirciana, uma fórmula da forma 𝐹𝜑é verdadeira em um instante 𝑡se e somente se toda história passando por 𝑡contém algum instante posterior 𝑡′

no qual 𝜑é verdadeiro. O operador forte de futuro 𝐺retém essencialmente sua semântica original, mas agora se lê “será necessariamente sempre o caso que …”. Note que nesse caso a quantificação universal sobre histórias é redundante e pode ser omitida sem perda de significado. O dual de 𝐺é o operador fraco de futuro de TL, o que é agora denotado por

𝑓, enquanto o dual do 𝐹peirciano é comumente escrito 𝑔(cf. Burgess, 1980). Todos os operadores de futuro envolvem (implícita ou explicitamente) quantificação sobre histórias e são modalizadas: elas capturam possibilidade e necessidade relativamente ao futuro. Não existe futuro atual e, de acordo com isso, nenhuma noção clara de verdade futura. Como isso está de acordo com a visão mantida por Peirce, Prior denominou esse sistema ‘peirciano’.

Note que, na lógica temporal peirciana, a fórmula 𝜑→𝐻𝐹𝜑não é mais válida, o que bloqueia o Argumento do Dominador de Diodoro Crono: o que é o caso agora não precisa ter sido necessariamente no passado. Além disso, enquanto o peircianismo preserva a bivalência e o princípio de terceiro excluído 𝜑∨¬𝜑, isso falsifica todas as fórmulas que expressam futuros contingentes e, portanto, invalida o princípio do terceiro excluído futuro 𝐹𝜑∨𝐹¬𝜑. Esse princípio afirma que, eventualmente, 𝜑ou ¬𝜑será o caso e é geralmente julgado intuitivamente válido (ver e.g. Thomason, 1970).

Uma axiomatização finita completa da lógica temporal de tempo ramificado peirciana foi dada por Burgess (1980), usando uma versão da assim-chamada Regra da Irreflexivi- dade de Gabbay. Zanardo (1990) fornece uma axiomatização alternativa, onde a Regra da Irreflexividade de Gabbay é substituída por uma lista infinita de axiomas.

5.3 A lógica temporal de tempo ramificado ockhamista

Embora o próprio Prior fosse favorável ao peircianismo, a lógica temporal de tempo ramificado ockhamista, que ele desenvolveu como uma alternativa possível, tem ganhado muito mais influência na literatura sobre tempo ramificado. Na lógica de tempo ramificado ockhamista OBTL, verdade não é somente relativizada a um instante de tempo na árvore, mas também a uma história passando através desse instante, e o operador de futuro 𝐹é agora valorada ao longo de uma história dada. Assim, o significado intuitivo de 𝐹torna-se ”com respeito à história dada, vai ser o caso que …”. Além dos operadores temporais 𝐹e 𝑃, a linguagem de OBTL contém um operador modal 3 e seu dual 2, os quais são interpretados como quantificadores sobre histórias. Dado um conjunto de proposições atômicas PROP, o conjunto das fórmulas de OBTL pode ser recursivamente definida por

𝜑∶= 𝑝∈𝑃𝑅𝑂𝑃∣⊥∣¬𝜑∣(𝜑∧𝜑) ∣𝑃𝜑∣𝐹𝜑∣3𝜑.

Na semântica ockhamista, fórmulas são interpretadas em um modelo sobre uma árvore 𝒯= ⟨𝑇, ≺⟩em pares (𝑡, ℎ) consistindo de um instante de tempo 𝑡∈𝑇e uma história

ℎ∈ℋ(𝑡) contendo esse instante. Algumas vezes os pares instante-história (𝑡, ℎ) são concebidos como ‘ramos iniciais’ que começam no instante 𝑡e abrangem o futuro possível especificado pela história ℎ(ver e.g. Zanardo, 1996).

Naturalmente, surge a questão de como valorar as proposições atômicas no modelo: os valores de verdade das proposições atômicas dependem somente dos instantes de tempo, ou dependem também da história? A resposta para essa questão liga-se crucialmente a se proposições atômicas podem conter ‘traços de futuridade’41 ou não (Prior, 1967, 124). Não há consenso no tratamento das proposições atômicas na literatura (cf. Zanardo, 1996), e o próprio Prior alimentou a ideia de uma linguagem de duas-classes42 com dois diferen- tes tipos de proposições atômicas43 cada qual requerendo um tratamento diferente (Prior, 1967, Capítulo 7.4). Aqui permitiremos que os valores de verdade de proposições atômicas dependam de ambos, o instante de tempo e a história. O caso mais específico de proposi- ções baseadas em instantes pode ser obtido impondo o requisito adicional de que a fórmula 𝑝→2𝑝seja válida para 𝑝∈𝑃𝑅𝑂𝑃.

Assim, um modelo de árvore ockhamista é uma tripla ℳ= ⟨𝑇, ≺, 𝑉⟩onde 𝒯= ⟨𝑇, ≺⟩é uma árvore e 𝑉é uma valoração que atribui a toda proposição atômica 𝑝∈ 𝑃𝑅𝑂𝑃o conjunto de pares instante-história 𝑉(𝑝) ⊆𝑇×ℋ(𝒯) em que 𝑝é considerado verdadeiro. A verdade de uma fórmula arbitrária 𝜑de OBTL em um par instante-história (𝑡, ℎ) em um modelo de árvore ockhamista ℳé definida indutivamente como se segue:

ℳ, 𝑡, ℎ⊧𝑝 sse (𝑡, ℎ) ∈𝑉(𝑝), para 𝑝∈𝑃𝑅𝑂𝑃;

ℳ, 𝑡, ℎ̸⊧⊥;

ℳ, 𝑡, ℎ⊧¬𝜑 sse ℳ, 𝑡, ℎ̸⊧𝜑; ℳ, 𝑡, ℎ⊧𝜑∧𝜓 sse ℳ, 𝑡, ℎ⊧𝜑e ℳ, 𝑡, ℎ⊧𝜓; ℳ, 𝑡, ℎ⊧𝑃𝜑 sse ℳ, 𝑡′, ℎ⊧𝜑, para algum instante de tempo 𝑡′ ∈ℎtal que 𝑡′ ≺𝑡; ℳ, 𝑡, ℎ⊧𝐹𝜙 sse ℳ, 𝑡′, ℎ⊧𝜙, para algum instante de tempo 𝑡′ ∈ℎtal que 𝑡≺𝑡′; ℳ, 𝑡, ℎ⊧3𝜑 sse ℳ, 𝑡′, ℎ′ ⊧𝜑para alguma história ℎ′ ∈ℋ(𝑡).

41N.T.: Uma tradução para expressão de Prior “traces of futurity”. 42N.T.: “two-sorted language”. 43N.T.: “kinds of atomic propositions”.

Os operadores temporais são essencialmente interpretados como na lógica temporal linear: o instante de valoração é simplesmente deslocado para trás e para frente na história dada. Note que o requisito de “𝑡∈ℎ” é redundante na cláusula semântica para o operador de passado 𝑃, como não há ramificação para trás. É crucial, contudo, na cláusula para o operador de futuro 𝐹. Como de costume, os operadores temporais fortes 𝐻e 𝐺são definidos como os duais de 𝑃e 𝐹, respectivamente. Os operadores modais quantificam sobre o conjunto das histórias que passam através do instante atual. O operador 3 é um quantificador existencial sobre esse conjunto e captura a possibilidade, enquanto seu dual 2 envolve uma quantificação universal e expressa ‘inevitabilidade’ ou ´necessidade histórica’.

Dizemos que uma fórmula de OBTL é ockhamisticamente válida se e somente se é verdade em todos os pares instante-história em todos os modelos de árvores ockhamistas. Obviamente, todas as fórmulas temporais que são válidas em modelos lineares de tempo são também ockamisticamente válidas. Portanto, o ockamismo valida o princípio de terceiro excluído futuro 𝐹𝜑∨𝐹¬𝜑(sob a suposição de que o tempo não termina) bem como a fórmula 𝜑→𝐻𝐹𝜑. Invalida, contudo, o princípio da necessidade do passado 𝑃𝜑→ 2𝑃𝜑, e, desse modo, bloqueia o Argumento do Dominador de Diodoro.

Enquanto na lógica de tempo ramificado peirciana PBTL a verdade futura é modalizada, na lógica de tempo ramificado ockhamista OBTL a verdade e a modalidade futuras separam- se. As fórmulas peircianas 𝐹𝜑e 𝐺𝜑são equivalentes às ockhamistas 2𝐹𝜑e 2𝐺𝜑, res- pectivamente. De fato, PBTL pode ser observada como um fragmento próprio de OBTL, a saber, o fragmento que compreende todas e somente aquelas fórmulas que são recur- sivamente construídas a partir de proposições atômicas (baseadas em instantes) usando conectivos verifuncionais e as modalidades combinadas 2𝐹, 2𝐺e seus duais 3𝐹e 3𝐺. Contudo, a linguagem peirciana é menos expressiva que a ockhamista, carecendo e.g. de um equivalente para 3𝐺𝐹𝜑(para uma prova, ver Reynolds, 2002).

Ao relativizar a verdade em um instante para uma história na árvore, a lógica de tempo ramificado ockhamista oferece uma noção de verdade futura clara. Do ponto de vista filosó- fico, contudo, a relativização para uma história não é inteiramente não-problemática. Existem essencialmente dois diferentes modos para interpretar o parâmetro de história ockhamista: primeiro, pode-se pensar no parâmetro de história como referindo-se ao curso atual dos eventos na árvore de possibilidade e, uma vez que essa ideia se encaixa bem na visão de Ockham sobre o futuro, Prior escolheu o rótulo ‘ockhamismo’. A posição atualista desen- cadeou uma variedade de lógicas temporais de tempo ramificado, que são frequentemente

resumidas sob as teorias do rótulo ‘Linha Vermelha Fina’44 (para uma discussão, ver Belnap e Green, 1994; Belnap et al. 2001; e Øhrstrøm, 2009). Segundo, pode-se pensar no parâme- tro da história como um parâmetro de verdade auxiliar que não pode ser inicializado em um contexto: um contexto de enunciado, pode-se argumentar, determina unicamente o instante de tempo do enunciado, mas não faz e não pode destacar uma das histórias que passam através desse instante se o futuro está genuinamente aberto. Essa linha de pensamento deu origem a relatos ‘pós-semânticos’, os quais visam preencher a lacuna entre a maqui- naria semântica recursiva e um contexto introduzindo uma noção de super-verdade, mais notavelmente o supervaloracionismo de Thomason (Thomason, 1970) e a pós-semântica avaliativamente sensível de MacFarlane (MacFarlane, 2003; 2014)45. Essas abordagens sacrificam a bivalência, mas preservam o princípio de terceiro excluído 𝜑∨¬𝜑e o princípio de terceiro excluído futuro 𝐹𝜑∨𝐹¬𝜑.

De um ponto de vista lógico, a abordagem ockhamista para tempo ramificado carrega uma forte semelhança com a ideia subjacente à noção de uma estrutura 𝑇× 𝑊e a noção mais geral de uma estrutura de Kamp, discutida em Thomason (1984); o último é tecnica- mente equivalente à noção de uma estrutura ockhamista introduzida em Zanardo (1996). Esses tipos de estruturas são construídas sobre um conjunto de mundos possíveis distintos, cada qual é dotado de uma estrutura temporal linear interna46, e assume uma relação de mundos possíveis de acessibilidade histórica relativa ao tempo47. Isso é, a sobreposição de histórias é substituída pela acessibilidade, e os mundos possíveis são considerados ele- mentos primitivos enquanto em histórias de tempo ramificado são definidos em termos de instantes. Como uma consequência, se mesclarmos uma estrutura consistindo de mundos possíveis historicamente relacionados em uma única árvore (substituindo a acessibilidade pela identidade), novas histórias poderão surgir que não correspondam a nenhum dos mun- dos possíveis (para a construção, ver e.g. Reynolds, 2002).

Tecnicamente, a diferença entre uma abordagem baseada em mundos possíveis e uma abordagem baseada em tempo ramificado pode ser superada equipando as estruturas de tempo ramificado com um conjunto primitivo de histórias que é rico o suficiente para cobrir a

44N.T.: “Thin Red Line”. 45N.T.: “Thomason’s supervaluationism and MacFarlane’s assessment-sensitive post-semantics”. 46N.T.: “an internal linear temporal structural”. 47N.T.: “a time-relative, historical accessibility relation between possible worlds”.

estrutura inteira, um assim-chamado ramalhete48. uma árvore ramalhenta49 é definida como uma tripla ⟨𝑇, ≺, ℬ⟩onde 𝒯= ⟨𝑇, ≺⟩é uma árvore e o ramalhete ℬ⊆𝒯(𝑡) é um conjunto não-vazio de histórias tal que todo instante em 𝒯pertence a alguma história em ℬ(Burgess, 1978; 1980). A lógica de tempo ramificado ockhamista generaliza diretamente as árvores ramalhentas: a única diferença é que a semântica está agora restrita às histórias do ramalhete. A validade de uma árvore ramalhenta é equivalente à validade de Kamp (Za- nardo, 1996; Reynolds, 2002), mas é mais fraca que a validade ockhamista total. Reynolds (2002) oferece o seguinte exemplo de uma fórmula que é ockhamisticamente válida, mas é falsificável em arvores ramalhentas (contra-exemplos adicionais foram oferecidos em e.g. Burgess, 1978 e Nishimura, 1979):

2𝐺(2𝑝→3𝐹2𝑝) →3𝐺(2𝑝→𝐹2𝑝)

O antecedente dessa fórmula intuitivamente permite a construção de uma ‘história li- mite’ em que 2𝑝sempre se sustenta em um ramalhete infinito de histórias diferentes. Tais histórias limite podem ser omitidas em árvores ramalhentas, o que deu origem a discussões filosóficas concernentes à adequação dessas estruturas (ver e.g. Nishimura, 1979; Thoma- son, 1984; e Belnap et al., 2001).

Uma axiomatização completa da validade em árvores ramalhentas é dada em Zanardo (1985) e Reynolds (2002). Encontrar uma axiomatização completa para a validade ockha- mista acabou sendo mais difícil. Foi demonstrado que a classe das árvores ockhmistas não é definível na classe das árvores ramalhentas (Zanardo et al., 1999). Em Reynolds (2003), uma axiomatização completa para a validade Ockhamista é reivindicada e uma prova é es- boçada. Nesse sistema, o problema das histórias emergentes é tratado por um esquema de axioma infinito que é baseado na fórmula dada acima e deve supostamente garantir a ‘propriedade de fechamento de limite’. A prova completa, contudo, não apareceu ainda. O sistema axiomático proposto pode ser encontrado no documento suplementar:

O Sistema Axiomático de Reynolds para OBTL

48N.T.: “bundle”. Termo aqui de difícil tradução para o português, mas que é entendido, nesse contexto, como um pacote de ramos (branches) ou ainda como um ”feixe de setas de tempo histórico” onde vários ramos estão agrupados e, paralelamente, estendendo-se na mesma direção (para o futuro e/ou para o passado) 49N.T.: “bundle tree”.

5.4 Extensões do peircianismo e do ockhamismo

Diversas variações e extensões das lógicas temporais de tempo ramificado perciana e ockhamista foram propostas e estudadas nos últimos anos, incluindo lógicas que unificam ambas estruturas50, e mencionaremos brevemente algumas delas aqui.

Brown e Goranko (1999) propuseram uma axiomatização de uma lógica que combina ideias peircianas e ockhamistas. A linguagem da lógica de tempo ramificado ockhamista é estendida por uma modalidade para um ramo alternativo, e um tipo especial de variáveis de ventilador51 é introduzido para representar todas as histórias passando por um instante.

A lógica de tempo ramificado com funções de indistiguibilidade52 desenvolvida em Za- nardo (1998) unifica o peircianismo e o ockhamismo. A linguagem estende a lógica tem- poral peirciana com operadores modais, e as fórmulas são valoradas nas assim-chamadas árvores-I, as quais são árvores 𝒯= ⟨𝑇, ≺⟩com uma função de indistinguibilidade I que atribui para cada instante de tempo em 𝒯uma partição do conjunto das histórias passando através desse instante. Enquanto na semântica ockhamista a verdade em um instante é re- lativa a uma história, na semântica sobre árvores-I a verdade em um instante é relativizada a uma classe de equivalência módulo indistinguível53 nesse instante, i.e., para um conjunto de histórias. O peircianismo e o ockhamismo correspondem aos casos limitantes onde a par- tição é trivial, isso é, um singuleto54 ou um conjunto de singuletos, respectivamente. Para detalhes, ver Zanardo (1998), bem como Zanardo (2013) e Ciuni e Zanardo (2010), onde a ideia é combinada com elementos da lógica stit de agência.

Uma abordagem que é similar em espírito e, do mesmo modo, unifica peircianismo e ockhamismo é a semântica de transição apresentada em Rumberg (2016). O novo recurso dessa estrutura55 é o de que cursos possíveis de eventos são sucessivamente construídos a partir das possibilidades locais futuras: eles são vistos como cadeias de transições possi- velmente não-maximais e fechadas-para-baixo, onde cada transição especifica uma direção

50N.T.: “frameworks”. 51N.T.: “fan variables”. 52N.T.: “indistinguishability functions”. 53N.T.: “equivalence class modulo indistinguishability”. 54N.T.: originalmente ‘singleton’ e frequentemente mencionado como ‘singleto’ na literatura em língua portu- guesa, trata-se, em matemática, de um conjunto unitário, ou seja, um conjunto que possui um único elemento. Tal termo é usado de outra forma em Química e Física. 55N.T.: “framework”.

possível em um ponto de ramificação56. Também cursos possíveis incompletos de eventos tornam-se disponíveis, que podem ser estendidos para o futuro, e a linguagem contém, em adição aos operadores temporais e modais, o assim-chamado operador de estabilidade57, que permite capturar como o valor de verdade de uma fórmula sobre o futuro muda em um instante no curso do tempo. O peircianismo e o ockhamismo resultam como casos limitan- tes, restringindo a gama de cursos admissíveis de eventos ao conjunto vazio das transições e cadeias maximais, respectivamente. Para detalhes, ver Rumberg (2016; 2019) e Rumberg e Zanardo (2019). Um breve panorama é apresentado no documento suplementar:

Semântica de Transição

5.5 As lógicas de árvore de computação CTL e CTL*

As lógicas de tempo ramificado são extensivamente utilizadas em ciência da computa- ção. As mais populares sãos as lógicas de árvore de computação CTL e CTL*, que são variações das lógicas de tempo ramificado peirciana e ockhamista. Elas são interpretadas na classe das assim-chamadas árvores de computação58, onde toda história tem o tipo de or- dem dos números naturais. Essas árvores são obtidas naturalmente como desdobramentos de árvores de sistemas de transição discretos e representam as possíveis computações in- finitas que surgem nesses sistemas. Enquanto CTL precede historicamente CTL*, hoje-em- dia CTL é frequentemente vista como um fragmento de CTL*, e seguimos essa convenção aqui.

• A lógica completa de árvore de computação59 CTL* é a variante computacional do ockhamismo, e foi introduzida por Emerson e Halpern (1985). A linguagem de CTL* contém (as versões reflexivas dos) operadores futuros 𝐺e 𝑈(Até que) bem como o operador Próxima Vez 𝑋(sem operadores de passado), os quais são agora in- terpretados em árvores de computação. Como na lógica geral de tempo ramificado

56N.T.: “branching point”. Para essa expressão em particular, mudamos o padrão até aqui de verter ‘branching’ para o português com ‘ramificado’ como em ‘lógica temporal de tempo ramificado’. 57N.T.: “stability operator”. 58N.T.: “computation trees”. 59N.T.: “full computation tree logic”.

ockhamista, a valoração é relativizada para ambos, um instante (aqui chamado es- tado60) e uma história (aqui chamada caminho61). Observamos que em ciência da computação geralmente são assumidas proposições atômicas baseadas em instan- tes, i.e., a valoração das proposições atômicas depende somente do estado.

• A lógica de árvore de computação CTL é a variante computacional do peircianismo, e foi introduzida por Emerson e Clarke (1982), CTL é o fragmento de CTL* onde cada um dos operadores 𝐺, 𝑈e 𝑋é imediatamente precedido por um operador modal, 2 ou 3, aqui denotado geralmente pelos quantificadores de caminho ∀e ∃. Isso é, a linguagem de CTL é recursivamente construída usando as modalidades combinadas ∀𝐺𝜑, ∀(𝜑𝑈𝜓),∃𝑋𝜑e ∃𝐺𝜑, ∃(𝜑𝑈𝜓), ∃𝑋𝜑. Um precursor de CTL é a lógica UB, introduzida por Ben-Ari et al. (1983), em que 𝑈não ocorre.

A lógica CTL tornou-se amplamente usada devido às suas boas propriedades compu- tacionais em vista de checagem de modelo62, tendo complexidade linear tanto no tamanho da fórmula de entrada63 quanto no tamanho do modelo de entrada (enquanto um sistema de transição finito). Contudo, CTL não é muito expressiva, o que levou à sua extensão CTL*. A lógica CTL* é expressivamente muio mais poderosa e subsume64 a lógica temporal de tempo linear LTL, mas tem complexidades mais altas de checagem de modelo (PSPACE) e de de- cisão de satisfação (2EXPTIME). Para referências e mais detalhes, ver Emerson (1990) e Stirling (1992).

Uma axiomatização completa de CTL pode ser obtida substituindo os axiomas de LTL por suas versões caminho-quantificadas65. Para provas de completude, ver Emerson (1990) e Golblatt (1992). Para CTL* mais axiomas devem ser adicionados para levar em conta as combinações de operadores temporais e modais e para impor a propriedade de fechamento limite das árvores. Uma axiomatização completa para CTL* foi obtida por Reynolds (2001), e um resultado de completude para as extensões de CTL* com operadores de passado é estabelecido em Reynolds (2005). Um esboço do sistema axiomático para CTL pode ser encontrado no documento suplementar:

60N.T.: “state”. 61N.T.: “path”. 62N.T.: “model checking”. 63N.T.: “input”. 64N.T.: “subsumes”. 65N.T.: “path-quantified versions”.

Um sistema axiomático para CTL

Observamos que as lógicas de tempo ramificado peirciana e ockhamista, bem como suas variantes computacionais, têm a propriedade de modelo finito e são decidíveis. Provas de decidibilidade das respectivas lógicas podem ser encontradas em e.g. Burgess (1980); Emerson e Sistla (1984); Gurevich e Shelah (1985); Emerson e Halpern (1985); Emerson (1990); Goldblatt (1992); Gabby et al. (1994); Finger et al. (2002); e Demri et al. (2016).

6. Lógicas temporais intervalares

Modelos de tempo baseados em instantes e baseados em intervalos são dois tipos dife- rentes de ontologias temporais e, embora sejam tecnicamente redutíveis um ao outro, isso não resolve a principal questão semântica que surge ao se desenvolver um formalismo lógico para capturar o raciocínio temporal: devem as proposições sobre o tempo, e, portanto, as fórmulas em uma dada linguagem lógica, serem interpretadas como referindo-se a instantes de tempo ou a intervalos?

Houve várias propostas e desenvolvimentos de lógicas temporais baseadas em inter- valos na literatura da lógica filosófica. Importantes contribuições iniciais incluem Hamblin (1972); Humberstone (1979); Röper (1980); e Burgess (1982b). O último fornece uma axi- omatização para uma lógica temporal baseada em intervalos envolvendo a relação de pre- cedência temporal entre intervalos nos racionais e nos reais. A abordagem baseada em intervalos para o raciocínio temporal tem sido muito proeminente em Inteligência Artificial. Alguns trabalhos notáveis aqui incluem a lógica do planejamento de Allen (Allen , 1984), o cálculo de eventos de Kowalski e Sergot (1986), e a lógica modal intervalar de Halpern e Shoham (Halpern e Shoham, 1986). Mas aparece também em algumas aplicações em ciên- cia da computação, como lógicas em tempo real66 e verificação de Hardware, notavelmente a Lógica Intervalar de Moszkowski (Moszkowski, 1983) e o Cálculo de Duração de Ravn, Zhou e Hoare (ver Hansen e Zhou, 1997).

Aqui apresentaremos brevemente a lógica proposicional modal intervalar proposta por Halpern e Shoham (1986), doravante chamada HS. A linguagem de HS inclui uma família de operadores intervalares unários da forma ⟨𝑋⟩, um para cada uma das relações intervalares de Allen sobre tempo linear. As respectivas notações são listadas na Tabela 1 (Seção 2.2).

66N.T.: “real-time logics”.

Dado um conjunto de proposições atômicas PROP, as fórmulas são recursivamente definidas pela seguinte gramática:

𝜑∶= 𝑝∈𝑃𝑅𝑂𝑃∣⊥∣¬𝜑∣(𝜑∧𝜑) ∣⟨𝑋⟩𝜑

A lógica intervalar HS começa a partir de modelos baseados em instantes sobre tempo linear, e intervalos são considerados elementos definidos. Então deixe 𝒯= ⟨𝑇, ≺⟩ser uma estrutura temporal e assuma que a relação de precedência temporal ≺induz uma ordem linear estrita no conjunto dos instantes de tempo 𝑇. Um intervalo em 𝒯é definido como um par ordenado [𝑎, 𝑏] tal que 𝑎, 𝑏∈𝑇e 𝑎≤𝑏. O conjunto de todos os intervalos em 𝒯 é denotado por 𝕀(𝒯). Note que a definição permite ‘intervalos de pontos’ cujos pontos de começo e fim coincidem, seguindo a proposta original de Halpern e Shoham (1986). Algumas vezes, somente intervalos ‘estritos’ são considerados, excluindo intervalos-ponto.

Em lógica temporal baseada em intervalos, fórmulas são valoradas em relação aos inter- valos de tempo, em vez dos instantes. Um modelo intervalar67 é uma tripla ℳ= ⟨𝑇, ≺, 𝑉⟩ consistindo de uma estrutura temporal 𝒯= ⟨𝑇, ≺⟩e uma valoração 𝑉que atribui a cada proposição atômica 𝑝∈𝑃𝑅𝑂𝑃o conjunto dos intervalos de tempo 𝑉(𝑝) ⊆𝒫(𝕀(𝒯)) em que 𝑝é considerado verdadeiro. A verdade de uma fórmula arbitrária 𝜑com relação a um dado intervalo [𝑎, 𝑏] em um modelo intervalar ℳé definido por indução estrutural em fórmulas como se segue:

• ℳ, [𝑎, 𝑏] ⊧𝑝sse [𝑎, 𝑏] ∈𝑉(𝑝), para 𝑝∈𝑃𝑅𝑂𝑃;

• ℳ, [𝑎, 𝑏]̸⊧⊥;

• ℳ, [𝑎, 𝑏] ⊧¬𝜑sse ℳ, [𝑎, 𝑏]̸⊧𝜑;

• ℳ, [𝑎, 𝑏] ⊧𝜑∧𝜓sse ℳ, [𝑎, 𝑏] ⊧𝜑e ℳ, [𝑎, 𝑏] ⊧𝜓;

• ℳ, [𝑎, 𝑏] ⊧⟨𝑋⟩𝜑sse ℳ, [𝑐, 𝑑] ⊧𝜑para algum intervalo [𝑐, 𝑑] tal que [𝑎, 𝑏]𝑅𝑋[𝑐, 𝑑], onde 𝑅𝑋é a relação intervalar de Allen correspondendo ao operador modal ⟨𝑋⟩(cf. Tabela 1).

67N.T.: “interval model”.

Isso é, os novos operadores intervalares recebem uma semântica no estilo de kripke sobre as relações de Allen associadas. E.g., para a relação “recebe” de Allen, temos:

ℳ, [𝑡0, 𝑡1] ⊧⟨𝐴⟩𝜑sse ℳ, [𝑡1, 𝑡2] ⊧𝜑para algum intervalo [𝑡1, 𝑡2].

Para cada modalidade de diamante ⟨𝑋⟩, a modalidade de caixa correspondente é defi- nida como seu dual: [𝑋]𝜑≡¬⟨𝑋⟩¬𝜑. Algumas vezes é útil incluir uma constante modal adicional para intervalos de pontos, denotada por 𝜋, com a seguinte definição de verdade:

ℳ, [𝑎, 𝑏] ⊧𝜋iff 𝑎= 𝑏.

Algumas das modalidades HS são definíveis em termos de outras, e, para cada semân- tica estrita e não-estrita, foram identificados fragmentos minimais que são suficientemente expressivos para definir todos os outros operadores. Conjuntos completos de equivalên- cias que permitem definir certas modalidades HS em termos de outras são apresentadas no documento suplementar:

Inter-definibilidade de Modalidades HS

A lógica HS tem mais de mil fragmentos expressivamente não-equivalentes envolvendo somente alguns dos operadores modais, os quais foram estudados extensivamente (ver Della Monica et al. 2011 para uma pesquisa recente). HS e a maioria de seus fragmentos são muito expressivos, e as respectivas noções de validade são geralmente indecidíveis (sob al- gumas suposições adicionais, mesmo altamente indecidíveis, viz. Π1

1-completa). Contudo, uns muitos fragmentos decidíveis não-triviais de HS foram identificados. Provavelmente o melhor estudado é a lógica de vizinhança intervalar, a qual envolve os operadores ⟨𝐴⟩e ⟨𝐴⟩(Goranko et al. 2003). Um axioma específico para ⟨𝐴⟩(e, simetricamente, para ⟨𝐴⟩) é ⟨𝐴⟩⟨𝐴⟩⟨𝐴⟩𝑝→⟨𝐴⟩⟨𝐴⟩𝑝, dizendo que quaisquer dois intervalos consecutivos vizinhos- à-direita podem ser jungidos a um intervalo vizinho-à-direita.

Além das modalidades unárias intervalares HS associadas às relações intervalares bi- nárias de Allen, existe uma operação natural e importante de cortar68 um intervalo em dois subintervalos, o que dá origem à relação intervalar ternária ‘corte’69, proposta e estudada em

68N.T.: “chopping”. Vertemos para o português esse termo utilizando apenas um de seus significados, aquele mais importante nesse contexto, a saber, a ideia de cortar ou partir (por exemplo, em subintervalos) um composto inteiro (como um certo intervalo de tempo). 69N.T.: “chop”.

Moszkowski (1983). A estrutura70 foi posteriormente estendida em Venema (1991) para a lógica CDT, a qual envolve próximo ao ‘corte’ (𝐶) os dois operadores residuais de ‘corte’ 𝐷e 𝑇. A lógica CDT foi completamente axiomatizada em Venema (1991); ver também Goranko et al. (2004) e Konur (2013).

Existe uma interpretação espacial natural das lógicas temporais intervalares, baseada na ideia de que os pares de pontos que definem um intervalo sobre uma ordem linear 𝐿 podem ser considerados coordenadas de um ponto no plano-𝐿× 𝐿. As relações entre os intervalos são, então, interpretadas como relações espaciais entre os pontos corresponden- tes. Essa interpretação foi frutíferamente explorada para transferir vários resultados técnicos entre lógicas espaciais e intervalares, tais como a indecibilidade, ver e.g. Venema (1990) e Marx e Reynolds (1999).

Finalmente, algumas palavras sobre o relacionamento entre lógicas temporais interva- lares e a lógica de primeira-ordem. A tradução padrão da lógica de tempo verbal básica de Prior TL em lógica de primeira-ordem (apresentada na Seção 3.3) se estende natural- mente às lógicas intervalares, onde proposições atômicas são representadas na linguagem de primeira-ordem por relações binárias. Ocorre que alguns fragmentos de HS podem ser traduzidos no fragmento FO2 de duas variáveis da lógica de primeira-ordem, o que eventu- almente implica sua decidibilidade. A lógica intervalar expressivamente mais forte é a lógica intervalar de vizinhança, que foi provada ser expressivamente completa para FO2 (Bresolin et al., 2009). Outros fragmentos de HS requerem ao menos três variáveis distintas para a tra- dução padrão. Ainda assim, mesmo a lógica inteira HS é menos expressiva que o fragmento FO3 de três variáveis da lógica de primeira-ordem, para o qual Venema (1991) mostrou que a lógica CDT é expressivamente completa.

Para mais sobre lógicas temporais intervalares, ver Halpern e Shoham (1986); Venema (1990); Goranko et al. (2003; 2004); Della Monica et al. (2011); a pesquisa de Konur (2013), e as suas referências.

7. Outras variantes de lógicas temporais

Até agora discutimos a família tradicional de lógicas temporais, mas existem numero- sas variações e desenvolvimentos alternativos que fornecem formalismos úteis para várias aplicações. Apresentaremos brevemente algumas delas aqui: lógicas temporais híbridas,

70N.T.: “framework”.

lógicas métricas e temporais em tempo-real, e lógicas proposicionais quantificadas.

7.1 Lógicas temporais híbridas

Uma família notável de lógicas temporais, que enriquecem a estrutura tradicional, são lógicas temporais híbridas, que combinam a lógica temporal proposicional com elementos de lógica de primeira-ordem e, assim, aumentam consideravelmente o poder de expressão da linguagem.

A noção mais proeminente nas lógicas temporais híbridas é a de um nominal. Os no- minais são proposições atômicas especiais, pois são considerados verdadeiros exatamente em um instante do modelo temporal. Consequentemente, pode-se pensar em um nominal enquanto dizendo “Agora é uma hora”71. Por essa razão, os nominais são às vezes também chamados ‘variáveis de relógio’72. A ideia dos nominais pode ser traçada até Prior (1967, Capítulo V; 1968, Capítulo XI), que considerou a possibilidade de identificar instantes com proposições-instante: um instante pode ser concebido como a conjunção de todas aquelas proposições que são verdadeiras nesse instante. Um primeiro tratamento sistemático da ló- gica temporal híbrida foi dado em Bull (1970). Além dos nominais, linguagens híbridas são frequentemente aumentadas por mecanismos sintáticos adicionais, tais como o operador de satisfação, quantificadores nominais, e ponteiros de referência73, que discutiremos bre- vemente abaixo. Os dois primeiros mecanismos podem ser já encontrados no trabalho de Prior (ver Blackburn, 2006) e foram reinventados independentemente em Passy e Tinchev (1985). Ponteiros de referência foram introduzidos somente mais tarde em Goranko (1996), e um mecanismo similar de referência é encontrado em Alur e Henzinger (1994).

• Operador de satisfação: O operador de satisfação @𝑖permite expressar que uma dada fórmula é verdadeira em um modelo no instante de tempo denotado pelo nominal 𝑖. Isso é, ℳ, 𝑡⊧@𝑖𝜑sse ℳ, 𝑉(𝑖) ⊧𝜑, onde 𝑉(𝑖) é o único instante onde 𝑖é verdadeiro. A noção de verdade em um instante de um modelo temporal é importada para a linguagem-objeto.

• Quantificadores sobre nominais: Por meio dos quantificadores nominais ∀𝑖pode-se expressar que uma dada fórmula é verdadeira em um dado instante de tempo em um

71N.T.: “It is a o‘clock now”. 72N.T.: “‘clock variables’”. 73N.T.: “reference pointers”.

modelo temporal sob cada possível enunciado de instantes de tempo para 𝑖. Mais formalmente, ℳ, 𝑡⊧∀𝑖𝜑sse ℳ[𝑖→𝑠], 𝑡⊧𝜑para qualquer instante 𝑠em ℳ, onde ℳ[𝑖→𝑠] é o modelo obtido a partir de ℳao redesignar a denotação de 𝑖para 𝑠. Todo o poder de quantificação em primeira-ordem é trazido para a linguagem temporal, enquanto muitas de suas virtudes proposicionais são preservadas.

• Ponteiros de referência: Ponteiros de referência ↓𝑖são também frequentemente re- feridos como ‘vinculantes’74, pois vinculam75 o valor do nominal 𝑖ao instante atual da valoração. A fórmula ↓𝑖𝜑é verdadeira em um dado instante 𝑡em um modelo tem- poral sse 𝜑é verdadeiro em 𝑡sempre que o nominal 𝑖denota 𝑡. Isso é, 𝑀, 𝑡⊧↓𝑖𝜑 sse 𝑀[𝑖→𝑡], 𝑡⊧𝜑. Ponteiros de referência fornecem um mecanismo para re- ferência ao instante de tempo atual, i.e. dizendo ‘agora’. Para um tratamento lógico sistemático do ‘agora’, ver Kamp (1971).

Outros operadores que podem ser considerados operadores híbridos de lógica tempo- ral são as modalidades universais, a modalidade de diferença, e quantificadores proposicio- nais. A modalidade universal 𝐴diz que uma dada fórmula é verdadeira em todo instante do modal temporal e, consequentemente, captura a noção global de verdade em um modelo: 𝑀, 𝑡⊧𝐴𝜑sse 𝑀⊧𝜑. A modalidade de diferença 𝐷, por outro lado, afirma que a fórmula dada é verdadeira em algum outro instante. Note que ambas as modalidades são abstraí- das da relação de acessibilidade subjacente. Quantificadores proposicionais 𝐴𝑝introduzem quantificação de segunda-ordem na linguagem proposicional, e discutimo-los na Seção 7.3 abaixo.

Linguagem híbridas são muito expressivas. Aqui estão somente dois exemplos:

• A irreflexividade da relação de precedência, a qual não é exprimível em TL, pode ser expressa na linguagem com nominais e o operador de satisfação @𝑖com @𝑖𝐺¬𝑖.

• Os operadores 𝑆e 𝑈são definíveis em uma linguagem com nominais e vinculantes76: 𝜑𝑈𝜓∶= ↓𝑖𝐹(𝜓∧𝐻(𝑃𝑖→𝜑)) e da mesma forma para 𝑆.

74N.T.: “binders”. 75N.T.: “bind”. 76N.T.: “binders”.

Enquanto as versões mais fracas das lógicas híbridas — com nominais, operadores de satisfação, modalidade universal, e modalidade de diferença — são ainda decidíveis, a mais expressiva delas — com quantificadores sobre nominais ou ponteiros de referência — são geralmente indecidíveis. Para detalhes, ver Goranko (1996); e Arecesse Ten Cate (2006).

Versões de tempo ramificado de lógicas temporais híbridas foram investigadas também. Para um panorama das variedades de lógicas temporais híbridas e seu desenvolvimento histórico, ver Blackburn e Tzakova (1999) e o verbete sobre lógica híbrida.

7.2 Lógicas temporais métricas e de tempo real

Lógicas temporais métricas remontam a Prior, também (ver Prior, 1967, Capítulo VI). Ele usou a notação 𝑃𝑛𝜑para “foi o caso no intervalo 𝑛antes que 𝜑” (i.e. 𝜑foi o caso 𝑛 unidades de tempo antes) e 𝐹𝑛𝜑para “será o caso no intervalo 𝑛depois que 𝜑” (i.e 𝜑vai ser o caso 𝑛unidades de tempo depois). Esses operadores pressupõem que o tempo tenha uma certa estrutura métrica e possa ser dividido em unidades temporais, as quais podem ser associadas a horários77 (e.g. horas, dias, anos, etc.). Se as unidades relevantes são dias, por exemplo, o operador 𝐹1 lê-se como ‘amanhã’.

Prior notou que 𝑃𝑛𝜑pode ser definido como 𝐹(−𝑛)𝜑. O caso 𝑛= 0 corresponde ao tempo presente. Os operadores métricos validam princípios de combinação tais como:

𝐹𝑛𝜑𝐹𝑚𝜑→𝐹(𝑛+ 𝑚)𝜑

A inter-relação das versões métricas e não-métricas dos operadores temporais é captu- rada pelas seguintes equivalências:

𝑃𝜑≡∃𝑛(𝑛< 0 ∧𝐹𝑛𝜑) 𝐹𝜑≡∃𝑛(𝑛> 0 ∧𝐹𝑛𝜑) 𝐻𝜑≡∀𝑛(𝑛< 0 →𝐹𝑛𝜑) 𝐺𝜑≡∀𝑛(𝑛> 0 →𝐹𝑛𝜑).

São estudadas lógicas temporais baseadas em instantes para o tempo métrico em e.g. Rescher e Urquhart (1971, Capítulo X); Montnari (1996); e Montanari e Policriti (1996). Para lógicas métricas intervalares, ver Bresolin et al. (2013).

Várias extensões métricas das lógicas temporais sobre a estrutura dos números reais foram propostas também, dando origem às assim-chamadas lógicas de tempo real78 Essas

77N.T.: “clock times”. 78N.T.: “real-time logics”.

lógicas introduzem operadores adicionais, tais como os seguintes, que permitem diferentes formalizações da sentença de exemplo “sempre que 𝑝ocorre no futuro, 𝑞ocorrerá dentro de três unidades de tempo depois”:

• operadores de tempo limitado, e.g.: 𝐺(𝑝→𝐹 ≤3𝑞);

• quantificadores de congelamento (semelhantes aos ponteiros de referência em lógica híbrida), e.g.: 𝐺𝑥.(𝑝→𝐹𝑦.(𝑞∧𝑦≤𝑥+ 3));

• Quantificadores sobre variáveis de tempo, e.g.: ∀𝑥𝐺(𝑝∧𝑡= 𝑥→𝐹(𝑞∧𝑡≤ 𝑥+ 3)).

Tais extensões de tempo real são usualmente mais expressivas e frequentemente levam a lógicas com problemas de decisão indecidível. Um caminho para recuperar a decidibilidade é relaxar79 os requisitos de “pontualidade” que envolvem durações precisas de tempo para requisitos envolvendo intervalos de tempo. Para detalhes, ver e.g. Koymans (1990); Alur e Henzinger (1992; 1993; 1994) bem como Reynolds (2010; 2014) sobre as lógicas temporais lineares de tempo real RTL, e a pesquisa de Konur (2013).

7.3 Lógicas temporais proposicionais quantificadas

Lógicas temporais proposicionais são estendíveis com quantificadores sobre proposi- ções atômicas (ver Rescher e Urquhart, 1971, Capítulo XIX). Semanticamente, esses quan- tificam sobre todas as valorações das respectivas proposições atômicas e, consequente- mente, são equivalentes aos quantificadores monádicos de segunda-ordem. As linguagens resultantes são muito expressivas, e as respectivas lógicas são geralmente indecidíveis (fre- quentemente nem axiomatizáveis recursivamente). Algumas extensões notáveis são a ló- gica QPTL, a versão proposicional quantificada de LTL (que é decidível embora com com- plexidade não-elementar), bem como a extensão de CTL* (ver French, 2001). Sistemas axiomáticos completos e os resultados de decidibilidade para a lógica temporal proposicio- nal quantificada QPTL (com e sem operadores de passado) foram apresentadas em Kesten e Pnueli (2002) e French e Reynolds (2003).

79N.T.: “to relax”.

8. Lógicas temporais de primeira-ordem

Objetos existem no tempo, e mudam suas propriedades ao longo do tempo. Lógicas temporais proposicionais não são suficientemente expressivas para capturar esse aspecto dinâmico do mundo, pois tudo o que está associado a um instante de tempo em um mo- delo de lógicas temporais proposicionais é um conjunto de proposições atômicas abstratas que são declaradas verdadeiras ali. O que é necessário, em vez disso, é um modelo ple- namente desenvolvido80 da história temporal do mundo, com objetos que possam ter certas propriedades e permanecer em certas relações. Em conformidade, a linguagem deve conter nomes para objetos, variáveis e quantificadores que abrangem objetos, bem como predica- dos para denotar propriedades e relações, para descrever adequadamente como o mundo é em um dado instante no tempo — além de operadores temporais para raciocínio sobre como o mundo muda ao longo do tempo. Isso é o que as lógicas temporais de primeira ordem fornecem.

8.1 Existência e quantificação no tempo

A existência no tempo é um tópico importante na filosofia do tempo. Objetos geralmente surgem em um ponto no tempo e deixam de existir em algum instante posterior. Mas o que é um objeto existir no tempo? Existem apenas objetos presentes, como um presentista gosta- ria, ou a existência deve ser entendida em um sentido mais amplo, compreendendo objetos do passado e do futuro também, como um eternalista gostaria? A controvérsia entre presen- tismo e eternalismo é acompanhada por um debate sobre a persistência81, isso é, sobre a questão de como objetos existem através do tempo. Estão os objetos completamente pre- sentes em cada instante em que existem — uma visão conhecida como endurantismo82 — ou persistem por estágios em diferentes instantes no tempo — uma visão chamada perdu- rantismo83? Para um panorama detalhado desses debates, ver e.g. Dyke e Bardon (2013), Meyer (2013), bem como os verbetes sobre tempo, partes temporais e identidade ao longo do tempo.

Questões similares acerca da existência de objetos no tempo e suas identidades ao

80N.T.: “full-fledged”. 81N.T.: “persistence”. 82N.T.: “endurantism”. 83N.T.: “perdurantism”.

longo do tempo surgem no contexto das lógicas temporais de primeira-ordem, embora sob um pretexto diferente. Essas questões tornam-se particularmente importantes quando vão para a interação de temporalidade e quantificação. Por exemplo, a sentença “Um filósofo será um rei” pode ser interpretada de diversas maneiras, tais como84

• ∃𝑥(filósofo(𝑥) ∧𝐹rei(𝑥)) Alguém que é agora um filósofo será um rei em algum tempo futuro.

• ∃𝑥𝐹(filósofo(𝑥) ∧rei(𝑥)) Agora existe alguém que, em algum tempo futuro, será ambos: um filósofo e um rei.

• 𝐹∃𝑥(filósofo(𝑥) ∧𝐹rei(𝑥)) Haverá alguém que é um filósofo e posteriormente será um rei.

• 𝐹∃𝑥(filósofo(𝑥) ∧rei(𝑥)) Haverá alguém que, ao mesmo tempo, é ambos: um filósofo e um rei.

As interpretações dadas acima assumem que o domínio da quantificação é sempre re- lativo a um instante de tempo e que o mesmo indivíduo pode existir em tempos múltiplos. Para habilitar essas interpretações, precisamos introduzir nos modelos um domínio local de objetos 𝐷(𝑡) para cada instante de tempo 𝑡, para restringir o alcance dos quantificadores a esse domínio, e identificar o mesmo objeto através de diferentes tempos.

Além disso, o exemplo acima sugere que o domínio local em um dado instante de tempo contém exatamente aqueles indivíduos que de fato existem naquele instante. A partir de um ponto de vista lógico, contudo, existem caminhos alternativos de como pensar nos domí- nios locais associados a instantes de tempo, os quais refletem diferentes concepções de existência no tempo. Aqui estão quatro opções naturais:

1. Os objetos surgem em um ponto no tempo e deixam de existir em um tempo pos- terior, i.e., eles realmente existem somente através de um certo período de tempo. Essa ideia pode ser formalmente capturada ao se assumir que o domínio local em um dado instante de tempo compreende esses, e somente esses, objetos que exis- tem presentemente nesse instante. Assim, os objetos pertencem aos domínios locais precisamente daqueles instantes nos quais realmente existem, e os domínios locais variam de acordo com o tempo.

84Adotamos este exemplo do verbete original de Lógica Temporal de Anthony Galton (Galton, 2008).

2. Os objetos realmente existem em um período de tempo, mas permanecem na histó- ria temporal do mundo depois que cessam de realmente existir. Nesta abordagem, o domínio local em um instante inclui não somente aqueles objetos que existem pre- sentemente, mas todos os objetos passados também. Isso é, os domínios locais aumentam com o progresso do tempo e novos objetos vem a existir.

3. Alternativamente, pode-se afirmar que todos os objetos que existirão são inicialmente parte da história temporal do mundo, mas desaparecem quando deixam de realmente existir. Tecnicamente, isso equivale à ideia de que o domínio local em um instante compreende todos os objetos presentes e futuros. Assim, os domínios locais dimi- nuem no decorrer do tempo e os objetos deixam de existir.

4. Os objetos do passado, do presente e do futuro existem igualmente. Essa é a noção de existência em um sentido eternalista. Uma maneira de capturar formalmente essa ideia é exigir que o domínio local associado a um instante de tempo contenha todos os objetos que são partes da história temporal do mundo. Consequentemente, os domínios locais permanecem constantes ao longo do tempo.

Uma questão conceitualmente diferente, mas tecnicamente intimamente relacionada, diz respeito ao escopo de quantificação. O que quantificamos em uma configuração temporal?

• Somente sobre aqueles objetos que presentemente existem no instante atual, como pressuposto no exemplo acima?

• Sobre todos os objetos presentes, passados e futuros da história temporal do mundo?

Adotando a terminologia ‘quantificação atualista’ e ‘quantificação possibilista’ de Fitting e Mendelsohn (1998) para o caso temporal, podemos nos referir ao primeiro tipo de quantifi- cação como quantificação presentista e usar o termo quantificação eternalista para o último. Dependendo da escolha entre essas opções, a sentença “Todo humano nasceu após 1888”, por exemplo, pode ser verdadeira ou falsa. É verdadeira se quantificarmos somente sobre aqueles humanos que vivem atualmente; mas é falsa se quantificarmos sobre todos os hu- manos na história temporal do mundo, incluindo aqueles que já viveram. Uma questão mais que surge aqui diz respeito às entidades fictícias, tais como Papai Noel ou Píppi Meialonga, os quais não existem atualmente em qualquer instante de tempo. Porém, pode-se dizer que

existem em um sentido mais amplo, e pode-se querer incluí-los no domínio de quantificação. Deixamos essa questão de lado aqui e indicamos ao leitor o verbete sobre lógica livre, que é uma lógica que permite referência a entidades inexistentes (cf. também Seção 8.6).

Muitas das questões que dizem respeito à inter-relação de existência e quantificação que surgem aqui correspondem também a problemas bem conhecidos em lógicas modais de primeira-ordem, onde uma discussão extensa nessas questões começou já com Frege e Russell e atingiu seu pico nas décadas de 1940-1950 nos trabalhos de R. Barcan-Marcus, R. Carnap, W. Quine, R. Montague, e outros (ver o verbete sobre lógica modal). Um tó- pico central em lógicas modais de primeira-ordem refere-se à validade ou à invalidade das assim-chamadas fórmulas de Barcan, cuja versão temporal diz intuitivamente: “Se em al- gum tempo no futuro houver algo que é 𝑄, então existe algo agora que será 𝑄em algum tempo no futuro”. A garantia de que esse enunciado é verdadeiro depende crucialmente de como os domínios locais nos vários instantes no tempo são construídos e do quanto nossos quantificadores alcançam. Além do mais, a lógica temporal produz duas versões da fórmula de Barcan, uma para o futuro e uma para o passado.

8.2 A linguagem e os modelos de FOTL

A linguagem básica da lógica temporal de primeira ordem (FOTL) é essencialmente uma extensão de uma dada linguagem de primeira-ordem pelos operadores 𝑃e 𝐹. Enquanto nas lógicas temporais proposicionais as proposições atômicas são entidades não-estruturadas, em lógicas temporais de primeira-ordem as fórmulas são construídas a partir de termos que denotam indivíduos e símbolos de predicado que denotam relações, e a linguagem é equi- pada com quantificadores que variam sobre os indivíduos85. (Um breve panorama da lógica de primeira-ordem é fornecido no documento suplementar Estruturas e Linguagens Relaci- onais de Primeira-ordem.) No que se segue, consideramos FOTL sobre uma linguagem de primeira-ordem relacional (sem símbolos funcionais) com igualdade. O conjunto de fórmulas é definido como se segue:

𝜑∶= 𝑅(𝜏1, … , 𝜏𝑛) | 𝜏1 = 𝜏2 | ⊥| ¬𝜑| (𝜑∧𝜑) | ∀𝑥𝜑| 𝑃𝜑| 𝐹𝜑,

onde 𝑅(𝜏1, … , 𝜏𝑛) e 𝜏1 = 𝜏2 são fórmulas atômicas. Os conectivos funcionais de

85N.T.: “with quantifiers ranging over individuals”.

verdade ∨, →, 𝑒↔, bem como os operadores temporais 𝐻e 𝐺, podem ser definidos como de costume. Ademais, o dual ∃de ∀é definido por ∃𝑥𝜑∶= ¬∀𝑥¬𝜑.

Os modelos de FOTL são baseados em estruturas temporais onde cada instante de tempo é associado a uma estrutura relacional de primeira-ordem. Formalmente, um modelo temporal de primeira-ordem é uma quíntupla:

ℳ= (𝑇, ≺, 𝒰, 𝐷, ℐ)

onde:

• 𝒯= ⟨𝑇, ≺⟩é uma estrutura temporal;

• 𝒰é um domínio global (universo) do modelo;

• 𝐷∶𝑇→𝒫(𝒰) é uma função de domínio, atribuindo para cada instante de tempo 𝑡∈𝑇um domínio local 𝐷𝑡⊆𝒰tal que 𝒰= ⋃𝑡∈𝑇𝐷𝑡.86

• ℐé uma função de interpretação, atribuindo para cada 𝑡∈𝑇:

– um objeto ℐ𝑡(𝑐) ∈𝒰para cada símbolo de constante 𝑐;

– uma relação 𝑛-ária ℐ𝑡(𝑅) ⊆𝒰𝑛para cada símbolo de predicado 𝑛-ário 𝑅.

Note que as interpretações dos símbolos de constante e predicado são definidos lo- calmente, i.e. em relação a um dado instante de tempo, enquanto as respectivas extensões variam sobre o domínio global. Essa abordagem permite a referência a objetos que não existem atualmente e permite um tratamento apropriado de relações intertemporais, como, por exemplo, na sentença “Um de meus amigos é um descen- dente de um seguidor de Guilherme, o Conquistador”87.

86Note que a suposição de que o domínio glocal é a união de todos os domínios locais intuitivamente exclui a possibilidade de indivíduos fictícios que não existam realmente e em algum instante de tempo. Esse problema pode ser resolvido permitindo instantes temporalmente isolados ou mundos possíveis, onde tais objetos fictícios podem residir, ou eliminando o requisito, i.e. permitindo objetos no domínio global que não pertençam a nenhum domínio local. 87N.T.: Em “One of my friends is a descendant of a follower of William the Conqueror”, o autor se refere ao primeiro rei normando da Inglaterra, Guilherme I (como usualmente é chamado em português), mas cujo nome em normando antigo era Williame I; em inglês antigo: Willelm I.

A quádrupla ℱ= (𝑇, ≺, 𝒰, 𝐷) é a chamada estrutura temporal aumentada88 do mo- delo ℳ. Como o modelo é suposto para representar a evolução temporal do mundo, os do- mínios locais nos diferentes instantes de tempo na estrutura temporal aumentada subjacente devem estar adequadamente conectados. Existem quatro casos naturais a se distinguir para uma estrutura temporal aumentada, respectivamente para um modelo temporal qualquer de primeira-ordem baseado em:

1. domínios variados: nenhuma restrição se aplica;

2. expansão (aumento) de domínios: para todo 𝑡, 𝑡′ ∈𝑇, se 𝑡≺𝑡′, então 𝐷𝑡⊆𝐷𝑡′;

3. encolhendo (diminuindo) domínios: 𝑡, 𝑡′ ∈𝑇, se 𝑡≺𝑡′, então 𝐷𝑡′ ⊆𝐷𝑡;

4. domínios localmente constantes: 𝑡, 𝑡′ ∈𝑇, se 𝑡≺𝑡′, então 𝐷𝑡= 𝐷𝑡′.

Assim, uma estrutura temporal aumentada ℱtem domínios localmente constantes se e somente se tem ambos: domínios de expansão e encolhimento. Em particular, dize- mos que ℱtem um domínio constante se todos os domínios locais são o mesmo que o domínio global. Como o domínio global é requerido para haver a união de todos os domínios locais, ter domínios localmente constantes implica ter um domínio constante caso o conjunto dos instantes de tempo forme um todo conectado temporalmente.

Uma maneira natural de dar sentido aos quatro casos aqui distinguidos é por meio das quatro noções de existência no tempo discutidas na Seção 8.1 acima.

8.3 Semântica de FOTL

Como em lógica temporal proposicional, as fórmulas de FOTL são valoradas em modelos temporais de primeira-ordem localmente em instantes de tempo. Contudo, como as fórmulas de FOTL podem conter variáveis, a noção de verdade é relativizada não somente a um modelo e um instante de tempo mas também à atribuição de variável. Denotamos o conjunto das variáveis individuais de FOTL por VAR e o conjunto dos termos individuais (i.e. variáveis e constantes) por TERM.

88N.T.: “the augmented temporal frame”.

Dado um modelo temporal de primeira-ordem ℳ= (𝑇, ≺, 𝒰, 𝐷, ℐ), uma atribuição de variável89 em ℳé um mapeamento 𝑣∶VAR →𝒰que atribui para cada variável 𝑥∈VAR um elemento 𝑣(𝑥) no domínio global 𝒰do modelo. Cada qual atribuição 𝑣pode ser unicamente estendida por uma valoração de termo90 𝑣∶𝑇× TERM →𝒰como se segue:

𝑣𝑡(𝑥) ∶= 𝑣(𝑥), 𝑣𝑡(𝑐) ∶= ℐ𝑡(𝑐).

Note que a atribuição de variável é globalmente definida, enquanto a valoração dos símbolos constantes dependem do respectivo instante de tempo.

A verdade de uma fórmula arbitrária 𝜑de FOTL em um dado instante de tempo 𝑡em um dado modelo temporal de primeira-ordem ℳem relação à atribuição de variável 𝑣(denotada por ℳ, 𝑡⊧𝑣𝜑) é agora definida indutivamente como se segue:

• ℳ, 𝑡⊧𝑣𝑅(𝜏1, … , 𝜏𝑛) sse (𝑣𝑡(𝜏1), … , 𝑣𝑡(𝜏𝑛)) ∈ℐ𝑡(𝑅), para qualquer símbolo de predicado 𝑛-ário e termos 𝜏1, … , 𝜏𝑛∈TERM;

• ℳ, 𝑡⊧𝑣𝜏1 = 𝜏2 sse 𝑣𝑡(𝜏1) = 𝑣𝑡(𝜏2), para quaisquer termos 𝜏1, 𝜏2 ∈TERM;

• ℳ, 𝑡̸⊧𝑣⊥;

• ℳ, 𝑡⊧𝑣¬𝜑sse ℳ, 𝑡̸⊧𝑣𝜑;

• ℳ, 𝑡⊧𝑣𝜑∧𝜓sse ℳ, 𝑡⊧𝑣𝜑e ℳ, 𝑡⊧𝑣𝜓;

• ℳ, 𝑡⊧𝑣𝑃𝜑sse ℳ, 𝑡′ ⊧𝑣𝜑para algum 𝑡′ ∈𝑇tal que 𝑡′ ≺𝑡;

• ℳ, 𝑡⊧𝑣𝐹𝜑sse ℳ, 𝑡′ ⊧𝑣𝜑para algum 𝑡′ ∈𝑇tal que 𝑡≺𝑡′;

• ℳ, 𝑡⊧𝑣∀𝑥𝜑sse …

– quantificação presentista: …ℳ, 𝑡⊧𝑣[𝑎/𝑥] 𝜑para todo 𝑎∈𝐷𝑡;

– quantificação eternalista: …ℳ, 𝑡⊧𝑣[𝑎/𝑥] 𝜑para todo 𝑎∈𝒰,

89N.T.: “variable assignment”. 90N.T.: “term valuation”.

onde 𝑣[𝑎/𝑥] é a variante da atribuição de variável 𝑣tal que 𝑣[𝑎/𝑥](𝑥) = 𝑎.

Como mencionamos anteriormente, existem duas abordagens naturais à quantificação em lógica temporal: a quantificação presentista e a quantificação eternalista. Tecnicamente, a quantificação presentista equivale à quantificação sobre o domínio local no dado instante de tempo, enquanto a quantificação eternalista é construída como quantificação sobre o domínio global. As respectivas cláusulas semânticas para o dual ∃de ∀são conformemente lidas como se segue:

• ℳ, 𝑡⊧𝑣∃𝑥𝜑sse …

– quantificação presentista: …ℳ, 𝑡⊧𝑣[𝑎/𝑥] 𝜑para algum 𝑎∈𝐷𝑡;

– quantificação eternalista: …ℳ, 𝑡⊧𝑣[𝑎/𝑥] 𝜑para algum 𝑎∈𝒰,

Note que a quantificação presentista naturalmente se relaciona a modelos temporais de primeira-ordem com domínios variantes, enquanto na semântica baseada em quantifica- ção eternalista os domínios locais não desempenham nenhum papel essencial. De fato, do ponto de vista técnico, a quantificação eternalista equivale à suposição de que o modelo tem um domínio constante, i.e., todos os domínios locais são iguais ao domínio global. Além disso, em modelos de domínios constantes a semântica baseada em quantificação presen- tista coincide com a semântica baseada em quantificação eternalista. Assim, a quantificação presentista sugere uma semântica de domínio variante91, enquanto a semântica associada à quantificação eternalista é uma semântica de domínio constante92, e pelo que se segue que usaremos essas expressões intercambiavelmente.

Em cada uma dessas semânticas, a fórmula 𝜑de FOTL é dita válida em um modelo ℳ se e somente se é verdadeira naquele modelo em cada instante de tempo em relação a toda atribuição variável; é válida em uma estrutura temporal aumentada se e somente se é válida em cada modelo baseado naquela estrutura; e é válida se e somente se é válida em todo modelo.

Adotar uma ou outra abordagem para quantificação afeta a noção de validade, mesmo para princípios não-temporais. Por exemplo, a sentença ∃𝑥(𝑥= 𝑐) é válida em lógica de

91N.T.: “varying domain semantics”. 92N.T.: “constant domain semantics”.

primeira-ordem, e é também válida na semântica de domínio constante, mas não é mais válida na semântica de domínio variante, porque o objeto atribuído à constante 𝑐pode não pertencer ao domínio local. Um outro princípio da lógica de primeira-ordem simples que distingue as duas semânticas é o esquema de Instanciação Universal (onde 𝜏é qualquer termo livre para substituir por 𝑥em 𝜑):

∀𝑥𝜑(𝑥) →𝜑(𝜏),

que é igualmente válido na semântica de domínio constante, mas inválido na semântica de domínio variante, por razões análogas. A principal distinção entre as duas semânticas está, contudo, em termos de princípios que envolvem a interação entre operadores temporais e quantificação, tais como os esquemas da fórmula de Barcan e suas conversas.

8.4 A quantificação eternalista e a semântica de domínio constante

Vejamos algumas validades e não-validades de FOTL na semântica de domínio cons- tante, isso é, na semântica com quantificação eternalista. Denotamos a validade na semân- tica de domínio constante com ⊧CD.

• Todas as instâncias de FOTL de fórmulas de primeira-ordem válidas são CD-válidas.

• Em particular, o esquema da Instanciação Universal é CD-válido: ⊧CD ∀𝑥𝜑(𝑥) →𝜑(𝜏), para qualquer termo 𝜏livre para substituir por 𝑥em 𝜑.

• O esquema da Fórmula de Barcan Futura93, BF𝐺, é CD-válida: ⊧CD ∀𝑥𝐺𝜑(𝑥) →𝐺∀𝑥𝜑(𝑥) ou, equivalentemente, ⊧CD 𝐹∃𝑥𝜑(𝑥) →∃𝑥𝐹𝜑(𝑥).

• O esquema da Fórmula Conversa de Barcan Futura, CBF𝐺, é CD-válida: ⊧CD 𝐺∀𝑥𝜑(𝑥) →∀𝑥𝐺𝜑(𝑥) ou, equivalentemente, ⊧CD ∃𝑥𝐹𝜑(𝑥) →𝐹∃𝑥𝜑(𝑥).

• Algumas importantes não-validades incluem:̸

⊧CD∀𝑥𝐹𝜑(𝑥) →𝐹∀𝑥𝜑(𝑥) e̸ ⊧CD𝐺∃𝑥𝜑(𝑥) →∃𝑥𝐺𝜑(𝑥).

93Adotamos aqui a terminologia de McArthur (1976).

Reivindicações análogas são sustentadas para as versões de passado dos esquemas acima, com 𝐻e 𝑃em vez de 𝐺e 𝐹. Um sistema axiomático para o FOTL minimal com se- mântica de domínio constante, bem como alguns teoremas importantes dele, são fornecidos no documento suplementar:

Sistema Axiomático FOTL (CD) para o FOTL Minimal com Semântica de Do- mínio Constante

8.5 Quantificação presentista e semântica de domínio variante

Na semântica de domínio variante, variáveis livres variam sobre o domínio global, en- quanto que os quantificadores são dados em uma leitura presentista, i.e., eles quantificam somente sobre os domínios locais. Como consequência, algumas fórmulas que são válidas na semântica com domínios constantes não são mais válidas na semântica de domínio va- riante. Mais importante, a semântica de domínio variante invalida a Instanciação Universal ∀𝑥𝜑(𝑥) →𝜑(𝜏) bem como ambas: os esquemas de Fórmula de Barcan Futura e Pretérita e suas conversas. Denotamos a validade na semântica de domínio variante com ⊧VD.

De fato, os esquemas das Fórmulas de Barcan BF𝐺e BF𝐻e suas conversas CBF𝐺e CBF𝐻correspondem às condições nos domínios locais. Para qualquer estrutura temporal aumentada ℱ, vale o seguinte:

• ℱtem domínios em expansão sse ℱ⊧VD BF𝐻sse ℱ⊧VD CBF𝐺;

• ℱtem domínios decrescentes94 sse ℱ⊧VD BF𝐺sse ℱ⊧VD CBF𝐻.

Note que o esquema de Barcan Futuro BF𝐺corresponde semanticamente ao esquema conversa de Barcan Pretérito CBF𝐻, e vice-versa. Do exposto acima segue-se que uma estrutura temporal aumentada ℱtem localmente domínios constantes se e somente se ou uma ou outra das seguintes fórmulas é VD-válida em ℱ: BF𝐺∧BF𝐻, CBF𝐺∧CBF𝐻, BF𝐺∧CBF𝐺, ou BF𝐻∧CBF𝐻.

Um sistema axiomático para FOTL minimal com semântica de domínio variante é forne- cido no documento suplementar:

Sistema Axiomático FOTL (VD) para FOTL Minimal com Semântica de Domí- nio Variante

94N.T.: “shrinking”.

8.6 O predicado de existência

Enquanto o presentismo e o eternalismo são teorias alternativas na filosofia do tempo, suas respectivas manifestações técnicas são inter-redutíveis. Por um lado, a semântica de domínio constante com quantificação eternalista pode ser obtida a partir da semântica de domínio variante com quantificação presentista impondo a restrição de que os esquemas da Fórmula de Barcan Pretérita e Futura e suas conversas sejam válidos. Por outro lado, a semântica de domínio variante pode ser simulada na semântica de domínio constante adicionando à linguagem de FOTL um predicado de existência para ‘existência no instante de tempo atual’, que pode ser definido na semântica de domínio variante por 𝐸(𝜏) ∶= ∃𝑥(𝑥= 𝜏).

Com o predicado de existência à nossa disposição, a sentença “Existe algum homem que assinou a Declaração de Independência” pode ser formalizado de duas formas diferen- tes:

∃𝑥(homem(𝑥) ∧𝑃(assina(𝑥)))

e

∃𝑥(𝐸(𝑥) ∧homem(𝑥) ∧𝑃(assina(𝑥)))

Enquanto a fórmula preliminar é verdadeira no instante presente na semântica de domí- nio constante com quantificação eternalista, a fórmula posterior é presentemente falsa nessa semântica, mas era verdadeira em 1777.

Para generalizar, para toda fórmula 𝜑de FOTL, sua relativização-E na linguagem es- tendida pode ser obtida substituindo toda ocorrência de ∀𝑥em 𝜑pode “∀(∃(𝑥) →… )” e toda ocorrência de ∃𝑥por “∃𝑥(𝐸(𝑥)∧… )”. Então vale o seguinte: para qualquer sentença de FOTL 𝜑que não contenha 𝐸, 𝜑é válida na semântica de domínio variante se e somente se sua relativização-𝐸é válida na semântica de domínio constante. A questão que perma- nece, a partir de um ponto de vista filosófico, é de se a existência é um predicado legítimo. Um sistema axiomático para o FOTL minimal com predicado de existência pode ser obtido nas linhas da lógica livre, conforme delineado no documento suplementar:

Os axiomas para o FOTL minimal com 𝐸: a Versão de Lógica Livre

8.7 Descrições definidas e nomes próprios

Uma questão adicional que surge em lógica temporal de primeira-ordem refere-se à interpretação de termos individuais. Dependendo de que tipo de termos nós estamos lidando, podemos ou não querer permitir que a interpretação deles varie com o tempo.

Na semântica delineada acima, as atribuições de variáveis são definidas globalmente, e consequentemente variáveis individuais selecionam o mesmo objeto em todos os tempos. A interpretação de símbolos constantes, por outro lado, é localmente específica, relativa ao instante de tempo, mesmo que as respectivas extensões abranjam o domínio global. De um ponto de vista filosófico, parece natural tratar símbolos constantes como nomes próprios ou como designadores rígidos, isso é, impor o requerimento adicional de que suas interpreta- ções sejam constantes através de diferentes tempos. Símbolos constantes podem, então, ser usados para identificar um objeto no tempo. Por exemplo, tratando 𝑎como um nome para Aristóteles, a sentença “Aristóteles existiu, mas não existe mais” pode ser formalizada na semântica de domínio variante como 𝑃∃𝑥(𝑥= 𝑎) ∧¬∃𝑥(𝑥= 𝑎).

Se constantes são tratadas como designadores rígidos, o princípio de Necessidade da Identidade 𝜏1 = 𝜏2 →𝐴(𝜏1 = 𝜏2) é válido para ambos: variáveis e constantes (lembre-se que 𝐴𝜑= 𝐻𝜑∧𝜑∧𝐺𝜑). Contudo, a linguagem pode também conter termos individuais para os quais esse princípio falha. As descrições definidas são um exemplo central, tais como “o Papa”, que podem selecionar objetos diferentes em tempos diferentes. De forma importante, nomes próprios e descrições definidas requerem um tratamento semântico di- ferente e não livremente inter-substituível. Por exemplo “O papa foi o soberano do Estado do Vaticano95 desde 1929” é verdadeira, enquanto “Jorge Mario Bergoglio foi o soberano do Estado do Vaticano desde 1929” é falsa. Além disso, em uma configuração temporal, surge a questão de como lidar com descrições definidas que se referem a objetos que não mais existe ou ainda não existem, tais como “o primeiro filho a nascer na África do Sul em 2050”. Os problemas ficam ainda mais intrincados em uma configuração de tempo ramificado, onde tempo e modalidade são combinadas. Note, por exemplo, que algumas descrições definidas que são temporalmente rígidas podem ser modalmente não-rígidas. Para mais sobre des- crições definidas no contexto da lógica temporal, ver Rescher e Urquhart (1971, Capítulos XIII e XX) e Cocchiarella (2002).

Uma maneira de lidar com descrições definidas é trocar uma abordagem extensional

95N.T.: Expressão mais usual em português para “Vatican City”.

dos termos individuais por uma intensional. Isso é, em vez de atribuir para cada termo em cada instante de tempo uma extensão, i.e. um objeto a partir do domínio, pode-se atribuir para cada termo uma intensão, i.e. uma função dos instantes de tempo nos objetos. Uma estrutura96 geral na qual aos termos individuais são atribuídos ambos, extensões e intensões, é a Lógica de Primeira-Ordem Intensional de Casos (CIFOL) proposta em Belnap e Müller (2014a; 2014b). Em CIFOL, a identidade é extensional, a predicação é intensional, e os indivíduos podem ser identificados através dos tempos sem se fazer uso da designação rígida. A estrutura97 é também interessante no contexto do debate sobre persistência, pois permanece metafisicamente neutra com relação à natureza precisa dos objetos incluídos no domínio geral.

8.8 Alguns resultados técnicos sobre lógicas temporais de primeira-ordem

Lógicas temporais de primeira-ordem são muito expressivas, e isso geralmente vem com um alto preço computacional: essas lógicas podem ser dedutivamente muito complexas e tipicamente são altamente indecidíveis (cf. Merz, 1992; Gabby et al. 1994; Hodkinson et al. 2002). A lógica temporal de primeira-ordem com semântica de domínio constante sobre os números naturais, por exemplo, com somente duas variáveis e símbolos de relações unárias, não somente é indecidível, mas nem mesmo recursivamente axiomatizável (cf. Börger et al. 1997; Hodkinson et al. 2000). Poucos fragmentos naturais axiomatizáveis, e também poucos decidíceis, de lógicas temporais de primeira-ordem foram identificados e investigados até hoje. Esses incluem ló- gicas temporais de primeira-ordem com Desde que e Até que sobre a classe de todos os fluxos lineares do tempo e sobre a ordem dos racionais (Merz, 1992; Reynolds, 1996), o fragmento 𝑇(𝐹𝑂𝑠) de FOTL, onde operadores temporais podem não ocorrer dentro do escopo de um quantificador (Gabbay et al., 1994, Capítulo 14), bem como o fragmento mo- nádico, permitindo apenas fórmulas com no máximo uma variável livre no escopo de um operador temporal (ver Hodkinson et al. 2000; 2001; 2002 e Wolter e Zakharyaschev, 2002). Porém, como mostrado no último artigo, já o fragmento monádico com igualdade não é mais recursivamente axiomatizável. Para mais resultados da decidibilidade para fragmentos ade- quadamente restritos de FOTL, ver Hodkinson et al. (2000). Referências técnicas adicionais

96N.T.: “framework”. 97N.T.: “framework”.

são dadas em Gabbay et al. (1994, Capítulo 14) e Kröger e Merz (2008). Para resultados de completude para lógicas modais de primeira-ordem ver também Fitting e Mendelsohn (1998) e o verbete sobre lógica modal.

Para mais discussão filosófica sobre lógicas modais e temporais de primeira-ordem, ver Rescher e Urquhart (1971, Capítulo XX); McArthur (1976); Garson (1984): Linsky e Zalta (1994); van Benthem (1995, Seção 7); Fitting e Mendelsohn (1998); Wölfl (1999); Cocchia- rella (2002); bem como Lindström e Segerberg (2006).

9. Combinando lógicas temporais e outras

Lógicas podem ser usadas para raciocinar sobre aspectos dinamicamente mutáveis do mundo, e o tempo desempenha um papel em muitos domínios. Por exemplo, a noção de conhecimento estudada em lógica epistêmica, a ideia de uma ação subjacente às lógicas de agência, ou o conceito físico de espaço em lógicas espaciais, todas suportam uma íntima relação com o tempo. É natural, portanto, adicionar uma dimensão temporal a essas lógicas e equipar as linguagens correspondentes com operadores temporais que são adequados para capturar a noção relevante de mudança.

De um ponto de vista filosófico, existem muitas maneiras de combinar modelos e sis- temas lógicos: produtos, fusões, etc. (ver o verbete sobre combinação de lógicas). Es- sas construções fornecem mecanismos diferentes para temporalizar uma lógica e levantam questões genéricas sobre a transferência de propriedades lógicas, tais como as axiomati- zações, completude, decidibilidade. Decidibilidade, por exemplo, é geralmente preservada em fusões, enquanto é frequentemente perdida em produtos de sistemas lógicos. Para uma discussão geral de temporalizar sistemas lógicos e propriedades de lógicas temporalizadas, ver Finger e Gabbay (1992; 1996); Finger et al. (2002); e Gabbay et al. (2003). Aqui so- mente apresentamos e discutimos brevemente alguns dos casos mais populares de sistemas lógicos temporalizados.

9.1 Lógicas epistêmico-temporais

Lógicas epistêmico-temporais reúnem lógicas temporais e lógicas do conhecimento (multi- agente). Algumas propriedades interessantes podem ser naturalmente expressas combi- nando a modalidade epistêmica 𝐾(“o agente sabe que”) com operadores temporais, e.g.

recordação perfeita98: 𝐾𝜑→𝐺𝐾𝜑(Se o agente conhece 𝜑agora, então o agente sem- pre conhecerá 𝜑no futuro) e não-aprendizagem99: 𝐹𝐾𝜑→𝐾𝜑.

Várias lógicas epistêmico-temporais foram desenvolvidas durante os anos 80, com um estudo unificador de Halpern e Vardi (1989). Eles consideram uma variedade de 96 lógicas epistêmico-temporais nos chamados sistemas interpretados, i.e. conjuntos de execuções em um sistema de transição com relações epistêmicas de indistinguibilidade no espaço de estados para cada agente. A variedade é baseada em diversos parâmetros: número de agentes (algum ou muitos), a linguagem (com ou sem conhecimento comum), o modelo formal de tempo (linear ou ramificado), habilidades de recordação100 (sem recordação, re- cordação limitada, ou recordação perfeita), habilidades de aprendizagem (aprendizagem ou sem aprendizagem), sincronia (sícrona ou assíncrona), estado inicial único. Dependendo da escolha particular desses parâmetros, a complexidade computacional do problema de decisão para essas lógicas varia amplamente desde PSPACE-completo até altamente inde- cidível (Π1

1-completo). Para detalhes, ver Halpern e Vardi (1989); Fagin et al. (1995); bem como mais recentemente van Benthem e Pacuit (2006), que examinam uma série de resulta- dos de decidibilidade e indecidibilidade para lógicas epistêmico-temporais e ilustram como a combinação do tempo com outras modalidades influencia na complexidade computacional.

9.2 Lógicas Temporais e Lógicas de Agência

O raciocínio temporal é um aspecto importante do raciocínio sobre os agentes e suas ações. A família provavelmente mais influente de lógicas de agência nos estudos filosóficos é a família das assim-chamadas lógicas stit, originárias do trabalho de Belnap e Perloff (1988). Essas lógicas contém fórmulas da forma stit𝜑, lendo-se “O agente cuida para que 𝜑”, que permitem raciocinar sobre como as escolhas de um agente para agir afetam o mundo. As versões originais da lógica stit não envolve operadores temporais. No entanto, sua semân- tica é baseada em modelos de tempo ramificado ockhamista, onde um conjunto de escolhas de um agente em um dado instante de tempos é representado por uma partição do conjunto das histórias passando por esse instante. Intuitivamente, a fórmula stit𝜑é verdadeira em um dado instante de tempo 𝑡em relação a uma dada história ℎsse a escolha do agente em um instante 𝑡em relação à história ℎgarante que 𝜑, i.e. se 𝜑é verdadeira em 𝑡em

98N.T.: “perfect recall”. 99N.T.: “no learning”. 100N.T.: “recall”.

relação a todas as histórias na respectiva célula de escolha. Para uma discussão detalhada das variedades de lógica stit e seu desenvolvimento histórico, ver Belnap et al.(2001) e o verbete sobre a lógica da ação. Extensões temporais das lógicas stit foram propostas em Broersen (2011) e Lorini (2013): em Broersen (2011) o operador stit é combinado com o operador Próxima Vez 𝑋em um único operador que requer que o objetivo seja atingido no próximo passo, enquanto em Lorini (2013) o operador stit e os operadores temporais são separadamente tratados.

Uma outra família importante de lógicas temporais de agência são as lógicas de tempo alternado101 ATL e ATL*, introduzidas em Alur et al. (2002). ATL e ATL* são extensões multi- agente das lógicas de árvore de computação CTL e CTL*, e se tornaram uma estrutura102

para o raciocínio estratégico em sistemas de multi-agente. Lógicas temporais de tempo al- ternado enriquecem a linguagem com quantificadores de caminho estratégico ⟨⟨𝐶⟩⟩𝜑, que intuitivamente dizem “a coalizão 𝐶tem uma estratégia coletiva para garantir que o objetivo 𝜑seja alcançado em todos os caminhos permitidos por essa estratégia coletiva”, onde o objetivo 𝜑é uma fórmula temporal. Enquanto as lógicas stit são construídas sobre a noção abstrata de uma história, ATL e ATL* são interpretadas sobre as assim-chamadas estrutu- ras de jogos concorrentes, nas quais os caminhos são vistos como sequências de estados sucessores que são gerados por transições discretas causadas por ações coletivas de to- dos os agentes. Uma combinação de ATL e teoria stit foi desenvolvida em Broersen et al. (2006). As lógicas de tempo ramificado CTL e CTL* podem ser consideradas como versões de agente único103 de ATL e ATL*. Muito embora os últimos sejam muito mais expressivos, eles geralmente preservam as boas propriedades computacionais das preliminares. Uma introdução geral para ATL a partir de uma perspectiva lógica temporal é fornecida em Demri et al. (2016, Capítulo 9).

9.3 Lógicas espaço-temporais

Espaço e tempo estão intimamente relacionados no mundo físico, e se tornaram insepa- ráveis em teorias físicas modernas. Enquanto as primeiras teorias físicas, que culminaram na mecânica clássica de Newton, pressupunham uma noção absoluta de tempo independente do espaço, a teoria da relatividade de Einstein vê o tempo e o espaço como inextrincavel-

101N.T.: “alternating-time logics” 102N.T.: “framework”. 103N.T.: “single-agent versions”.

mente entrelaçados, como modelado pela variedade quadrimensional do espaço-tempo de Minkowski.

O raciocínio lógico combinado sobre o espaço-tempo é discutido em Rescher e Urquhart (1971, Capítulo XVI). Em Goldblatt (1980), a lógica modal diodoreana de Minkowski de espaço-tempo foi estudada e provada em Uckelman e Uckelman (2007). Foram realizadas também investigações lógicas na teoria da relatividade, ver e.g. Andréka et al. (2007).

Em Inteligência Artificial, o raciocínio do espaço-tempo evoluiu ativamente nas décadas passadas, particularmente no contexto de bancos de dados espaço-temporais104, ontologias, e redes de restrição. O principal foco aqui está sobre a caracterização lógica dos modelos espaço-temporais, expressividade e complexividade computacional (Gabelaia et al., 2005; Kontchakov et al., 2007).

Uma outra linha interessante de pesquisa é desencadeada pela teoria do espaço-tempo ramificado desenvolvida em Belnap (1992). Essa teoria refere-se ao espaço-tempo tal como a teoria do tempo ramificado de Prior refere-se ao tempo linear, isso é, combina o raciocínio de espaço-tempo com o indeterminismo. Ver e.g. Müller (2013) e Placek (2014), onde a to- pologia do espaço-tempo ramificado é estudada no pano-de-fundo da teoria da relatividade.

9.4 Lógicas de descrição temporal

Lógicas de descrição são essencialmente variações de lógicas modais. Elas envolvem conceitos (predicados unários) e papéis (predicados binários) e são usadas para descrever várias ontologias e as relações entre os conceitos delas (ver e.g. Baader e Lutz, 2006). Lógicas de descrição podem ser temporalizadas de várias maneiras. Para detalhes, ver Artale e Franconi (2000); Wolter e Zakhryaschev (2000); e Lutz et al. (2008).

9.5 Lógicas temporais e outras lógicas não-clássicas

O raciocínio temporal pode naturalmente ser combinado com vários sistemas lógicos não-clássicos, resultando, por exemplo, em lógicas temporais multivaloradas (Rescher e Urquhart, 1971, Capítulo XVIII), lógicas temporais intuicionistas (Ewald, 1986), lógicas tem- porais construtivas e paraconsistentes (Kamide e Wansing, 2010; 2011), lógicas temporais probabilísticas (Hart e Sharir, 1986; Konur, 2013), etc.

104N.T.: “spatio-temporal databases”.

10. Dedução lógica e métodos de decisão para lógicas temporais

Extensas pesquisas e numerosas publicações nos últimos 50 anos desenvolveram uma variedade de sistemas de dedução lógica e métodos de decisão para as lógicas temporais aqui mencionadas e muito mais. Os sistemas axiomáticos ao estilo de Hilbert são os siste- mas de dedução lógica mais comuns para lógicas temporais, mas muitos sistemas comple- tos de tableaux semânticos, cálculos sequenciais, e sistemas baseados em resolução foram propostos também. Algumas referências gerais sobre sistemas dedutivos para lógicas tem- porais (além das referências mais específicas mencionadas em outras partes desse texto) incluem: Rescher e Urquhart (1971); McArthur (1976); Burgess (1984); Emerson (1990); Goldblatt (1992); Gabbay et al. (1994); van Benthem (1995); Bolc e Szalas (1995); Gabbay e Guenthner (2002); Gabbay et al. (2003); Fisher et al. (2005); Blackburn et al. (2006); Baier e Katoen (2008); Kröger e Merz (2008); Fisher (2011); Demri et al. (2016).

Um dos problemas de decisão lógica mais importantes é o de determinar se uma dada fórmula de uma dada lógica é válida (ou satisfatória105) na semântica fornecida por essa ló- gica. Particularmente eficientes e praticamente úteis para decidir a satisfatibilidade são os métodos baseados em tableaux, originários do trabalho pioneiro de Beth, Hintikka, Smullyan, e Fitting. Esses métodos são baseados em uma pesquisa sistemática da um modelo satis- fatório (ou de falsificação de contra-modelos106) se uma fórmula de entrada que é testada para satisfatibilidade é fornecida, e eles garantem a detecção desse modelo sempre que exista107. Métodos baseados em tableaux foram desenvolvidos com sucesso para testes construtivos de satisfiabilidade para uma variedade de lógicas temporais. Ver Goré (1999) para uma pesquisa sobre sistemas de tableaux para muitas lógicas temporais e mais espe- cificamente: Ben-Ari et al. (1983) para a lógica de tempo ramificado UB; Emerson e Halpern (1985) para a lógica de árvore de computação CTL; Wolper (1985) para a lógica temporal de tempo linear LTL; Kontchakov et al. (2004) sobre tableaux temporalizantes; Reynolds (2007) para CTL com semântica de árvores ramalhentas108; Goranko e Shkatov (2010) para ATL; Reynolds (2011) para a lógica de árvore de computação total CTL*; Reynolds (2014) para a lógica temporal de tempo real RTL, etc.

105N.T.: “restp. satisfiable”. 106N.T.: “restp. falsifying countermodel”. 107N.T.: “they are guaranteed to find such a model whenever it exists”. 108N.T.: “bundled tree semantics”.

Outros métodos que se provaram praticamente frutíferos para decisão de satisfatibili- dade bem como para checagem de modelo de lógicas temporais em ciência da computação são os métodos baseados em autômatos, os quais foram ativamente desenvolvidos desde o início dos anos 1990. Esses métodos transformam fórmulas temporais em autômatos nas palavras infinitas109 (para lógicas de tempo linear) ou árvores infinitas (para lógicas de tempo ramificado) e representam modelos para as lógicas como objetos de entrada (árvores ou palavras infinitas) para seus autômatos associados. Assim, a satisfatibilidade de uma fórmula torna-se equivalente à linguagem do autômato associado não ser vazia. Os méto- dos são baseados em resultados clássicos sobre decidibilidade das teorias monádicas de segunda-ordem dos números naturais (de Büchi) e das árvores binárias infinitas (de Rabin). Por exemplo, em Emerson e Sistla (1984), autômatos em árvores infinitas e o teorema de Rabin foram usados para obter um procedimento de decisão para CTL*. Para mais detalhes, ver Vardi (2006).

Referências importantes sobre resultados de decidibilidade e procedimentos de deci- são para várias lógicas temporais incluem: Burgess (1980) e Gurevich e Shelah (1985) para lógicas de tempo ramificado; Burgess e Gurevich (1985) para lógicas temporais lineares; Goldblatt (1992) para lógicas temporais métricas e em camadas110; French (2001) para al- gumas lógicas de tempo ramificado proposicionais quantificadas.

Embora a maioria das lógicas temporais sejam decidíveis, a adição de alguns recursos sintáticos ou semânticos podem fazê-las explodir computacionalmente e tornarem-se indeci- díveis. As causas mais comuns de indecidibilidade de lógicas temporais, além de combina- ções com outras lógicas expressivas, incluem: modelos em grade111; operadores temporais ao longo de múltiplas linhas do tempo; produtos de lógicas temporais; lógicas baseadas em intervalos sem nenhuma suposição de localidade; mecanismos de referência de tempo, tais como ponteiros de referência híbridos e quantificadores de congelamento; recursos aritmé- ticos, tais como adição de tempo, restrição exata de tempo, etc. Contudo, existem várias maneiras de domar as lógicas temporais e restaurar a decidibilidade, tais como a adição de restrições sintáticas e paramétricas (e.g. sobre o número de variáveis proposicionais ou a profundidade do aninhamento112), a imposição de restrições semânticas adequadas (e.g. lo-

109N.T.: “on infinite words”. 110N.T.: “metric and layered temporal logics”. 111N.T.: “grid-like models”. 112N.T.: “the depth of nesting”.

calidade pra lógicas intervalares), a identificação de fragmentos decidíveis (e.g. os fragmen- tos de duas variáveis FO2 da lógica clássica de primeira-ordem, fragmentos guardados113, fragmentos monádicos), etc.

11. Aplicações de lógicas temporais

A lógica temporal é um campo cujo desenvolvimento foi pesadamente movido por con- siderações filosóficas. Ao mesmo tempo, os formalismos lógicos e os sistemas técnicos desenvolvidos ao longo dos anos encontraram aplicação em várias disciplinas diferentes, abrangendo desde ciência da computação, inteligência artificial e linguística até ciências na- turais, cognitivas e sociais. Nessa seção, discutimos brevemente algumas aplicações perti- nentes de lógicas temporais em ciência da computação, inteligência artificial e linguística.

11.1 Lógicas temporais em Ciência da Computação

A ideia de aplicar o raciocínio temporal à análise de sistemas de transição determinísticos e estocásticos estava já presente na teoria de processos e eventos em Rescher e Urquhart (1971, Capítulo XIV). Contudo, foi com o artigo seminal de Pnueli (1977) que a lógica tempo- ral tornou-se realmente proeminente em ciência da computação. Pnueli propôs a aplicação de lógicas temporais para a especificação e verificação de programas e sistemas reativos e concorrentes. A fim de assegurar o comportamento correto de um programa reativo, no qual as computações são não-terminais (e.g. um sistema operacional), é necessário especificar e verificar formalmente as execuções infinitas aceitáveis desse programa. Além disso, para assegurar a correção de um programa concorrente, onde dois ou mais processadores estão trabalhando em paralelo, é necessário especificar e verificar formalmente sua interação e sincronização.

As propriedades-chave de computações infinitas que podem ser capturadas por pa- drões114 temporais são vivacidade, segurança e equidade115 (ver Manna e Pnueli, 1992):

• As propriedades ou eventualidades de vivacidade envolvem padrões temporais das formas 𝐹𝑝, 𝑞→𝐹𝑝, ou 𝐺(𝑞→𝐹𝑝), os quais asseguram que se uma condição

113N.T.: “guarded fragments”. 114N.T.: “patterns”. 115N.T.: “liveness, safety, and fairness”.

prévia específica (𝑞) é inicialmente satisfeita, então um estado desejável (satisfazendo 𝑝) vai eventualmente ser alcançado no curso da computação. Exemplos são “Se uma mensagem é enviada, será eventualmente entregue” e “Sempre que um trabalho de impressão for ativado, será eventualmente completado”.

• As propriedades de segurança ou invariância envolvem padrões temporais das for- mas 𝐺𝑝, 𝑞→𝐺𝑝, ou 𝐺(𝑞→𝐺𝑝), que asseguram que se uma condição prévia específica (𝑞) for inicialmente satisfeita, então estados indesejáveis (violando a con- dição de segurança de 𝑝) nunca ocorrerão. Exemplos são: “Não haverá mais de um processo em sua seção crítica em qualquer momento de tempo”, “Um recurso nunca será usado por dois ou mais processos simultaneamente” ou, para dar exemplos mais práticos: “Os semáforos nunca mostram verde em ambas direções”, “Um trem nunca passará em um semáforo vermelho”.

• As propriedades de equidade envolvem combinações de padrões temporais das for- mas 𝐺𝐹𝑝(“infinitamente frequentemente 𝑝”) ou 𝐹𝐺𝑝(“eventualmente sempre 𝑝”). Intuitivamente, a equidade requer que sempre que vários processos que comparti- lham recursos sejam executados concorrentemente, eles sejam tratados ‘de maneira equânime116’ pelo sistema operacional, escalonador, etc. Um requerimento típico de equidade diz que se um processo é persistente suficiente no envio de uma solicita- ção (e.g. mantém-se enviando-o outra e outra vez novamente), sua solicitação será eventualmente concedida.

Uma computação infinita é formalmente representada pelo modelo da lógica temporal de tempo linear LTL. Sistemas não-determinísticos são modelados em estruturas de tempo ramificado. Assim, ambos, LTL e as lógicas de árvore de computação CTL e CTL*, foram muito importantes para a especificação e a verificação de sistemas reativos e concorrentes.

O exemplo a seguir combina as propriedades de vivacidade e segurança de uma única computação: “Sempre que um estado de alerta é alcançado, o alarme é ativado e permanece ativado até um estado seguro seja eventualmente alcançado”. Essa propriedade é exprimível em LTL como

𝐺(alerta →(alarme 𝑈estado seguro)).

116N.T.: “fairly”.

Um outro exemplo, referindo-se a todas as computações no sistema, é: “Se o processo 𝜎for eventualmente ativado em alguma computação partindo do estado atual, então em toda computação partindo de lá sempre que 𝜎for ativado permanecerá ativado até que o processo 𝜏esteja desativo”. Essa propriedade pode ser formalizada em CTL* como

3𝐹ativado𝜎→2𝐺(ativado𝜎→(ativado𝜎𝑈desativado𝜏)).

11.2 Lógicas temporais em Inteligência Artificial

Inteligência Artificial (IA) é uma das áreas principais da aplicação das lógicas temporais. Relacionar o raciocínio temporal à IA foi sugerido já na discussão filosófica inicial em IA por McCarthy e Hayes (1969), a teoria de eventos e processos em Rescher e Urquhart (1971, Capítulo XIV), e as teorias baseadas em períodos de Hamblin (1972); ver Øhrstrøm e Hasle (1995) para um panorama desses desenvolvimentos iniciais. Nos anos 1980, a represen- tação e o raciocínio temporais tornaram-se um tema progressivamente proeminente em IA com muitos trabalhos influentes, incluindo a lógica temporal de McDermott para o raciocínio sobre processos e planos (McDermott, 1982); a teoria geral de ação e tempo de Allen (Al- len, 1984); o cálculo de eventos de Kowalski e Sergot (1986); a lógica temporal reificada de Shoham (1987); a lógica da representação do tempo de Ladkin (1987); e o trabalho sobre gerenciamento de banco de dados temporal de Dean e McDermott (1987). Galton (1987) for- nece uma abordagem sistemática desse e de outros desenvolvimentos importantes nesse período, ver também Vila (1994) e Pani e Bhattacharjee (2001) para revisões abrangentes. Trabalhos influentes nos anos 1990 incluem a introdução das lógicas temporais baseadas em intervalos de Helpern e Shoham (1991) e de Allen e Ferguson (1994), com a represen- tação de ações e eventos; o Cálculo de Situação de Pinto e Reiter (1995); e a Teoria da Ação de Lamport (Lamport, 1994), etc. Mais desenvolvimentos importantes relacionados ao raciocínio temporal e à IA desde então incluem: o raciocínio temporal em linguagem natural, ontologias temporais, banco de dados temporais e resolução de restrições117, planejamento temporal, lógicas temporais executáveis, raciocínio espaço-temporal, raciocínio temporal em sistemas baseados em agentes, etc. O campo tem gradualmente se tornado rico e amplo — como testemunhado pelo manual de 20 capítulos editado por Fisher et al. (2005) — que é impossível inspecionar mesmo que brevemente aqui, então somente marcamos uns poucos

117N.T.: “constraint solving”.

de seus principais tópicos de relevância filosófica que estiveram no foco das lógicas e do raciocínio temporal em IA.

• A abordagem lógica prevalente para a representação temporal e o raciocínio em IA, especialmente nos anos 1980-1990, tem sido tradicionalmente baseadas em varia- ções temporais da lógica de primeira-ordem, e não na lógica temporal ao estilo de Prior. A abordagem é melhor ilustrada pelo assim-chamado método dos argumen- tos temporais118 (McCarthy e Hayes, 1969; Shoham, 1987; Vila, 1994). De acordo com esse método, a dimensão temporal é capturada pelo aumento de proposições e predicados com argumentos de ‘registro de data e hora’119, como, por exemplo, “Publicar(A. Prior, Tempo e Modalidade, 1957)”120. Uma alternativa, ainda que uma abordagem intimamente relacionada, é a de uma lógica temporal reificada121 (McDer- mott, 1982; Allen, 1984; Shoham, 1987; ver Ma e Knight, 2001 para uma pesquisa). Essa abordagem faz uso de meta-predicados reificadores, tais como ‘VERDADEIRO’ e ‘FALSO’, mas também ‘MANTÉM’, ‘OCORRE’, ‘ANTES’, ‘DEPOIS’, relações in- tervalares tais como ‘ENCONTRA’, ‘SOBREPÕE-SE’, etc., as quais são aplicadas para proposições de algumas linguagens lógicas padrões (e.g. a lógica clássica de primeira-ordem). Um exemplo de uma expressão reificada é “OCORRE (Nascido (A. Prior), 1914)”. Associada às teorias do tempo estão as teorias de incidência tem- poral122 (cf. Vila 2005). Ainda, a proeminência da abordagem baseada em lógica modal foi sempre forte, e mais recentemente ressurgiu, e.g. no contexto do raciocínio temporal baseado em agente (cf. Fisher e Wooldridge, 2005).

• As teorias do raciocínio temporal em IA distinguem entre fluentes123, que são propo- sições que descrevem estados do mundo que podem mudar ao longo do tempo, e eventos124, representando o que acontece no mundo e causa mudanças entre esta- dos. Tópicos filosóficos que surgem aqui dizem respeito à natureza dos fluentes e

118N.T.: “method of temporal arguments”. 119N.T.: “‘time stamp”’. 120N.T.: “Publish(A. Prior, Time and Modality, 1957)””. 121N.T.: “reified temporal logics”. 122N.T.: “temporal incidence”. 123N.T.: “fluents”. 124N.T.: “events”.

eventos, o significado de eventos instantâneos, a distinção entre estados homogê- neos e eventos não-homogêneos, o problema de um instante em divisão125, o pro- blema de estrutura126, etc. Para mais discussão, ver Shoham (1987); Galton (1990); e Vila (2005). Ver também a discussão mencionada no raciocínio sobre ação e mu- dança na Seção 4 do verbete sobre lógica e inteligência artificial.

• Ambos: fluentes e eventos, podem ser considerados em tempo discreto ou contínuo e podem ser duradouros ou instantâneos. Isso mantém vivo o debate sobre modelos formais baseados em instantes versus baseados em intervalos, com várias teorias seguindo e comparando ambas abordagens, incluindo van Benthem (1983); Allen (1983); Allen e Hayes (1989); Allen e Ferguson (1994); Galton (1995); Vila (2005); etc.

Para mais leituras e discussões sobre raciocínio temporal e lógicas em IA, ver Vila (1994); Galton (1995); o manual abrangente de Fisher et al. (2005); e o capítulo mais conciso do manual de Fisher (2008).

11.3 Lógicas temporais em Linguística

Tempo verbal127 é uma característica importante das linguagens naturais. É um dis- positivo linguístico que permite especificar uma localização relativa dos eventos no tempo, geralmente com relação ao tempo de fala. Na maioria das linguagens, incluindo o Inglês, o tempo verbal torna-se manifesto em um sistema de diferentes tempos verbais. O Inglês permite uma distinção entre tempo verbal passado, presente e futuro (‘will’ futuro) e, tra- dicionalmente, as respectivas formas perfeitas e progressivas são também referidas como tempos verbais.

Conforme dito acima, a invenção da lógica de tempo verbal de Prior foi largamente mo- tivada pelo uso do tempo verbal em linguagem natural. Uma abordagem lógica alternativa ao tempo para tempo verbal foi fornecida por Reichenbach (1947), que sugeriu uma análise dos tempos verbais em inglês em termos de três pontos no tempo: tempo de fala, tempo

125N.T.: “dividing instant problem”. 126N.T.: “frame problem”. 127N.T.: “Tense”.

de evento, e tempo de referência, onde o tempo de referência é um ponto contextualmente saliente no tempo, o qual, intuitivamente, captura a perspectiva da qual o evento é visto. Usando a noção de tempo de referência, Reichenbach foi capaz de distinguir, por exemplo, entre o passado simples (“Eu escrevi uma carta”)128 e o presente perfeito (“Eu escrevi uma carta”)129, que são conflitantes na abordagem de Prior. Em ambos os casos, de passado simples e de presente perfeito, o tempo de evento precede o tempo de fala; mas, no caso preliminar o tempo de referência coincide com o tempo de evento enquanto no último caso o tempo de referência é simultâneo ao tempo de fala.

Nem a estrutura130 de Prior nem a de Reichenbach pode dar conta da diferença entre, por exemplo, o passado simples (“Eu escrevi uma carta”) e o passado progressivo (“Eu es- tava escrevendo uma carta”). A distinção relevante aqui é de aspecto em vez de tempo verbal e naturalmente requer que uma configuração baseada em intervalos ou baseada em even- tos seja adequadamente tratada. Para abordagens nessas linhas, ver e.g. Dowty (1979); Parsons (1980); Galton (1984); e van Lambalgen e Hamm (2005).

Enquanto a análise de Reichenbach faz referência a um ponto no tempo contextual- mente saliente, na abordagem de Prior os tempos verbais são construídos como operadores temporais, os quais são interpretados como quantificadores sobre instantes no tempo. Isso levanta a questão geral: os tempos verbais em linguagem natural devem ser tratados como quantificadores, ou eles se referem a pontos específicos no tempo? Em um artigo influente, Partee (1973) forneceu o seguinte contra-exemplo contra um tratamento quantificador de tempos verbais: a sentença “Eu não desliguei o fogão” significa nem que (1) não há um instante anterior no qual eu não desligo o fogão, nem isso significa que (2) não existe um instante anterior no qual eu desligo o fogão. O primeiro requisito é muito fraco, o segundo é muito forte. Partee sugeriu uma analogia entre tempos verbais e pronomes referenciais. Com essa proposta, tempos verbais referem-se a pontos específicos contextualmente da- dos no tempo (e.g. 8 horas dessa manhã) que sejam pressupostos para se manter relações temporais apropriadas com o tempo de fala. Consecutivamente, as abordagens que res- tringem a quantificação a um intervalo de tempo contextualmente dado (e.g. essa manhã)

128N.T.: “I wrote a letter”. 129N.T.: “I have written a letter”. Em português não há diferença sintática entre presente perfeito e passado simples. Contudo, a diferença semântica pode ser percebida em alguns contextos de uso, por exemplo: “Quando eu era adolescente, eu escrevi (I wrote) uma carta para o meu ídolo”; “Eu escrevi (I have written) uma carta todo mês este ano”. 130N.T.: “frameworks”.

tornaram-se populares. Nessas abordagens, a sentença de exemplo de Partee tem o signi- ficado intuitivo: não há um instante de tempo anterior no intervalo de tempo contextualmente saliente no qual eu desliguei o fogão. Formalmente, essa ideia é compatível com ambos: um quantificador e um tratamento referencial de tempos verbais; para detalhes, ver Kuhn e Portner (2002) e Ogihara (2011).

Outras questões pertinentes em linguística relacionadas ao tempo dizem respeito ao sig- nificado dos advérbios temporais e conectivos, a interação de tempo verba e quantificação, a interpretação de tempos verbais incorporados e sequência de tempo, bem como a inter- relação de tempo verbal e modalidade. Para um panorama e uma discussão adicional na aplicação das lógicas temporais em linguística, ver e.g. Steedman (1997); Kuhn e Portner (2002); Mani et al. (2005); ter Meulen (2005); Moss e Tiede (2006); Ogihara (2007; 2011); Dyke (2013); e o verbete sobre aspecto e tempo verbais.

Leitura adicional

Para referências adicionais sobre lógicas temporais, ver os panoramas em Venema (2001) e Müller (2011), bem como as bibliografias detalhadas em Rescher e Urquhart (1971); Øhrstrøm e Hasle (1995); Gabbay et al. (1994); Fisher et al. (2005); Baier e Katoen (2008); e Demri ete al. (2016).

12. Apêndice

12.1 Suplemento: O Sistema Axiomático de Burgess-Xu para Desde que e Até que e Algumas Extensões

O sistema axiomático de Burgess-Xu para versões reflexivas de 𝑆e 𝑈estende a lógica proposicional clássica com os seguintes esquemas de axiomas e suas imagens espelhadas, com 𝑈e 𝑆bem como 𝐺e 𝐻trocados:

• 𝐺𝜑→𝜑

• 𝐺(𝜑→𝜓) →𝜑𝑈𝜒→𝜓𝑈𝜒

• 𝐺(𝜑→𝜓) →𝜒𝑈𝜑→𝜒𝑈𝜓

• 𝜑∧𝜒𝑈𝜓→𝜒𝑈(𝜓∧𝜒𝑆𝜑)

• 𝜑𝑈𝜓→(𝜑∧𝜑𝑈𝜓)𝑈𝜓

• 𝜑𝑈(𝜑∧𝜑𝑈𝜓) →𝜑𝑈𝜓

• 𝜑𝑈𝜓∧𝜒𝑈𝜃→(𝜑∧𝜒)𝑈(𝜓∧𝜃) ∨(𝜑∧𝜒)𝑈(𝜓∧𝜒) ∨(𝜑∧𝜒)𝑈(𝜑∧𝜃)

e as regras de inferência NEC𝐺e NEC𝐻. Essa axiomatização, traduzida pelas versões estritas de 𝑆e 𝑈, foi estendida por Venema (1993) para completar sistemas axiomáticos para:

• todas as ordenações lineares discretas, por adição de 𝐹⊤→⊥𝑈⊤e seu dual 𝑃⊤→⊥𝑆⊤;

• todas as boas-ordenações, por adição também de 𝐻⊥∨𝑃𝐻⊥e 𝐹𝜑→(¬𝜑)𝑈𝜑;

• ⟨N, <⟩, por adição de 𝐹⊤ao sistema prévio.

12.2 Suplemento: Algumas variações do Sistema Axiomático para LTL

Note que (GFP𝐺) generaliza o axioma de indução (IND): 𝜑∧𝐺(𝜑→𝑋𝜑) →𝐺𝜑. De fato, o axioma (GFP𝐺) pode ser substituído pela seguinte regra de indução, a qual é dedutível no sistema acima:

• Se ⊢𝜓→𝜑∧𝑋𝜓, então ⊢𝜓→𝐺𝜑.

Da mesma forma, (LFP𝑈) pode ser substituída pela seguinte regra derivável:

• Se ⊢(𝜓∨(𝜑∧𝑋𝜃)) →𝜃, então ⊢𝜑𝑈𝜓→𝜃.

Além disso, após definir 𝐺𝑝como ¬(⊤𝑈¬𝑝), os axiomas (FP𝐺) e (GFP𝐺) tornam-se dedutíveis a partir do resto.

12.3 Suplemento: O Sistema Axiomático de Reynolds para OBTL

Reynolds (2003) propôs sistemas axiomáticos completos para OBTL para ambos: a validade de árvore remalhenta e a validade ockhamista, assumindo proposições atômicas baseadas em instantes. O sistema preliminar estende a lista de axiomas e regras de infe- rência para 𝐺e 𝐻em um fluxo de tempo linearmente ordenado com os axiomas de S5 para 2, o axioma 𝐺⊥→2𝐺⊥implicando maximalidade de histórias, o esquema de axioma (HN) 𝑃𝜑→2𝑃3𝜑, dizendo que todas as histórias que passam pelo instante atual compartilham o mesmo passado, e a assim-chamada Regra da Irreflexividade de Gabbay, usada para forçar a irre- flexividade da relação de precedência temporal:

(IRR) Se ⊧(𝑝∧𝐻¬𝑝) →𝜑, então ⊧𝜑, fornecido que 𝑝não ocorra em 𝜑. Para axiomatizar completamente a validade ockhamista, Reynolds adiciona o seguinte esquema infinito de “axiomas de fechamento limite”131:

𝑛−1 𝑖=0 (3𝜑𝑖→𝐹3𝜑𝑖+1) onde 𝜑0, … , 𝜑𝑛−1 são quaisquer fórmulas de OBTL, 𝜑𝑛= 𝜑0, e 𝐺≤𝜃∶= 𝜃∧𝐺𝜃.

𝑛−1 𝑖=0 (3𝜑𝑖→3𝐹3𝜑𝑖+1) →3𝐺≤⋀

(LC) Se 2𝐺≤⋀

12.4 Suplemento: Semântica de Transição

A semântica de transição, introduzida em Rumberg (2016), define uma lógica temporal de tempo ramificado em que os cursos possíveis de eventos são modelados por cadeias de possibilidades locais futuras, i.e. pelos conjuntos de transições132 linearmente ordenadas, e não por histórias. Enquanto histórias representam cursos possíveis completos de even- tos, conjuntos de transições podem também representar cursos possíveis incompletos de eventos, que podem, então, ser estendidos para o futuro, assim viabilizando uma imagem dinâmica da inter-relação da atualidade, da possibilidade e do tempo (para uma introdução intuitiva da semântica de transição nessas linhas, ver Rumberg, 2019).

A noção de transição aqui empregada generaliza a noção de transição prevalente em ciência da computação. Intuitivamente, transições capturam as possíveis continuações fu- turas imediatas de um ponto de ramificação em uma árvore 𝒯= ⟨𝑇, ≺⟩, e uma transi- ção é formalmente definida como um par ⟨𝑡, 𝐻⟩consistindo de um ponto de ramificação 𝑡∈𝑇e uma classe de equivalência 𝐻⊆ℋ(𝑡) de histórias indivisas em 𝑡(onde duas

131N.T.: “limit closure axioms”. 132N.T.: “transitions”.

histórias ℎ, ℎ′ ∈ℋ(𝑡) são ditas indivisíveis em 𝑡se e somente se ℎ, ℎ′ ∈ℋ(𝑡′) para algum instante de tempo 𝑡′ tal que 𝑡≺𝑡′). Uma ordenação parcial estrita linear-para-trás entre transições é obtida ao longo das seguintes linhas: ⟨𝑡, 𝐻⟩precede ⟨𝑡′, 𝐻′⟩se e so- mente se (𝑡≺𝑡′ e 𝐻′ ⊂𝐻, e um curso possível de eventos 𝐶é definido como uma cadeia de transições possivelmente não-maximal e fechada-para-baixo ordenada por essa relação. Note que todo curso possível de eventos 𝐶naturalmente corresponde a um con- junto não-vazio de histórias, a saber, o conjunto das histórias permitidas por 𝐶, definido por ℋ(𝐶) ∶= ⋂⟨𝑡,𝐻⟩∈𝐶𝐻.

A linguagem de transição contém, além dos operadores temporais e modais, um assim- chamado operador de estabilidade 𝑆, o qual é interpretado como um quantificador universal sobre as possíveis extensões futuras de um dado conjunto de transição. Dado um conjunto de proposições atômicas PROP, o conjunto de fórmulas da linguagem de transição pode ser recursivamente definido como se segue:

𝜑∶= 𝑝∈𝑃𝑅𝑂𝑃∣⊥∣¬𝜑∣(𝜑∧𝜑) ∣𝑃𝜑∣𝐹𝜑∣𝐺𝜑∣3𝜑∣𝑆𝜑.

Em semântica de transição, as fórmulas são valoradas em um modelo de uma árvore 𝒯= ⟨𝑇, ≺⟩em pares (𝑡, 𝐶) que consistem de um instante de tempo 𝑡∈𝑇e um curso possível de eventos 𝐶compatível com esse instante, i.e. ℋ(𝐶)∩ℋ(𝑡) ≠∅. Um modelo de árvore de transição é uma tripla ℳ= ⟨𝑇, ≺, 𝑉⟩onde 𝒯= ⟨𝑇, ≺⟩é uma árvore e 𝑉é uma valoração que atribui para toda proposição atômica 𝑝∈𝑃𝑅𝑂𝑃o conjunto dos pares (𝑡, 𝐶) em que 𝑝é considerado verdadeiro. A verdade de uma fórmula arbitrária 𝜑em um instante 𝑡relativamente ao curso possível de eventos 𝐶em uma transição de modelo de árvore ℳé definida indutivamente como se segue:

ℳ, 𝑡, 𝐶⊧𝑝 sse (𝑡, 𝐶) ∈𝑉(𝑝), para 𝑝∈𝑃𝑅𝑂𝑃;

ℳ, 𝑡, 𝐶̸⊧⊥;

ℳ, 𝑡, 𝐶⊧¬𝜑 sse ℳ, 𝑡, 𝐶̸⊧𝜑; ℳ, 𝑡, 𝐶⊧𝜑∧𝜓 sse ℳ, 𝑡, 𝐶⊧𝜑e ℳ, 𝑡, 𝐶⊧𝜓; ℳ, 𝑡, 𝐶⊧𝑃𝜑 sse ℳ, 𝑡′, 𝐶′ ⊧𝜑, para algum instante de tempo 𝑡′ ∈ℎtal que 𝑡′ ≺𝑡; ℳ, 𝑡, 𝐶⊧𝐹𝜙 sse para toda história ℎ∈ℋ(𝐶) ∩ℋ(𝑡) existe algum 𝑡′ ∈ℎtal que 𝑡≺𝑡′ e ℳ, 𝑡′, 𝐶⊧𝜑; ℳ, 𝑡, 𝐶⊧𝐺𝜙 sse para toda história ℎ∈ℋ(𝐶) ∩ℋ(𝑡) e para todo instante de tempo 𝑡′ ∈ℎtal que 𝑡≺𝑡′, ℳ, 𝑡′, 𝐶⊧𝜑; ℳ, 𝑡, 𝐶⊧3𝜑 sse ℳ, 𝑡, 𝐶′ ⊧𝜑para algum curso possível de eventos 𝐶′

tal que ℋ(𝐶′) ∩ℋ(𝑡) ≠∅; ℳ, 𝑡, 𝐶⊧𝑆𝜙 sse ℳ, 𝑡, 𝐶′ ⊧𝜙para todo curso possível de eventos 𝐶′ ⊆𝐶

tal que ℋ(𝐶′) ∩ℋ(𝑡) ≠∅.

Assim, uma fórmula da forma 𝐹𝜑é verdadeira em um instante 𝑡com relação a um curso possível de eventos 𝐶se e somente se toda história que passa por 𝑡e é permitida por 𝐶contém algum instante posterior 𝑡′ no qual 𝜑é verdadeiro relativamente a 𝐶. Note que, devido à relativização do conjunto das histórias permitidas por 𝐶, os valores de ver- dade das fórmulas sobre o futuro podem mudar sob extensões do conjunto de transição 𝐶, e o operador de estabilidade 𝑆captura esse comportamento. Uma fórmula 𝜑é dita estavel- mente verdadeira (estavelmente falsa) em (𝑡, 𝐶) se é verdadeira (falsa) em 𝑡com relação a todas as extensões possíveis de 𝐶, i.e. não importa como o futuro se desenrola mais tarde. Fórmulas que não são nem estavelmente verdadeiras e nem estavelmente falsas são contingentes.

Uma fórmula da linguagem de transição é válida se e somente se é verdadeira em to- dos os pares (𝑡, 𝐶) em todos os modelos de árvore de transição. Enquanto a semântica de transição valida o princípio do terceiro excluído 𝜑∨¬𝜑, ela invalida o princípio do terceiro ex- cluído futuro 𝐹𝜑∨𝐹¬𝜑. Contudo, a última disjunção pode somente ser contingentemente falsa: o esquema ¬𝑆¬(𝐹𝜑∨𝐹¬𝜑) é válido de modo geral.

Ambas as lógicas temporais de tempo ramificado, peirciana e ockhamista, podem ser obtidas como casos limitantes restringindo o alcance de cursos possíveis de eventos ao

conjunto vazio de transições e cadeias maximais, respectivamente. Para evocar a ideia formalmente, nós precisamos equipar as árvores 𝒯= ⟨𝑇, ≺⟩com um conjunto primitivo de conjuntos de transição TS tais que todo instante de tempo em 𝒯pertença a uma história permitida por algum conjunto das transições em TS. O peircianismo equivale ao caso onde TS = {∅}, enquanto o ockhamismo sai como resultado se TS = {𝐶∣𝐶linear maximal}. As correspondentes classes das estruturas são definíveis pelas fórmulas 𝜑↔2𝜑e 𝐹𝜑∨ 𝐹¬𝜑, respectivamente.

Note que a semântica de transição não é uma genuína semântica à maneira de Kripke, i.e., as fórmulas não são somente avaliadas em instantes de tempo, que formam os elemen- tos primitivos de uma árvore, e a linguagem contém operadores intensionais que não são interpretados na relação de precedência temporal entre instantes de tempo. Em vez disso, a semântica de transição faz uso de um segundo parâmetro definido de verdade, e os conjun- tos de transição empregados como esse segundo parâmetro são conjunto-teoreticamente bastante complexos133. Em Rumberg e Zanardo (2019) é mostrado que a complexidade conjunto-teorética pode ser evitada: com base em uma correspondência um-a-um entre con- juntos de transição e certas subestruturas de árvore, chamadas podas134, é fornecida uma classe de estruturas de Kripke definíveis em primeira-ordem com uma genuína semântica à maneira de Kripke que preserva a validade, o que, então, naturalmente leva a resultados de axiomatizabilidade.

12.5 Suplemento: Um sistema axiomático para CTL

Para obter uma axiomatização completa de CTL é suficiente substituir os axiomas da lógica temporal de tempo linear LTL por suas versões caminho-quantificadas. Por exemplo, os axiomas que caracterizam os operadores temporais 𝐺e 𝑈como pontos fixados agora tornam-se:

• ∃𝐺𝜑↔(𝜑∧∃𝑋∃𝐺𝜑);

• ∀𝐺𝜑↔(𝜑∧∀𝑋∀𝐺𝜑);

• ∃(𝜑𝑈𝜓) ↔(𝜓∨(𝜑∧(𝜑∧∃𝑋∃(𝜑𝑈𝜓)));

133N.T.: “set-theoretically rather complex” 134N.T.: Originalmente “prunings”.

• ∀(𝜑𝑈𝜓) ↔(𝜓∨(𝜑∧∀𝑋∀(𝜑𝑈𝜓).

As regras de inferência são modus ponens e a regra de necessitação-∀𝐺: se ⊢𝜑, então ⊢∀𝐺𝜑.

12.6 Suplemento: Inter-definibilidade de Modalidades HS

• Nas semânticas estritas (i.e. as semânticas sem intervalos-ponto), as seis modalida- des ⟨𝐴⟩, ⟨𝐵⟩, ⟨𝐸⟩, ⟨𝐴⟩, ⟨𝐵⟩, ⟨𝐸⟩são suficientes para expressar todas as outras, como mostrado pelas seguintes equivalências:

⟨𝐿⟩𝜑≡⟨𝐴⟩⟨𝐴⟩𝜑, ⟨𝐿⟩𝜑≡⟨𝐴⟩⟨𝐴⟩𝜑, ⟨𝐷⟩𝜑≡⟨𝐵⟩⟨𝐸⟩𝜑, ⟨𝐷⟩𝜑≡⟨𝐵⟩⟨𝐸⟩𝜑, ⟨𝑂⟩𝜑≡⟨𝐸⟩⟨𝐵⟩𝜑, ⟨𝑂⟩𝜑≡⟨𝐵⟩⟨𝐸⟩𝜑.

• Nas semânticas não-estritas, as quatro modalidades ⟨𝐵⟩, ⟨𝐸⟩, ⟨𝐵⟩, ⟨𝐸⟩são sufici- entes para expressar todas as outras, como mostrado pelas seguintes equivalências:

⟨𝐴⟩𝜑≡([𝐸]⊥∧(𝜑∨⟨𝐵⟩𝜑)) ∨⟨𝐸⟩([𝐸]⊥∧(𝜑∨⟨𝐵⟩𝜑)),

⟨𝐴⟩𝜑≡([𝐵]⊥∧(𝜑∨⟨𝐸⟩𝜑)) ∨⟨𝐵⟩([𝐵]⊥∧(𝜑∨⟨𝐸⟩𝜑)),

⟨𝐿⟩𝜑≡⟨𝐴⟩(⟨𝐸⟩⊤∧⟨𝐴⟩𝜑),

⟨𝐿⟩𝜑≡⟨𝐴⟩(⟨𝐵⟩⊤∧⟨𝐴⟩𝜑),

⟨𝐷⟩𝜑≡⟨𝐵⟩⟨𝐸⟩𝜑,

⟨𝑂⟩𝜑≡⟨𝐸⟩(⟨𝐸⟩⊤∧⟨𝐵⟩𝜑),

⟨𝑂⟩𝜑≡⟨𝐵⟩(⟨𝐵⟩⊤∧⟨𝐸⟩𝜑).

E também a constante modal 𝜋é definível em termos de ⟨𝐵⟩e ⟨𝐸⟩, respectivamente, como [𝐵]⊥e [𝐸]⊥.

12.7 Suplemento: Estruturas e Linguagens Relacionais de Primeira-ordem

Uma estrutura relacional de primeira-ordem consiste de:

• Um conjunto não-vazio de objetos 𝐷, chamado domínio (de discurso);

• Objetos ou indivíduos designados em 𝐷denotados por constantes;

• Relações designadas em 𝐷denotadas por predicados;

Focamos aqui em estrutura puramente relacionais. Isso é, não consideramos estruturas com funções designadas.

Aqui estão alguns exemplos de estruturas relacionais de primeira-ordem:

• a estrutura numérica 𝒩sobre o conjunto dos números naturais N com as relações = e <, e os objetos designados 0.

• a estrutura ℋsobre o conjunto de todos os humanos com as relações unárias (i.e. propriedades) homem e mulher, relações binárias de pai de, filho de, e ama a, e indivíduos designados Adam, Eve, Joe, Mia, etc.

O vocabulário de uma linguagem de primeira-ordem relacional ℒcompreende:

• Símbolos não-lógicos:

– constantes: 𝑎, 𝑏, 𝑐, …

– predicados (de aridades especificadas): 𝑄, 𝑅, …

• Variáveis individuais: 𝑥, 𝑦, 𝑧, …

• Símbolos lógicos:

– conectivos veri-funcionais: 𝑥, 𝑦, 𝑧, …

– igualdade: =

– quantificadores: ∀, ∃

– símbolos auxiliares: (, )

Os termos em ℒsão símbolos constantes e variáveis individuais. As Fórmulas atômicas em ℒsão da forma 𝑅(𝜏1, … , 𝜏𝑛), onde 𝜏1, … , 𝜏𝑛são termos em ℒe 𝑅é um símbolo de predicado 𝑛-ário em ℒ. Em particular, 𝜏1 = 𝜏2 é uma fórmula atômica. O conjunto das fórmulas de ℒpodem ser recursivamente definidas como se segue:

𝜑∶= 𝑅(𝜏1, … , 𝜏𝑛) | 𝜏1 = 𝜏2 | ⊥| ¬𝜑| (𝜑∧𝜑) | ∀𝑥𝜑,

onde 𝑅(𝜏1, … , 𝜏𝑛) e 𝜏1 = 𝜏2 são fórmulas atômicas. Os conectivos veri-funcionais ∨, →, 𝑒↔são definíveis em termos de ¬ e /𝑤𝑒𝑑𝑔𝑒como de costume. Além disso, ∃𝑥𝜑∶= ¬∀𝑥¬𝜑. Distinguimos entre ocorrências livres e associadas135 de variáveis em fórmulas (dependendo se a variável ocorre no escopo de um quantificador ou não). Fór- mulas fechadas, i.e. fórmulas que não contém qualquer ocorrência livre de variáveis, são chamadas sentenças. Para mais pano-de-fundo136 sobre lógica de primeira-ordem, ver e.g. Fitting e Mendelsohn (1998).

12.8 Suplemento: Sistema Axiomático FOTL (CD) para o FOTL Minimal com Semântica de Domínio Constante

O sistema axiomático fornecido aqui é uma adaptação de sistemas axiomáticos seme- lhantes que podem ser encontrados em Rescher e Urquhart (1971, Capítulo XX) e McArthur (1976, Capítulo 4).

I. Esquemas de axioma:

1. Todos os axiomas da lógica proposicional minimal K𝑡 2. Instanciação Universal (Eliminação-∀): ∀𝑥𝜑(𝑥) →𝜑(𝜏), para qualquer termo 𝜏livre para substituir por 𝑥em 𝜑

3. Reflexividade da igualdade: ∀𝑥(𝑥= 𝑥)

4. Extensionalidade: ∀𝑥∀𝑦(𝑥= 𝑦→(𝜑[𝑥/𝑧] →𝜑[𝑦/𝑧]))

5. Necessidade futura da não-igualdade: ∀𝑥∀𝑦(𝑥≠𝑦→𝐺(𝑥≠𝑦))

II. Regras de inferência (onde ⊢CD denota derivabilidade em FOTL(CD)):

1. Modus Ponens: Se ⊢CD 𝜑→𝜓e ⊢𝐶𝐷, então ⊢CD 𝜓

2. Necessitação-G: Se ⊢𝐶𝐷𝜑, então ⊢𝐶𝐷𝐺𝜑

135N.T.: “free and bound occurrences”. 136N.T.: “background”.

3. Necessitação-H: Se ⊢𝐶𝐷𝜑, então ⊢𝐶𝐷𝐻𝜑

4. Generalização Universal (Introdução-∀): Se ⊢𝐶𝐷𝜓→𝜑(𝑥), então ⊢𝐶𝐷𝜓→∀𝑥𝜑, onde 𝑥não ocorre livre em 𝜓

III. Alguns teoremas importantes:

1. Simetria da igualdade: ⊢CD ∀𝑥∀𝑦(𝑥= 𝑦→𝑦= 𝑥) Derivada da Extensionalidade, aplicada a 𝜑∶= (𝑧= 𝑥)

2. Necessidade futura da igualdade: ⊢CD ∀𝑥∀𝑦(𝑥= 𝑦→𝐺(𝑥= 𝑦)) Derivada da Extensionalidade, aplicada a 𝜑∶= 𝐺(𝑥= 𝑧)

3. Necessidade passada da igualdade: ⊢CD ∀𝑥∀𝑦(𝑥= 𝑦→𝐻(𝑥= 𝑦)) Igualmente derivada

4. Necessidade passada da não-igualdade: ∀𝑥∀𝑦(𝑥≠𝑦→𝐻(𝑥≠𝑦)) Derivada da necessidade futura da igualdade

5. Transitividade da igualdade: ⊢CD ∀𝑥∀𝑦∀𝑧(𝑥= 𝑦∧𝑦= 𝑧→𝑥= 𝑧)

6. A fórmula Conversa de Barcan Futura CBF𝐺: ⊢CD 𝐺∀𝑥𝜑(𝑥) →∀𝑥𝐺𝜑(𝑥) Prova:

(a) ⊢CD ∀𝑥𝜑(𝑥) →𝜑(𝑥) (Instanciação Universal) (b) ⊢CD 𝐺∀𝑥𝜑(𝑥) →𝐺𝜑(𝑥) (de (a) por NEC𝐺, K𝐺, MP)

(c) ⊢CD 𝐺∀𝑥𝜑(𝑥) →∀𝑥𝐺𝜑(𝑥) (de (b) por Generalização Univ.)

7. A fórmula Conversa de Barcan Pretérita CBF𝐻: ⊢CD ∀𝑥𝐻𝜑(𝑥) →𝐻∀𝑥𝜑(𝑥) Derivada por substituição de 𝐺por 𝐻na prova acima

8. ⊢CD 𝑃∀𝑥𝜑(𝑥) →∀𝑥𝑃𝜑(𝑥) Derivada por substituição de 𝐺por 𝑃na prova acima e aplicando contraposi- ção.

9. A fórmula de Barcan Futura BF𝐺: ⊢CD ∀𝑥𝐺𝜑(𝑥) →𝐺∀𝑥𝜑(𝑥) Esquema de prova:

(a) ⊢CD 𝑃𝐺𝜑(𝑥) →𝜑(𝑥) (Instância de uma validade TL)

(b) ⊢CD ∀𝑥𝑃𝐺𝜑(𝑥) →𝑃𝐺𝜑(𝑥) (Instanciação Universal)

(c) ⊢CD ∀𝑥𝑃𝐺𝜑(𝑥) →𝜑(𝑥) (De (a) e (b) por lógica prop.) (d) ⊢CD 𝑃∀𝑥𝐺𝜑(𝑥) →∀𝑥𝑃𝐺𝜑(𝑥) (Instância do Teorema 8 acima) (e) ⊢CD 𝑃∀𝑥𝐺𝜑(𝑥) →𝜑(𝑥) (De (c) e (d) por lógica proposicional)

(f) ⊢CD 𝑃∀𝑥𝐺𝜑(𝑥) →∀𝑥𝜑(𝑥) (De (e) por Instanciação Universal) (g) ⊢CD 𝐺𝑃∀𝑥𝐺𝜑(𝑥) →𝐺∀𝑥𝜑(𝑥) (De (f) por NEC𝐺, K𝐺, MP) (h) ⊢CD ∀𝑥𝐺𝜑(𝑥) →𝐺𝑃∀𝑥𝐺𝜑(𝑥) (Instância de uma validade de TL)

(i) ⊢CD ∀𝑥𝐺𝜑(𝑥) →𝐺∀𝑥𝜑(𝑥) (De (g) e (h) por lógica prop.).

10. A fórmula de Barcan pretérita BF𝐻: ⊢CD ∀𝑥𝐻𝜑(𝑥) →𝐻∀𝑥𝜑(𝑥) Derivada por substituição de 𝑃e 𝐺por 𝐹e 𝐻na prova acima.

12.9 Suplemento: Sistema Axiomático FOTL (VD) para FOTL Minimal com Semântica de Domínio Variante

O sistema axiomático abaixo é uma adaptação de sistemas axiomáticos semelhantes que podem ser encontrado em Rescher e Urquhart (1971, Capítulo XX) e McArthur (1976, Capítulo 4).

I. Esquemas de axioma:

1. Todos os axiomas da lógica temporal proposicional minimal K𝑡 2. Instanciação Universal restringida (Eliminação-∀): ∀𝑦(∀𝑥𝜑(𝑥) →𝜑[𝑦/𝑥]), para qualquer 𝑦livre para substituir por 𝑥em 𝜑

3. Generalização Vazia: ∀𝑥𝜑↔𝜑, se 𝑥não ocorre livre em 𝜙

4. Distributividade-∀: ∀𝑥(𝜑→𝜓) →(∀𝑥𝜑→∀𝑥𝜓)

5. Permutação-∀: ∀𝑥∀𝑦𝜑→∀𝑦∀𝑥𝜑

6. Reflexividade da igualdade: ∀𝑥(𝑥= 𝑥)

7. Extensionalidade: ∀𝑥∀𝑦(𝑥= 𝑦→(𝜑[𝑥/𝑧] →𝜑[𝑦/𝑧]))

8. Necessidade da não-igualdade: ∀𝑥∀𝑦(𝑥≠𝑦→𝐴(𝑥≠𝑦)) (Lembre-se de que 𝐴𝜑= 𝐻𝜑∧𝜑∧𝐺𝜑.)

II. Regras de Inferência (onde ⊢VD denota derivabilidade em FOTL(VD)):

1. Modus Ponens: Se ⊢VD 𝜑→𝜓e ⊢VD 𝜑, então ⊢VD 𝜓

2. Necessitação-𝐺: Se ⊢VD 𝜑, então ⊢VD 𝐺𝜑

3. Necessitação-𝐻: Se ⊢VD 𝜑, então ⊢VD 𝐻𝜑

12.10 Suplemento: Os axiomas para o FOTL minimal com E: a Versão de Lógica Livre

Aqui abandonamos as regras clássicas para os quantificadores e, em vez delas, adota- mos as regras da Lógica Livre, que é uma lógica que permite termos que não se referem a qualquer entidade existente (cf. o verbete sobre lógica livre). A aplicação da regra de Instan- ciação Universal é restringida ao predicado 𝐸para ‘existência no instante de tempo atual’ e a regra da Generalização Universal é modificada em conformidade:

• Instanciação Universal (Eliminação-∀): ⊢∀𝑥𝜑(𝑥) →(𝐸(𝑦) →𝜑[𝑦/𝑥]), onde 𝑦não ocorre livre em 𝜑

• Generalização Universal (Introdução-∀): ⊢𝜓→(𝐸(𝑥) →𝜑(𝑥)), onde 𝑥não ocorre livre em 𝜓

Assim, fórmulas como ∃𝑥𝐺(𝑥= 𝜏), 𝐺∃𝑥(𝑥= 𝜏), e ∀𝑦𝐺∃𝑥𝐺(𝑥= 𝑦) não são mais deriváveis.

Referências Bibliográficas

J.F. Allen. Maintaining knowledge about temporal intervals. Communications of the ACM, 26

(11):832–843, 1983. J.F. Allen. Towards a general theory of action and time. Artificial Intelligence, 23:123–154,

1984. J.F. Allen and G. Ferguson. Actions and events in interval temporal logic. Journal of Logic

and Computation, 4(5):531–579, 1994. J.F. Allen and P. Hayes. Moments and points in an interval-based temporal logic. Computa-

tional Intelligence, 5(4):225–238, 1989.

R. Alur and T. Henzinger. Logics and models of real-time: A survey. In Real-Time: Theory in

Practice, volume 600 of Lecture Notes in Computer Science, pages 74–106, Berlin, 1992. Springer. R. Alur and T. Henzinger. Real-time logics: Complexity and expressiveness. Information and

Computation, 104:35–77, 1993. R. Alur and T. Henzinger. A really temporal logic. Journal of the ACM, 41:181–204, 1994. R. Alur, T. Henzinger, and O. Kupferman. Alternating-time temporal logic. Journal of the

ACM, 49(5):672–713, 2002. H. Andréka, V. Goranko, S. Mikulas, I. Németi, and I. Sain. Effective first-order temporal

logics of programs. In Bolc and Szalas (1995), page 51–129. H. Andréka, J. Madarász, and I. Németi. Logic of space-time and relativity theory. In M. Aiello,

J. van Benthem, and I. Pratt-Hartmann, editors, Handbook of Spatial Logics, page 607– 711. Springer, Dordrecht, 2007. C. Areces and B. ten Cate. Hybrid logics. In Handbook of Modal Logics Blackburn et al.

(2006), page 821–868. Aristotle. II - On interpretation. <https://archive.org/stream/AristotleOrganon/> AristotleOrganoncollectedWorks. A. Artale and E. Franconi. A survey of temporal extensions of description logics. Annals of

Mathematics and Artificial Intelligence, 30:171–210, 2000. F. Baader and C. Lutz. Description logic. In Handbook of Modal Logics Blackburn et al.

(2006), page 757–819. C. Baier and J.P. Katoen. Principles of Model Checking. MIT Press, Cambridge, Massachu-

setts, 2008. P. Balbiani, V. Goranko, and G. Sciavicco. Two-sorted point-interval temporal logics. In

Proceedings of the 7th International Workshop on Methods for Modalities, volume 278 of Electronic Notes in Theoretical Computer Science, page 31–45, 2011. N. Belnap. Branching space-time. Synthese, 92(3):385–434, 1992. N. Belnap and M. Green. Indeterminism and the thin red line. Philosophical Perspectives, 8:

365–388, 1994. N. Belnap and T. Muller. Cifol: Case-intensional first order logic (i): Toward a theory of sorts.

Journal of Philosophical Logic, 43(2–3):393–437, 2014a. N. Belnap and T. Muller. Bh-cifol: Case-intensional first order logic (ii): Branching histories.

Journal of Philosophical Logic, 43(5):835–866, 2014b.

N. Belnap and M. Perloff. Seeing to it that: A canonical form for agentives. Theoria, 54:

175–199, 1988. N. Belnap and M. Perloff. Seeing to it that: A canonical form for agentives. In H. E. Kyberg

et al., editor, Real-Time: Theory in Practice, page 167–190. Kluwer, Dordrecht, 1990. N. Belnap, M. Perloff, and M. Xu. Facing the Future: Agents and Choices in Our Indeterminist

World. Oxford University Press, Oxford, 2001. P. Blackburn and M. Tzakova. Hybrid languages and temporal logic. Logic Journal of the

IGPL, 7:27–54, 1999. P. Blackburn, J. van Benthem, and F. Wolter. Handbook of Modal Logics. Elsevier, Amster-

dam, 2006. P. Blackburn, P. Hasle, and P. Øhrstrøm, editors. Logic and Philosophy of Time: Further

Themes from Prior, volume 2. Aalborg University Press, Aalborg, 2019. L. Bolc and A. Szalas, editors. Time and Logic: A Computational Approach. UCL Press,

London, 1995. S. Boyd. Defending history: Temporal reasoning in genesis 2:7–3:8. Answers Research

Journal, 7:215–237, 2014. D. Bresolin, V. Goranko, A. Montanari, and G. Sciavicco. Propositional interval neighborhood

logics: Expressiveness, decidability, and undecidable extensions. Annals of Pure and Applied Logic, 161(3):289–304, 2009. D. Bresolin, D. Della Monica, V. Goranko, A. Montanari, and G. Sciavicco. Metric propositional

neighborhood logics on natural numbers. Software and Systems Modeling, 12(2):245–264, 2013. J. Broersen. Deontic epistemic Stit logic distinguishing modes of mens rea. Journal of Applied

Logic, 9:137–152, 2011. M. Brown and V. Goranko. An extended branching-time ockhamist temporal logic. Journal of

Logic, Language and Information, 8(2):143–166, 1999. R. Bull. An approach to tense logic. Theoria, 36:282–300, 1970. J. Burgess. The unreal future. Theoria, 44(3):157–179, 1978. J. Burgess. Logic and time. Journal of Symbolic Logic, 44:566–582, 1979. J. Burgess. Decidability for branching time. Studia Logica, 39:203–218, 1980. J. Burgess. Axioms for tense logic i: ‘since’ and ‘until’. Notre Dame Journal of Formal Logic,

23:367–374, 1982a. J. Burgess. Axioms for tense logic ii: Time periods. Notre Dame Journal of Formal Logic, 23:

375–383, 1982b. J. Burgess. Basic tense logic. In D.M. Gabbay and F. Guenthner, editors, Handbook of

Philosophical Logic, volume 2, page 89–133. Reidel, Dordrecht, 1984. E. Börger, E. Grädel, and Y. Gurevich. The Classical Decision Problem. Springer, Berlin,

Heidelberg, 1997. R. Ciuni and A. Zanardo. Completeness of a branching-time logic with possible choices.

Studia Logica, 96:393–420, 2010. N. Cocchiarella. Philosophical perspectives on quantification in tense and modal logic. In

Gabbay and Guenthner (2002), page 235–276. F. Correia and F. Iacona, editors. Around the Tree: Semantic and Metaphysical Issues Con-

cerning Branching and the Open Future, volume 361 of Synthese Library. Springer, Dor- drecht, 2013. T. Dean and D.V. McDermott. Temporal data base management. Artificial Intelligence, 32:

1–55, 1987. D. Della Monica, V. Goranko, A. Montanari, and G. Sciavicco. Interval temporal logics: A

journey. Bulletin of the European Association for Theoretical Computer Science, 105:73– 99, 2011. S. Demri, V. Goranko, and M. Lange. Temporal Logics in Computer Science. Cambridge

University Press, Cambridge, 2016. D. Dowty. Word Meaning and Montague Grammar. Reidel, Dordrecht, 1979. H. Dyke. Time and tense. In Dyke and Bardon (2013), page 328–344. H. Dyke and A. Bardon, editors. A Companion to the Philosophy of Time. Blackwell Compa-

nions to Philosophy. Wiley-Blackwell, Oxford, 2013. E.A. Emerson. Temporal and modal logics. In J. van Leeuwen, editor, Handbook of Theo-

retical Computer Science, volume B of Formal Models and Semantics, page 995–1072. Elsevier, Amsterdam, 1990. E.A. Emerson and E.C. Clarke. Using branching time temporal logic to synthesise synchro-

nisation skeletons. Science of Computer Programming, 2:241–266, 1982. E.A. Emerson and J. Halpern. Decision procedures and expressiveness in the temporal logic

of branching time. Journal of Computer and Systems Science, 30:1–24, 1985. E.A. Emerson and A. Sistla. Deciding full branching time logic. Information and Control, 61:

175–201, 1984. J. Euzenat and A. Montanari. Time granularity. In Handbook of Temporal Reasoning in

Artificial Intelligence Fisher et al. (2005), page 59–118. W. Ewald. Intuitionistic tense and modal logic. Journal of Symbolic Logic, 51(1):166–179,

1986. Wolter F. and M. Zakharyaschev. Temporalizing description logics. In D.M. Gabbay and

M. de Rijke, editors, Frontiers of Combining Systems II, page 379–401. Wiley, New York, 2000. Wolter F. and M. Zakharyaschev. Axiomatizing the monodic fragment of first-order temporal

logic. Annals of Pure and Applied Logic, 118(1–2):133–145, 2002. R. Fagin, J. Halpern, Y. Moses, and M. Vardi. Reasoning about Knowledge. MIT Press,

Boston, 1995. M. Finger and D.M. Gabbay. Adding a temporal dimension to a logic system. Journal of

Logic, Language and Information, 1(3):203–233, 1992. M. Finger and D.M. Gabbay. Combining temporal logic systems. Notre Dame Journal of

Formal Logic, 37(2):204–232, 1996. M. Finger, D.M. Gabbay, and M. Reynolds. Advanced tense logic. In Gabbay and Guenthner

(2002), page 43–204. M. Fisher. Temporal representation and reasoning. In F. van Harmelen, V. Lifschitz, and

B. Porter, editors, Handbook of Knowledge Representation, page 513–550. Elsevier, Ams- terdam, 2008. M. Fisher. An Introduction to Practical Formal Methods Using Temporal Logic. Wiley, New

York, 2011. M. Fisher and M. Wooldridge. Temporal reasoning in agent-based systems. In Handbook of

Temporal Reasoning in Artificial Intelligence Fisher et al. (2005), page 469–495. M. Fisher, D.M. Gabbay, and L. Vila. Handbook of Temporal Reasoning in Artificial Intelli-

gence. Elsevier, Amsterdam, 2005. M. Fitting and R. Mendelsohn. First Order Modal Logic. Kluwer, Dordrecht, 1998. T. French. Decidability of quantified propositional branching time logics. In Advances in

AI, volume 2256 of Lecture Notes in Computer Science, page 165–176. Springer, Berlin, 2001. T. French and M. Reynolds. A sound and complete proof system for QPTL. In Balbiani et al.,

editor, Advances in Modal Logic, volume 4, page 127–148. College Publication, London, 2003. D. Gabbay, A. Kurucz, F. Wolter, and M. Zakharyaschev. Many-Dimensional Modal Logics:

Theory and Applications. Elsevier, Amsterdam, 2003. D.M. Gabbay and F. Guenthner, editors. Handbook of Philosophical Logic, volume 7. Kluwer,

Dordrecht, second edition, 2002. D.M. Gabbay, A. Pnueli, S. Shelah, and J. Stavi. On the temporal basis of fairness. In

Proceedings of the 7th ACM SIGPLAN-SIGACT Symposium on Principles of Programming Languages, page 163–173, 1980. D.M. Gabbay, I. Hodkinson, and M. Reynolds. Temporal Logic: Mathematical Foundations

and Computational Aspects, volume 1. Clarendon Press, Oxford, 1994. D.M. Gabbay, M. Reynolds, and M. Finger. Temporal Logic: Mathematical Foundations and

Computational Aspects, volume 2. Oxford University Press, Oxford, 2000. D. Gabelaia, R. Kontchakov, A. Kurucz, F. Wolter, and M. Zakharyaschev. Combining spa-

tial and temporal logics: Expressiveness vs. complexity. Journal of Artificial Intelligence Research, 23:167–243, 2005. A.P. Galton. The Logic of Aspect. Clarendon Press, Oxford, 1984. A.P. Galton. Temporal Logics and their Applications. Academic Press, London, 1987. A.P. Galton. A critical examination of allen’s theory of action and time. Artificial Intelligence,

42:159–188, 1990. A.P. Galton. Time and change for ai. In D.M. Gabbay, C.J. Hogger, and J.A. Robinson,

editors, Handbook of Logic in Artificial Intelligence and Logic Programming, volume 4, page 175–240. Clarendon Press, Oxford, 1995. A.P. Galton. Time and continuity in philosophy, mathematics, and artificial intelligence. Ko-

dikas/Code, 19(1–2):101–119, 1996. A.P. Galton. Temporal logic, 2008. J. Garson. Quantification in modal logic. In D.M. Gabbay and F. Guenthner, editors, Handbook

of Philosophical Logic, page 249–307. Reidel, Dordrecht, 1984. R. Goldblatt. Diodorean modality in minkowski spacetime. Studia Logica, 39:219–236, 1980.

Reprinted in Mathematics of Modality (CSLI Lecture Notes 43), Stanford: CSLI Publicati- ons, 1993. R. Goldblatt. Logics of Time and Computation. CSLI Lecture Notes 7. CSLI Publications,

Stanford, second edition, 1992. V. Goranko. Hierarchies of modal and temporal logics with reference pointers. Journal of

Logic, Language and Information, 5(1):1–24, 1996. V. Goranko and D. Shkatov. Tableau-based decision procedures for logics of strategic ability

in multi-agent systems. ACM Transactions of Computational Logic, 11(1):3–51, 2010. V. Goranko and G. van Drimmelen. Complete axiomatization and decidablity of the alternating-time temporal logic. Theoretical Computer Science, 353:93–117, 2006. V. Goranko, A. Montanari, and G. Sciavicco. Propositional interval neighborhood logics.

Journal of Universal Computer Science, 9(9):1137–1167, 2003. V. Goranko, A. Montanari, and G. Sciavicco. A road map of propositional interval temporal

logics and duration calculi. Journal of Applied Non-Classical Logics, 14(1-2):11–56, 2004. Special Issue on Interval Temporal Logics and Duration Calculi. R. Goré. Tableau methods for modal and temporal logics. In M. D’Agostino, D.M. Gab-

bay, R. Hahnle, and J. Posegga, editors, Handbook of Tableau Methods, page 297–396. Kluwer, Dordrecht, 1999. E. Grädel and M. Otto. On logics with two variables. Theoretical Computer Science, 224

(1–2):73–113, 1999. Y. Gurevich and S. Shelah. The decision problem for branching time logic. Journal of Symbolic

Logic, 50:668–681, 1985. J. Halpern and Y. Shoham. A propositional modal logic of time intervals. In Proceedings of

the 2nd IEEE Symposium on Logic in Computer Science, page 279–292, 1986. J. Halpern and Y. Shoham. A propositional modal logic of time intervals. Journal of the ACM,

38(4):935–962, 1991. J. Halpern and M. Vardi. The complexity of reasoning about knowledge and time i: Lower

bounds. Journal of Computer and System Sciences, 38(1):195–237, 1989. C.L. Hamblin. Instants and intervals. In J.T. Fraser, F. Haber, and G. Muller, editors, The

Study of Time, page 324–331. Springer, Berlin/Heidelberg, 1972. M.R. Hansen and C. Zhou. Duration calculus: Logical foundations. Formal Aspects of Com-

puting, 9:283–330, 1997. S. Hart and M. Sharir. Probabilistic propositional temporal logics. Information and Control,

70(2–3):97–155, 1986. P. Hasle, P. Blackburn, and P. Øhrstrøm, editors. Logic and Philosophy of Time: Themes

from Prior, volume 1. Aalborg University Press, Aalborg, 2017. I. Hodkinson and M. Reynolds. Temporal logic. In Handbook of Modal Logics Blackburn et al.

(2006), page 655–720. I. Hodkinson, F. Wolter, and M. Zakharyaschev. Decidable fragments of first-order temporal

logics. Annals of Pure and Applied Logic, 106(1–3):85–134, 2000.

I. Hodkinson, F. Wolter, and M. Zakharyaschev. Monodic fragments of first-order temporal

logics: 2000-2001 a.d. In Logic for Programming, Artificial Intelligence, and Reasoning, page 1–23. Springer, 2001. I. Hodkinson, F. Wolter, and M. Zakharyaschev. Decidable and undecidable fragments of

first-order branching temporal logics. In Proceedings of the 17th Annual IEEE Symposium on Logic in Computer Science, page 393–402. IEEE Computer Society Press, 2002. I.L. Humberstone. Interval semantics for tense logic: Some remarks. Journal of Philosophical

Logic, 8:171–196, 1979. R.D. Ingthorsson. McTaggart’s Paradox. Routledge, New York, 2016. N. Kamide and H. Wansing. Combining linear-time temporal logic with constructiveness and

paraconsistency. Journal of Applied Logic, 6:33–61, 2010. N. Kamide and H. Wansing. A paraconsistent linear-time temporal logic. Fundamenta Infor-

maticae, 106:1–23, 2011. J. Kamp. Tense Logic and the Theory of Linear Order. PhD thesis, University of California,

Los Angeles, 1968. J. Kamp. Formal properties of ‘now’. Theoria, 37:227–273, 1971. J. Kamp. Events, instants and temporal reference. In R. Bäuerle, U. Egli, and A. von Stechow,

editors, Semantics from Different Points of View, page 376–417. Springer, Berlin, 1979. Y. Kesten and A. Pnueli. Complete proof system for qptl. Journal of Logic and Computation,

12(5):701–745, 2002. R. Kontchakov, C. Lutz, F. Wolter, and M. Zakharyaschev. Temporalising tableaux. Studia

Logica, 76(1):91–134, 2004. R. Kontchakov, A. Kurucz, F. Wolter, and M. Zakharyaschev. Spatial logic + temporal logic

= ? In M. Aiello, J. van Benthem, and I. Pratt-Hartmann, editors, Handbook of Spatial Logics, page 497–564. Springer, Berlin, 2007. S. Konur. A survey on temporal logics for specifying and verifying real-time systems. Frontiers

of Computer Science, 7(3):370–403, 2013. R.A. Kowalski and M.J. Sergot. A logic-based calculus of events. New Generation Computing,

4:67–95, 1986. R. Koymans. Specifying real-time properties with metric temporal logic. Real-Time Systems,

2(4):55–299, 1990. F. Kröger and S. Merz. Temporal Logic and State Systems. EATCS Texts in Theoretical

Computer Science Series. Springer, Berlin, 2008.

S.T. Kuhn and P. Portner. Tense and time. In Gabbay and Guenthner (2002), page 277–346. P. Ladkin. The Logic of Time Representation. PhD thesis, University of California, Berkeley,

1987. L. Lamport. The temporal logic of actions. ACM Transactions on Programming Languages

and Systems, 16(3):872–923, 1994. S. Lindström and K. Segerberg. Modal logic and philosophy. In Handbook of Modal Logics

Blackburn et al. (2006), page 1149–1214. B. Linsky and E. Zalta. In defense of the simplest quantified modal logic. Philosophical

Perspectives, 8:431–458, 1994. E. Lorini. Temporal stit logic and its application to normative reasoning. Journal of Applied

Non-Classical Logics, 23(4):372–399, 2013. K. Lutz, F. Wolter, and M. Zakharyaschev. Temporal description logics: A survey. In Proce-

edings of TIME 2008, page 3–14, 2008. Ben-Ari M., A. Pnueli, and Z. Manna. The temporal logic of branching time. Acta Informatica,

20(3):207–226, 1983. J. Ma and B. Knight. Reified temporal logics: An overview. Artificial Intelligence Review, 15

(3):189–217, 2001. J. MacFarlane. Future contingents and relative truth. The Philosophical Quarterly, 53(212):

321–336, 2003. J. MacFarlane. Assessment Sensitivity: Relative Truth and Its Applications. Oxford University

Press, Oxford, 2014. I. Mani, J. Pustejovsky, and R. Gaizauskas. The Language of Time: A Reader. Oxford

University Press, Oxford, 2005. Z. Manna and A. Pnueli. The Temporal Logic of Reactive and Concurrent Systems, volume 1

of Specification. New York, Springer, 1992. M. Marx and M. Reynolds. Undecidability of compass logic. Journal of Logic and Computa-

tion, 9(6):897–914, 1999. R. McArthur. Tense logic, 1976. J. McCarthy and P.J. Hayes. Some philosophical problems from the standpoint of artificial

intelligence. In D. Michie and B. Meltzer, editors, Machine Intelligence 4, page 463–502. Edinburgh University Press, Edinburgh, 1969. D. McDermott. A temporal logic for reasoning about processes and plans. Cognitive Science,

6:101–155, 1982.

E.J. McTaggart. The unreality of time. Mind, 17(68):457–472, 1908. S. Merz. Decidability and incompleteness results for first-order temporal logics of linear time.

Journal of Applied Non-Classical Logic, 2(2):139–156, 1992. U. Meyer. The Nature of Time. Oxford University Press, Oxford, 2013. A. Montanari. Metric and Layered Temporal Logic for Time Granularity. PhD thesis, University

of Amsterdam, 1996. A. Montanari and A. Policriti. Decidability results for metric and layered temporal logics. Notre

Dame Journal Formal Logic, 37(2):260–282, 1996. S.L. Moss and H.J. Tiede. Applications of modal logic in linguistics. In Handbook of Modal

Logics Blackburn et al. (2006), page 1003–1076. B. Moszkowski. Reasoning about Digital Circuits. PhD thesis, Department of Computer

Science, Stanford University, 1983. Technical Report STAN-CS-83–970. T. Muller. Tense or temporal logic. In R. Pettigrew, editor, The Continuum Companion to

Philosophical Logic, page 324–350. Continuum, London, 2011. T. Muller. A generalized manifold topology for branching space-times. Philosophy of Science,

80:1089–1100, 2013. T. Muller. Nuel Belnap on Indeterminism and Free Action, volume 2 of Outstanding Contri-

butions to Logic. Springer, 2014. H. Nishimura. Is the semantics of branching structures adequate for non-metric ockhamist

tense logics? Journal of Philosophical Logic, 8:477–478, 1979. T. Ogihara. Tense and aspect in truth-conditional semantics. Lingua, 117:392–418, 2007. T. Ogihara. Tense. In C. Maienborn, K. von Heusinger, and P. Portner, editors, Semantics:

An International Handbook of Natural Language Meaning, page 1463–1484. de Gruyter, 2011. A.K. Pani and G.P. Bhattacharjee. Temporal representation and reasoning in artificial intelli-

gence: A review. Mathematical and Computer Modelling, 34:55–80, 2001. T. Parsons. Events in the Semantics of English: A Study in Subatomic Semantics. MIT Press,

Cambridge, 1990. B. Partee. Some structural analogies between tenses and pronouns in english. The Journal

of Philosophy, 70(18):601–609, 1973. S. Passy and T. Tinchev. Quantifiers in combinatory pdl: Completeness, definability, incom-

pleteness. In Fundamentals of Computation Theory FCT 85, volume 199 of Lecture Notes in Computer Science, page 512–519. Springer, Berlin, 1985.

J. Pinto and R. Reiter. Reasoning about time in the situation calculus. Annals of Mathematics

and Artificial Intelligence, 14(2–4):251–268, 1995. T. Placek. Branching for general relativists. In Nuel Belnap on Indeterminism and Free Action

Muller (2014), pages 191–221. T. Ploug and P. Øhrstrøm. Branching time, indeterminism, and tense logic: Unveiling the

prior-kripke letters. Synthese, 188(3):367–379, 2012. A. Pnueli. The temporal logic of programs. In Proceedings of the 18th IEEE Symposium on

Foundations of Computer Science, pages 44–67, 1977. A.N. Prior. Time and Modality. Oxford University Press, Oxford, 1957. A.N. Prior. Thank goodness that’s over. Philosophy, 34(128):12–17, 1959. A.N. Prior. Past, Present and Future. Oxford University Press, Oxford, 1967. A.N. Prior. Papers on Time and Tense. Oxford University Press, Oxford, 1968. A.N. Prior. Papers on Time and Tense. Oxford University Press, Oxford, 2003. new edition. H. Reichenbach. Elements of Symbolic Logic. Macmillan, New York, 1947. N. Rescher and A. Urquhart. Temporal Logic. Springer, Berlin, 1971. M. Reynolds. Axiomatizing U and S over integer time. In D.M. Gabbay and H.J. Ohlbach,

editors, Temporal Logic, volume 828 of Lecture Notes in Artificial Intelligence, page 117– 132, Berlin/Heidelberg, 1994. Springer. M. Reynolds. Axiomatising first-order temporal logic: Until and since over linear time. Studia

Logica, 57(2–3):279–302, 1996. M. Reynolds. An axiomatization of full computation tree logic. Journal of Symbolic Logic, 66:

1011–1057, 2001. M. Reynolds. Axioms for branching time. Journal of Logic and Computation, 12(4):679–697,

2002. M. Reynolds. An axiomatization of prior’s ockhamist logic of historical necessity. In Balbiani

et al., editor, Advances in Modal Logic, volume 4, page 355–370. College Publications, London, 2003. M. Reynolds. An axiomatization of PCTL*. Information and Computation, 201(1):72–119,

2005. M. Reynolds. A tableau for bundled CTL. Journal of Logic and Computation, 17(1):117–132,

2007. M. Reynolds. The complexity of temporal logic over the reals. Annals of Pure and Applied

Logic, 161(8):1063–1096, 2010.

M. Reynolds. A tableau-based decision procedure for CTL*. Formal Aspects of Computing,

23(6):739–779, 2011. M. Reynolds. A tableau for temporal logic over the reals. In Goré et al., editor, Advances in

Modal Logic, volume 10, page 439–458. College Publications, London, 2014. A. Rumberg. Transition semantics for branching time. Journal of Logic, Language and Infor-

mation, 25(1):77–108, 2016. A. Rumberg. Actuality and possibility in branching time: The roots of transition semantics. In

Blackburn et al. (2019), page 145–161. A. Rumberg and A. Zanardo. First-order definability of transition structures. Journal of Logic,

Language and Information, 28(3):459–488, 2019. P. Röper. Intervals and tenses. Journal of Philosophical Logic, 9:451–469, 1980. K. Segerberg. Modal logics with linear alternative relations. Theoria, 36:301–322, 1970. Y. Shoham. Temporal logic in ai: Semantical and ontological considerations. Artificial Intelli-

gence, 33:89–104, 1987. M. Steedman. Temporality. In J. van Benthem and A. ter Meulen, editors, Handbook of Logic

and Language, page 925–969. Elsevier, Amsterdam, 1997. C. Stirling. Modal and temporal logics. In Handbook of Logic in Computer Science, volume 2

of Computational Structures, page 477–563. Clarendon Press, Oxford, 1992. A. ter Meulen. Temporal reasoning in natural language. In Handbook of Temporal Reasoning

in Artificial Intelligence Fisher et al. (2005), page 559–585. R.H. Thomason. Indeterminist time and truth-value gaps. Theoria, 36(3):264–281, 1970. R.H. Thomason. Combinations of tense and modality. In D.M. Gabbay and F. Guenther,

editors, Handbook of Philosophical Logic, volume 2 of Extensions of Classical Logic, page 135–165. Reidel, Dordrecht, 1984. M. Tkaczyk and T. Jarmuzek. Jerzy los positional calculus and the origin of temporal logic.

Logic and Logical Philosophy, (28):259–276, 2019. S.L. Uckelman and J. Uckelman. Modal and temporal logics for abstract space-time structu-

res. Studies in History and Philosophy of Science, 38(3):673–681, 2007. Part B: Studies in History and Philosophy of Modern Physics. J. van Benthem. The Logic of Time. Kluwer Academic Publishers, Dordrecht, Boston, and

London, 1983. J. van Benthem. The Logic of Time. Kluwer Academic Publishers, Dordrecht, Boston, and

London, second edition, 1991.

M. van Lambalgen and F. Hamm. The Proper Treatment of Events. Blackwell, Malden, 2005. M. Vardi. Automata-theoretic techniques for temporal reasoning. In Handbook of Modal

Logics Blackburn et al. (2006), page 971–989. M. Vardi and P. Wolper. Reasoning about infinite computations. Information and Computation,

115:1–37, 1994. Y. Venema. Expressiveness and completeness of an interval tense logic. Notre Dame Journal

of Formal Logic, 31:529–547, 1990. Y. Venema. A modal logic for chopping intervals. Journal of Logic and Computation, 1(4):

453–476, 1991. Y. Venema. Completeness via completeness: Since and until. In M. de Rijke, editor, Dia-

monds and Defaults, page 279–286. Kluwer, Dordrecht, 1993. Y. Venema. Temporal logic. In L. Goble, editor, Blackwell Guide to Philosophical Logic.

Blackwell Publishers, Oxford, 2001. L. Vila. A survey on temporal reasoning in artificial intelligence. AI Communications, 7:4–28,

1994. L. Vila. Formal theories of time and temporal incidence. In Handbook of Temporal Reasoning

in Artificial Intelligence Fisher et al. (2005), page 1–24. P. Wolper. The tableau method for temporal logic: An overview. Logique et Analyse, 28

(110–111):119–136, 1985. S. Wölfl. Combinations of tense and modality for predicate logic. Journal of Philosophical

Logic, 28:371–398, 1999. M. Xu. On some U,S-tense logics. Journal of Philosophical Logic, 17:181–202, 1988. A. Zanardo. A finite axiomatization of the set of strongly valid ockhamist formulas. Journal of

Philosophical Logic, 14:447–468, 1985. A. Zanardo. Axiomatization of ‘peircean’ branching-time logic. Studia Logica, 49:183–195,

1990. A. Zanardo. A complete deductive system for since-until branching time logic. Journal of

Philosophical Logic, 20:131–148, 1991. A. Zanardo. Branching-time logic with quantification over branches: The point of view of

modal logic. Journal of Symbolic Logic, 61:1–39, 1996. A. Zanardo. Undivided and indistinguishable histories in branching-time logics. Journal of

Logic, Language and Information, 7(3):297–315, 1998. A. Zanardo. Indistinguishability, choices, and logics of agency. Studia Logica, 101(6):1215–

1236, 2013. A. Zanardo, B. Barcellan, and M. Reynolds. Axiomatization of ‘peircean’ branching-time logic.

Studia Logica, 49:183–195, 1990. A. Zanardo, B. Barcellan, and M. Reynolds. A complete deductive system for since-until

branching time logic. Journal of Philosophical Logic, 20:131–148, 1991. A. Zanardo, B. Barcellan, and M. Reynolds. Branching-time logic with quantification over

branches: The point of view of modal logic. Journal of Symbolic Logic, 61:1–39, 1996. A. Zanardo, B. Barcellan, and M. Reynolds. Undivided and indistinguishable histories in

branching-time logics. Journal of Logic, Language and Information, 7(3):297–315, 1998. A. Zanardo, B. Barcellan, and M. Reynolds. Non-definability of the class of complete bundled

trees. Logic Journal of the IGPL, 7(1):125–136, 1999. Special Issue on Temporal Logic. A. Zanardo, B. Barcellan, and M. Reynolds. Indistinguishability, choices, and logics of agency.

Studia Logica, 101(6):1215–1236, 2013. P. Øhrstrøm. In defense of the thin red line: A case for ockhamism. Humana Mente, 8:17–32,

2009. P. Øhrstrøm. A critical discussion of prior’s philosophical and tense-logical analysis of the

ideas of indeterminism and human freedom. Synthese, 196(1):69–85, 2019. P. Øhrstrøm and P. Hasle. Temporal Logic: From Ancient Ideas to Artificial Intelligence.

Kluwer Academic Publishers, Dordrecht, 1995. P. Øhrstrøm and P. Hasle. Modern temporal logic: The philosophical background. In Hand-

book of the History of Logic, volume 7, pages 447–498. 2006. P. Øhrstrøm and P. Hasle. The significance of the contributions of a.n. prior and jerzy Łoś in

the early history of modern temporal logic. In Blackburn et al. (2019), page 31–40.
