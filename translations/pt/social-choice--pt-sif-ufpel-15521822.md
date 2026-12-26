<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "pt-sif-ufpel-15521822__social-choice", "source_id": "pt-sif-ufpel", "lang": "pt", "slug": "social-choice", "sep_edition": "Winter 2013", "retrieved": "2026-12-22"} -->

# Christian List (LMU)

Teoria da Escolha Social*

Christian List (LMU)** Tradução: Mariana Kuhn de Oliveira (CEBRAP) Revisão: Thomas Hyeono Kang (ESPM/ FGV- São Paulo)

A teoria da escolha social é o estudo de processos e procedimentos de decisão coletiva. Não é uma teoria única, mas um conjunto de modelos e resultados que concernem a agregação de dados individuais (por exemplo, votos, preferências, julgamentos, bem-estar) em resultados coletivos (por exemplo, decisões coletivas, preferências, julgamentos, bem-estar). As questões centrais são: como pode um grupo de indivíduos escolher um resultado vencedor (por exemplo, política pública, candidatura eleitoral) a partir de um dado conjunto de opções? Quais são as propriedades de diferentes sistemas de votação? Quando um sistema de votação

* LIST, C. Social Choice Theory. In: ZALTA, E. N. (ed.). The Stanford Encyclopedia of Philosophy. Winter Edition. Stanford, CA: The Metaphysics Research Lab, 2013. Disponível em: <https://plato.stanford.edu/archives/win2013/entries/social-choice/>. Acesso em: 15 jan. 2022.

The following is the translation of the entry on Social Choice Theory de Christian List, in the Stanford Encyclopedia of Philosophy. The translation follows the version of the entry in the SEP’s archives at <https://plato.stanford.edu/archives/win2013/entries/social-choice/>. This translated version may differ from the current version of the entry, which may have been updated since the time of this translation. The current version is located at https:// plato.stanford.edu/entries/social-choice/ We’d like to thank the Editors of the Stanford Encyclopedia of Philosophy, mainly Prof. Dr. Edward Zalta, for granting permission to translate and to publish this entry.

** Agradeço aos editores, aos revisores, Franz Dietrich, Iain McLean e Michael Morreau pelos comentários.

é democrático? Como pode uma coletividade (por exemplo, eleitorado, legislatura, tribunais colegiados, painel de especialistas ou comitê) alcançar preferências ou julgamentos coletivos coerentes em alguns assuntos a partir das preferências ou julgamentos de seus membros individuais? Como podemos ordenar diferentes alternativas sociais em uma ordem de bem-estar social? Os teóricos da escolha social estudam essas questões não apenas olhando para exemplos, mas também desenvolvendo modelos gerais e provando teoremas.

Tendo como seus pioneiros, no século XVIII, Nicolas de Condorcet e Jean- Charles de Borda e, no século XIX, Charles Dodgson (também conhecido como Lewis Carrol), a teoria da escolha social decolou no século XX com os trabalhos de Kenneth Arrow, Amartya Sen e Duncan Black. Sua influência se estende pelos campos da economia, da ciência política, da filosofia, da matemática e, recentemente, da computação científica e da biologia. Além de contribuir para nossa compreensão dos procedimentos de decisão coletiva, a teoria da escolha social tem aplicação nas áreas de desenho institucional, economia do bem-estar e epistemologia social.

1 História da teoria da escolha social

1.1 Condorcet

Os dois estudiosos mais frequentemente associados ao desenvolvimento da teoria da escolha social são o francês Nicolas de Condorcet (1743–1794) e o americano Kenneth Arrow (nascido em 1921)24 . Condorcet foi um pensador liberal na era da Revolução Francesa que foi perseguido pelas autoridades revolucionárias por as ter criticado. Após um período se escondendo, ele acabou sendo preso, porém aparentemente não foi imediatamente identificado, e morreu na prisão (para mais detalhes sobre Condorcet, veja McLean e Hewitt, 1994). Em seu Ensaio sobre a Aplicação de Análise à Probabilidade da Decisões Majoritárias [Essai sur l'Application de l'Analyse] (1785), ele defendeu um sistema particular de votação, votação majoritária em pares, e apresentou suas duas ideias mais proeminentes. A primeira,

24 N.T.: Kenneth Arrow faleceu em 2017, após a última atualização da versão em língua inglesa desse artigo.

conhecida como o teorema do júri de Condorcet, afirma que se cada membro de um júri tem uma chance independente e igual melhor que o acaso, mas pior que a perfeição, de julgar corretamente se um réu é culpado (ou sobre alguma outra proposição factual), a maioria dos jurados tem a maior probabilidade de estar correta do que cada jurado individual, e a probabilidade de um julgamento majoritário correto se aproxima de 1 à medida que o tamanho do júri aumenta. Assim, sob certas condições, a regra da maioria é boa em “rastrear a verdade” (e.g., Grofman, Owen e Feld 1983; List e Goodin, 2001).

A segunda ideia de Condorcet, normalmente chamada de paradoxo de Condorcet, é a observação de que as preferências da maioria podem ser “irracionais” (especificamente, intransitivas) mesmo quando as preferências individuais são “racionais” (especificamente, transitivas). Suponha, por exemplo, que um terço de um grupo prefere alternativa x a y e y a z, e o último terço prefere z a x e x a y. Há maiorias (de dois terços) para x contra y, para y contra z e para z contra x: um “ciclo”, o que viola a transitividade. Além disso, nenhuma alternativa é uma vencedora de Condorcet, uma alternativa que ganhe de, ou ao menos empate com, cada uma das outras alternativas em competições majoritárias em pares.

Condorcet antecipou um tema chave na teoria da escolha social: a regra da maioria é ao mesmo tempo o método plausível de se realizar decisões coletivas e também sujeito a alguns problemas surpreendentes. Resolver ou contornar esses problemas continua sendo uma das preocupações centrais da teoria da escolha social.

1.2 Arrow e sua influência

Enquanto Condorcet investigou um método particular de votação (votação majoritária), Arrow, que ganhou o Prêmio Nobel em Economia em 1972, introduziu uma abordagem geral ao estudo da agregação de preferências, parcialmente inspirado por seu professor de lógica, Alfred Tarski (1901-1983), com quem ele havia aprendido teoria das relações enquanto era um estudante de graduação na City College of New York (SUPPES, 2005). Arrow considerou um grupo de métodos de agregação possíveis, os quais ele denominou funções de bem-estar social, e perguntou quais deles satisfaziam certos axiomas ou desideratos. Ele provou que, surpreendentemente, não existe método para agregação de preferências de dois ou mais indivíduos sobre três ou mais alternativas em preferências coletivas, onde este método satisfaz cinco axiomas aparentemente plausíveis discutidos abaixo.

Esse resultado, conhecido como teorema da impossibilidade de Arrow, provocou muito trabalho e muitos debates em teoria da escolha social e economia do bem-estar. William Riker (1920-1993), que inspirou a escola Rochester de ciência política, interpretou o teorema como prova matemática da impossibilidade de uma democracia populista (RIKER, 1982). Outros, mais proeminentemente Amartya Sen (nascido em 1933), que ganhou o Prêmio Nobel de 1998, buscaram mostrar que as preferências ordinais são insuficientes para fazer escolhas sociais satisfatórias. Comentadores também questionaram se os desideratos de Arrow para um método de agregação são tão inócuos quanto alegados ou se eles deveriam ser mais brandos.

As lições do teorema de Arrow dependem, em parte, de como interpretamos uma função social de bem-estar arroviana. O uso de preferências ordinais como “agregandos” pode ser mais facilmente justificado se interpretarmos a regra de agregação como um método de votação do que se a interpretarmos como um método de avaliação de bem-estar. Sen argumentou que, quando um planejador social busca ordenar diferentes alternativas sociais em uma ordem de bem-estar social (empregando, assim, alguma regra de agregação como um método de avaliação de bem-estar), pode ser justificável usar informações adicionais para além das preferências ordinais, como medidas de bem-estar interpessoalmente comparáveis (SEN, 1982).

O próprio Arrow afirmava que a comparação interpessoal de utilidades não possui significado e [...] que não há significado relevante para comparações de bem-estar na mensurabilidade de utilidade individual. (1951/1963, p. 9)

Esta visão foi influenciada pela economia neoclássica, associada a teóricos como Vilfredo Pareto (1848-1923), Lionel Robbins (1898-1984), John Hicks (1904- 1989), convencedor do Prêmio Nobel de Economia com Arrow, e Paul Samuelson (1915-2009), outro ganhador do Nobel. O teorema de Arrow demonstra as implicações drásticas dos pressupostos “ordinalistas” do pensamento neoclássico.

Hoje em dia, a maioria dos teóricos da escolha social superaram as interpretações negativas iniciais do teorema de Arrow e estão interessados nas compensações (trade-offs) envolvidas na descoberta de procedimentos de decisão satisfatórios. Sen promoveu esta interpretação “possibilista” da teoria da escolha social (por exemplo, em sua palestra na premiação do Nobel de 1998).

Nessa abordagem, o método axiomático de Arrow é talvez até mesmo mais influente do que o teorema da impossibilidade. Sobre o método axiomático, confira Thomson (2000). O tipo de resultado paradigmático em trabalho axiomático contemporâneo é o “teorema da caracterização”. Aqui o objetivo é identificar um

conjunto de condições plausíveis necessárias e suficientes que caracterizam de maneira única uma solução particular (ou classe de soluções) para um determinado tipo de problema de decisão coletiva. Um exemplo inicial é a caracterização de Kenneth May (1952) da regra da maioria, discutida abaixo.

1.3 Borda, Carroll, Black e outros

Condorcet e Arrow não são as únicas figuras fundantes da teoria da escolha social. Contemporâneo e compatriota de Condorcet, Jean-Charles de Borda (1733- 1799) defendeu um sistema de votação que é frequentemente visto como alternativa proeminente à votação majoritária. A contagem de Borda, formalmente definida posteriormente, evita o paradoxo de Condorcet, violando, entretanto, uma das condições de Arrow, a da independência de alternativas irrelevantes. Portanto, o debate entre Condorcet e Borda é um precursor de alguns debates modernos sobre como responder ao teorema de Arrow.

As origens desse debate precedem Condorcet e Borda. Na Idade Média, Ramon Llull (c. 1235-1315) propôs o método de agregação da votação majoritária em pares, enquanto Nicolas Cusanus (1401-1464) propôs uma variante da contagem de Borda (MCLEAN, 1990). Em 1672, o estadista e estudioso alemão Samuel von Pufendorf (1632-1694) comparou as regras de maioria simples, maioria qualificada e unanimidade e ofereceu uma análise da estrutura de preferências, que pode ser vista como precursora de descobertas posteriores, como é o caso do pico único, discutido abaixo. (GAERTNER, 2005).

No século XIX, o matemático e clérigo britânico Charles Dodgson (1832- 1898), mais conhecido como Lewis Carroll, redescobriu de forma independente muitas das ideias já apresentadas por Condorcet e Borda e também desenvolveu uma teoria da representação proporcional. Foi em grande parte graças ao economista escocês Duncan Black (1908-1991) que as ideias teóricas da escolha social de Condorcet, Borda e Dodgson ganharam atenção da comunidade moderna de pesquisadores (MCLEAN; MCMILLAN; MONROE, 1995). Black também realizou várias descobertas relacionadas à votação majoritária, algumas das quais são discutidas abaixo.

Na França, George-Théodule Guilbaud (1966) escreveu um artigo importante, em 1952, mas muitas vezes negligenciado, que revisita a teoria da votação de Condorcet sob uma perspectiva lógica e provoca o desenvolvimento de uma literatura

francesa sobre o efeito Condorcet, o problema lógico subjacente ao paradoxo de Condorcet, que apenas recentemente recebeu maior atenção na teoria da escolha social anglófona (Monjardet, 2005). Para outras contribuições sobre a história da teoria da escolha social, consulte McLean, McMillan e Monroe (1996); McLean e Urken (1995); McLean e Hewitt (1994) e uma edição especial da revista Social Choice and Welfare, editada por Salles (2005).

2. Três argumentos formais para a regra da maioria

Para introduzir formalmente a teoria da escolha social, ajuda se considerar um problema simples de decisão: uma escolha coletiva entre duas alternativas.

2.1 O conceito de uma regra de agregação

Seja N = {1, 2, …., n} um conjunto de indivíduos, onde n ≥ 2. Os indivíduos devem escolher entre duas alternativas (candidatos, políticas públicas etc.). Cada indivíduo i ∈ N deposita um voto, denotado vi, onde:

● vi = 1 representa um voto pela primeira alternativa, ● vi = -1 representa um voto pela segunda alternativa, ou opcionalmente ● vi = 0 representa uma abstenção (para simplificar, deixamos esta possibilidade de lado)

Uma combinação de votos dentre todos os indivíduos, <v1, v2, …, vn>, é chamada de perfil. Para qualquer perfil, o grupo busca chegar em uma decisão social v, onde:

● v= 1 representa uma decisão pela primeira alternativa, ● v= -1 representa uma decisão pela segunda alternativa, e ● v= 0 representa um empate.

Uma regra de agregação é uma função f que atribui a cada perfil <v1, v2, …, vn> (em um domínio de perfis admissíveis) uma decisão social v = f (v1, v2, …,

vn). Exemplos são:

Regra da maioria: Para cada perfil <v1, v2, …, vn>,

Ditadura: Para cada perfil <v1, v2, …, vn>,

f ( v1, v2, …, vn) = vi,

onde i ∈ N é um indivíduo antecedente fixo (o “ditador”).

Regra da maioria ponderada: Para cada perfil <v1, v2, …, vn>,

onde w1, w2, ... wn são números reais, interpretados como “pesos dos votos” de n indivíduos.

Dois pontos sobre o conceito de regra de agregação são dignos de nota. Primeiro, sob a definição padrão, uma regra de agregação é definida extensionalmente, não intensionalmente: é um mapeamento (relação funcional) entre dados individuais iniciais e resultados coletivos, não um conjunto de instruções explícitas (uma regra, no sentido da linguagem comum) que poderia ser estendido a dados fora do domínio formal da função. Em segundo lugar, uma regra de agregação é definida para um conjunto fixo de indivíduos N e um problema de decisão fixo, de modo que a regra da maioria em um grupo de dois indivíduos é um objeto matemático diferente da regra da maioria em um grupo de três.

Para ilustrar, as Tabelas 1 e 2 mostram a regra da maioria para esses dois tamanhos de grupo como objetos extensionais. As linhas de cada tabela correspondem aos diferentes perfis possíveis de votos; a coluna final exibe as decisões sociais

resultantes.

Tabela 1: Regra da maioria entre dois indivíduos

Tabela 2: Regra da maioria entre três indivíduos

A forma atual de representar uma regra de agregação nos auxilia a perceber quantas regras de agregação possíveis existem (vide LIST, 2011). Suponha que existam k perfis no domínio dos dados admissíveis (no presente exemplo, k = 2n, desde que cada um dos n indivíduos tenha duas escolhas, com abstenção não permitida). Suponha, ainda, que haja l decisões sociais possíveis para cada perfil (no exemplo, l = 3, permitindo empates). Então, existem lk regras possíveis de agregação: a tabela relevante tem k linhas e, em cada linha, há l maneiras possíveis de especificar o registro final (a decisão coletiva). Portanto, o número de regras de agregação possíveis cresce exponencialmente com o número de perfis admissíveis e o número de resultados de decisão possíveis.

Para selecionar uma regra de agregação não arbitrariamente dentre a classe numerosa de regras possíveis, algumas restrições são necessárias. Agora considero três argumentos formais para a regra da maioria.

2.2 Um argumento procedimental para a regra da maioria

O primeiro argumento envolve a imposição de alguns requisitos “procedimentais” sobre a relação entre votos individuais e decisões sociais e mostra que a regra da maioria é a única regra de agregação que os satisfaz. May (1952) introduziu quatro desses requisitos:

Domínio universal (irrestrito): o domínio de dados iniciais admissíveis da regra de agregação consiste em todos os perfis logicamente possíveis de votos <v1, v2, …, vn>, onde cada vi ∈ {−1,1}.

Anonimato: para quaisquer perfis admissíveis <v1, v2, …, vn> e <w1, w2,…, wn> que são permutações um do outro (ou seja, um pode ser obtido do outro reordenando as entradas), a decisão social é a mesma, ou seja, f (v1, v2, …, vn) = f (w1, w2,…, wn).

Neutralidade: para qualquer perfil admissível <v1, v2, …, vn>, se os votos para as duas alternativas forem invertidos, a decisão social também é invertida, ou seja, f(-v1, -v2, …, -vn) = -f(w1, w2,…, wn).

Responsividade positiva: para qualquer perfil admissível <v1, v2, …, vn>, se alguns eleitores mudarem seus votos a favor de uma alternativa (digamos a primeira) e todos os outros votos permanecerem iguais, a decisão social não muda na direção contrária; se a decisão social foi um empate antes da mudança, o empate é desfeito na direção da mudança, ou seja, se [wi > vi para alguns i e wj = vj para todos os outros j] e f (v1, v2, …, vn) = 0 ou 1, então f (w1, w2,…, wn) = 1.

O pressuposto do domínio universal requer que a regra de agregação lide com qualquer nível de “pluralismo” em seus dados iniciais; o do anonimato exige que a regra trate todos os eleitores igualmente; e o da neutralidade exige que ela trate todas as alternativas igualmente; e a responsividade positiva requer que a decisão social seja uma função positiva da forma como as pessoas votam. May (1952) provou o seguinte:

Teorema: uma regra de agregação satisfaz os requisitos de domínio universal, anonimato, neutralidade e responsividade positiva se e somente se for a regra da maioria.

Além de fornecer um argumento para a regra da maioria com base em quatro desideratos procedimentais plausíveis, o teorema nos auxilia a caracterizar outras regras de agregação em termos de quais desideratos eles violam. Ditaduras e regras de maioria ponderada com pesos individuais desiguais violam o anonimato. Regras assimétricas de supermaioria (sob as quais uma supermaioria dos votos, como dois terços ou três quartos, é necessária para uma decisão a favor de uma das alternativas, enquanto a outra alternativa é a escolha automática padrão) violam a neutralidade. Isso pode às vezes ser justificável, por exemplo, quando há uma presunção a favor de uma alternativa, como a presunção de inocência em uma decisão de júri. As regras da supermaioria simétrica (sob as quais nenhuma alternativa é escolhida, a menos que seja apoiada por uma maioria suficientemente grande) violam a responsividade positiva. Um exemplo mais rebuscado de uma regra de agregação que viola responsividade positiva é a regra da maioria inversa (na qual a alternativa rejeitada pela maioria vence).

2.3 Um argumento epistêmico para a regra da maioria

O teorema do júri de Condorcet fornece um argumento consequencialista para a regra da maioria. O argumento é “epistêmico”, na medida em que a regra de agregação é interpretada como um dispositivo de rastreamento da verdade (GROFMAN; OWEN; FELD, 1983; LIST; GOODIN, 2001).

Suponha que o objetivo seja julgar algum fato independente de procedimento ou estado do mundo, denominado X. Em uma decisão de júri, o réu é ou culpado (X = 1) ou inocente (X = −1). Em uma decisão de um painel de especialistas sobre a segurança de alguma tecnologia, a tecnologia pode ser ou segura (X = 1) ou insegura (X = −1). O voto de cada indivíduo expressa um julgamento sobre aquele fato ou estado, e a decisão social representa o julgamento coletivo. O objetivo é chegar a um julgamento coletivo factualmente correto. Qual regra de agregação tem melhor desempenho em “rastrear a verdade” depende da relação entre os votos

individuais e o fato ou estado do mundo relevante.

Condorcet assumiu que cada indivíduo é mais capaz de fazer um julgamento correto (a suposição de competência) quando comparado a um julgamento aleatório e que os julgamentos de diferentes indivíduos são estocasticamente independentes, dado o estado do mundo (o pressuposto da independência). Formalmente, sejam V1, V2, ..., Vn (em letras maiúsculas) as variáveis aleatórias que geram os votos individuais específicos v1, v2, ..., vn (em letras minúsculas), e seja V = f (V1, V2, ..., Vn) a variável aleatória resultante que representa a decisão social v = f (v1, v2, ..., vn) sob uma dada regra de agregação f, tal como a regra da maioria. Os pressupostos de Condorcet podem ser apresentados da seguinte forma:

Competência: para cada indivíduo i ∈ N e cada estado do mundo x ∈ {−1,1}, Pr (Vi = x | X = x) = p> 1/2, onde p é o mesmo entre indivíduos e estados.

Independência: os votos de diferentes indivíduos V1, V2, ..., Vn são independentes uns dos outros, condicionais a cada valor x ∈ {−1,1} de X.

Sob essas premissas, a votação majoritária é um bom rastreador da verdade:

Teorema (teorema do júri de Condorcet): para cada estado do mundo x ∈ {−1,1}, a probabilidade de uma decisão majoritária correta, Pr (V = x | X = x), é maior do que a probabilidade de um voto individual correto, Pr (Vi = x | X = x), e converge para 1, conforme o número de indivíduos n aumenta.25

A primeira conjunção (“é maior do que a probabilidade de um voto individual”) é a conclusão não assintótica, a segunda (“converge para 1”) é a conclusão assintótica. É possível ainda mostrar que, se os dois estados do mundo têm uma probabilidade anterior igual (i.e., Pr (X = 1) = Pr (X = −1) = 1/2), a regra da maioria

25 Quando n é par, a primeira parte do teorema só é válida para tamanhos de grupos n acima de um certo limite inferior (que depende de p), devido à possibilidade de empates majoritários. Quando n é ímpar, vale para qualquer n> 1.

é a mais confiável de todas as regras de agregação, maximizando Pr (V = X) (como em BEN-YASHAR; NITZAN, 1997).

Embora o teorema do júri seja frequentemente invocado para estabelecer os méritos epistêmicos da democracia, seus pressupostos são altamente idealistas. O pressuposto de competência não é uma afirmação conceitual, mas empírica e depende do problema de decisão dado. Embora uma competência individual média (não necessariamente igual) acima de 1/2 possa ser suficiente para a conclusão de Condorcet (GROFMAN; OWEN; FELD, 1983; BOLAND, 1989; KANAZAWA, 1998),26 o teorema deixa de ser válido se as decisões dos indivíduos forem aleatórias (nem melhor nem pior do que cara ou coroa) ou se forem piores do que aleatórias (p <1/2). No último caso, a probabilidade de uma decisão majoritária correta é menor do que a probabilidade de cada indivíduo de apresentar um voto correto e converge para 0, conforme o tamanho do júri aumenta. A conclusão do teorema também pode ser enfraquecida em casos menos extremos (BEREND; PAROUSH, 1998), por exemplo quando a confiabilidade de cada indivíduo, embora acima de 1/2, é uma função exponencialmente decrescente que se aproxima de 1/2 com o aumento do tamanho do júri (LIST, 2003a).

De forma similar, a veracidade da suposição de independência depende do problema de decisão em questão. Embora a conclusão de Condorcet seja robusta à presença de algumas interdependências entre votos individuais, a estrutura dessas interdependências é importante (BOLAND, 1989; LADHA, 1992; ESTLUND, 1994; DIETRICH; LIST, 2004; BEREND; SAPIR, 2007; DIETRICH; SPIEKERMANN, 2013). Se todos os votos dos indivíduos estão perfeitamente correlacionados uns com os outros ou imitam um pequeno número de líderes de opinião, o julgamento coletivo não é mais confiável do que o julgamento entre um pequeno número de indivíduos independentes.

Redes bayesianas, conforme empregadas no trabalho de Pearl sobre causalidade (2000), têm sido empregadas para modelar os efeitos das dependências dos votantes no teorema do júri e para distinguir entre variantes mais fortes e mais

26 Se diferentes indivíduos têm diferentes níveis conhecidos de confiabilidade, a votação por maioria ponderada supera a votação por maioria simples na maximização da probabilidade de uma decisão correta, com o peso do voto de cada indivíduo proporcional a log (p / (1 − p)), onde p é a confiabilidade do indivíduo conforme definida acima (SHAPLEY; GROFMAN, 1984; GROFMAN; OWEN; FELD, 1983; BEN-YASHAR; NITZAN, 1997).

fracas de independência condicional (DIETRICH; LIST, 2004; DIETRICH; SPIEKERMANN, 2013). Dietrich (2008) argumentou que os dois pressupostos de Condorcet nunca são simultaneamente justificados no sentido de que, mesmo quando ambos são verdadeiros, não se pode obter evidências em favor de ambos ao mesmo tempo.

Finalmente, a pesquisa em teoria dos jogos desafia uma suposição implícita do teorema do júri, qual seja a que os eleitores sempre revelarão seus julgamentos com veracidade. Mesmo se todos os eleitores preferirem um julgamento coletivo correto ao incorreto, eles ainda podem ter incentivos para representar mal seus julgamentos individuais. Isso pode acontecer quando, condicionado ao evento de ser fundamental para o resultado, um votante tem maior expectativa de alcançar um julgamento coletivo correto votando contra seu próprio julgamento privado do que em consonância com ele (AUSTIN-SMITH E BANKS, 1996; FEDDERSEN; PESENDORFER ,1998).

2.4 Um argumento utilitarista para a regra da maioria

Outro argumento consequencialista para o governo da maioria é utilitarista ao invés de epistêmico. Ele não requer a existência de um fato ou estado do mundo independentes que a decisão coletiva supostamente rastreia. Suponha que cada votante obtenha alguma utilidade da decisão coletiva, o que depende de a decisão corresponder ao seu voto (preferência): especificamente, cada votante obtém uma utilidade de 1 de uma correspondência entre seu voto e o resultado coletivo e uma utilidade de 0 de uma incompatibilidade27 . O teorema de Rae-Taylor afirma, assim, que se cada indivíduo tem uma probabilidade anterior igual de preferir cada uma das duas alternativas, a regra da maioria maximiza a utilidade esperada de cada indivíduo (vide, por exemplo, MUELLER, 2003).

De forma relacionada, a regra da maioria minimiza o número de votantes frustrados (definidos como votantes do lado perdedor) e maximiza a utilidade total entre os votantes. Brighouse e Fleurbaey (2010) generalizam esse resultado. Definamos o interesse do votante i na decisão, di, como a diferença de utilidade

27 Opcionalmente, pode-se estipular que a utilidade de um empate é 1/2.

entre seu resultado preferido e seu resultado diferido. O teorema de Rae-Taylor baseia-se em uma suposição implícita de interesses iguais, ou seja, di = 1 para cada i ∈ N. Brighouse e Fleurbaey mostram que quando os interesses podem variar entre os votantes, a utilidade total é maximizada não pela regra da maioria, mas por uma regra de maioria ponderada, em que o peso wi do voto de cada indivíduo i é proporcional a seu interesse di.

3. Agregação de preferências

No cerne da teoria da escolha social está a análise da agregação de preferências, compreendida como a agregação de ordenações de preferência de duas ou mais alternativas sociais de diversos indivíduos em uma única ordenação de preferência (ou escolha) coletiva sobre essas alternativas.

O modelo básico é o seguinte. Novamente, considere um conjunto N = {1, 2, ..., n} de indivíduos (n ≥ 2). Seja X = {x, y, z, ...} um conjunto de alternativas sociais, por exemplo, mundos possíveis, plataformas de políticas públicas, candidatos eleitorais ou alocações de bens. Cada indivíduo i ∈ N tem uma ordem de preferência Ri sobre essas alternativas: uma relação binária completa e transitiva de X.28 Para qualquer x, y ∈ X, xRiy significa que o indivíduo i prefere fracamente x a y. Escrevemos xPiy se xRiy e não yRix (“indivíduo i prefere estritamente x a y”), e xIiy se xRiy e yRix (“indivíduo i é indiferente entre x e y”).

Uma combinação de ordens de preferência entre os indivíduos, <R1, R2,…, Rn>, é chamada de perfil. Uma regra de agregação de preferência, F, é uma função que atribui a cada perfil <R1, R2,…, Rn> (em algum domínio de perfis admissíveis) uma relação de preferência social R = F (R1, R2,…, Rn) em X. Quando F é claro no contexto, simplesmente escrevemos R para a relação de preferência social correspondente a <R1, R2,…, Rn>.

Para qualquer x, y ∈ X, xRy significa que x é socialmente fracamente preferível a y. Também escrevemos xPy se xRy e não yRx (“x é estritamente socialmente preferível a y”), e xIy se xRy e yRx (“x e y estão socialmente empatados”). Por generalidade, o requisito de que R seja completo e transitivo não está embutido

28 Completude requer que, para qualquer x, y ∈ X, xRiy ou yRix, e transitividade requer que, para qualquer x, y, z ∈ X, se xRiy e yRiz, então xRiz.

na definição de uma regra de agregação de preferências.

O exemplo paradigmático de uma regra de agregação de preferências é a votação majoritária em pares, conforme discutido por Condorcet. Aqui, para qualquer perfil <R1, R2,…, Rn> e qualquer x, y ∈ X, xRy se e somente se pelo menos tantos indivíduos têm xRiy quanto têm yRix, formalmente | {i ∈ N: xRiy} | ≥ | {i ∈ N: yRix}|. Conforme visto, isso não garante preferências sociais transitivas.29

Quão frequentes são as preferências intransitivas da maioria? É possível mostrar que a proporção de perfis de preferência (entre todos os possíveis) que levam a preferências majoritárias cíclicas aumenta com o número de indivíduos (n) e o número de alternativas (|X|). Se todos os perfis de preferência possíveis são igualmente prováveis de ocorrer (o chamado cenário de “cultura imparcial”), então os ciclos majoritários devem ser prováveis em grandes eleitorados (GEHRLEIN, 1983). (O trabalho técnico ainda distingue entre “ciclos superiores” e ciclos abaixo de uma possível alternativa vencedora de Condorcet). No entanto, a probabilidade de ciclos pode ser significativamente menor sob certos desvios sistemáticos, mesmo pequenos, de uma cultura imparcial (LIST; GOODIN, 2001, apêndice 3; TSETLIN, REGENWETTER; GROFMAN, 2003; REGENWETTER et al., 2006).

3.1 Teorema de Arrow

Abstraindo da votação majoritária em pares, Arrow introduziu as seguintes condições em uma regra de agregação de preferência, F.

Domínio universal: o domínio de F é o conjunto de todos os perfis logicamente possíveis de ordenações de preferência individuais completas e transitivas.

Ordenação: para qualquer perfil <R1, R2,…, Rn> no domínio de F, a relação de preferência social R é completa e transitiva.

29 No exemplo clássico, existem três indivíduos com ordenações de preferência xP1yP1z, yP2zP2x e zP3xP3y relativamente a três alternativas x, y e z. As preferências majoritárias resultantes são cíclicas: temos xPy, yPz além de zPx.

Princípio fraco de Pareto: para qualquer perfil <R1, R2,…, Rn> no domínio de F, se para todo i ∈ N xPiy, então xPy.

Independência das alternativas irrelevantes: para quaisquer dois perfis <R1, R2,…, Rn> e <R*1, R*2,…, R*n> no domínio de F e qualquer x, y ∈ X, se para todos i ∈ N a ordenação de Ri entre x e y coincide com a ordenação de R*i entre x e y, então xRy se e somente se xR*y.

Não-ditadura: não existe um indivíduo i ∈ N tal que, para todos <R1, R2,…, Rn> no domínio de F e todo x, y ∈ X, xPiy implica xPy.

O domínio universal requer que a regra de agregação lide com qualquer nível de “pluralismo” em seus dados iniciais. A ordenação exige que ela produza preferências sociais “racionais”, evitando os ciclos de Condorcet. O princípio fraco de Pareto requer que, quando todos os indivíduos preferirem estritamente a alternativa x à alternativa y, também o faça a sociedade. A independência de alternativas irrelevantes requer que a preferência social entre quaisquer duas alternativas x e y dependa apenas das preferências individuais entre x e y, não das preferências dos indivíduos sobre outras alternativas. Não-ditadura exige que não haja “ditador”, alguém que sempre determina a preferência social, independentemente das preferências de outros indivíduos. (Note que a votação majoritária em pares satisfaz todas essas condições, exceto a ordenação).

Teorema (ARROW, 1951, 1963): se |X| > 2, não existe regra de agregação de preferência que satisfaça domínio universal, ordenação, princípio fraco de Pareto, independência de alternativas irrelevantes e não-ditadura.

É evidente que esse resultado é transportado para a agregação de outros tipos de ordenações, distintas das ordenações de preferência, como (i) ordenações de crença sobre várias hipóteses (crenças ordinais), (ii) diversos critérios que um

único tomador de decisão pode usar para, tudo o mais considerado, gerar uma ordenação de várias opções de decisão e (iii) ordenações de valor conflitantes a serem reconciliadas.

Exemplos de outros problemas de agregação aos quais o teorema de Arrow tem sido aplicado incluem: problemas de agregação intrapessoal (por exemplo/ e.g. MAY, 1954; HURLEY, 1985), agregação de restrições na teoria de otimalidade na área de linguística (por exemplo/ e.g. HARBOR; LIST, 2000), teoria da escolha (por exemplo/ e.g. OKASHA, 2011; MORREAU, no prelo), amalgamação de evidências (por exemplo/ e.g. STEGENGA, 2013) e a agregação de múltiplas ordens de similaridade em uma ordem de similaridade “com tudo considerado” (por exemplo/ e.g. MORREAU, 2010; KROEDEL; HUBER, 2013). Em cada caso, a plausibilidade do teorema de Arrow depende da plausibilidade específica ao caso do arcabouço ordinalista de Arrow e das condições do teorema.

Geralmente, se considerarmos o arcabouço de Arrow apropriado e suas condições indispensáveis, o teorema de Arrow cria um sério desafio. Para evitá-lo, devemos relaxar pelo menos uma das cinco condições ou desistir da restrição dos dados iniciais da regra de agregação para ordenações e defender o uso de dados iniciais mais ricos, conforme discutido na Seção 4.

3.2 Regras de agregação de preferências não ditatoriais

3.2.1 Relaxando o domínio universal

Uma maneira de evitar o teorema de Arrow é relaxar o domínio universal. Se for requerido à regra de agregação aceitar como dados iniciais apenas perfis de preferência que satisfaçam certas condições de “coesão”, então regras de agregação como votação majoritária em pares produzirão preferências sociais completas e transitivas. A condição de coesão mais conhecida é chamada pico único (BLACK, 1948).

Um perfil <R1, R2,…, Rn> possui pico único se as alternativas puderem ser alinhadas da “esquerda” para a “direita” (por exemplo, em alguma dimensão cognitiva ou ideológica), tal que cada indivíduo tenha uma posição de maior preferência nesse alinhamento com preferência decrescente conforme as alternativas ficam mais distantes (em qualquer direção) da posição de maior preferência. Formalmente,

isso requer a existência de uma ordem linear Ω em X de modo que, para cada trio de alternativas x, y, z ∈ X, se y estiver entre x e z em Ω, não é o caso de xRiy e zRix (isso exclui uma cava entre x e z, em y). O pico único é plausível em alguns contextos democráticos. Se as alternativas em X são diferentes taxas de tributos, por exemplo, cada indivíduo pode ter uma taxa de maior preferência (que será menor para um indivíduo libertário do que para um socialista) e ter menor preferência por outras taxas à medida que se distanciam mais do ideal.

Black (1948) provou que, se o domínio da regra de agregação é restrito ao conjunto de todos os perfis de ordenações de preferência individuais que satisfazem a condição de pico único, os ciclos de maioria não podem ocorrer, e a alternativa de maior preferência do indivíduo mediano em relação ao alinhamento esquerda-direita é uma vencedora de Condorcet (assumindo que n é ímpar). Assim, a votação majoritária em pares satisfaz as demais condições de Arrow.

Outras condições de restrição de domínio com implicações semelhantes incluem a de cava-única, uma imagem geométrica de espelho do pico único (INADA, 1964), separabilidade em dois grupos (ibid.) e a ausência do quadrado latino (WARD, 1965), sendo as duas últimas condições combinatórias mais complexas (para uma revisão, ver Gaertner, 2001). Sen (1966) mostrou que todas essas condições implicam uma condição mais fraca, restrição de valor por trios. Essa condição requer que, para cada trio de alternativas x, y, z ∈ X, exista uma alternativa em {x, y, z} e uma ordenação r ∈ {1, 2, 3} tal que nenhum indivíduo a ordene no r-ésimo lugar entre x, y e z. Por exemplo, todos os indivíduos podem concordar que y não é a última (r = 3) entre x, y e z. A restrição de valor por trios é suficiente para preferências transitivas majoritárias (para uma demonstração simples do teorema de Sen, consulte Elsholtz e List, 2005).

Tem havido muita discussão sobre se, e sob que condições, as preferências do mundo real caem em tal domínio restrito. Foi sugerido, por exemplo, que a deliberação em grupo pode induzir preferências de pico único, ao direcionar os participantes a se concentrarem em uma dimensão cognitiva ou ideológica compartilhada (MILLER, 1992; KNIGHT; JOHNSON, 1994; DRYZEK; LIST, 2003). Evidência experimental de pesquisas de opinião deliberativas é consistente com essa hipótese (LIST, LUSKIN, FISHKIN, MCLEAN, 2013), embora sejam necessárias mais pesquisas empíricas.

3.2.2 Relaxando a ordem

Espera-se normalmente que regras de agregação de preferência produzam ordenações como resultados de suas aplicações, mas às vezes pode-se exigir apenas ordenações parciais ou relações binárias não totalmente transitivas. Uma regra de agregação que produz preferências sociais transitivas mas frequentemente incompletas, é o procedimento de dominância de Pareto: aqui, para qualquer perfil <R1, R2, ..., Rn> e qualquer x, y ∈ X, xRy se e somente se, para todo i ∈ N, xPiy. Uma regra de agregação que produz preferências sociais completas mas frequentemente intransitivas é o procedimento de extensão de Pareto: aqui, para qualquer perfil <R1, R2, ..., Rn> e qualquer x, y ∈ X, xRy se e somente se não for o caso que, para todo i ∈ N, yPix. Ambas as regras têm espírito de unanimidade, dando a cada indivíduo poder de veto contra a presença de uma preferência social fraca por x a y ou contra sua ausência.

Gibbard (1969) provou que, mesmo se substituirmos o requisito de transitividade pelo que ele chamou de quase transitividade, as possibilidades de agregação resultantes ainda são muito limitadas. Chamemos uma relação de preferência R de quase transitiva se a relação estrita induzida P for transitiva (enquanto a relação de indiferença I não precisa ser transitiva). Chamemos uma regra de agregação de oligárquica se houver um subconjunto M ⊆ N (os “oligarcas”) tal que (i) se, para todo i ∈ M, xPiy, então xPy, e (ii) se, para algum i ∈ M, xPiy e, então, xRy. O procedimento de extensão de Pareto é um exemplo de regra de agregação oligárquica com M = N. Em uma oligarquia, os oligarcas são decisivos em conjunto e têm poder individual de veto. Gibbard provou o seguinte:

Teorema (GIBBARD, 1969): se |X| > 2, não há regra de agregação de preferência que satisfaça domínio universal, quase transitividade e completude das preferências sociais, o princípio fraco de Pareto, independência de alternativas irrelevantes e não- oligarquia.

3.2.3 Relaxando o princípio fraco de Pareto

O princípio fraco de Pareto é difícil de abandonar. Um caso em que podemos abdicar dele é o da unanimidade espúria, em que uma preferência unânime por x

relativamente a y é baseada em razões mutuamente inconsistentes (MONGIN, 1997; GILBOA, SAMET; SCHMEIDLER, 2004). Dois homens podem preferir lutar um duelo (alternativa x) a não lutar (alternativa y), porque ambos superestimam suas chances de vitória. Pode não haver atribuição de probabilidade mutuamente aceitável sobre os resultados possíveis do duelo (ou seja, quem venceria) que poderia “racionalizar” a preferência unânime de x em detrimento de y. Nesse caso, a preferência unânime é um indicador ruim de preferência social. Este exemplo, entretanto, depende do fato de que as alternativas de lutar e não lutar não são resultados totalmente especificados, mas perspectivas incertas. Pode-se afirmar que o princípio fraco de Pareto é mais plausível em casos sem incerteza.

Uma regra de agregação que se torna possível quando o princípio fraco de Pareto é abandonado é um procedimento imposto, em que, para qualquer perfil <R1, R2, ..., Rn>, a relação de preferência social R é uma ordenação Rimposta previamente fixada (“imposta”) das alternativas. Embora completamente não- responsiva às preferências individuais, essa regra de agregação satisfaz o restante das condições de Arrow.

Sen (1970a) ofereceu outra crítica ao princípio fraco de Pareto, mostrando que ele entra em conflito com um princípio “liberal”. Aqui, interpretamos a regra de agregação como um método que um planejador social pode usar para ordenar as alternativas sociais em uma ordem de bem-estar social. Suponha que cada indivíduo na sociedade detenha alguns direitos básicos, no sentido de que sua preferência às vezes é socialmente decisiva (ou seja, não pode ser anulada pelas preferências dos outros). Tanto Lewd quanto Prude, por exemplo, devem individualmente decidir sobre se lerão um livro específico, O Amante de Lady Chatterley30 .

Liberalismo mínimo: existem ao menos dois indivíduos distintos i, j ∈ N que são cada um decisivos em pelo menos um par de alternativas; ou seja, há pelo menos um par de alternativas x, y ∈ X tal que, para cada perfil <R1, R2, ..., Rn>, xPiy implica xPy e yPix implica yPx, e ao menos um par de alternativas x*, y* ∈ X

30 N.T.: Sen baseia-se aqui em um livro que causou, em meados do século passado, polêmicas por conter cenas eróticas. Os nomes dos personagens, no exemplo, “Prude” e “Lewd”, remetem a uma possível disputa nesse contexto, significando, em inglês, “Pudico” e “Lascivo”.

tal que, para cada perfil <R1, R2, ..., Rn>, x*Pjy* implica x*Py* e y*Pjx* implica y*Px*.

Sen pede que imaginemos que Lewd possui maior preferência que Prude leia o livro (alternativa x), prefere em segundo lugar ler o livro sozinho (alternativa y) e o que ele menos prefere é que nenhum dos dois leia o livro (z). Prude tem como maior preferência que nenhum dos dois leia o livro (z), prefere em segundo lugar que ele mesmo leia o livro (x) e tem como menor preferência que Lewd leia o livro (y). Assumindo que Lewd é decisivo sobre o par y e z, a sociedade deve preferir y a z. Supondo que Prude é decisivo sobre o par x e z, a sociedade deve preferir z a x. Mas, dado que tanto Lewd quanto Prude preferem x a y, o princípio fraco de Pareto (aplicado a N = {Lewd, Prude}) implica que a sociedade deve preferir x a y. Portanto, estamos diante de um ciclo de preferência social. Sen chamou esse problema de “paradoxo liberal” e generalizou-o da seguinte maneira.

Teorema (SEN, 1970a): Não existe regra de agregação de preferências que satisfaça domínio universal, aciclicidade das preferências sociais, princípio fraco de Pareto e liberalismo mínimo.

O resultado sugere que, se desejarmos respeitar os direitos individuais, às vezes teremos que sacrificar a eficiência paretiana. Uma conclusão alternativa é que o princípio de Pareto fraco pode ser tornado compatível com o liberalismo mínimo apenas quando o domínio dos perfis de preferência admissíveis é adequadamente restrito, por exemplo, às preferências que são “tolerantes” ou não “intrusivas” (BLAU, 1975; CRAVEN, 1982; GIGLIOTTI, 1986; SEN, 1983). As preferências de Lewd e Prude no exemplo de Sen são “intrusivas”.

Vários autores contestaram a relevância do resultado de Sen, criticando, no entanto, a formalização de direitos por ele realizada (vide GAERTNER, PATTANAIK; SUZUMURA, 1992; DOWDING; VAN HEES, 2003).

3.2.4 Relaxando a independência de alternativas irrelevantes

Uma maneira comum de obter regras possíveis de agregação de preferências é renunciando à independência de alternativas irrelevantes. Quase todos os métodos

conhecidos de votação com três ou mais alternativas que envolvem alguma forma de votação preferencial (com os eleitores sendo solicitados a expressar ordens de preferência total ou parcial) violam essa condição.

Um exemplo padrão é a regra de pluralidade: aqui, para qualquer perfil <R1, R2, ..., Rn> e qualquer x, y ∈ X, xRy se e somente se | {i ∈ N: para todo z ≠ x, xPiz} | ≥ | {i ∈ N: para todo z ≠ y, yPiz} |. Informalmente, as alternativas são socialmente ordenadas de acordo com quantos indivíduos possuem maior preferência por cada uma delas. A regra da pluralidade evita o paradoxo de Condorcet, mas esbarra em outros problemas. Sobretudo, uma alternativa que a maioria não prefere a todas as outras alternativas pode vencer sob a regra da pluralidade: se 34% dos eleitores ordenam x acima de y acima de z, 33% ordenam y acima de z acima de x, e 33% ordenam z acima de y acima x, a regra da pluralidade ordena x acima de y e de z, enquanto a votação majoritária em pares ordenaria y acima de z acima de x (y é o vencedor de Condorcet). Ao desconsiderar as alternativas de ordenação inferior dos indivíduos, a regra da pluralidade também viola o princípio fraco de Pareto. No entanto, a regra da pluralidade pode ser plausível em “ambientes informativos restritos”, em que o procedimento de votação coleta informações apenas sobre as preferências maiores dos eleitores, não sobre suas ordenações completas de preferência. Aqui, a regra da pluralidade satisfaz variantes generalizadas das quatro condições de May apresentadas acima (GOODIN; LIST, 2006).

Um segundo exemplo de uma regra de agregação de preferência que viola a independência de alternativas irrelevantes é a contagem de Borda (vide SAARI, 1990). Aqui, para qualquer perfil <R1, R2, ..., Rn> e qualquer x, y ∈ X, xRy se e somente se Σi∈N | {z ∈ X : xRiz} | ≥ Σi∈N | {z ∈ X : yRiz} |. Informalmente, cada votante atribui uma pontuação a cada alternativa dependendo do lugar que ela ocupa em sua ordenação de preferências. A alternativa de maior preferência obtém uma pontuação k (onde k = | X |), a segunda alternativa de maior preferência uma pontuação de k – 1, a terceira alternativa de maior preferência uma pontuação de k – 2 e assim por diante. As alternativas são então socialmente ordenadas em termos das somas de suas pontuações entre os votantes: a alternativa com a maior soma total é a primeira, a alternativa com a segunda maior soma total a seguir, e assim por diante.

Para perceber como isso viola a independência de alternativas irrelevantes, considere os dois perfis de ordenações de preferência individuais sobre quatro alternativas (x, y, z, w) nas Tabelas 3 e 4.

Tabela 3: um perfil de ordens de preferência individuais.

Tabela 4: Um perfil ligeiramente modificado de ordens de preferência individuais

Na Tabela 3, as pontuações de Borda das quatro alternativas são:

● x: 9 * 3 + 6 * 4 = 51, ● y: 1*4 + 6*1 + 8*2 = 26, ● z: 1*2 + 6*3 + 8*4 = 52, ● w: 1*1 + 6*2 + 8*1 = 21,

resultando em uma preferência social por z a x, x a y, y a w. Na Tabela 4, as pontuações de Borda são:

● x: 7*4 + 8*3 = 52, ● y: 1*3 + 6*1 + 8*2 = 25, ● z: 1*1 + 6*3 + 8*4 = 51, ● w: 7*2 + 8*1 = 22,

resultando em uma preferência social por x a z a y a w. A única diferença entre os dois perfis está na ordem de preferência do Indivíduo 1 e, mesmo aqui, não há mudança na ordenação relativa de x e z. Apesar das preferências individuais idênticas entre x e z nas Tabelas 3 e 4, a preferência social entre x e z é invertida, uma violação da independência de alternativas irrelevantes.

Essas violações são comuns nas regras de votação do mundo real e tornam a agregação de preferências potencialmente vulnerável à votação estratégica e /

ou definição de agenda estratégica. Ilustro isso no caso da votação estratégica.

3.3 Teorema de Gibbard-Satterthwaite

Até o momento, discutimos regras de agregação de preferências, que mapeiam perfis de ordenações de preferência individuais para relações de preferência social. Agora consideraremos as regras de escolha social, cujo resultado, diferentemente, é uma ou várias alternativas vencedoras. Formalmente, uma regra de escolha social, f, é uma função que atribui a cada perfil <R1, R2, ..., Rn> (em algum domínio de perfis admissíveis) um conjunto de escolha social f (R1, R2, ..., Rn) ⊆ X . Uma regra de escolha social f pode ser derivada de uma regra de agregação de preferência F, ao definir f (R1, R2, ..., Rn) = {x ∈ X: para todo y ∈ X, xRy} onde R = F (R1, R2, ..., Rn); o inverso geralmente não é válido. Chamamos o conjunto de alternativas às vezes escolhidas de intervalo de f.31

O critério vencedor de Condorcet define uma regra de escolha social, onde, para cada perfil <R1, R2, ..., Rn>, f (R1, R2, ..., Rn) contém todas as alternativas em X que ganha ou pelo menos empata com todas as outras na votação majoritária em pares. Como mostra o paradoxo de Condorcet, isso pode produzir um conjunto de escolha vazio. Em contraste, a regra da pluralidade e a contagem de Borda induzem regras de escolha social que sempre produzem conjuntos de escolha não- vazios. Eles também satisfazem as seguintes condições básicas (a última para | X | ≥ 3):

Domínio universal: o domínio de f é o conjunto de todos os perfis logicamente possíveis de ordenações de preferência individuais completas e transitivas.

Não-ditadura: não existe um indivíduo i ∈ N tal que, para todo <R1, R2, ..., Rn > no domínio de f e todo x

31 Formalmente, {x ∈ X : x ∈ f (R1,R2,…,Rn) para algum <R1,R2,…,Rn> no domínio de f }.

no intervalo de f, yRix onde y ∈ f (R1, R2, ..., Rn).32

A restrição de intervalo: o intervalo de f contém pelo menos três alternativas distintas (e idealmente todas as alternativas em X).

Quando complementadas com um critério de desempate apropriado, as regras da pluralidade e de Borda podem ainda ser tornadas “determinadas”:

Determinação: a regra de escolha social f sempre produz uma alternativa vencedora única – um conjunto de escolha de um único elemento (então, escrevemos x = f (R1, R2, ..., Rn) para denotar a alternativa vencedora para o perfil <R1, R2, ..., Rn>).

Surpreendentemente, esta lista de condições está em conflito com o seguinte requisito adicional.

Resistência à estratégia: não existe um perfil <R1, R2, ..., Rn> no domínio de f onde f é manipulável por algum indivíduo i ∈ N, onde a manipulabilidade significa o seguinte: se i apresenta uma ordem falsa de preferência R’i (≠ Ri), o vencedor é uma alternativa y’ que i estritamente prefere (de acordo com Ri) à alternativa y que ganharia se i submetesse a ordem de preferência verdadeira Ri

33 .

Teorema (GIBBARD, 1973; SATTERTHWAITE, 1975): não existe regra de escolha social que satisfaça domínio universal, não-ditadura, restrição de intervalo, determinação e resistência à estratégia.

32 Para os presentes propósitos, pode-se estipular que a última cláusula (para todo x no intervalo de f, yRix em que y ∈ f (R1, R2, ..., Rn)) é violada se f (R1, R2, ..., Rn) é vazio. 33 Formalmente, y’Piy, em que y’ = f (R1, ..., R’i, ..., Rn) e y = f (R1, ..., Ri, ..., Rn), assumindo que <R1, ..., R’i, ..., Rn> está no domínio de f. A definição pressupõe que os conjuntos de escolha social para os perfis <R1, ..., Ri, ..., Rn> e <R1, ..., R’i, ..., Rn> sejam únicos.

Esse resultado gera questões importantes sobre as compensações (trade- offs) entre diferentes requisitos em uma regra de escolha social. Uma ditadura, que sempre escolhe a alternativa preferida do ditador, é trivialmente resistente à estratégia. O ditador obviamente não tem incentivos para votar estrategicamente, e ninguém mais o faz, já que o resultado depende apenas do ditador.

Para ver que a contagem de Borda não é resistente à estratégia, lembre- se do exemplo das Tabelas 3 e 4 acima. Se o Indivíduo 1 na Tabela 3 realmente enviar a ordenação de preferências yP1xP1zP1w, o vencedor de Borda será z, como vimos. Se o Indivíduo 1 apresentar falsamente a ordenação de preferência xP1yP1wP1z, como na Tabela 4, o vencedor de Borda é x. Porém o Indivíduo 1 prefere x a z de acordo com sua ordem verdadeira de preferências (na Tabela 3) e, portanto, ele ou ela tem um incentivo para votar estrategicamente.

Moulin (1980) mostrou que quando o domínio da regra de escolha social é restrito a perfis de preferência de pico único, a votação majoritária em pares e outros esquemas de “votação mediana” podem satisfazer o resto das condições do teorema de Gibbard-Satterthwaite. De forma similar, quando as decisões coletivas são restritas a escolhas binárias apenas, o que equivale a eliminar a condição de restrição de intervalo, a votação majoritária satisfaz o resto das condições. Outras possíveis rotas de fuga do teorema se abrem se a condição de determinação for abandonada. No caso limite em que todas as alternativas são sempre escolhidas, as outras condições são satisfeitas de forma vazia.

O requisito de ser resistente à estratégia também foi desafiado. Uma linha de argumento é que, mesmo quando existem incentivos estratégicos no sentido técnico do teorema de Gibbard-Satterthwaite, os indivíduos não necessariamente agirão sobre eles. Eles exigiriam informações detalhadas sobre as preferências dos outros e poder computacional suficiente para descobrir quais seriam as preferências ótimas estrategicamente modificadas. Nenhuma das demandas é geralmente atendida. Bartholdi, Tovey e Trick (1989) mostraram que, devido à complexidade computacional, algumas regras de escolha social são resistentes à manipulação estratégica: pode ser um problema NP-difícil para um eleitor ou eleitora determinar como votar estrategicamente. Nesse sentido, Harrison e McDaniel (2008) fornecem evidências experimentais sugerindo que a “regra de Kemeny”, uma extensão da votação majoritária em pares projetada para evitar ciclos de Condorcet, é “compatível com incentivos comportamentais”: isto é, a manipulação estratégica é computacionalmente difícil.

Dowding e van Hees (2008) argumentaram que nem todas as formas de votação estratégica são normativamente problemáticas. Eles distinguem entre formas “sinceras” e “não sinceras” de manipulação e argumentam que apenas a última forma, mas não a primeira, é normativamente problemática. A manipulação sincera ocorre quando um eleitor ou eleitora (i) vota em uma alternativa de compromisso cujas chances de vitória aumentam e (ii) genuinamente prefere essa alternativa de compromisso à alternativa que, de outra forma, venceria. Por exemplo, na eleição presidencial dos EUA de 2000, os apoiadores de Ralph Nader (um candidato de um terceiro partido com poucas chances de vitória) que votaram em Al Gore para aumentar suas chances de derrotar George W. Bush se envolveram em manipulação sincera conforme (i) e (ii). A regra da pluralidade é suscetível à manipulação sincera, mas invulnerável à manipulação insincera.

4. Agregação de bem-estar

Uma suposição implícita até agora tem sido que as preferências são ordinais e não interpessoalmente comparáveis: as ordenações de preferências não contêm informações sobre a força da preferência de cada indivíduo ou sobre como comparar as preferências de diferentes indivíduos entre si. Afirmações como “Indivíduo 1 prefere a alternativa x mais do que o Indivíduo 2 prefere a alternativa y” ou “Indivíduo 1 prefere uma mudança de x para y mais do que o Indivíduo 2 prefere uma mudança de x* para y*” são consideradas sem sentido.

Em contextos de votação, essa suposição pode ser plausível, mas em contextos de avaliação de bem-estar – quando um planejador social busca ordenar diferentes alternativas sociais em uma ordem de bem-estar social – o uso de uma base informacional mais rica pode ser justificado. Sen (1970b) generalizou o modelo de Arrow para incorporar essa base mais ampla.

Como antes, considere um conjunto N = {1, 2,…, n} de indivíduos (n ≥ 2) e um conjunto X = {x, y, z,…} de alternativas sociais. Agora, cada indivíduo i ∈ N tem uma função de bem-estar Wi sobre essas alternativas, a qual atribui um número real Wi(x) a cada alternativa x ∈ X interpretado como uma medida do bem-estar de i sob a alternativa x. Qualquer função de bem-estar em X induz uma ordenação em X, mas o inverso não é verdadeiro: as funções de bem-estar codificam mais informações. Uma combinação de funções de bem-estar entre os indivíduos, <W1, W2,…, Wn>, é chamada de perfil.

Um funcional de bem-estar social (FLBS), também denominado F, é uma função que atribui a cada perfil <W1, W2,…, Wn> (em algum domínio de perfis admissíveis) uma relação de preferência social R = F (W1, W2,…, Wn) em X, com a interpretação usual. Novamente, quando F é claro no contexto, escrevemos R para a relação de preferência social correspondente a <W1, W2,…, Wn>. O resultado de um FLBS é semelhante ao de uma regra de agregação de preferências (novamente, não incluímos a completude ou transitividade de R na definição34 ), mas os dados iniciais são mais ricos.

O que ganhamos com isso depende de quanto dessa base informacional mais rica nos permitimos usar para determinar as preferências da sociedade: tecnicamente, depende de nossa suposição sobre mensurabilidade e comparabilidade interpessoal de bem-estar.

4.1 Mensurabilidade e comparabilidade interpessoal de bem-estar

Ao atribuir números reais às alternativas, os perfis de bem-estar contêm muitas informações além dos perfis de ordenações em X que eles induzem. Em particular, muitas atribuições diferentes de números para alternativas podem dar origem às mesmas ordenações. Contudo, podemos não considerar todas essas informações significativas. Parte disso pode ser um artefato da representação numérica. Por exemplo, a diferença entre o perfil <W1, W2,…, Wn> e sua versão ampliada <10*W1, 10*W2,…, 10*Wn>, onde tudo é o mesmo em termos proporcionais, pode ser como a diferença entre as medidas de comprimento em centímetros e em polegadas. Os dois perfis podem ser vistos como representações alternativas de exatamente as mesmas informações, apenas em escalas diferentes.

Para expressar diferentes suposições sobre quais informações são verdadeiramente codificadas por um perfil de funções de bem-estar e quais informações não são (e devem, portanto, ser vistas, na melhor das hipóteses, como um artefato da representação numérica), é útil introduzir a noção de declarações significativas. Alguns exemplos de declarações sobre o bem-estar individual que são candidatas a declarações significativas são os seguintes (LIST, 2003b; ver

34 Sen, assim como Arrow em sua definição de funções de bem-estar social (enquanto opostas a funcionais), exigiu que R fosse uma ordenação por definição.

também BOSSERT; WEYMARK, 1996, seção 5):

Uma comparação de nível: o bem-estar do indivíduo i sob a alternativa x é pelo menos tão grande quanto o bem-estar do indivíduo j sob a alternativa y, formalmente Wi(x) ≥ Wj(y). (A comparação é intrapessoal se i = j, e interpessoal se i ≠ j.)

Uma comparação de unidade: a proporção de [ganho ou perda de bem-estar do indivíduo i se mudarmos da alternativa y1 para a alternativa x1] para [ganho ou perda de bem-estar do indivíduo j se mudarmos da alternativa y2 para a alternativa x2] é λ, onde λ é algum número real, formalmente (x1 – y1) / (x2 – y2) = λ. (Novamente, a comparação é intrapessoal se i = j, e interpessoal se i ≠ j.)

Uma comparação zero: o bem-estar do indivíduo i sob a alternativa x é maior que / igual a / menor que zero, formalmente sinal(Wi(x)) = λ, onde λ ∈ {−1, 0, 1} e sinal é uma função de valor real que mapeia estritamente números negativos para -1, zero para 0 e números estritamente positivos para +1.

A interpretação de Arrow, conforme mostrado, é que apenas as comparações no nível intrapessoal são significativas, enquanto todos os outros tipos de comparações não o são. Sen (1970b) formalizou várias suposições sobre mensurabilidade e comparabilidade interpessoal de bem-estar ao (i) definir uma relação de equivalência nos perfis de bem-estar que especifica quando dois perfis contam como “contendo as mesmas informações” e (ii) exigir quaisquer perfis na mesma classe de equivalência para gerar a mesma ordenação de preferência social. Dos três tipos de comparação introduzidos acima, as significativas são aquelas que são invariáveis em cada classe de equivalência. A suposição ordinalista de Arrow pode ser assim expressada:

Mensurabilidade ordinal sem comparabilidade interpessoal (OSC): Dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = φi(Wi), onde φi

é alguma transformação monotônica positiva, possivelmente diferente para diferentes indivíduos.

Assim, as funções de bem-estar individuais em qualquer perfil podem ser arbitrariamente transformadas de forma monotônica (“alongadas ou comprimidas”) sem perda de informação, descartando assim quaisquer comparações interpessoais ou mesmo comparações de unidades intrapessoais.

Se o bem-estar é cardinalmente mensurável, mas ainda interpessoalmente não comparável, temos:

Mensurabilidade cardinal sem comparabilidade interpessoal (CSC): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = aiWi + bi, onde ais e bis são números reais (com ai> 0), possivelmente diferentes para indivíduos diferentes.

Aqui, a função de bem-estar de cada indivíduo é única até as transformações afins positivas (“escalonamento e deslocamento”), mas ainda não há uma escala comum entre os indivíduos. Isso torna as comparações de nível e unidade intrapessoais significativas, mas exclui as comparações interpessoais e as comparações zero.

A comparabilidade de nível interpessoal é alcançada sob a seguinte variante enriquecida de mensurabilidade ordinal:

Mensurabilidade ordinal com comparabilidade de nível interpessoal (OCN): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = φi (W i), onde φ é a mesma transformação monotônica positiva para todos os indivíduos.

Aqui, um perfil de funções de bem-estar individual pode ser transformado arbitrariamente de forma monotônica (“alongado ou comprimido”) sem perda de informação, mas a mesma transformação deve ser usada para todos os indivíduos, tornando assim as comparações de nível interpessoal significativas.

A comparabilidade da unidade interpessoal é alcançada sob a seguinte variante enriquecida de mensurabilidade cardinal:

Mensurabilidade cardinal com comparabilidade de unidade interpessoal (CCU): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = aWi + bi, onde a é o mesmo número real para todos os indivíduos (a> 0) e os bis são números reais.

Aqui, as funções de bem-estar em cada perfil podem ser reescalonadas e deslocadas sem perda de informação, mas o mesmo múltiplo escalar (embora não necessariamente a mesma constante de deslocamento) deve ser usado para todos os indivíduos, tornando assim as comparações de unidades interpessoais significativas.

As comparações de zero, finalmente, tornam-se significativas sob a seguinte variante enriquecida de mensurabilidade ordinal (LIST, 2001):

Mensurabilidade ordinal com comparabilidade zero (OSC + 0): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = φi (W i), onde φi é alguma transformação monotônica positiva e com preservação de zero, possivelmente diferente para diferentes indivíduos. (Aqui a preservação de zero significa que φi(0) = 0.)

Isso permite o alongamento e a compressão arbitrários das funções de bem-estar individual sem perda de informações, desde que o nível de bem-estar de zero permaneça fixo, garantindo assim a comparabilidade zero.

Vários outros pressupostos de mensurabilidade e comparabilidade interpessoal foram discutidos na literatura. O seguinte garante a significância das comparações interpessoais de ambos os níveis e unidades:

Mensurabilidade cardinal com comparabilidade interpessoal total (CCT): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = aWi + b, onde a, b são os mesmos números reais para todos os indivíduos (a> 0).

Por último, as comparações intra e interpessoais de todos os três tipos (nível, unidade e zero) são significativas se aceitarmos o seguinte:

Mensurabilidade da razão da escala com comparabilidade interpessoal total (RCT): dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> contêm a mesma informação sempre que, para cada i ∈ N, W*i = aWi, onde a é o mesmo número real para todos os indivíduos (a> 0).

Qual pressuposto se justifica depende de como se interpreta o bem-estar. Se o bem-estar é uma utilidade hedônica, que pode ser experimentada apenas a partir de uma perspectiva de primeira pessoa, as comparações interpessoais são mais difíceis de justificar do que se o bem-estar é a satisfação objetiva de preferências ou desejos subjetivos (abordagem da satisfação do desejo) ou um bem objetivo ou estado (abordagem da lista de objetivos) (por exemplo HAUSMAN, 1995; LIST, 2003b). A abordagem da satisfação do desejo pode tornar as comparações interpessoais empiricamente significativas (ao relacionar os níveis máximos e mínimos interpessoalmente significativos de bem-estar para cada indivíduo com vistas a obtenção de suas alternativas mais e menos preferidas), mas às custas de enfrentar problemas de gostos caros ou de preferências adaptativas (HAUSMAN, 1995). Unidades de bem-estar baseadas em recursos, em funcionamentos ou em bens primários, por outro lado, podem permitir comparações interpessoais empiricamente significativas e menos moralmente problemáticas.

4.2 A possibilidade de agregação de bem-estar

Uma vez que introduzimos comparações interpessoais de níveis ou unidades de bem-estar, ou comparações zero, existem FLBSs possíveis que satisfazem os análogos às condições de Arrow, bem como desideratos mais fortes. Em um contexto de agregação de bem-estar, a impossibilidade de Arrow pode, portanto, ser atribuída a uma falta de comparabilidade interpessoal.

Conforme mencionado, um FLBS respeita uma determinada suposição sobre mensurabilidade e comparabilidade interpessoal se, para quaisquer dois

perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> que são considerados como contendo a mesma informação, temos F(W1, W2,…, Wn) = F(W*1, W*2,…, W*n). As condições e o teorema de Arrow podem ser reformulados da seguinte forma:

Domínio universal: o domínio de F é o conjunto de todos os perfis logicamente possíveis de funções de bem-estar individuais.

Ordenação: para qualquer perfil <W1, W2,…, Wn> no domínio de F, a relação de preferência social R é completa e transitiva.

Princípio fraco de Pareto: para qualquer perfil <W1, W2,…, Wn> no domínio de F, se para todo i ∈ N Wi(x) > Wi(y), então xPy.

Independência de alternativas irrelevantes: para quaisquer dois perfis <W1, W2,…, Wn> e <W*1, W*2,…, W*n> no domínio de F e qualquer x, y ∈ X, se para todo i ∈ N Wi(x) = W*i(x) e Wi(y) = W*i(y), então xRy se e somente se xR*y.

Não-ditadura: não existe um indivíduo i ∈ N tal que, para todos <W1, W2,…, Wn> no domínio de F e todos os x, y ∈ X, Wi(x)> Wi(y) implica xPy.

Teorema: sob OSC, ou CSC, como Sen (1970b) demonstrou, se |X| > 2, não existe nenhum FLBS que satisfaça domínio universal, ordenação, princípio fraco de Pareto, independência de alternativas irrelevantes e não-ditadura.

Crucialmente, entretanto, cada um dos OCN, CCU e OSC + 0 é suficiente para a existência de FLBSs que satisfaçam todas as outras condições:

Teorema (combinando vários resultados da literatura, conforme ilustrado abaixo): sob cada um dos OCN, CCU e OSC + 0, existem FLBSs que satisfazem

domínio universal, ordenação, princípio fraco de Pareto, independência de alternativas irrelevantes e não-ditadura (bem como condições mais fortes).

Alguns exemplos de tais FLBSs vêm da filosofia política e da economia do bem-estar. Um possível FLBS sob OCN é uma versão do princípio da diferença de Rawls (1971).

Maximin: para qualquer perfil <W1, W2,…, Wn> e qualquer x, y ∈ X, xRy se e somente se mini∈N(Wi(x)) ≥ mini∈N(Wi(y)).

Enquanto o maximin ordena as alternativas sociais em termos do nível de bem-estar do indivíduo em pior situação sozinho, sua extensão lexicográfica (leximin), que foi endossada pelo próprio Rawls, usa o nível de bem-estar do segundo indivíduo em pior situação como critério de desempate quando houver empate no nível do pior nível, o nível de bem-estar do terceiro indivíduo em pior situação como critério de desempate quando houver empate no segundo estágio, e assim por diante. (Importa observar, no entanto, que Rawls se concentrou em bens primários, em vez de bem-estar, como a unidade de análise relevante.) Isso satisfaz o princípio forte de Pareto (não apenas fraco), exigindo que se para todo i ∈ N Wi(x) ≥ Wi(y), então xRy, e, além disso, se para algum i ∈ N Wi(x) > Wi(y), então xPy.

Um exemplo de um possível FLBS sob o CCU é o utilitarismo clássico.

Utilitarismo: para qualquer perfil <W1, W2,…, Wn> e qualquer x, y ∈ X, xRy se e somente se W1(x) + W2(x) +… + Wn(x) ≥ W1(y) + W2(y) +… + Wn(y).

Finalmente, um exemplo de um possível FLBS sob OSC + 0 é uma variante de uma medida de pobreza frequentemente usada, embora bastante simplista.

Uma regra de contagem de pessoas: para qualquer perfil <W1, W2,…, Wn> e qualquer x, y ∈ X, xRy se e somente se | {i ∈ N : Wi(x) <0} | < | {i ∈ N : Wi(y) <0} | ou [| {i ∈ N : Wi(x) <0} | = | {i ∈ N : Wi(y) <0} | e xRjy], onde j ∈ N é algum indivíduo usado como critério de desempate previamente fixado.

Embora substancialmente menos convincentes do que as regras maximin ou utilitárias, as regras de contagem de pessoas exigem apenas comparabilidade zero do bem-estar (LIST, 2001).

Uma conclusão importante, portanto, é que o princípio da diferença de Rawls, o princípio utilitário clássico e até mesmo o método de contagem de pessoas para medição da pobreza podem ser vistos como soluções para o problema de agregação de Arrow que se tornam possíveis uma vez que transpomos o arcabouço de Arrow de preferências ordinais e interpessoalmente não-comparáveis.

Sob CCT, pode-se fornecer uma caracterização simultânea do maximin Rawlsiano e do utilitarismo (Deschamps e Gevers, 1978). Ela se utiliza de dois axiomas adicionais. Um, equidade mínima, requer “que uma pessoa que vai estar melhor de qualquer forma não precisa rigorosamente sempre fazer as coisas como deseja” (SEN, 1977, p. 1548), e outro, separabilidade, requer que dois perfis de bem-estar que coincidam para algum subconjunto M ⊆ N, enquanto todos em N \ M são indiferentes entre todas as alternativas em X, resultem na mesma ordenação social.

Teorema (DESCHAMPS; GEVERS, 1978): sob o CCT, qualquer FLBS que satisfaça domínio universal, ordenação, princípio forte de Pareto, independência de alternativas irrelevantes, anonimato (conforme o teorema de May), equidade mínima e separabilidade é ou leximin ou de tipo utilitário (o que significa que, exceto possivelmente quando há empates na soma total de bem-estar, ela coincide com a FLBS utilitária definida acima).

Finalmente, as informações adicionais disponíveis sob RCT tornam os FLBSs “prioritários” possíveis35 . Como os FLBSs utilitários, eles ordenam as alternativas sociais com base nas somas de bem-estar entre os indivíduos em N, mas em vez de somar o bem-estar diretamente, eles somam o bem-estar transformado de forma côncava, dando maior peso marginal aos níveis mais baixos de bem-estar.

35 Tecnicamente, isso requer uma restrição de domínio para perfis positivos de bem-estar.

Prioritarismo: para qualquer perfil <W1, W2,…, Wn> e qualquer x, y ∈ X, xRy se e somente se W1

r(x) + W2

r(y) +… + Wn r(y), onde 0 < r <1.

r (x) +… + Wn

r(x) ≥ W1

r(y) + W2

O prioritarismo requer RCT e não apenas CCT porque, dado seu desenho, a ordenação social prioritária para qualquer perfil de bem-estar não é invariável sob mudanças nos níveis de bem-estar (deslocamento).

4.3 Outros tópicos

A presente estrutura de agregação de bem-estar foi aplicada a várias outras áreas. Foi generalizado para problemas de escolha de população variável, de modo a formalizar a ética populacional na tradição de Parfit (1984). Aqui, devemos ordenar as alternativas sociais (p. ex., mundos possíveis) em que existem diferentes indivíduos. Assuma que N(x) denota o conjunto de indivíduos existentes sob a alternativa x. Por exemplo, o conjunto N(x) pode diferir do conjunto N(y), quando x e y são alternativas distintas (isso generaliza nossa suposição anterior de um conjunto fixo N). O caso da população variável levanta questões como se um mundo com número menor de indivíduos em melhor situação é melhor, igualmente bom ou pior do que um mundo com um número maior de indivíduos em situação pior. (O foco aqui está em questões axiológicas sobre a bondade relativa de tais mundos, não questões normativas sobre a correção ou torpeza em produzi-los).

Parfit (1984) e outros argumentaram que o utilitarismo clássico está sujeito à conclusão repugnante: um mundo com grande número de indivíduos cujos níveis de bem-estar estão pouco acima de zero poderia ter uma soma total de bem-estar maior e, portanto, contar como melhor do que um mundo com número menor de indivíduos muito abonados.

Blackorby, Donaldson e Bossert (2005) caracterizaram axiomaticamente diferentes métodos de agregação de bem-estar de população variável que evitam a conclusão repugnante e satisfazem alguns outros desideratos. Uma solução é a seguinte:

Utilitarismo de nível crítico: para qualquer perfil <W1, W2,…, Wn> e qualquer x, y ∈ X, xRy se e somente

se Σi∈N(x) [Wi(x) – c] ≥ Σi∈N(y) [Wi(y) – c], onde c ≥ 0 é algum “nível crítico” de bem-estar acima do qual a qualidade de vida conta como “decente / boa”.

O utilitarismo de nível crítico evita a conclusão repugnante quando o parâmetro c é definido de forma grande o suficiente. Ele requer uma mensurabilidade de bem-estar mais forte do que o utilitarismo clássico, uma vez que gera uma ordenação social R que geralmente não é invariante sob o reescalonamento das unidades de bem-estar ou mudanças nos níveis de bem-estar. Mesmo a estrutura rica da RCT forçaria o nível crítico c a ser zero, colapsando o utilitarismo de nível crítico no utilitarismo clássico e tornando-o vulnerável à conclusão repugnante novamente. Conforme Blackorby, Bossert e Donaldson (1999, p. 420) observam,

[A]lguns ambientes de informação que são eticamente adequados em ambientes de população fixa têm consequências eticamente pouco atraentes em ambientes de população variável.

Assim, no caso da população variável, um afastamento mais significativo da estrutura informacional limitada do modelo original de Arrow é necessário para evitar resultados impossíveis.

A abordagem FLBS foi generalizada para o caso em que cada indivíduo tem várias funções de bem-estar (por exemplo, um k-tuplo delas), capturando (i) múltiplas opiniões sobre o bem-estar de cada indivíduo (por exemploROBERTS, 1995; OOGHE; LAUWERS, 2005) ou (ii) múltiplas dimensões de bem-estar (por exemploLIST, 2004a). Nesse caso, nos deparamos não apenas com questões de mensurabilidade e comparabilidade interpessoal, mas também com questões de comparabilidade inter-opinião ou interdimensional. Para obter resultados de possibilidade convincentes, é necessária a comparabilidade entre os indivíduos e as dimensões/opiniões. Uma literatura relacionada aborda a medição da desigualdade multidimensional. Para uma revisão introdutória, consulte Weymark (2006).

Finalmente, na filosofia da biologia, as estruturas FLBS unidimensionais e multidimensionais foram usadas por Okasha (2009) e Bossert, Qi e Weymark (2013) para analisar a noção de aptidão de grupo, definida como uma função de indicadores de aptidão individual.

5. Agregação de julgamentos

Um ramo mais recente da teoria da escolha social é a teoria da agregação de julgamentos. Seu desenvolvimento é motivado pela observação de que votos, ordenações ou funções de bem-estar em relação a várias alternativas não são os únicos objetos que podemos desejar agregar de um nível individual a um nível coletivo. Muitos órgãos de tomada de decisão, como legislaturas, tribunais colegiados, painéis de especialistas e outros comitês, enfrentam um “agregando” mais complexo. Em particular, eles podem ter que agregar conjuntos individuais de julgamentos sobre proposições múltiplas e logicamente conectadas em conjuntos coletivos de julgamentos.

Um tribunal, para julgar se um réu é responsável por violação de contrato, deve analisar se o contrário era válido e se houve uma violação. Um painel de especialistas pode ter que julgar se as concentrações atmosféricas de gases do efeito estufa excederão um determinado limite em 2050, se há uma cadeia causal de maiores concentrações de gases do efeito estufa ao aumento da temperatura e se a temperatura aumentará. Legisladores podem ter de julgar se um fim específico é socialmente desejável, se uma política pública proposta é o melhor meio para atingir esse fim e se a política deve ser adotada.

Esses problemas não podem ser formalizados em modelos padrão de agregação de preferências, pois os objetos da agregação não são ordenações, mas conjuntos de julgamentos sobre proposições múltiplas. A teoria da agregação de julgamentos representa esses agregandos na lógica proposicional (ou outra lógica adequada). O campo foi inspirado pelo “paradoxo doutrinário” da teoria do direito, com o qual começamos.

5.1 O “paradoxo doutrinário” e o “dilema discursivo”

Kornhauser e Sager (1986) descreveram o seguinte problema. (Um problema estruturalmente semelhante foi descoberto por Vacca, 1921 e, como Elster, 2013 aponta, por Poisson, 1837). Um colegiado de três juízes em um tribunal deve fazer julgamentos sobre as seguintes proposições:

● p: o réu foi contratualmente obrigado a não fazer a ação X. ● q: o réu executou a ação X. ● r: o réu é responsável por quebrar o contrato.

De acordo com a doutrina jurídica, as premissas p e q são, em conjunto, necessárias e suficientes para a conclusão r. Suponha que os juízes individuais tenham as opiniões mostradas na Tabela 5.

Tabela 5: Um exemplo do “paradoxo doutrinário”

Embora cada juiz individual respeite a doutrina jurídica relevante, há uma maioria a favor de p, uma maioria a favor de q e, ainda assim, uma maioria contra r – em violação à doutrina jurídica. O tribunal enfrenta um dilema: ele pode tanto seguir os julgamentos da maioria nas premissas (p e q) e chegar a um veredicto “responsável” por inferência lógica (a abordagem questão por questão ou baseada em premissa); ou adotar o julgamento da maioria sobre a conclusão (r) e chegar a um veredicto “não responsável”, ignorando os julgamentos da maioria sobre as premissas (a abordagem caso a caso ou baseada em conclusões). O “paradoxo doutrinário” de Kornhauser e Sager consiste no fato de que essas duas abordagens podem levar a resultados opostos.

Podemos aprender outra lição com este exemplo. Em relação à doutrina jurídica, os julgamentos da maioria são logicamente inconsistentes. Expresso formalmente, o conjunto de proposições aceitas pela maioria, {p, q, não r}, é inconsistente em relação à restrição r se e somente se (p e q). Essa observação foi o ponto de partida da literatura mais recente, baseada em lógica formal, sobre agregação de julgamentos (começando com um modelo e resultado de impossibilidade em List e Pettit, de 2002).

A possibilidade de julgamentos por maioria inconsistentes não está ligada à presença de uma doutrina jurídica ou de outra restrição secundária explícita (conforme apontado por Pettit, em 2001, que chamou esse fenômeno de “dilema discursivo”). Suponha, por exemplo, que um painel de especialistas tenha que fazer julgamentos sobre três proposições (e suas negações):

● p: o CO2 atmosférico excederá 600ppm em 2050. ● se p então q: se o CO2 atmosférico exceder esse nível até 2050, haverá um aumento de temperatura de mais de 3,5° até 2010.

● q: haverá um aumento de temperatura de mais de 3,5° até 2010.

Se os julgamentos individuais são como mostrados na Tabela 6, os julgamentos da maioria são inconsistentes: apesar dos julgamentos individualmente consistentes, o conjunto de proposições aceitas pela maioria, {p, se p, então q, não q}, é logicamente inconsistente.

Tabela 6: Uma inconsistência majoritária

5.2 As condições para julgamentos majoritários inconsistentes

Os padrões de julgamentos nas Tabelas 5 e 6 são estruturalmente equivalentes ao padrão de preferências que levam ao paradoxo de Condorcet, quando reinterpretamos essas preferências como julgamentos sobre proposições da forma “x é preferível a y”, “y é preferível a z”, e assim por diante, conforme mostrado na Tabela 7 (LIST; PETTIT, 2004). Uma interpretação anterior das preferências nessa linha pode ser encontrada em Guilbaud, de 1952 (1966). Aqui, o conjunto de proposições aceitas pela maioria é inconsistente em relação à restrição de transitividade.

Tabela 7: Paradoxo de Condorcet, reinterpretado proposicionalmente.

Um resultado combinatório geral inclui todos esses fenômenos. Chamamos um conjunto de proposições minimamente inconsistente se for um conjunto logicamente inconsistente, mas todos os seus subconjuntos são consistentes.

Proposição (DIETRICH; LIST, 2007a; NEHRING; PUPPE, 2007): a votação majoritária por proposições pode gerar julgamentos coletivos inconsistentes se e somente se o conjunto de proposições (e suas negações) sobre as quais se realizam os julgamentos tem um subconjunto minimamente inconsistente de três ou mais proposições.

Nos exemplos das Tabelas 6, 5 e 7, os conjuntos minimamente inconsistentes relevantes de tamanho (pelo menos) três são: {p; se p, então q; não q}, que é minimamente inconsistente simpliciter; {p, q, não-r}, que é minimamente inconsistente em relação à restrição lateral r se e somente se (p e q); e {“x é preferível a y”, “y é preferível a z”, “z é preferível a x”}, o que é minimamente inconsistente em relação a uma restrição de transitividade na preferibilidade.

5.3 Um modelo geral e um resultado de impossibilidade simples

O modelo básico de agregação de julgamentos pode ser definido no formato a seguir (LIST; PETTIT, 2002). Seja N = {1, 2,…, n} um conjunto de indivíduos (n ≥ 2). As proposições sobre as quais os julgamentos devem ser feitos são representadas por sentenças da lógica proposicional (ou alguma outra lógica expressivamente mais rica, como a de predicado, a modal ou a condicional; ver Dietrich, 2007). Definimos a agenda, X, como um conjunto finito de proposições, fechado sob uma única negação36 . Por exemplo, X poderia ser {p, ¬p, p → q, ¬ (p → q), q, ¬q}, como no caso do painel de especialistas.

36 Formalmente, X = {p, ¬p: p ∈ X+}, onde X+ é um conjunto de proposições não-negadas. Para evitar tecnicalidades, assumimos que X não contém proposições contraditórias ou tautológicas.

Cada indivíduo i ∈ N tem um conjunto de julgamentos Ji, definido como um subconjunto Ji ⊆ X e interpretado como o conjunto de proposições que o indivíduo i aceita. Um conjunto de julgamentos é consistente se for um conjunto de proposições logicamente consistente37 e completo (em relação a X) se contiver um membro de cada par proposição-negação p, ¬p ∈ X.

Uma combinação de conjuntos de julgamento entre os indivíduos, <J1, J2, …, Jn>, é chamada de perfil. Uma regra de agregação de julgamentos, F, é uma função que atribui a cada perfil <J1, J2, …, Jn> (em algum domínio de perfis admissíveis) um conjunto de julgamento coletivo J = F(J1, J2, …, Jn) ⊆ X, interpretado como o conjunto de proposições aceitas pelo grupo como um todo. Como antes, quando F é claro no contexto, escrevemos J para o conjunto de julgamento coletivo correspondente a <J1, J2, …, Jn>. Novamente, por generalidade, não desenvolvemos nenhum requisito de racionalidade em J (como consistência ou completude) na definição de uma regra de agregação de julgamentos.

O exemplo mais simples de uma regra de agregação de julgamentos é a votação majoritária por proposição. Aqui, para qualquer perfil <J1, J2, …, Jn>, J = {p ∈ X : | {i ∈ N : p ∈ Ji} | > n/2}. Como vimos, isso pode produzir julgamentos coletivos inconsistentes.

Considere as seguintes condições em uma regra de agregação:

Domínio universal: o domínio de F é o conjunto de todos os perfis logicamente possíveis de conjuntos de julgamento individual consistentes e completos.

Racionalidade coletiva: para qualquer perfil <J1, J2, …, Jn> no domínio de F, o conjunto de julgamento coletivo J é consistente e completo.

Anonimato: para quaisquer dois perfis <J1, J2, …, Jn> e <J*1, J*2, …, J*n> que são permutações entre si, F(J1, J2, …, Jn) = F(J*1, J*2, …, J*n)

37 Em princípio, consistência pode ser definida em relação a alguma restrição lateral, tal como a doutrina jurídica no exemplo do “paradoxo doutrinário”.

Sistematicidade: para quaisquer dois perfis <J1, J2, …, Jn> e <J*1, J*2, …, J*n> no domínio de F e qualquer p, q ∈ X, se para todo i ∈ N p ∈ Ji se e somente se q ∈ J*i, então p ∈ J se e somente se q ∈ J*.

As três primeiras condições são análogas a domínio universal, ordenação e anonimato na agregação de preferências. A última é a contrapartida da independência de alternativas irrelevantes, embora mais forte: requer que (i) os julgamentos coletivos sobre qualquer proposição p ∈ X (da qual uma proposição de ordenação binária como “x é preferível a y” é um caso especial) dependem apenas de proposições individuais em p (a parte da independência) e (ii) o padrão de dependência entre os julgamentos individuais e coletivos seja o mesmo em todas as proposições em X (a parte da neutralidade). Formalmente, a independência é o caso especial com a quantificação restrita a p = q. A votação majoritária por proposição satisfaz todas essas condições, exceto a parte de consistência da racionalidade coletiva.

Teorema (List e Pettit, 2002): se {p, q, p ∧ q} ⊆ X (onde p e q são proposições mutuamente independentes e “∧” também pode ser substituído por “∨” ou “→”), não existe regra de agregação de julgamentos que satisfaça domínio universal, racionalidade coletiva, anonimato e sistematicidade.

Como outros teoremas de impossibilidade, este resultado é melhor interpretado como descrevendo as compensações (trade-offs) entre diferentes condições em uma regra de agregação. O resultado foi generalizado e fortalecido de várias maneiras, começando com a prova de Pauly e van Hees (2006) de que a impossibilidade persiste se o anonimato for enfraquecido para não-ditadura. Para outras generalizações, confira Dietrich (2006) e Mongin (2008).

5.4 Teoremas de impossibilidade e possibilidade mais gerais

Conforme vimos, na agregação de preferência, o “limite” entre os resultados de possibilidade e impossibilidade é fácil de traçar: quando há apenas duas alternativas de decisão, todos os desideratos em uma regra de agregação de preferência

revisados acima podem ser satisfeitos (e a regra da maioria realiza essa função); quando há três ou mais alternativas, há resultados de impossibilidade. Na agregação de julgamentos, ao contrário, o quadro é mais complicado. O que importa não é o número de proposições em X, mas a natureza das interconexões lógicas entre elas.

Os resultados de impossibilidade na agregação de julgamentos têm a seguinte forma genérica: para uma determinada classe de agendas, as regras de agregação que satisfazem um conjunto particular de condições (geralmente, uma condição de domínio, uma condição de racionalidade e algumas condições de responsividade) são inexistentes ou degeneradas (p. ex., ditatorial). Diferentes tipos de agendas acionam diferentes instâncias deste esquema, com condições mais fortes ou mais fracas impostas na regra de agregação dependendo das propriedades dessas agendas. Para uma revisão mais detalhada, consulte List (2012). A significância das propriedades combinatórias da agenda foi descoberta primeiro por Nehring e Puppe (2002) em um arcabouço matematicamente relacionado, mas com interpretação distinta (escolha social resistente à estratégia sobre os chamados espaços de propriedade). Três tipos de agenda se destacam:

Uma agenda não-simples: X tem um subconjunto minimamente inconsistente de três ou mais proposições.

Uma agenda par-negável: X tem um subconjunto minimamente inconsistente Y que pode ser tornado consistente pela negação de um par de proposições contidos nele. De forma equivalente, X não é isomórfico a um conjunto de proposições cujos únicos conectivos são ¬ e ↔. (DOKOW; HOLZMAN, 2010a.)

Uma agenda trajetória-conexa, ou totalmente bloqueada, como em Nehring e Puppe (2002): para qualquer p, q ∈ X, há uma sequência p1, p2, ..., pk ∈ X com p1 = p e pk = q tal que p1 condicionalmente acarreta p2, p2 acarreta condicionalmente p3, ..., e pk − 1 acarreta condicionalmente pk. (Aqui, pi condicionalmente acarreta pj se pi ∪ Y acarreta pj para algum Y ⊆ X consistente com pi e ¬pj.)

Algumas agendas têm duas ou mais dessas propriedades. As agendas em nossos exemplos de “paradoxo doutrinário” e “dilema discursivo” são não-simples e par- negáveis. A agenda de preferências, X = {“x é preferível a y”, “y é preferível a x”, “x é

preferível a z”, “z é preferível a x”, ...}, é não-simples, par-negável e trajetória-conectada (assumindo que a preferência é transitiva e completa). O seguinte resultado é consistente:

Teorema (DIETRICH; LIST, 2007b; DOKOW; HOLZMAN, 2010a), desenvolvido a partir de Nehring e Puppe (2002): se X for não-simples, par-negável e trajetória-conectada, não existe regra de agregação de julgamentos que satisfaça domínio universal, racionalidade coletiva, independência, preservação da unanimidade (exigindo que, para qualquer perfil unânime <J, J,…, J>, F(J, J,…, J) = J), e não-ditadura38 .

Aplicado à agenda de preferências, este resultado produz o teorema de Arrow (para ordenações de preferência estritas) como um corolário. Predecessores desse resultado podem ser encontrados em List e Pettit (2004) e em Nehring (2003).39 Assim, a agregação de preferências arroviana pode ser reinterpretada como um caso especial de agregação de julgamentos.

A literatura contém diversas variantes deste teorema. Uma variante descarta a propriedade de trajeto-conexidade da agenda e fortalece a independência para a sistematicidade. Uma segunda variante descarta a propriedade de par-negabilidade da agenda e impõe uma condição de monotonicidade na regra de agregação (exigindo que o suporte adicional nunca prejudique uma proposição aceita) (NEHRING; PUPPE, 2010). O último resultado foi provado pela primeira vez na supracitada estrutura matematicamente relacionada de Nehring e Puppe (2002). Uma variante final descarta tanto a propriedade de trajeto-conexidade quanto de par-negabilidade, ao mesmo tempo que impõe sistematicidade e monotonicidade (ibid.).

Em cada caso, as propriedades da agenda não são apenas suficientes, mas também (se n ≥ 3) necessárias para o resultado (NEHRING; PUPPE, 2002, 2010; DOKOW; HOLZMAN, 2010a). Observe também que a propriedade trajeto-conexidade implica não-simplicidade. Portanto, a não-simplicidade não precisa ser listada entre

38 Veja também a observação sobre a relação entre as propriedades de trajeto- conexidade e de não-simplicidade no final desta subseção. 39 Uma contribuição anterior matematicamente relacionada, embora distinta em sua interpretação, é o trabalho de Wilson sobre agregação abstrata (1975).

as condições do teorema, embora seja necessária nas variantes que eliminam a trajeto-conexidade.

5.5 Regras de agregação de julgamentos não-ditatoriais

5.5.1 Relaxando o domínio universal

Como na agregação de preferências, uma maneira de evitar os resultados de impossibilidade presentes é relaxar o domínio universal. Se o domínio dos perfis admissíveis de conjuntos de julgamento individual é restrito àqueles que satisfazem condições específicas de “coesão”, a votação majoritária por proposição produz julgamentos coletivos consistentes.

A condição de coesão mais simples é o alinhamento unidimensional (List, 2003c). Um perfil <J1, J2, ..., Jn> é unidimensionalmente alinhado se os indivíduos em N podem ser ordenados da esquerda para a direita (por exemplo, em alguma dimensão cognitiva ou ideológica) tal que, para cada proposição p ∈ X, os indivíduos que aceitarem p (ou seja, aqueles com p ∈ Ji) estão todos ou à esquerda ou à direita daqueles que rejeitam p (ou seja, aqueles com p ∉ Ji), conforme ilustrado na Tabela 8. Para qualquer perfil desse tipo, os julgamentos majoritários são consistentes: o conjunto de julgamento do indivíduo mediano em relação à ordenação esquerda- direita prevalecerá (onde n é ímpar). Esse conjunto de julgamentos herdará sua consistência do indivíduo mediano, assumindo que os julgamentos individuais sejam consistentes. Por implicação, em domínios alinhados unidimensionalmente, a votação majoritária por proposição satisfará as demais condições das regras de agregação de julgamentos revisadas acima.

Tabela 8: Alinhamento unidimensional

Em analogia com o caso do pico único na agregação de preferências, várias condições menos restritivas já são suficientes para julgamentos majoritários

consistentes. Uma dessas condições (introduzida em Dietrich e List, em 2010a, em que uma revisão da literatura é apresentada) generaliza restrição de valor por trios de Sen. Um perfil <J1, J2, ..., Jn> tem restrição de valor se todo subconjunto minimamente inconsistente Y ⊆ X tem um par de elementos p, q tal que nenhum indivíduo i ∈ N tem {p, q} ⊆ Ji. A restrição de valor evita que qualquer subconjunto minimamente inconsistente de X se torne aceito pela maioria e, portanto, garante julgamentos por maioria consistentes. Aplicada à agenda de preferências, a restrição de valor reduz-se à condição igualmente nomeada de Sen.

5.2.2 Relaxando a racionalidade coletiva

Enquanto o requisito de que os julgamentos coletivos sejam consistentes é amplamente aceito, o requisito de que os julgamentos coletivos sejam completos (em X) é fonte de debates. Em apoio à completude, pode-se dizer que uma dada proposição não seria incluída em X a menos que fosse ser julgada coletivamente. Contra a completude, pode-se dizer que há circunstâncias nas quais o nível de discordância sobre uma proposição particular (ou conjunto de proposições) é tão grande que formar uma visão coletiva sobre ela é indesejável ou contraproducente. Vários artigos oferecem resultados sobre a possibilidade ou a impossibilidade do relaxamento da completude (por exemplo

LIST; PETTIT, 2002; GÄRDENFORS, 2006; DIETRICH; LIST, 2007a, 2008; DOKOW; HOLZMAN, 2010b).

As regras de agregação de julgamentos que violam a completude coletiva mesmo satisfazendo (todas ou quase todas) as outras condições introduzidas acima incluem: regra de unanimidade, onde, para qualquer perfil <J1, J2, ..., Jn>, J = {p ∈ X : p ∈ Ji para todos i ∈ N}; regras da supermaioria, onde, para qualquer perfil <J1, J2, ..., Jn>, J = {p ∈ X : | {i ∈ N : p ∈ Ji} | > qn} para uma cota de aceitação adequada q ∈ (0.5, 1); e regras baseadas em conclusões, onde um subconjunto Y ⊆ X de proposições logicamente independentes (e suas negações) é designado como um conjunto de conclusões e J = {p ∈ Y : | {i ∈ N : p ∈ Ji} | > n/2}. No exemplo de tribunal com vários membros da Tabela 5, o conjunto de conclusões é simplesmente Y = {r, ¬r}.

Dado os conjuntos consistentes de julgamento individual, a regra da unanimidade garante conjuntos consistentes de julgamento coletivo, porque a interseção de vários conjuntos consistentes de proposições é sempre consistente. As regras da supermaioria também garantem conjuntos de julgamento coletivo

consistentes, desde que a cota q seja escolhida para ser pelo menos (k − 1)/k, onde k é o tamanho do maior subconjunto minimamente inconsistente de X. A razão é combinatória: quaisquer k supermaiorias distintas do tamanho relevante sempre terão pelo menos um indivíduo em comum. Assim, para que qualquer conjunto minimamente inconsistente de proposições (que é no máximo de tamanho k) seja aceito pela maioria, pelo menos um indivíduo teria que aceitar todas as proposições no conjunto, contradizendo a consistência desse indivíduo (DIETRICH; LIST, 2007a; LIST; PETTIT, 2002). Regras baseadas em conclusões, finalmente, produzem conjuntos consistentes de julgamento coletivo por construção, mas sempre deixam as não-conclusões sem decisão.

Gärdenfors (2006) e, de forma mais geral, Dietrich e List (2008) e Dokow e Holzman (2010b) mostraram que se – enquanto relaxamos a completude – exigimos que os conjuntos de julgamento coletivo sejam dedutivamente fechados (ou seja, para qualquer p ∈ X acarretado por J, deve ser que p ∈ J), nos deparamos com um resultado de impossibilidade novamente. Para as mesmas agendas que levam ao resultado de impossibilidade revisado na Seção 5.4, não existe regra de agregação de julgamentos que satisfaça domínio universal, consistência coletiva e fechamento dedutivo, independência, preservação de unanimidade e não-oligarquia. Uma regra de agregação é chamada de oligárquica se houver um subconjunto previamente fixo M ⊆ N (os “oligarcas”) tal que, para qualquer perfil <J1, J2, ..., Jn>, J = {p ∈ X : p ∈ Ji para todos i ∈ M}. A regra de unanimidade e as ditaduras são casos especiais com M = N e M = {i} para algum i ∈ N, respectivamente.

A desvantagem das regras de agregação oligárquica é que elas recaem na ditadura ou levam ao impasse com as menores divergências entre os oligarcas resultando em indecisão (já que todo oligarca tem poder de veto em todas as proposições).

5.5.3 Relaxando sistematicidade / independência

Uma variedade de regras de agregação de julgamentos torna-se possível quando relaxamos a sistematicidade / independência. Lembre-se de que a sistematicidade combina requisitos de independência e neutralidade. Relaxar apenas a neutralidade não nos leva muito longe, dado que para muitas agendas há resultados de impossibilidade apenas com independência, conforme ilustrado na Seção 5.4.

Uma classe muito discutida de regras de agregação que violam a independência é fornecida pelas regras baseadas em premissas. Aqui, um subconjunto

Y ⊆ X de proposições logicamente independentes (e suas negações) é designado como um conjunto de premissas, como no exemplo do tribunal. Para qualquer perfil <J1, J2, ..., Jn>, J = {p ∈ X : JY implica p} onde JY são as proposições aceitas pela maioria entre as premissas, formalmente {p ∈ Y : | {i ∈ N : p ∈ Ji} | > n/2}. Informalmente, os votos da maioria são apresentados nas premissas, e os julgamentos coletivos sobre todas as outras proposições são determinados por implicação lógica. Se as premissas constituem uma base lógica para toda a agenda, uma regra baseada em premissas garante conjuntos de julgamento coletivo consistentes e (sem empates) completos. A presente definição segue List e Pettit (2002); para generalizações, consulte Dietrich e Mongin (2010). As propriedades procedimentais e epistêmicas das regras baseadas em premissas são discutidas em Pettit (2001), Chapman (2002), Bovens e Rabinowicz (2006), Dietrich (2006) e List (2006).

Uma generalização é oferecida pelas regras de prioridade sequencial (LIST, 2004b; DIETRICH; LIST, 2007a). Aqui, para cada perfil <J1, J2, ..., Jn>, as proposições em X são julgadas coletivamente em uma ordem fixa de prioridade, por exemplo, temporal ou epistêmica. O julgamento coletivo de cada proposição p ∈ X é realizado da seguinte maneira. Se o julgamento majoritário em p for consistente com os julgamentos coletivos sobre proposições anteriores, este julgamento da maioria prevalece; caso contrário, o julgamento coletivo em p é determinado pelas implicações de julgamentos anteriores. Por construção, isso garante julgamentos coletivos consistentes e (sem empates) completos. No entanto, é dependente de trajetória (path-dependent): a ordem na qual as proposições são consideradas pode afetar o resultado, especificamente quando os julgamentos majoritários subjacentes são inconsistentes. Por exemplo, quando essa regra de agregação é aplicada aos perfis das Tabelas 5, 6 e 7 (mas não 8), os julgamentos coletivos dependem da ordem na qual as proposições são consideradas. Assim, as regras de prioridade sequencial são vulneráveis à manipulação da agenda. Fenômenos semelhantes ocorrem na votação majoritária em pares sequencial na agregação de preferências (por exemplo RIKER, 1982).

Outra classe proeminente de regras de agregação, que violam a independência, é oferecida pelas regras baseadas na distância, proposta em Pigozzi (2006), com base em Konieczny e Pino Pérez (2002). Confira, também, Miller e Osherson (2009). Uma regra baseada na distância é definida em termos de alguma métrica de distância entre conjuntos de julgamento, por exemplo a distância de Hamming, onde, para quaisquer dois conjuntos de julgamento J, J’ ⊆ X, d(J, J’) = | {p ∈ X : não [p ∈ J ⇔ p ∈ J’]} |. Cada perfil <J1, J2, ..., Jn> é mapeado para um conjunto de julgamento

consistente e completo J que minimiza a distância da soma-total de cada um dos Jis. As regras baseadas na distância podem ser interpretadas como capturando a ideia de identificar julgamentos de compromisso. Diferentemente das regras de prioridade baseadas em premissas ou sequenciais, as regras baseadas na distância não requerem uma distinção entre premissas e conclusões ou qualquer outra ordem de prioridade entre as proposições.

Como na agregação de preferências, o custo de relaxar a independência é a perda da resistência à estratégia. A conjunção de independência e monotonicidade é necessária e suficiente para a não manipulabilidade de uma regra de agregação de julgamentos por votação estratégica (DIETRICH; LIST, 2007c). Para resultados relacionados, consulte Nehring e Puppe (2002). Assim, geralmente não podemos alcançar a resistência à estratégia sem relaxar ou o domínio universal, ou a racionalidade coletiva, ou a preservação da unanimidade, ou a não-ditadura. Na prática, devemos, portanto, buscar maneiras de tornar as oportunidades de manipulação estratégica menos ameaçadoras.

6. Outros tópicos

Como deveria ser evidente, a teoria da escolha social é um campo vasto. As áreas não cobertas neste verbete, ou mencionadas apenas de passagem, incluem: teorias de divisão justa (como dividir um ou vários bens divisíveis ou indivisíveis, como bolos ou casas, entre vários requerentes). Confira, por exemplo, os trabalhos de Brams e Taylor (1996) e Moulin (2004). Sobre a teoria da escolha social comportamental (análise de evidências empíricas de comportamento de voto sob várias regras de agregação), confira Regenwetter et al. (2006), List, Luskin, Fishkin e McLean (2013). Acerca da teoria da escolha social empírica (análise de surveys e experimentos sobre as intuições das pessoas sobre justiça distributiva), consulte Gaertner e Schokkaert (2012). Em relação à teoria da escolha social computacional (análise de propriedades computacionais de regras de agregação, incluindo sua complexidade computacional), veja Bartholdi, Tovey e Trick (1989), Brandt, Conitzer e Endriss (2013). Sobre as teorias de agregação de probabilidade (que estudam a agregação de funções de probabilidade ou credibilidade), consulte Lehrer e Wagner (1981), McConway (1981), Genest e Zidek (1986), Mongin (1995), Dietrich e List (2007d); Por sua vez, sobre teorias de agregação de atitude geral (as que generalizam agregação de julgamentos de dois valores, agregação de

probabilidade/credibilidade e agregação de preferências), confira Dietrich e List (2010b), Dokow e Holzman (2010c). Acerca de estudo da tomada de decisão coletiva em animais não humanos (ou seja, estudo de decisões de grupo em uma variedade de espécies animais de insetos sociais a primatas), confira a pesquisa de Conradt e List (2009) e a edição especial que o texto introduz. E, por fim, em relação às aplicações à epistemologia social (a análise de estados doxásticos de grupo e sua relação com estados doxásticos individuais), veja Goldman (2004, 2010).

Referência bibliográfica

ARROW, K. Social Choice and Individual Values. New York: Wiley, 1951/1963. AUSTEN-SMITH, D.; BANKS, J. S. Information Aggregation, Rationality, and the

Condorcet Jury Theorem. American Political Science Review, v. 90, p. 34-45, 1996. BARTHOLDI, J. J.; TOVEY, C. A.; TRICK, M. A. The computational difficulty of

manipulating an election. Social Choice and Welfare, v. 6, p. 227-241, 1989. BEN-YASHAR, R.; NITZAN, S. The optimal decision rule for fixed-size committees

in dichotomous choice situations: the general result. International Economic Review, v. 38, p. 175-186, 1997. BEREND, D.; PAROUSH, J. When is Condorcet's Jury Theorem valid? Social

Choice and Welfare. v. 15, p. 481-488, 1998. BEREND, D.; SAPIR, L. Monotonicity in Condorcet's Jury Theorem with dependent

voters. Social Choice and Welfare, v. 28, p. 507-528, 2007. BLACK, D. On the Rationale of Group Decision-Making. Journal of Political

Economy, v. 56, p. 23-34, 1948. BLACKORBY, C.; BOSSERT, W.; DONALDSON, D. Information Invariance in

Variable-Population Social-Choice Problems. International Economic Review, v. 40, p. 403-422, 1999. BLACKORBY, C.; BOSSERT, W.; DONALDSON, D. Population Issues in Social

Choice Theory, Welfare Economics, and Ethics. Cambridge: Cambridge University Press, 2005. BLAU, J. H. Liberal Values and Independence. Review of Economic Studies, v.

42, p. 395-401, 1975. BOLAND, P. J. Majority systems and the Condorcet jury theorem. Statistician, v.

38, p. 181-189, 1989.

BOSSERT, W.; WEYMARK, J. A. Utility in social choice. In: BARBERÀ, P.; HAMMOND,

J.; SEIDEL, C. (ed.). Handbook of Utility Theory. S. Boston: Kluwer, 1996. v. 2. BOSSERT, W.; QI, C. X.; WEYMARK, J. A. Extensive social choice and the

measurement of group fitness in biological hierarchies. Biology and Philosophy, v. 28, p. 75-98, 2013. BOVENS, L.; RABINOWICZ, W. Democratic Answers to Complex Questions: An

Epistemic Perspective. Synthese, v. 150, p. 131-153, 2006. BRAMS, S. J.; TAYLOR, A. D. Fair Division: From Cake-Cutting to Dispute Resolution.

Cambridge: Cambridge University Press, 1996. BRANDT, F.; CONITZER, V.; ENDRISS, U. Computational Social Choice. Multiagent

Systems. Cambridge: MIT Press, 2013, p. 213-283. BRIGHOUSE, H.; FLEURBAEY, M. Democracy and Proportionality. Journal of

Political Philosophy, v. 18, p. 137-155, 2010. CHAPMAN, B. Rational Aggregation. Politics, Philosophy and Economics, v. 1,

p. 337-354, 2002. CONDORCET, N. de. Essay sur l'Application de l'Analyse à la Probabilité des

Décisions Rendue à la Pluralité des Voix. Paris, 1785, CONRADT, L.; LIST, C. Group decisions in humans and animals: a survey.

Philosophical Transactions of the Royal Society, v. B 364, p. 719-742, 2009. CRAVEN, J. Liberalism and Individual Preferences. Theory and Decision, v. 14,

p. 351-360, 1982. DESCHAMPS, R.; GEVERS, L. Leximin and utilitarian rules: A joint characterization.

Journal of Economic Theory, v. 17, p. 143-163, 1978. DIETRICH, F. Judgment Aggregation: (Im)Possibility Theorems. Journal of Economic

Theory, v. 126, p. 286-298, 2006. DIETRICH, F. A generalised model of judgment aggregation. Social Choice and

Welfare, v. 28, p. 529-565, 2007. DIETRICH, F. The premises of Condorcet's jury theorem are not simultaneously

justified. Episteme, v. 5, p. 56-73, 2008. DIETRICH, F.; LIST, C. A Model of Jury Decisions Where All Jurors Have the Same

Evidence. Synthese, v. 142, p. 175-202, 2004. DIETRICH, F.; LIST, C. Judgment aggregation by quota rules: majority voting

generalized. Journal of Theoretical Politics, v. 19, p. 391-424, 2007a. DIETRICH, F.; LIST, C. Arrow's theorem in judgment aggregation. Social Choice

and Welfare, v. 29, p. 19-33, 2007b.

DIETRICH, F.; LIST, C. Strategy-proof judgment aggregation. Economics and

Philosophy, v. 23, p. 269-300, 2007c. DIETRICH, F.; LIST, C. Opinion pooling on general agendas, 2007d. Disponível

em: <https://personal.lse.ac.uk/list/pdf-files/opinionpooling.pdf>. Acesso em: 13 jan. 2022. DIETRICH, F.; LIST, C. Judgment aggregation without full rationality. Social Choice

and Welfare, v. 31, p. 15-39, 2008. DIETRICH, F.; LIST, C. Majority voting on restricted domains. Journal of Economic

Theory, v. 145, p. 512-543, 2010a. DIETRICH, F.; LIST, C. The aggregation of propositional attitudes: towards a general

theory. Oxford Studies in Epistemology, v. 3, p. 215-234, 2010b. DIETRICH, F.; MONGIN, P. The premise-based approach to judgment aggregation.

Journal of Economic Theory, v. 145, p. 562-582, 2010. DIETRICH, F.; SPIEKERMANN, K. Epistemic Democracy with Defensible Premises.

Economics and Philosophy, v. 29, n.1, p. 87-120, 2013. DOKOW, E.; HOLZMAN, R. Aggregation of binary evaluations. Journal of Economic

Theory, v. 145, p. 495-511, 2010a. DOKOW, E.; HOLZMAN, R. Aggregation of binary evaluations with abstentions.

Journal of Economic Theory, v. 145, p. 544-561, 2010b. DOKOW, E.; HOLZMAN, R. Aggregation of non-binary evaluations. Advances in

Applied Mathematics, v. 45, p. 487-504, 2010c. DOWDING, K.; VAN HEES, M. The Construction of Rights. American Political

Science Review, v. 97, p. 281-293, 2003. DOWDING, K.; VAN HEES, M. In Praise of Manipulation. British Journal of Political

Science, v. 38, p. 1-15, 2008. DRYZEK, J.; LIST, C. Social Choice Theory and Deliberative Democracy: A

Reconciliation. British Journal of Political Science, v. 33, p. 1-28, 2003. ELSHOLTZ, C.; LIST, C. A Simple Proof of Sen's Possibility Theorem on Majority

Decisions. Elemente der Mathematik, v. 60, p. 45-56, 2005. ELSTER, J. Excessive Ambitions (II). Capitalism and Society, v. 8, n. 1, art. 1, 2013. ESTLUND, D. Opinion Leaders, Independence, and Condorcet's Jury Theorem.

Theory and Decision, v. 36, p. 131-162, 1994. FEDDERSEN, T. J.; PESENDORFER, W. Convicting the Innocent. American

Political Science Review, v. 92, p. 23-35, 1998. GAERTNER, W. Domain Conditions in Social Choice Theory. Cambridge:

Cambridge University Press, 2001.

GAERTNER, W. De jure naturae et gentium: Samuel von Pufendorf's contribution

to social choice theory and economics. Social Choice and Welfare, v. 25, p. 231-241, 2005. GAERTNER, W.; PATTANAIK, P. K.; SUZUMURA, K. Individual Rights Revisited.

Economica, v. 59, p. 161-177, 1992. GAERTNER, W.; SCHOKKAERT, E. Empirical Social Choice: Questionnaire-

Experimental Studies on Distributive Justice. Cambridge: Cambridge University Press, 2012. GÄRDENFORS, P. An Arrow-like theorem for voting with logical consequences.

Economics and Philosophy, v. 22, p. 181-190, 2006. GEHRLEIN, W. V. Condorcet's Paradox. Theory and Decision, v. 15, p. 161-197, 1983. GENEST, C.; ZIDEK, J. V. Combining Probability Distributions: A Critique and

Annotated Bibliography. Statistical Science, v. 1, p. 113-135, 1986. GIBBARD, A. Social Choice and the Arrow Conditions. 1969. Disponível em:

<http://www-personal.umich.edu/~gibbard/Gibbard1968-Social-Choice-Arrow-> Conditions.pdf. Acesso em: 13 jan. 2022. GIBBARD, A. Manipulation of voting schemes: a general result. Econometrica, v.

41, p. 587-601, 1973. GIGLIOTTI, G. A. Comment on Craven. Theory and Decision, v. 21, p. 89-95, 1986. GILBOA, I.; SAMET, D.; SCHMEIDLER, D. Utilitarian Aggregation of Beliefs and

Tastes. Journal of Political Economy, v. 112, p. 932-938, 2004. GOLDMAN, A. Group Knowledge versus Group Rationality: Two Approaches to

Social Epistemology. Episteme. A Journal of Social Epistemology, v. 1, p. 11-22, 2004. GOLDMAN, A. Why Social Epistemology Is Real Epistemology. Social Epistemology.

Oxford: Oxford University Press, 2010. GOODIN, R. E.; LIST, C. A Conditional Defense of Plurality Rule: Generalizing May's

Theorem in a Restricted Informational Environment. American Journal of Political Science, v. 50, p. 940-949, 2006. GROFMAN, B.; OWEN, G.; FELD, S. L. Thirteen theorems in search of the truth.

Theory and Decision, v. 15, p. 261-278, 1983. GUILBAUD, G. T. Theories of the General Interest, and the Logical Problem of

Aggregation. Readings in Mathematical Social Science. Cambridge: MIT Press, [1952] 1966, p. 262-307. HARBOUR, D.; LIST, C. Optimality Theory and the problem of constraint aggregation.

In: BHATT, R.; HAWLEY, P.; HACKL, M.; MAITRA, I. (ed.). MIT Working

Papers in Linguistics and Philosophy 1: The Linguistics/Philosophy Interface. Cambridge: MITWIPL, 2000, p. 175-213. HARRISON, G. W.; MCDANIEL, T. Voting Games and Computational Complexity.

Oxford Economic Papers, v. 60, p. 546-565, 2008. HAUSMAN, D. The Impossibility of Interpersonal Utility Comparisons. Mind, v. 104,

p. 473-490, 1995. HURLEY, S. Supervenience and the Possibility of Coherence. Mind, v. 94, p. 501-

525, 1985. INADA, K.-I. A Note on the Simple Majority Decision Rule. Econometrica, v, 32, p.

525-531, 1964. KANAZAWA, S. A brief note on a further refinement of the Condorcet Jury Theorem

for heterogeneous groups. Mathematical Social Sciences, v. 35, p. 69- 73, 1998. KNIGHT, J.; JOHNSON, J. Aggregation and Deliberation: On the Possibility of

Democratic Legitimacy. Political Theory, v. 22, p. 277-296, 1994. KONIECZNY, S.; PINO PÉREZ, R.Merging Information Under Constraints: A Logical

Framework. Journal of Logic and Computation, v. 12, p. 773-808, 2002. KORNHAUSER, L. A.; SAGER, L. G. Unpacking the Court. Yale Law Journal, v.

96, p. 82-117, 1986. KROEDEL, T.; HUBER, F. Counterfactual Dependence and Arrow. Noûs, v. 47, n.

3, p. 453-466, 2013. LADHA, K. The Condorcet Jury Theorem, Free Speech and Correlated Votes.

American Journal of Political Science, v. 36, p. 617-634, 1992. LEHRER, K.; WAGNER, C. Rational Consensus in Science and Society. Dordrecht/

Boston: Reidel, 1981. LIST, C. A Note on Introducing a ‘Zero-Line’ of Welfare as an Escape-Route from

Arrow's Theorem. Pacific Economic Review, n. 6, p. 223-238, 2001. LIST, C. The epistemology of special majority voting. Working paper, London

School of Economics. 2003a. Disponível em: <https://personal.lse.ac.uk/> list/PDF-files/proportion3107.pdf. Acesso em: 13 jan. 2022. LIST, C. Are Interpersonal Comparisons of Utility Indeterminate? Erkenntnis, v. 58,

p. 229-260, 2003b. LIST, C. A Possibility Theorem on Aggregation over Multiple Interconnected

Propositions. Mathematical Social Sciences, v. 45, p. 1-13, 2003c. (with Corrigendum in Mathematical Social Sciences, v. 52, p. 109-110). LIST, C. Multidimensional Welfare Aggregation. Public Choice, v. 119, p. 119-142, 2004a.

LIST, C. A Model of Path-Dependence in Decisions over Multiple Propositions.

American Political Science Review, v. 98, p. 495-513, 2004b. LIST, C. The Discursive Dilemma and Public Reason. Ethics, v. 116, p. 362-402, 2006. LIST, C. The Logical Space of Democracy. Philosophy and Public Affairs, v. 39,

p. 262-297, 2011. LIST, C. The Theory of Judgment Aggregation: An Introductory Review. Synthese,

v. 187, p. 179-207, 2012. LIST, C.; GOODIN, R. E. Epistemic Democracy: Generalizing the Condorcet Jury

Theorem. Journal of Political Philosophy, v. 9, p. 277-306, 2001. LIST, C.; LUSKIN, R. C.; FISHKIN, J. S.; MCLEAN, I. Deliberation, Single-Peakedness,

and the Possibility of Meaningful Democracy: Evidence from Deliberative Polls. Journal of Politics, v. 75, p. 80-95, 2013. LIST, C.; PETTIT, P. Aggregating Sets of Judgments: An Impossibility Result.

Economics and Philosophy, v. 18, n. 1, p. 89-110, 2002. LIST, C.; PETTIT, P. Aggregating Sets of Judgments: Two Impossibility Results

Compared. Synthese, v. 140, p. 207-235, 2004. MAY, K. O. A set of independent, necessary and sufficient conditions for simple

majority decision. Econometrica, v. 20, p. 680-684, 1952. MAY, K. O. Intransitivity, Utility, and the Aggregation of Preference Patterns.

Econometrica, v. 22, p. 13, 1954. MCCONWAY, K. J. Marginalization and Linear Opinion Pools. Journal of the

American Statistical Association, v. 76, p. 410-414, 1981. MCLEAN, I. The Borda and Condorcet principles: Three medieval applications.

Social Choice and Welfare, v. 7, p. 99-108, 1990. MCLEAN, I.; HEWITT, F. (ed.). Condorcet: Foundations of Social Choice and Political

Theory. Cheltenham: Edward Elgar Publishing, 1994. MCLEAN, I. S.; MCMILLAN, A.; MONROE, B. L. Duncan Black and Lewis Carroll.

Journal of Theoretical Politics, v. 7, p. 107-123, 1995. MCLEAN, I. S.; MCMILLAN, A.; MONROE, B. L. (ed.). A Mathematical Approach

to Proportional Representation: Duncan Black on Lewis Carroll. Dordrecht: Kluwer, 1996. MCLEAN, I.; URKEN, A. B. (ed.). Classics of Social Choice. Ann Arbor: University

of Michigan Press, 1995. MILLER, D. Deliberative Democracy and Social Choice. Political Studies, v. 40,

special issue, p. 54-67, 1992.

MILLER, M. K.; OSHERSON, D. Methods for distance-based judgment aggregation.

Social Choice and Welfare, v. 32, p. 575-601, 2009. MONJARDET, B. Social choice theory and the Centre de Mathématique Sociale:

some historical notes. Social Choice and Welfare, v. 25, p. 433-456, 2005. MONGIN, P. Consistent Bayesian aggregation. Journal of Economic Theory, v.

66, p. 313-351, 1995. MONGIN, P. Spurious Unanimity and the Pareto Principle. Paper presented at

the Conference on Utilitarianism, New Orleans, March, 1997. Disponível em:<http://eprints.lse.ac.uk/> 23942/1Spurious_Unanimity_and_the_Pareto_Principle_(LSERO).pdf. Acesso em: 14 jan. 2022. MONGIN, P. Factoring Out the Impossibility of Logical Aggregation. Journal of

Economic Theory, v, 141, p. 100-113, 2008. MORREAU, M. It simply does not add up: Trouble with overall similarity. Journal of

Philosophy, v. 107, p. 469-490, 2010. MORREAU, M. Theory Choice and Social Choice: Kuhn Vindicated. Mind, v. 124,

n. 493, p. 239-262, 2015. MOULIN, H. On Strategy-Proofness and Single Peakedness. Public Choice, v. 35,

p. 437-455, 1980. MOULIN, H. Fair Division and Collective Welfare. Cambridge: MIT Press, 2004. MUELLER, D. C. Public Choice III. Cambridge: Cambridge University Press, 2003. NEHRING, K. Arrow's theorem as a corollary. Economics Letters, v. 80, p. 379-382, 2003. NEHRING, K.; PUPPE, C. Strategyproof Social Choice on Single-Peaked

Domains: Possibility, Impossibility and the Space Between. California: University of California at Davis, 2002. NEHRING, K.; PUPPE, C. The structure of strategy-proof social choice - Part I:

General characterization and possibility results on median spaces. Journal of Economic Theory, v. 135, p. 269-305, 2007. NEHRING, K.; PUPPE, C. Abstract Arrovian Aggregation. Journal of Economic

Theory, v. 145, p. 467-494, 2010. OKASHA, S. Individuals, groups, fitness and utility: multi-level selection meets social

choice theory. Biology and Philosophy, v. 24, p. 561-584, 2009. OKASHA, S. Theory Choice and Social Choice: Kuhn versus Arrow. Mind, v. 120,

p. 83-115, 2011. OOGHE, E.; LAUWERS, L. Non-dictatorial extensive social choice. Economic

Theory, v. 25, p. 721-743, 2005.

PARFIT, D. Reasons and Persons. Oxford: Oxford University Press,1984. PAULY, M.; VAN HEES, M. Logical Constraints on Judgment Aggregation. Journal

of Philosophical Logic, v. 35, p. 569-585, 2006. PEARL, J. Causality: models, reasoning, and inference. Cambridge: Cambridge

University Press, 2000. PETTIT, P. Deliberative Democracy and the Discursive Dilemma. Philosophical

Issues, v. 11, p. 268-299, 2001. PIGOZZI, G. Belief merging and the discursive dilemma: an argument-based account

to paradoxes of judgment aggregation. Synthese, v. 152, p. 285-298, 2006. POISSON, S. D. Recherches sur la probabilité des jugements en matière

criminelle et en matière civile: précédées des règles générales du calcul des probabilités, 1837. RAWLS, J. A Theory of Justice. Cambridge: Harvard University Press, 1971. RAWLS, J. Uma Teoria da Justiça. São Paulo: Martins Fontes, 2016. REGENWETTER, M.; B. GROFMAN, B.; MARLEY, A. A. J.; TSETLIN, I. Behavioral

Social Choice. Cambridge: Cambridge University Press, 2006. RIKER, W. Liberalism against Populism. San Francisco: W.H. Freeman and Co., 1982. ROBERTS, K. Valued Opinions or Opinionated Values: The Double Aggregation

Problem. Choice, Welfare and Development: A Festschrift in Honour of Amartya Sen. Oxford: Oxford University Press, 1995, p. 141-165. SAARI, D. G. The Borda dictionary. Social Choice and Welfare, v. 7, p. 279-317, 1990. SALLES, M. The history of Social Choice. Social Choice and Welfare, v. 25, p.

229-564, 2005. SATTERTHWAITE, M. Strategy-proofness and Arrow's conditions: existence and

correspondence theorems for voting procedures and social welfare functions. Journal of Economic Theory, v. 10, p. 187-217, 1975. SEN, A. K. A Possibility Theorem on Majority Decisions. Econometrica, v. 34, p.

491-499, 1966. SEN, A. K. The Impossibility of a Paretian Liberal. Journal of Political Economy,

v. 78, p. 152-157, 1970a. SEN, A. K. Collective Choice and Social Welfare. San Francisco: Holden-Day, 1970b. SEN, A. K. Escolha Coletiva e Bem-estar Social. São Paulo: Almedina, 2019. SEN, A. K. On weights and measures: informational constraints in social welfare

analysis. Econometrica, v. 45, p. 1539-1572, 1977. SEN, A. K. Choice, Welfare and Measurement. Oxford: Blackwell, 1982. SEN, A. K. Liberty and social choice. Journal of Philosophy, v. 80, p. 5-28, 1983.

SEN, A. K. The Possibility of Social Choice. Nobel lecture, December 8, 1998,

Stockholm. Disponível em: <https://www.nobelprize.org/prizes/economic-> sciences/1998/sen/lecture/. Acesso em: 14 jan. 2022. SHAPLEY, L.; GROFMAN, B. Optimizing group judgment accuracy in the presence

of interdependencies. Public Choice, v. 43, p. 329-343, 1984. STEGENGA, J. An impossibility theorem for amalgamating evidence. Synthese, v.

190, n. 2, p. 2391-2411, 2013. SUPPES, P. The pre-history of Kenneth Arrow's social choice and individual values.

Social Choice and Welfare, v. 25, p. 319-226, 2005. THOMSON, W. On the axiomatic method and its recent applications to game theory

and resource allocation. Social Choice and Welfare, v. 18, p. 327-386, 2000. TSETLIN, I.; REGENWETTER, M.; GROFMAN, B. The Impartial Culture Maximizes

the Probability of Majority Cycles. Social Choice and Welfare, v. 21, p. 387-398, 2003. VACCA, R. Opinioni Individuali e Deliberazioni Collettive. Rivista Internazionale

di Filosofia del Diritto, p. 52-59, 1921. WARD, B. Majority Voting and Alternative Forms of Public Enterprises. The Public

Economy of Urban Communities. Baltimore: Johns Hopkins Press, 1965. WEYMARK, J. The Normative Approach to the Measurement of Multidimensional

Inequality. Inequality and Economic Integration. London: Routledge, 2006, p. 303-328. WILSON, R. On the Theory of Aggregation. Journal of Economic Theory, v. 10,

p. 89-99, 1975.
