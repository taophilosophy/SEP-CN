# Model Theory

**First published Sat Nov 10, 2001; substantive revision Mon Dec 14, 2026**

*Hodges, Wilfrid, Macpherson, H. Dugald*

Model theory began with the study of formal languages and their interpretations, and of the kinds of classification that a particular formal language can make. Mainstream model theory is now a sophisticated branch of mathematics (see the entry on [first-order model theory](../m/modeltheory-fo.md)). But in a broader sense, model theory is the study of the interpretation of any language, formal or natural, by means of set-theoretic structures, with Alfred Tarski’s [truth definition](../t/tarski-truth.md) as a paradigm. In this broader sense, model theory meets philosophy at several points, for example in the theory of logical consequence and in the semantics of natural languages.

## 1. Basic notions of model theory

Sometimes we write or speak a sentence $S$ that expresses nothing either true or false, because some crucial information is missing about what the words mean. If we go on to add this information, so that $S$ comes to express a true or false statement, we are said to *interpret* $S$, and the added information is called an *interpretation* of $S$. If the interpretation $I$ happens to make $S$ state something true, we say that $I$ is a *model* of $S$, or that $I$ *satisfies* $S$, in symbols ‘$I \vDash S$’. Another way of saying that $I$ is a model of $S$ is to say that $S$ is *true in* $I$, and so we have the notion of *model-theoretic truth*, which is truth in a particular interpretation. But one should remember that the statement ‘$S$ is true in $I$’ is just a paraphrase of ‘$S$, when interpreted as in $I$, is true’; so model-theoretic truth is parasitic on plain ordinary truth, and we can always paraphrase it away.

For example I might say

> He is killing all of them,

and offer the interpretation that ‘he’ is Alfonso Arblaster of 35 The Crescent, Beetleford, and that ‘them’ are the pigeons in his loft. This interpretation explains (a) what objects some expressions refer to, and (b) what classes some quantifiers range over. (In this example there is one quantifier: ‘all of them’). Interpretations that consist of items (a) and (b) appear very often in model theory, and they are known as *structures*. Particular kinds of model theory use particular kinds of structure; for example mathematical model theory tends to use so-called *first-order structures*, model theory of modal logics uses *Kripke structures*, and so on.

The structure $I$ in the previous paragraph involves one fixed object and one fixed class. Since we described the structure today, the class is the class of pigeons in Alfonso’s loft today, not those that will come tomorrow to replace them. If Alfonso Arblaster kills all the pigeons in his loft today, then $I$ satisfies the quoted sentence today but won’t satisfy it tomorrow, because Alfonso can’t kill the same pigeons twice over. Depending on what you want to use model theory for, you may be happy to evaluate sentences today (the default time), or you may want to record how they are satisfied at one time and not at another. In the latter case you can relativise the notion of model and write ‘$I \vDash_t S$’ to mean that $I$ is a model of $S$ at time $t$. The same applies to places, or to anything else that might be picked up by other implicit indexical features in the sentence. For example if you believe in possible worlds, you can index $\vDash$ by the possible world where the sentence is to be evaluated. Apart from using set theory, model theory is completely agnostic about what kinds of thing exist.

Note that the objects and classes in a structure carry labels that steer them to the right expressions in the sentence. These labels are an essential part of the structure.

If the same class is used to interpret all quantifiers, the class is called the *domain* or *universe* of the structure. But sometimes there are quantifiers ranging over different classes. For example if I say

> One of those thingummy diseases is killing all the birds.

you will look for an interpretation that assigns a class of diseases to ‘those thingummy diseases’ and a class of birds to ‘the birds’. Interpretations that give two or more classes for different quantifiers to range over are said to be *many-sorted*, and the classes are sometimes called the *sorts*.

The ideas above can still be useful if we start with a sentence $S$ that does say something either true or false without needing further interpretation. (Model theorists say that such a sentence is *fully interpreted*.) For example we can consider *misinterpretations* $I$ of a fully interpreted sentence $S$. A misinterpretation of $S$ that makes it true is known as a *nonstandard* or *unintended* model of $S$. The branch of mathematics called nonstandard analysis is based on nonstandard models of mathematical statements about the real or complex number systems; see Section 4 below.

One also talks of *model-theoretic semantics* of natural languages, which is a way of *describing* the meanings of natural language sentences, not a way of *giving* them meanings. The connection between this semantics and model theory is a little indirect. It lies in Tarski’s truth definition of 1933. See the entry on [Tarski’s truth definitions](../t/tarski-truth.md) for more details.

## 2. Model-theoretic definition

A sentence $S$ divides all its possible interpretations into two classes, those that are models of it and those that are not. In this way it defines a class, namely the class of all its models, written $\text{Mod}(S)$. To take a legal example, the sentence

> The first person has transferred the property to the second person, who thereby holds the property for the benefit of the third person.

defines a class of structures which take the form of labelled 4-tuples, as for example (writing the label on the left):

* the first person = Alfonso Arblaster;
* the property = the derelict land behind Alfonso’s house;
* the second person = John Doe;
* the third person = Richard Roe.

This is a typical model-theoretic definition, defining a class of structures (in this case, the class known to the lawyers as *trusts*).

We can extend the idea of model-theoretic definition from a single sentence $S$ to a set $T$ of sentences; $\text{Mod}(T)$ is the class of all interpretations that are simultaneously models of all the sentences in $T$. When a set $T$ of sentences is used to define a class in this way, mathematicians say that $T$ is a *theory* or a *set of axioms*, and that $T$ *axiomatises* the class $\text{Mod}(T)$.

Take for example the following set of first-order sentences:

$$\begin{align*} & \forall x\forall y\forall z (x + (y + z) = (x + y) + z). \\ & \forall x (x + 0 = x). \\ & \forall x (x + (-x) = 0). \\ & \forall x\forall y (x + y = y + x). \end{align*}$$

Here the labels are the addition symbol ‘+’, the minus symbol ‘$-$’ and the constant symbol ‘0’. An interpretation also needs to specify a domain for the quantifiers. With one proviso, the models of this set of sentences are precisely the structures that mathematicians know as *abelian groups*. The proviso is that in an abelian group $A$, the domain should contain the interpretation of the symbol 0, and it should be closed under the interpretations of the symbols + and $-$. In mathematical model theory one builds this condition (or the corresponding conditions for other function and constant symbols) into the definition of a structure.

Each mathematical structure is tied to a particular first-order language. A structure contains interpretations of certain predicate, function and constant symbols; each predicate or function symbol has a fixed arity. The collection $K$ of these symbols is called the *signature* of the structure. Symbols in the signature are often called *nonlogical constants*, and an older name for them is *primitives*. The first-order language of signature $K$ is the first-order language built up using the symbols in $K$, together with the equality sign =, to build up its atomic formulas. (See the entry on [classical logic](../l/logic-classical.md).) If $K$ is a signature, $S$ is a sentence of the language of signature $K$ and $A$ is a structure whose signature is $K$, then because the symbols match up, we know that $A$ makes $S$ either true or false. So one defines the class of abelian groups to be the class of all those structures of signature $+$, $-$, $0$ which are models of the sentences above. Apart from the fact that it uses a formal first-order language, this is exactly the algebraists’ usual definition of the class of abelian groups; model theory formalises a kind of definition that is extremely common in mathematics.

Now the defining axioms for abelian groups have three kinds of symbol (apart from punctuation). First there is the logical symbol = with a fixed meaning. Second there are the nonlogical constants, which get their interpretation by being applied to a particular structure; one should group the quantifier symbols with them, because the structure also determines the domain over which the quantifiers range. And third there are the variables $x, y$ etc. This three-level pattern of symbols allows us to define classes in a second way. Instead of looking for the interpretations of the nonlogical constants that will make a sentence true, we *fix* the interpretations of the nonlogical constants by choosing a particular structure $A$, and we look for assignments of elements of $A$ to variables which will make a given formula true in $A$.

For example let $\mathbb{Z}$ be the additive group of integers. Its elements are the integers (positive, negative and 0), and the symbols $+$, $-$, $0$ have their usual meanings. Consider the formula

$$ v_1 + v_1 = v_2. $$

If we assign the number $-3$ to $v_1$ and the number $-6$ to $v_2$, the formula works out as true in $\mathbb{Z}$. We express this by saying that the pair $(-3,-6)$ *satisfies* this formula *in* $\mathbf{Z}$. Likewise (15,30) and (0,0) satisfy it, but $(2,-4)$ and (3,3) don’t. Thus the formula *defines* a binary relation on the integers, namely the set of pairs of integers that satisfy it. A relation defined in this way in a structure $A$ is called a *first-order definable relation in* $A$. A useful generalisation is to allow the defining formula to use added names for some specific elements of $A$; these elements are called *parameters* and the relation is then *definable with parameters*.

This second type of definition, defining relations inside a structure rather than classes of structure, also formalises a common mathematical practice. But this time the practice belongs to geometry rather than to algebra. You may recognise the relation in the field of real numbers defined by the formula

$$ v_1^2 + v_2^2 = 1. $$

It’s the circle of radius 1 around the origin in the real plane. Algebraic geometry is full of definitions of this kind.

During the 1940s it occurred to several people (chiefly Anatolii Mal’tsev in Russia, Alfred Tarski in the USA and Abraham Robinson in Britain) that the metatheorems of classical logic could be used to prove mathematical theorems about classes defined in the two ways we have just described. In 1950 both Robinson and Tarski were invited to address the International Congress of Mathematicians at Cambridge Mass. on this new discipline (which as yet had no name – Tarski proposed the name ‘theory of models’ in 1954)[^tarski-1954]. The conclusion of Robinson’s address to that Congress is worth quoting:

> [The] concrete examples produced in the present paper will have shown that contemporary symbolic logic can produce useful tools – though by no means omnipotent ones – for the development of actual mathematics, more particularly for the development of algebra and, it would appear, of algebraic geometry. This is the realisation of an ambition which was expressed by Leibniz in a letter to Huyghens as long ago as 1679. (Robinson 1952, 694)[^robinson-1952]

In fact Mal’tsev had already made quite deep applications of model theory in group theory several years earlier, but under the political conditions of the time his work in Russia was not yet known in the West. By the end of the twentieth century, Robinson’s hopes had been amply fulfilled; see the entry on [first-order model theory](../m/modeltheory-fo.md).

There are at least two other kinds of definition in model theory besides these two above. The third is known as *interpretation* (a special case of the interpretations that we began with). Here we start with a structure $A$, and we build another structure $B$ whose signature need not be related to that of $A$, by defining the domain $X$ of $B$ and all the labelled relations and functions of $B$ to be the relations definable in $A$ by certain formulas with parameters. A further refinement is to find a definable equivalence relation on $X$ and take the domain of $B$ to be not $X$ itself but the set of equivalence classes of this relation. The structure $B$ built in this way is said to be *interpreted in* the structure $A$.

A simple example, again from standard mathematics, is the interpretation of the group $\mathbb{Z}$ of integers in the structure $\mathbb{N}$ consisting of the natural numbers 0, 1, 2 etc. with labels for 0, 1 and +. To construct the domain of $\mathbb{Z}$ we first take the set $X$ of all ordered pairs of natural numbers (clearly a definable relation in $\mathbb{N})$, and on this set $X$ we define the equivalence relation $\sim$ by

$$ (a,b) \sim(c,d) \text{ if and only if } a + d = b + c $$

(again definable). The domain of $\mathbb{Z}$ consists of the equivalence classes of this relation. We define addition on $\mathbb{Z}$ by

$$ (a,b) + (c,d) = (e,f) \text{ if and only if } a + c + f = b + d + e. $$

The equivalence class of $(a,b)$ becomes the integer $a - b$.

When a structure $B$ is interpreted in a structure $A$, every first-order statement about $B$ can be translated back into a first-order statement about $A$, and in this way we can read off the complete theory of $B$ from that of $A$. In fact if we carry out this construction not just for a single structure $A$ but for a family of models of a theory $T$, always using the same defining formulas, then the resulting structures will all be models of a theory $T'$ that can be read off from $T$ and the defining formulas. This gives a precise sense to the statement that the theory $T'$ is *interpreted in* the theory $T$. Philosophers of science have sometimes experimented with this notion of interpretation as a way of making precise what it means for one theory to be reducible to another. But realistic examples of reductions between scientific theories seem generally to be much subtler than this simple-minded model-theoretic idea will allow. See the entry on [intertheory relations in physics](../p/physics-interrelate.md).

The fourth kind of definability is a pair of notions, implicit definability and explicit definability of a particular relation in a theory. See section 3.3 of the entry on [first-order model theory](../m/modeltheory-fo.md).

Unfortunately there used to be a very confused theory about model-theoretic axioms, that also went under the name of implicit definition. By the end of the nineteenth century, mathematical geometry had generally ceased to be a study of space, and it had become the study of classes of structures which satisfy certain ‘geometric’ axioms. Geometric terms like ‘point’, ‘line’ and ‘between’ survived, but only as the primitive symbols in axioms; they no longer had any meaning associated with them. So the old question, whether Euclid’s parallel postulate (as a statement about space) was deducible from Euclid’s other assumptions about space, was no longer interesting to geometers. Instead, geometers showed that if one wrote down an up-to-date version of Euclid’s other assumptions, in the form of a theory $T$, then it was possible to find models of $T$ which fail to satisfy the parallel postulate. (See the entry on [geometry in the 19th century](../g/geometry-19th.md) for the contributions of Lobachevski and Klein to this achievement.) In 1899 David Hilbert published a book in which he constructed such models, using exactly the method of interpretation that we have just described.

Problems arose because of the way that Hilbert and others described what they were doing. The history is complicated, but roughly the following happened. Around the middle of the nineteenth century people noticed, for example, that in an abelian group the minus function is definable in terms of 0 and + (namely: $-a$ is the element $b$ such that $a + b = 0)$. Since this description of minus is in fact one of the axioms defining abelian groups, we can say (using a term taken from J. D. Gergonne, who should not be held responsible for the later use made of it) that the axioms for abelian groups *implicitly define* minus. In the jargon of the time, one said not that the axioms define the function minus, but that they define the *concept* minus. Now suppose we switch around and try to define plus in terms of minus and 0. This way round it can’t be done, since one can have two abelian groups with the same 0 and minus but different plus functions. Rather than say this, the nineteenth century mathematicians concluded that the axioms only partially define plus in terms of minus and 0. Having swallowed that much, they went on to say that the axioms together form an implicit definition of the concepts plus, minus and 0 together, and that this implicit definition is only partial but it says about these concepts precisely as much as we need to know.

One wonders how it could happen that for fifty years nobody challenged this nonsense. In fact some people did challenge it, notably the geometer Moritz Pasch who in section 12 of his *Vorlesungen über Neuere Geometrie* (1882) insisted that geometric axioms tell us nothing whatever about the meanings of ‘point’, ‘line’ etc. Instead, he said, the axioms give us *relations* between the concepts. If one thinks of a structure as a kind of ordered $n$-tuple of sets etc., then a class $\text{Mod}(T)$ becomes an $n$-ary relation, and Pasch’s account agrees with ours. But he was unable to spell out the details, and there is some evidence that his contemporaries (and some more recent commentators) thought he was saying that the axioms may not determine the meanings of ‘point’ and ‘line’, but they do determine those of relational terms such as ‘between’ and ‘incident with’! Frege’s demolition of the implicit definition doctrine was masterly, but it came too late to save Hilbert from saying, at the beginning of his *Grundlagen der Geometrie*, that his axioms give ‘the exact and mathematically adequate description’ of the relations ‘lie’, ‘between’ and ‘congruent’. Fortunately Hilbert’s mathematics speaks for itself, and one can simply bypass these philosophical faux pas. The model-theoretic account that we now take as a correct description of this line of work seems to have surfaced first in the group around Giuseppe Peano in the 1890s, and it reached the English-speaking world through Bertrand Russell’s *Principles of Mathematics* in 1903.

## 3. Model-theoretic consequence

Suppose $L$ is a language of signature $K, T$ is a set of sentences of $L$ and *φ* is a sentence of $L$. Then the relation

$$ \text{Mod}(T) \subseteq \text{Mod}(\phi) $$

expresses that every structure of signature $K$ which is a model of $T$ is also a model of *φ*. This is known as the *model-theoretic consequence relation*, and it is written for short as

$$ T \vDash \phi $$

The double use of $\vDash$ is a misfortune. But in the particular case where $L$ is first-order, the completeness theorem (see the entry on [classical logic](../l/logic-classical.md)) tells us that ‘$T \vDash \phi$’ holds if and only if there is a proof of *φ* from $T$, a relation commonly written

$$ T \vdash \phi $$

Since $\vDash$ and $\vdash$ express exactly the same relation in this case, model theorists often avoid the double use of $\vDash$ by using $\vdash$ for model-theoretic consequence. But since what follows is not confined to first-order languages, safety suggests we stick with $\vDash$ here.

Before the middle of the nineteenth century, textbooks of logic commonly taught the student how to check the validity of an argument (say in English) by showing that it has one of a number of standard forms, or by paraphrasing it into such a form. The standard forms were syntactic and/or semantic forms of argument in English. The process was hazardous: semantic forms are almost by definition not visible on the surface, and there is no purely syntactic form that guarantees validity of an argument. For this reason most of the old textbooks had a long section on ‘fallacies’ – ways in which an invalid argument may seem to be valid.

In 1847 George Boole changed this arrangement. For example, to validate the argument

> All monarchs are human beings. No human beings are infallible. Therefore no infallible beings are monarchs.

Boole would interpret the symbols $P, Q, R$ as names of classes:

> $P$ is the class of all monarchs.
> $Q$ is the class of all human beings.
> $R$ is the class of all infallible beings.

Then he would point out that the original argument paraphrases into a set-theoretic consequence:

$$ (P \subseteq Q), (Q \cap R = 0) \vDash(R \cap P = 0) $$

(This example is from Stanley Jevons, 1869. Boole’s own account is idiosyncratic, but I believe Jevons’ example represents Boole’s intentions accurately.)[^jevons-1869] Today we would write $\forall x(Px \rightarrow Qx)$ rather than $P \subseteq Q$, but this is essentially the standard definition of $P \subseteq Q$, so the difference between us and Boole is slight.

Insofar as they follow Boole, modern textbooks of logic establish that English arguments are valid by reducing them to model-theoretic consequences. Since the class of model-theoretic consequences, at least in first-order logic, has none of the vaguenesses of the old argument forms, textbooks of logic in this style have long since ceased to have a chapter on fallacies.

But there is one warning that survives from the old textbooks: If you formalise your argument in a way that is *not* a model-theoretic consequence, it doesn’t mean the argument is *not valid*. It may only mean that you failed to analyse the concepts in the argument deeply enough before you formalised. The old textbooks used to discuss this in a ragbag section called ‘topics’ (i.e. hints for finding arguments that you might have missed). Here is an example from Peter of Spain’s 13th century *Summulae Logicales*:

> ‘There is a father. Therefore there is a child.’ … Where does the validity of this argument come from? From the relation. The maxim is: When one of a correlated pair is posited, then so is the other.

Hilbert and Ackermann, possibly the textbook that did most to establish the modern style, discuss in their section III.3 a very similar example: ‘If there is a son, then there is a father’. They point out that any attempt to justify this by using the symbolism

$$ \exists xSx \rightarrow \exists xFx $$

is doomed to failure. “A proof of this statement is possible only if we analyze conceptually the meanings of the two predicates which occur”, as they go on to illustrate. And of course the analysis finds precisely the relation that Peter of Spain referred to.

On the other hand if your English argument translates into an invalid model-theoretic consequence, a counterexample to the consequence may well give clues about how you can describe a situation that would make the premises of your argument true and the conclusion false. But this is not guaranteed.

One can raise a number of questions about whether the modern textbook procedure does really capture a sensible notion of logical consequence. For example in Boole’s case the set-theoretic consequences that he relies on are all easily provable by formal proofs in first-order logic, not even using any set-theoretic axioms; and by the completeness theorem (see the entry on [classical logic](../l/logic-classical.md)) the same is true for first-order logic. But for some other logics it is certainly not true. For instance the model-theoretic consequence relation for some logics of time presupposes some facts about the physical structure of time. Also, as Boole himself pointed out, his translation from an English argument to its set-theoretic form requires us to believe that for every property used in the argument, there is a corresponding class of all the things that have the property. This comes dangerously close to Frege’s inconsistent comprehension axiom!

In 1936 Alfred Tarski proposed a definition of logical consequence for arguments in a fully interpreted formal language. His proposal was that an argument is valid if and only if: under any allowed reinterpretation of its nonlogical symbols, if the premises are true then so is the conclusion. Tarski assumed that the class of allowed reinterpretations could be read off from the semantics of the language, as set out in his [truth definition](../t/tarski-truth.md). He left it undetermined what symbols count as nonlogical; in fact he hoped that this freedom would allow one to define different kinds of necessity, perhaps separating ‘logical’ from ‘analytic’. One thing that makes Tarski’s proposal difficult to evaluate is that he completely ignores the question we discussed above, of analysing the concepts to reach all the logical connections between them. The only plausible explanation I can see for this lies in his parenthetical remark about

> the necessity of eliminating any defined signs which may possibly occur in the sentences concerned, i.e. of replacing them by primitive signs.

This suggests to me that he wants his primitive signs to be *by stipulation* unanalysable. But then by stipulation it will be purely accidental if his notion of logical consequence captures everything one would normally count as a logical consequence.

Historians note a resemblance between Tarski’s proposal and one in section 147 of Bernard Bolzano’s *Wissenschaftslehre* of 1837. Like Tarski, Bolzano defines the validity of a proposition in terms of the truth of a family of related propositions. Unlike Tarski, Bolzano makes his proposal for propositions in the vernacular, not for sentences of a formal language with a precisely defined semantics.

On all of this section, see also the entry on [logical consequence](../l/logical-consequence.md).

## 4. Expressive strength

A sentence $S$ defines its class $\text{Mod}(S)$ of models. Given two languages $L$ and $L'$, we can compare them by asking whether every class $\text{Mod}(S)$, with $S$ a sentence of $L$, is also a class of the form $\text{Mod}(S')$ where $S'$ is a sentence of $L'$. If the answer is Yes, we say that $L$ is *reducible to* $L'$, or that $L'$ is *at least as expressive as* $L$.

For example if $L$ is a first-order language with identity, whose signature consists of 1-ary predicate symbols, and $L'$ is the language whose sentences consist of the four syllogistic forms (All $A$ are $B$, Some $A$ are $B$, No $A$ are $B$, Some $A$ are not $B)$ using the same predicate symbols, then $L'$ is reducible to $L$, because the syllogistic forms are expressible in first-order logic. (There are some quarrels about which is the right way to express them; see the entry on the traditional [square of opposition](../s/square.md).) But the first-order language $L$ is certainly not reducible to the language $L'$ of syllogisms, since in $L$ we can write down a sentence saying that exactly three elements satisfy $Px$, and there is no way of saying this using just the syllogistic forms. Or moving the other way, if we form a third language $L''$ by adding to $L$ the quantifier $Qx$ with the meaning “There are uncountably many elements $x$ such that …”, then trivially $L$ is reducible to $L''$, but the downward Loewenheim-Skolem theorem shows at once that $L''$ is not reducible to $L$.

These notions are useful for analysing the strength of database query languages. We can think of the possible states of a database as structures, and a simple Yes/No query becomes a sentence that elicits the answer Yes if the database is a model of it and No otherwise. If one database query language is not reducible to another, then the first can express some query that can’t be expressed in the second.

So we need techniques for comparing the expressive strengths of languages. One of the most powerful techniques available consists of the back-and-forth games of Ehrenfeucht and Fraïssé between the two players Spoiler and Duplicator; see the entry on [logic and games](../l/logic-games.md) for details. Imagine for example that we play the usual first-order back-and-forth game $G$ between two structures $A$ and $B$. The theory of these games establishes that if some first-order sentence *φ* is true in exactly one of $A$ and $B$, then there is a number $n$, calculable from *φ*, with the property that Spoiler has a strategy for $G$ that will guarantee that he wins in at most $n$ steps. So conversely, to show that first-order logic can’t distinguish between $A$ and $B$, it suffices to show that for every finite $n$, Duplicator has a strategy that will guarantee she doesn’t lose $G$ in the first $n$ steps. If we succeed in showing this, it follows that any language which does distinguish between $A$ and $B$ is not reducible to the first-order language of the structures $A$ and $B$.

These back-and-forth games are immensely flexible. For a start, they make just as much sense on finite structures as they do on infinite; many other techniques of classical model theory assume that the structures are infinite. They can also be adapted smoothly to many non-first-order languages.

In 1969 Per Lindström used back-and-forth games to give some abstract characterisations of first-order logic in terms of its expressive power. One of his theorems says that if $L$ is a language with a signature $K, L$ is closed under all the first-order syntactic operations, and $L$ obeys the downward Loewenheim-Skolem theorem for single sentences, and the compactness theorem, then $L$ is reducible to the first-order language of signature $K$. These theorems are very attractive; see Chapter XII of Ebbinghaus, Flum and Thomas for a good account. But they have never quite lived up to their promise. It has been hard to find any similar characterisations of other logics. Even for first-order logic it is a little hard to see exactly what the characterisations tell us. But very roughly speaking, they tell us that first-order logic is the unique logic with two properties: (1) we can use it to express arbitrarily complicated things about finite patterns, and (2) it is hopeless for discriminating between one infinite cardinal and another.

These two properties (1) and (2) are just the properties of first-order logic that allowed Abraham Robinson to build his *nonstandard analysis*. The background is that Leibniz, when he invented differential and integral calculus, used infinitesimals, i.e. numbers that are greater than 0 and smaller than all of 1/2, 1/3, 1/4 etc. Unfortunately there are no such real numbers. During the nineteenth century all definitions and proofs in the Leibniz style were rewritten to talk of limits instead of infinitesimals. Now let $\mathbb{R}$ be the structure consisting of the field of real numbers together with any structural features we care to give names to: certainly plus and times, maybe the ordering, the set of integers, the functions sin and log, etc. Let $L$ be the first-order language whose signature is that of $\mathbb{R}$. Because of the expressive strength of $L$, we can write down any number of theorems of calculus as sentences of $L$. Because of the expressive weakness of $L$, there is no way that we can express in $L$ that $\mathbb{R}$ has no infinitesimals. In fact Robinson used the compactness theorem to build a structure $\mathbb{R}'$ that is a model of exactly the same sentences of $L$ as $\mathbb{R}$, but which has infinitesimals. As Robinson showed, we can copy Leibniz’s arguments using the infinitesimals in $\mathbb{R}'$, and so prove that various theorems of calculus are true in $\mathbb{R}'$. But these theorems are expressible in $L$, so they must also be true in $\mathbb{R}$.

Since arguments using infinitesimals are usually easier to visualise than arguments using limits, nonstandard analysis is a helpful tool for mathematical analysts. Jacques Fleuriot in his Ph.D. thesis (2001) automated the proof theory of nonstandard analysis and used it to mechanise some of the proofs in Newton’s *Principia*.

## 5. Continuous Model Theory

Continuous model theory, or continuous logic, has developed prominence since around 2005 as a variant of first-order model theory particularly well-suited for the logic of functional analysis, when dealing with the logic of objects such as Banach spaces, Hilbert spaces, and $C^*$-algebras. However it is a flexible tool, with an important place in general model theory. A key feature is that the Compactness Theorem holds in continuous model theory. The theory builds on earlier work of Chang and Keisler, Henson, and others, and can be viewed as part of a broader tradition on many-valued logics, that is, logic where $\{{\rm True}, {\rm False}\}$ (or $\{0,1\}$) is replaced by a possibly-infinite set of truth values. There are several closely-related presentations of the theory, with the connections well-summarised in a 2024 book by Pillay. Below, an overview is given of the presentation of continuous logic for example in a 2008 survey by Ben Yaacov, Berenstein, Henson, and Usvyatsov, but there are several variants.

The set of truth values will be the interval $[0,1]$ in the real numbers, with 0 corresponding to ‘True’ and 1 to ‘False’. Analogously to first-order logic, a ‘language’ $L$ of continuous logic consists of logical symbols and non-logical symbols. The logical symbols are again parentheses, commas, variable symbols, propositional connectives, and quantifiers, but in continuous model theory, propositional connectives correspond to continuous functions $[0,1]^n \to [0,1]$ (for all $n$), and quantifiers take the form ${\rm inf}$ and ${\rm sup}$ (corresponding respectively to the existential quantifier $\exists$ and the universal quantifier $\forall$ of first-order logic). In principle, we here have as propositional connectives *all* continuous functions $[0,1]^n \to [0,1]$ for all $n$, so there are uncountably many ‘propositional connectives’. However, for most purposes one can make do with a finite carefully chosen set of such continuous functions, and, after closing under projections and compositions, approximate arbitrarily well any continuous function $[0,1]^n\to [0,1]$. This is analogous to the fact that in ordinary propositional logic, *any* propositional function $\{T,F\}\to \{T,F\}$ can be built from the connectives $\wedge, \neg$.

As with first-order logic, the non-logical symbols consist of predicate symbols, function symbols each equipped as in first-order logic with an ‘arity’ (the number of arguments), and also equipped with a ‘modulus of uniform continuity’; we may also have some constant symbols. In place of = in classical first order logic, we also have a symbol $d$, intended to denote a real-valued metric, or concept of distance, taking values in $[0,1]$. This is viewed as a privileged binary predicate symbol.

Given such a language $L$, an *$L$-structure* will consist of a set $M$ equipped with a metric $d^M$ (interpreting the above special predicate symbol $d$), taking values in the interval $[0,1]$, such that $(M,d^M)$ is *complete*, that is, every Cauchy sequence in $M$ converges to an element of $M$. Each predicate symbol $P$ of arity $n$ is interpreted by a function $P^M:M^n\to [0,1]$ which is uniformly continuous with the appropriate modulus of continuity; this is a natural extension of first-order logic, in which the interpretation in $M$ of an $n$-ary predicate $P$ could be viewed as a function $P^M:M^n \to \{0,1\}$. Likewise, every function symbol $F$ of arity $n$ will be interpreted by a uniformly continuous function (with the appropriate modulus of continuity) $F^M:M^n \to M$, and every constant symbol $c$ will be interpreted by some $c^M\in M$.

In classical first-order logic, we build inductively *terms* and *formulas*. We do the same here. So variable symbols and constant symbols are terms, and if $t_1,\ldots,t_n$ are terms and $f$ is an $n$-ary function symbol, then $f(t_1,\ldots, t_n)$ is a term. For formulas, an atomic formula (the base case of the inductive definition) is one of the form $P(t_1,\ldots,t_n)$ where $P$ is an $n$-ary predicate (which might be the binary metric symbol $d$) and $t_1,\ldots,t_n$ are terms. As the inductive step, if $\phi_1,\ldots,\phi_n$ are formulas and $F:[0,1]^n \to [0,1]$ is a propositional connective, then $F(\phi_1,\ldots,\phi_n)$ is a formula. Likewise, for the quantifier step, if *φ* is a formula and $x$ is a variable, then ${\rm sup}_x\phi$ and ${\rm inf}_x\phi$ are formulas. We define free variables in analogy with first order logic, and a *sentence* is a formula with no free variables.

The above summarises the syntax. For the semantics, given an $L$-structure $M$ and elements $a_1,\ldots,a_m\in M$, and variables $x_1,\ldots,x_m$, if $t$ is a term with variables from $x_1,\ldots,x_m$, then the interpretation of $t$ in $M$ under the assignment of the $a_i$ to the $x_i$ is an element of $M$, defined inductively as for first order logic; intuitively, the $a_i$ are substituted for the $x_i$ and the term evaluated, rather like evaluating a polynomial when values are substituted for the variables. The interpretation of the formula $\phi(x_1,\ldots,x_m)$ in $M$, under the interpretation of the $x_i$ by elements $a_i\in M$, will be an element $\phi(M)(a_1,\ldots,a_m)$ of $[0,1]$. This is defined inductively, and as a base case, if *φ* is the atomic formula $P(t_1,\ldots,t_n)$ where the variables for $t_1,\ldots,t_n$ are from $x_1,\ldots,x_m$, then $\phi(M)(a_1,\ldots,a_m)$ is the element $P^M(t_1^M(a_1,\ldots,a_m),\ldots, t_n^M(a_1,\ldots,a_m))$. We omit the details for the inductive step. Thus a formula *φ* in free variables $x_1,\ldots,x_m$ will determine a function $M^m\to [0,1]$, and if *σ* is a sentence, then $\sigma^M$ is just a value in $[0,1]$; this is just as in first-order logic, where for a sentence *σ*, the value of $\sigma^M$ would be $0$ or $1$ (‘True’ or ‘False’, respectively).

An important further concept is that of a *condition*, that is, an expression of the form $\phi=0$ where *φ* is a formula. If *φ* is a sentence, we call the expression $\phi=0$ a *closed condition*. If *φ* has free variables $x_1,\ldots,x_m$, and $a_1,\ldots,a_m\in M$, then we say $\phi=0$ is *true* of $a_1,\ldots,a_m$ in $M$ and write $M\models \phi[a_1,\ldots,a_m]=0$ if the element $\phi^M(a_1,\ldots,a_m)$ of $[0,1]$ is 0. We can now define the *theory* of $M$ to be the set of closed conditions which are true in $M$; we say that $M$ *is a model* of these closed conditions.

Many of the tools and concepts of first-order logic have versions that can be developed in this framework too, though there are often subtleties. For example, there is a notion of *metric ultraproduct* in continuous logic, a version of Łos’s Theorem, and hence a Compactness Theorem: namely, if a set of closed conditions is finitely satisfiable (that is, every finite subset has a model), then it has a model. Other concepts such as that of *stable* formula and stable theory can also be developed. There is a rich supply of important examples often from functional analysis, hard to treat in first-order logic, whose model theory can be smoothly developed in this setting. For example, in continuous logic there is a complete and stable theory of real infinite-dimensional Hilbert spaces, and likewise a complete stable theory of atomless probability spaces. A rich model theory of $C^*$-algebras has been developed in continuous logic, and the framework also has strong interactions with descriptive set theory and topological dynamics. Continuous logic is another flexible tool and, for example, leads to the treatment of ‘probability logic’ adopted by Hrushovski to develop the model theory of ‘approximate equivalence relations’. The latter builds on the theory of ‘approximate subgroups’ in additive combinatorics, and yields many results, such as measure-theoretic statements about the amalgamation of families of sets in a structure.

## 6. Models and modelling

To *model* a phenomenon is to construct a formal theory that describes and explains it. In a closely related sense, you *model* a system or structure that you plan to build, by writing a description of it. These are very different senses of ‘model’ from that in model theory: the ‘model’ of the phenomenon or the system is not a structure but a theory, often in a formal language. The *Unified Modeling Language*, UML for short, is a formal language designed for just this purpose. It’s reported that the Australian Navy once hired a model theorist for a job ‘modelling hydrodynamic phenomena’. (Please don’t enlighten them!)

A little history will show how the word ‘model’ came to have these two different uses. In late Latin a ‘modellus’ was a measuring device, for example to measure water or milk. By the vagaries of language, the word generated three different words in English: mould, module, model. Often a device that measures out a quantity of a substance also imposes a form on the substance. We see this with a cheese mould, and also with the metal letters (called ‘moduli’ in the early 17th century) that carry ink to paper in printing. So ‘model’ comes to mean an object in hand that expresses the design of some other objects in the world: the artist’s model carries the form that the artist depicts, and Christopher Wren’s ‘module’ of St Paul’s Cathedral serves to guide the builders.

Already by the late 17th century the word ‘model’ could mean an object that shows the form, not of real-world objects, but of mathematical constructs. Leibniz boasted that he didn’t need models in order to do mathematics. Other mathematicians were happy to use plaster or metal models of interesting surfaces. The models of model theory first appeared as abstract versions of this kind of model, with theories in place of the defining equation of a surface. On the other hand one could stay with real-world objects but show their form through a theory rather than a physical copy in hand; ‘modelling’ is building such a theory.

We have a confusing halfway situation when a scientist describes a phenomenon in the world by an equation, for example a differential equation with exponential functions as solutions. Is the model the theory consisting of the equation, or are these exponential functions themselves models of the phenomenon? Examples of this kind, where theory and structures give essentially the same information, provide some support for Patrick Suppes’ claim that “the meaning of the concept of model is the same in mathematics and the empirical sciences” (1969, 12). Several philosophers of science have pursued the idea of using an informal version of model-theoretic models for scientific modelling. Sometimes the models are described as non-linguistic – this might be hard to reconcile with our definition of models in section 1 above.

Cognitive science is one area where the difference between models and modelling tends to become blurred. A central question of cognitive science is how we represent facts or possibilities in our minds. If one formalises these mental representations, they become something like ‘models of phenomena’. But it is a serious hypothesis that in fact our mental representations have a good deal in common with simple set-theoretic structures, so that they are ‘models’ in the model-theoretic sense too. In 1983 two influential works of cognitive science were published, both under the title *Mental Models*. The first, edited by Dedre Gentner and Albert Stevens, was about people’s ‘conceptualizations’ of the elementary facts of physics; it belongs squarely in the world of ‘modelling of phenomena’. The second, by Philip Johnson-Laird, is largely about reasoning, and makes several appeals to ‘model-theoretic semantics’ in our sense. Researchers in the Johnson-Laird tradition tend to refer to their approach as ‘model theory’, and to see it as allied in some sense to what we have called model theory.

Pictures and diagrams seem at first to hover in the middle ground between theories and models. In practice model theorists often draw themselves pictures of structures, and use the pictures to think about the structures. On the other hand pictures don’t generally carry the labelling that is an essential feature of model-theoretic structures. There is a fast growing body of work on reasoning with diagrams, and the overwhelming tendency of this work is to see pictures and diagrams as a form of language rather than as a form of structure. For example Eric Hammer and Norman Danner (1996) describe a ‘model theory of Venn diagrams’; the Venn diagrams themselves are the syntax, and the model theory is a set-theoretical explanation of their meaning. (A curious counterexample is the horizontal line diagrams of the 12th century Baghdad Jewish scholar Abū l-Barakāt they represent structures and not propositions, and Abū l-Barakāt uses them to express model-theoretic consequence in syllogisms. Further details are in Hodges 2018 on model-theoretic consequence.)

The model theorist Yuri Gurevich introduced *abstract state machines* (ASMs) as a way of using model-theoretic ideas for specification in computer science. According to the Abstract State Machine website (see Other Internet Resources below),

> any algorithm can be modeled at its natural abstraction level by an appropriate ASM. … ASMs use classical mathematical structures to describe states of a computation; structures are well-understood, precise models.

The book of Börger and Stärk cited below is an authoritative account of ASMs and their uses.

Today you can make your name and fortune by finding a good representation system. There is no reason to expect that every such system will fit neatly into the syntax/semantics framework of model theory, but it will be surprising if model-theoretic ideas don’t continue to make a major contribution in this area.

## 7. Model theory as a source of philosophical questions

The sections above considered some of the basic ideas that fed into the creation of model theory, noting some ways in which these ideas appeared either in mathematical model theory or in other disciplines that made use of model theory. None of this is particularly philosophical, except in the broad sense that philosophers work with ideas. But as mathematical model theory has become more familiar to philosophers, it has increasingly become a source of material for philosophical questions. In 2018 two books appeared that directly addressed this philosophical use of model theory, though in very different ways.

In the first book, Button and Walsh 2018, the authors present an invitation to the reader to help create a discipline, ‘philosophy and model theory’, which is gradually coming into existence. (This is partly belied by the large amount of carefully-worked material in the book.) Mathematics in general is a source of fundamental philosophical worries. For example mathematicians refer to entities that we have no causal interaction with (such as the number π or the set of real numbers), and this creates questions about how we can identify these entities to ourselves or each other, and how we can discover facts about them. These problems are not new or peculiar to model theory; but mathematical model theory is the part of mathematics most concerned with ‘reference’ and ‘isomorphism types’ and ‘indiscernibility’, notions which go directly to the philosophical problem areas. The authors give clear analyses of exactly what the issues are in key discussions in these areas.

The second book, Baldwin 2018, presents mathematical model theory of the period from 1970 to today as a source of material for the discipline of philosophy of mathematical practice. This discipline studies the work of particular mathematicians within their historical context, and asks such questions as: Why did this mathematician prefer classifications in terms of *X* to classifications in terms of *Y*? Why did this group of mathematical researchers choose to formalise their subject matter using such-and-such a language or set of symbols? How did they decide what to formalise and what to leave unformalised? The discipline is partly historical, but it looks for conceptual justifications of the historical choices made. (See the entries [mathematical style](../m/mathematical-style.md) and [explanation in mathematics](../m/mathematics-explanation.md).) Baldwin has a long history of work in mathematical model theory, so he can answer questions like those above from personal knowledge. This book gives a rich supply of examples, explained with helpful pictures and remarkably little technical notation.

## References（引用注释）

> 原文参考文献已转为脚注引用：文内“作者-年份”引用组后附 [^key] 标记，完整条目见本文末脚注定义。

### Introductory texts

### Model-theoretic definition

### Model-theoretic consequence

### Expressive strength

### Continuous Model Theory

### Models and modelling

### Philosophy of model theory

## Academic Tools

> <table class="vert-top"> <tr> <td><img src="../../symbols/sepman-icon.jpg" alt="sep man icon" /></td> <td><a href="https://plato.stanford.edu/cgi-bin/encyclopedia/archinfo.cgi?entry=model-theory" target="other">How to cite this entry</a>.</td> </tr> <tr> <td><img src="../../symbols/sepman-icon.jpg" alt="sep man icon" /></td> <td><a href="https://leibniz.stanford.edu/friends/preview/model-theory/" target="other">Preview the PDF version of this entry</a> at the <a href="https://leibniz.stanford.edu/friends/" target="other">Friends of the SEP Society</a>.</td> </tr> <tr> <td><img src="../../symbols/inpho.png" alt="inpho icon" /></td> <td><a href="https://www.inphoproject.org/entity?sep=model-theory&amp;redirect=True" target="other">Look up topics and thinkers related to this entry</a> at the Internet Philosophy Ontology Project (InPhO).</td> </tr> <tr> <td><img src="../../symbols/pp.gif" alt="phil papers icon" /></td> <td><a href="https://philpapers.org/sep/model-theory/" target="other">Enhanced bibliography for this entry</a> at <a href="https://philpapers.org/" target="other">PhilPapers</a>, with links to its database.</td> </tr> </table>

## Other Internet Resources

* [mentalmodelsblog: Mental Models in Human Thinking and Reasoning](http://mentalmodelsblog.wordpress.com/), by Ruth Byrne.
* [Algorithmic Model Theory](https://logic.rwth-aachen.de/Research/AlMoTh/index.html.en), by E. Graedel, D. Berwanger and M. Hoelzel (Mathematische Grundlagen der Informatik, RWTH Aachen)
* [Abstract State Machines](http://www.eecs.umich.edu/gasm/intro.html), by Jim Huggins (no longer maintained)

## Related Entries

[diagrams: and diagrammatical reasoning](../d/diagrams.md) | [geometry: in the 19th century](../g/geometry-19th.md) | [logic: classical](../l/logic-classical.md) | [logical consequence](../l/logical-consequence.md) | [logical truth](../l/logical-truth.md) | [mathematics, philosophy of](../p/philosophy-mathematics.md) | [models in science](../m/models-science.md) | [physics: intertheory relations in](../p/physics-interrelate.md) | [physics: structuralism in](../p/physics-structuralism.md) | [square of opposition](../s/square.md) | [Tarski, Alfred](../t/tarski.md) | [Tarski, Alfred: truth definitions](../t/tarski-truth.md)

[^doets-1996]: Doets, K., 1996, *Basic Model Theory*, Stanford: CSLI Publications.

[^hodges-1997]: Hodges, W., 1997, *A Shorter Model Theory*, Cambridge: Cambridge University Press.

[^kirby-2019]: Kirby, J., 2019, *An Invitation to Model Theory*, Cambridge: Cambridge University Press.

[^manzano-1999]: Manzano, M., 1999, *Model Theory*, Oxford: Oxford University Press.

[^rothmaler-2000]: Rothmaler, P., 2000, *Introduction to Model Theory*, Amsterdam: Gordon and Breach.

[^frege-1906]: Frege, G., 1906, “Grundlagen der Geometrie”, *Jahresbericht der deutschen Mathematikervereinigung*, 15: 293–309, 377–403, 423–430.

[^gergonne-1818]: Gergonne, J., 1818, “Essai sur la théorie de la définition”, *Annales de Mathématiques Pures et Appliquées*, 9: 1–35.

[^hilbert-1899]: Hilbert, D., 1899, *Grundlagen der Geometrie*, Leipzig: Teubner.

[^hodges-2008]: Hodges, W., 2008, “Tarski’s Theory of Definition”, in D. Patterson (ed.), *New Essays on Tarski and Philosophy*, Oxford: Oxford University Press, pp. 94–132.

[^lascar-1998]: Lascar, D., 1998, “Perspective Historique sur les Rapports entre la Théorie des Modèles et L’algèbre”, *Revue d’histoire des mathématiques*, 4: 237–260.

[^mancosu-2009]: Mancosu, P., R. Zach, and C. Badesa, 2009, “The Development of Mathematical Logic from Russell to Tarski”, in L. Haaparanta (ed.), *The Development of Modern Logic*, Oxford: Oxford University Press, pp. 318–470.

[^pasch-1882]: Pasch, M., 1882, *Vorlesungen über Neuere Geometrie*, Berlin: Springer-Verlag.

[^robinson-1952]: Robinson, A., 1952, “On the Application of Symbolic Logic to Algebra”, *Proceedings of the International Congress of Mathematicians* (Cambridge, MA, 1950, Volume 1), Providence, RI: American Mathematical Society, pp. 686–694.

[^russell-1903]: Russell, B., 1903, *Principles of Mathematics*, first edition, London: George Allen & Unwin.

[^suppes-1957]: Suppes, P., 1957, “Theory of Definition” in *Introduction to Logic* (Chapter 8), Princeton, NJ: Van Nostrand.

[^tarski-1954]: Tarski, A., 1954, “Contributions to the Theory of Models, I”, *Indagationes Mathematicae*, 16: 572–581.

[^blanchette-1996]: Blanchette, P., 1996, “Frege and Hilbert on Consistency”, *The Journal of Philosophy*, 93: 317–336.

[^blanchette-2012]: –––, 2012, *Frege’s Conception of Logic*, New York: Oxford University Press.

[^bolzano-1837]: Bolzano, B., 1837, *Wissenschaftslehre*. *Versuch einer ausführlichen und grösstentheils neuen Darstellung der Logik mit steter Rücksicht auf deren bisherige Bearbeiter*, 4 volumes, Sulzbach: J. E. v. Seidel.

[^boole-1847]: Boole, G., 1847, *The Mathematical Analysis of Logic*, Cambridge: Macmillan, Barclay and Macmillan.

[^etchemendy-1990]: Etchemendy, J., 1990, *The Concept of Logical Consequence*, Cambridge, MA: Harvard University Press.

[^frege-1971]: Frege, G., 1971, *On the Foundations of Geometry, and Formal Theories of Arithmetic*, E. Kluge (trans.), New Haven: Yale University Press.

[^gómez-torrente-1996]: Gómez-Torrente, M., 1996, “Tarski on Logical Consequence”, *Notre Dame Journal of Formal Logic*, 37: 125–151.

[^hodges-2004]: Hodges, W., 2004, “The Importance and Neglect of Conceptual Analysis: Hilbert-Ackermann iii.3”, in V. Hendricks *et al*. (eds.), *First-Order Logic Revisited*, Berlin: Logos, pp. 129–153.

[^hodges-2018]: –––, 2018, “Two Early Arabic Applications of Model-theoretic Consequence”, *Logica Universalis*, 12: 37–54.

[^jevons-1869]: Jevons, Stanley, 1869, *The Substitution of Similars: The True Principle of Reasoning, Derived from a Modification of Aristotle's Dictum*, London: Macmillan.

[^kreisel-1969]: Kreisel, G., 1969, “Informal Rigour and Completeness Proofs”, in J. Hintikka (ed.), *The Philosophy of Mathematics*, London: Oxford University Press, pp. 78–94.

[^tarski-1983]: Tarski, A., 1983, “On the Concept of Logical Consequence”, translated in A. Tarski, *Logic, Semantics, Metamathematics*, J. Corcoran (ed.), Indianapolis: Hackett, pp. 409–420.

[^benthem-1991]: van Benthem, J., 1991 [1983], *The Logic of Time: A Model-Theoretic Investigation into the Varieties of Temporal Ontology and Temporal Discourse*, Dordrecht: Reidel, 1983; second edition, Springer, 1991.

[^cutland-2009]: Cutland, N., 2009, *Nonstandard Analysis and its Applications*, Cambridge: Cambridge University Press.

[^ebbinghaus-1999]: Ebbinghaus, H.-D., and J. Flum, 1999, *Finite Model Theory*, Berlin: Springer-Verlag.

[^ebbinghaus-1984]: Ebbinghaus, H.-D., J. Flum, and W. Thomas, 1984, *Mathematical Logic*, New York: Springer-Verlag.

[^fleuriot-2001]: Fleuriot, J., 2001, *A Combination of Geometry Theorem Proving and Nonstandard Analysis, with Application to Newton’s Principia*, New York: Springer-Verlag.

[^immerman-1999]: Immerman, N., 1999, *Descriptive Complexity*, New York: Springer-Verlag.

[^libkin-2004]: Libkin, L., 2004, *Elements of Finite Model Theory*, Berlin: Springer-Verlag.

[^lindström-1969]: Lindström, P., 1969, “On Extensions of Elementary logic”, *Theoria*, 35: 1–11.

[^loeb-2000]: Loeb, P., and M. Wolff (eds.), 2000, *Nonstandard Analysis for the Working Mathematician*, Dordrecht: Kluwer.

[^robinson-1967]: Robinson, A., 1967, “The Metaphysics of the Calculus”, in *Problems in the Philosophy of Mathematics*, I. Lakatos (ed.), Amsterdam: North-Holland, pp. 28–40.

[^ben-2008]: Ben Yaacov, I., A. Berenstein, W. Henson, and A. Usvyatsov, 2008, “Model Theory for Metric Structures”, in *Model Theory with Applications to Algebra and Analysis* (Volume 2) (London Mathematical Society Lecture Notes 350), Cambridge: Cambridge University Press, pp. 315–427.

[^ben-2010]: Ben Yaacov, I., and A. Usvyatsov, 2010, “Continuous First Order Logic and Local Stability”, *Transactions of the American Mathematical Society*, 362(10): 5213–5259.

[^chang-1966]: Chang, C., and H. Keisler, 1966, *Continuous Model Theory* (Annals of Mathematical Studies: Number 58), Princeton: Princeton University Press.

[^farah-2021]: Farah, I., B. Hart, M. Lupino, L. Robert, A. Tikuisis, A. Vignati, and W. Winter, 2021, “Model theory of *C*\*-algebras”, *Memoirs of the American Mathematical Society*, 271(1324): viii + 127pp.

[^hrushovski-2024]: Hrushovski, E., 2024, “Approximate equivalence relations”, *Model Theory*, 3(2): 317–416.

[^pillay-2024]: Pillay, A., 2024, *Topics in Model Theory*, Hackensack, NJ: World Scientific Publishing Co.

[^allwein-1996]: Allwein, G., and J. Barwise (eds.), 1996, *Logical Reasoning with Diagrams*, New York: Oxford University Press.

[^börger-2003]: Börger, E., and R. Stärk, 2003, *Abstract State Machines: A Method for High-Level System Design and Analysis*, Berlin: Springer-Verlag.

[^fowler-2000]: Fowler, M., 2000, *UML Distilled*, Boston: Addison-Wesley.

[^garnham-2001]: Garnham, A., 2001, *Mental Models and the Interpretation of Anaphora*, Philadelphia: Taylor and Francis.

[^gentner-1983]: Gentner, D., and A. Stevens (eds.), 1983, *Mental Models*, Hillsdale, NJ: Lawrence Erlbaum.

[^gurevich-1993]: Gurevich, Yuri, 1993, “Evolving Algebras: An Attempt to Discover Semantics”, in E. Börger (ed.), *Specification and Validation Methods*, Oxford: Oxford University Press, pp. 9–36.

[^hammer-1996]: Hammer, E., and N. Danner, 1996, “Towards a Model Theory of Venn Diagrams”, in Allwein and Barwise (eds.) 1996, pp. 109–128.

[^johnson-laird-1983]: Johnson-Laird, P., 1983, *Mental Models: Towards a cognitive science of language, inference, and consciousness*, Cambridge: Cambridge University Press.

[^meijers-2009]: Meijers, A. (ed.), 2009, *Philosophy of Technology and Engineering Sciences*, Amsterdam: Elsevier; see chapters W. Hodges, “Functional modelling and mathematical models”; R. Müller, “The Notion of a Model, Theories of Models and History”; and N. Nersessian, “Model Based Reasoning in Interdisciplinary Engineering”.

[^moktefi-2013]: Moktefi, A., and S.-J. Shin (eds.), 2013, *Visual Reasoning with Diagrams*, Basel: Birkhäuser.

[^morgan-1999]: Morgan, M. S., and M. Morrison (eds.), 1999, *Models as Mediators*, Cambridge: Cambridge University Press.

[^pullum-2001]: Pullum, G. K., and B. C. Scholz, 2001, “On the Distinction Between Model-theoretic and Generative-enumerative Syntactic Frameworks”, in *Logical Aspects of Computational Linguistics* (Lecture Notes in Computer Science: Volume 2099), P. De Groote *et al*. (eds.), Berlin: Springer-Verlag, pp. 17–43.

[^stenning-2002]: Stenning, K., 2002, *Seeing Reason*, Oxford: Oxford University Press.

[^suppes-1969]: Suppes, P., 1969, *Studies in the Methodology and Foundations of Science*, Dordrecht: Reidel.

[^baldwin-2018]: Baldwin, J., 2018, *Model Theory and the Philosophy of Mathematical Practice: Formalization without Foundationalism*, Cambridge: Cambridge University Press.

[^button-2018]: Button, T., and W. Walsh, 2018, *Philosophy and Model Theory*, Oxford: Oxford University Press.
