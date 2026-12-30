# axiom-choice — choice-and-type-theory（supplement）

> （《axiom-choice》词条补充材料，源：plato.stanford.edu/entries/axiom-choice/choice-and-type-theory.html）

## Supplement to The Axiom of Choice

## The Axiom of Choice in Type Theory

In conclusion, we examine the role of the Axiom of Choice in type theory. The type theory we consider here is the *constructive dependent type theory* (**CDTT**) introduced[^note-sup1] by Per Martin-Löf (1975, 1982, 1984) . This theory is both predicative (so that in particular it lacks a type of propositions), and based on intuitionistic logic[^note-sup2]. Also, as its name indicates, it contains *dependent* types, wherein types can depend on, or “vary over” other types. Type symbols may accordingly take the form ${\mathbf{B}}(x)$, with $x$ a variable of a given type ${\mathbf{A}}: {\mathbf{B}}(x)$ is then a type dependent on or varying over the type ${\mathbf{A}}$. It is through the presence of dependent types that *AC* becomes expressible in **CDTT**.

**CDTT** embodies the so-called *propositions-as- types* doctrine, the central thesis of which is that each proposition is to be *identified* with the type, set, or assemblage of its proofs[^note-sup3]. As a result, such proof types, or sets of proofs, have to be accounted the *only* types, or sets. Strikingly, then, in the propositions-as-types doctrine, a type, or set, simply *is* the type, or set, of proofs of a proposition, and, reciprocally, a proposition *is* just the type, or set, of its proofs.

It turns out that **ACL**, the “logical” form of the axiom of choice, is not merely formulable in **CDTT**, *but actually derivable* in it. To see this, we need to outline the correspondence between logical operators and operations on types in **CDTT** obtained by implementing the “propositions-as-types” doctrine. This is most simply done by sketching Tait’s [1994] exposition of the idea in set-theoretic terms. To begin with, consider two propositions/types/sets ${\mathbf{A}}$ and ${\mathbf{B}}$. What should be required of a proof $f$ of, for example, the implication ${\mathbf{A}} {\mathbf{\rightarrow}} {\mathbf{B}}$? Just that, given any proof $x$ of ${\mathbf{A}}$, $f$ should yield a proof of ${\mathbf{B}}$, that is, $f$ should be a function from ${\mathbf{A}}$ to ${\mathbf{B}}$. In other words, the proposition ${\mathbf{A}} {\mathbf{\rightarrow}} {\mathbf{B}}$ is just the type of functions from ${\mathbf{A}}$ to ${\mathbf{B}}$:

$$ {\mathbf{A}} {\mathbf{\rightarrow}} {\mathbf{B}} = {\mathbf{B}}^{{\mathbf{A}}} $$

Similarly, all that should be required of a proof $c$ of the conjunction ${\mathbf{A}} \wedge {\mathbf{B}}$ is that it should yield proofs $x$ and $y$ of ${\mathbf{A}}$ and ${\mathbf{B}}$, respectively. From this point of view ${\mathbf{A}} \wedge {\mathbf{B}}$ is accordingly just the type ${\mathbf{A}} \times {\mathbf{B}}$ of all pairs $(x, y)$, with $x$ of type ${\mathbf{A}}$ (we write this as $x: {\mathbf{A}}$) and $y: {\mathbf{B}}$.

A proof of the disjunction ${\mathbf{A}} \vee {\mathbf{B}}$ is either a proof of ${\mathbf{A}}$ or a proof of ${\mathbf{B}}$ together with the information as to which of ${\mathbf{A}}$ or ${\mathbf{B}}$ it is a proof. That is, if we introduce the type **2** with the two distinct elements 0 and 1, a proof of ${\mathbf{A}} \vee {\mathbf{B}}$ may be identified as a pair $(c, n)$ in which either $c$ is a proof of ${\mathbf{A}}$ and $n$ is 0, or $c$ is a proof of ${\mathbf{B}}$ and $n$ is 1. This means that ${\mathbf{A}} \vee {\mathbf{B}}$ should be construed as the disjoint union ${\mathbf{A}} + {\mathbf{B}}$ of ${\mathbf{A}}$ and ${\mathbf{B}}$.

The true proposition $\top$ may be identified with the one element type ${\mathbf{1}} = \{0\}: 0$ thus counts as the unique proof of $\top$. The false proposition $\bot$ is taken to be a proposition which lacks a proof altogether: accordingly $\bot$ is identified with the empty set $\varnothing$. The negation $\neg{\mathbf{A}}$ of a proposition ${\mathbf{A}}$ is defined as ${\mathbf{A}} \rightarrow \bot$, which therefore becomes identified with the set $\varnothing^A$.

A proposition $A$ is deemed to be true if it (i.e, the associated type ${\mathbf{A}}$) has an element, that is, if there is a function ${\mathbf{1}} {\mathbf{\rightarrow}} {\mathbf{A}}.$ Accordingly the *law of excluded middle* for a proposition $A$ becomes the assertion that there is a function ${\mathbf{1}} \rightarrow A + \varnothing^A$.

In order to deal with the quantifiers we require operations defined on families of types, that is, types ${\mathbf{\Phi}}(x)$ depending on objects $x$ of some type ${\mathbf{A}}$. By analogy with the case ${\mathbf{A}} {\mathbf{\rightarrow}} {\mathbf{B}}$, a proof $f$ of the proposition $\forall x:{\mathbf{A}} {\mathbf{\Phi}}(x)$, that is, an object of type $\forall x:{\mathbf{A}} {\mathbf{\Phi}}(x)$, should associate with each $x:{\mathbf{A}}$ a proof of ${\mathbf{\Phi}}(x)$. So $f$ is just a function with domain $A$ such that, for each $x:{\mathbf{A}}$, $fx$ is of type ${\mathbf{\Phi}}(x)$. That is, $\forall x:{\mathbf{A}} {\mathbf{\Phi}}(x)$ is the *product* $\Pi x:{\mathbf{A}} {\mathbf{\Phi}}(x)$ of the ${\mathbf{\Phi}}(x)$’s. We use the *λ*-notation in writing $f$ as $\lambda xfx$.

A proof of the proposition $\exists x:{\mathbf{A}} {\mathbf{\Phi}}(x)$, that is, an object of type $\exists x:{\mathbf{A}} {\mathbf{\Phi}}(x)$, should determine an object $x:{\mathbf{A}}$ and a proof $y$ of ${\mathbf{\Phi}}(x)$, and *vice-versa*. So a proof of this proposition is just a pair $(x,y)$ with $x:{\mathbf{A}}$ and $y:{\mathbf{\Phi}}(x)$. Therefore $\exists x:{\mathbf{A}} {\mathbf{\Phi}}(x)$ is the *disjoint union*, or *coproduct* $Cx:{\mathbf{A}} {\mathbf{\Phi}}(x)$ of the ${\mathbf{\Phi}}(x)$’s.

To translate all this into the language of **CDTT**[^note-sup4], one uses the following concordance:

| **Logical Operation** | **Set-Theoretic Operation** | **Type-Theoretic Operation** |
| --------------------- | --------------------------- | ---------------------------- |
| $\wedge$ | $\times$ | $\times$ |
| $\vee$ | $+$ | two-term dependent sum |
| $\rightarrow$ | set exponentiation | type exponentiation |
| $\forall x$ | cartesian product $\prod_{i \in I}$ | dependent product $\prod x:{\mathbf{A}}$ |
| $\exists x$ | coproduct or disjoint union $C_{i \in I}$ | dependent sum $Cx:{\mathbf{A}}$ |

In **CDTT** the logical version **ACL** of *AC* takes the form of the proposition

**ACLT** $\forall x:{\mathbf{A}}\ \exists y:{\mathbf{B}}{\mathbf{\Phi}}(x,y) \rightarrow \exists f:{\mathbf{B}}^{{\mathbf{A}}}\ \forall x:{\mathbf{A}}{\mathbf{\Phi}}(x,fx).$

Now **ACLT** is *provable* in **CDTT**, as the following argument shows. To begin with, again following Tait, we introduce the functions *σ*, *π*, $\pi^{\prime}$ of types $\forall x:{\mathbf{A}}({\mathbf{\Phi}}(x) \rightarrow \exists x:{\mathbf{A}} {\mathbf{\Phi}}(x)), \exists x:{\mathbf{A}}{\mathbf{\Phi}}(x) \rightarrow {\mathbf{A}}$, and $\forall y: (\exists x{\mathbf{\Phi}}(x)).{\mathbf{\Phi}}(\pi(y))$ as follows. If $b:{\mathbf{A}}$ and $c: {\mathbf{\Phi}}(b)$, then $\sigma bc$ is $(b, c)$. If $d:\exists x:{\mathbf{A}} {\mathbf{\Phi}}(x)$, then $d$ is of the form $(b, c)$ and in that case $\pi(d) = b$ and $\pi^{\prime}(d) = c$. These yield the equations

$$\begin{align} \pi(\sigma bc) &= b \\ \pi^{\prime}(\sigma bc) &= c \\ \sigma(\pi d)(\pi^{\prime} d) &= d. \end{align}$$

Now let $u$ be a proof of the antecedent $\forall x:{\mathbf{A}}\exists y:{\mathbf{B}} {\mathbf{\Phi}}(x, y))$ of **ACLT.** Then, for any $x: {\mathbf{A}},\pi(ux)$ is of type ${\mathbf{B}}$ and $\pi^{\prime}(ux)$ is a proof of ${\mathbf{\Phi}}(x, \pi ux)$. So $s(u) = \lambda x \pi(ux)$ is of type ${\mathbf{B}}^{{\mathbf{A}}}$ and $t(u) = \lambda x\pi^{\prime}(ux)$ is a proof of $\forall x:{\mathbf{A}} {\mathbf{\Phi}}(x,s(u)x)$. Accordingly $\lambda u\sigma s(u)t(u)$ is a proof of $\forall x:{\mathbf{A}}\ \exists y:{\mathbf{B}} {\mathbf{\Phi}}(x, y)) \rightarrow \exists x:{\mathbf{B}}^{{\mathbf{A}}}\ \forall x:{\mathbf{A}}{\mathbf{\Phi}}(x, fx))$, so that **ACLT** is derivable in **CDTT**.

Put informally, what this shows is that in **CDTT** the consequent of **ACLT** means *nothing more than its antecedent*. Indeed, in many versions of constructive mathematics the assertability of an alternation of quantifiers $\forall x\exists yR(x,y)$ means *precisely* that one is given a function $f$ for which $R(x,fx)$ holds for all $x$.

We note that in ordinary set theory the argument establishes the *isomorphism* of the sets $\prod x:{\mathbf{A}} Cy:{\mathbf{B}}{\mathbf{\Phi}}(x, y))$ and $Cf:{\mathbf{B}}^{{\mathbf{A}}} \prod x:{\mathbf{A}} {\mathbf{\Phi}}(x,fx))$, but *not* the validity of the usual axiom of choice. This is because in set theory **AC** is not represented by this isomorphism, but rather by the equality—the set-theoretic distributive law[^note-sup5] obtained by replacing $\prod$ by $\cap$ and $C$ by $\cup$, namely

$$ \bigcap_{x \in A} \bigcup_{y\in B} \Phi(x,y) = \bigcup_{f \in B^A} \bigcap_{x \in A} \Phi(x,fx) $$

While in **CDTT** *AC* is provable, and so *a fortiori* has no “untoward” logical consequences, in intuitionistic set theory this is far from being the case, for, as we have noted, in the latter *AC* implies the law of excluded middle. In other words, *AC* interpreted à la propositions-as-types is tautologous[^note-sup6], yet construed set-theoretically it is anything but, since so construed its affirmation yields classical logic. This prompts the question: what modification needs to be made to the propositions-as-types doctrine so as to yield the set-theoretic interpretation of *AC*? An illuminating answer has been given by Maietti (2005) through the use of so-called *monotypes* (or mono-objects), that is, (dependent) types containing at most one entity or having at most one proof. In set theory, mono-objects are *singletons*, that is, sets containing at most one element[^note-sup7].

Maietti’s modification of the propositions-as-types doctrine to bring it into line with the set-theoretic interpretation of formulas is, in essence, to take propositions (or formulas) to correspond to *mono*-objects, that is, singletons, rather than to *arbitrary* sets. Let us call this the *propositions-as-monotypes* interpretation.

Now, finally, let us reconsider *AC* under the propositions-as-monotypes interpretation within set theory<strong>.</strong> It will be convenient to rephrase *AC* as the assertion

$$ \tag{*} {\forall i \,{\in}\, I}\ {\exists j \,{\in}\, J}\ M_{ij} \leftrightarrow {\exists f \,{\in}\, J^I}\ {\forall i \,{\in}\, I}\ M_{if(i)} $$

where $\langle M_{ij}: i \in I, j \in J\rangle$ is any doubly indexed family of propositions (or sets). In the “propositions as types” interpretation, (\*) corresponds, as we know, to the existence of an isomorphism between $\prod_{i \in I}C_{j \in J} M_{ij}$ and $C_{f \in J^I} \prod_{i \in I} M_{if(i)}$. On the other hand, *AC* interpreted set-theoretically can be presented in the form of the distributive law

$$ \tag{**} \bigcap_{i \in I} \bigcup_{j \in J} M_{ij} = \bigcup_{f \in J^I} \bigcap_{i \in I} M_{if(i)}. $$

In the propositions-as-types interpretation, the universal quantifier $\forall i \in I$ corresponds to the product $prod_{i \in I}$ and the existential quantifier $\exists i \in I$ to the coproduct $C_{i \in I}$. Now in the propositions-as-monotypes interpretation, wherein formulas correspond to singletons, $\forall i \in I$ continues to correspond to $prod_{i \in I}$, since the product of singletons is still a singleton. But the interpretation of $\exists i \in I$ is *changed*. In fact, the interpretation of $\exists i \in I\ M_{i}$ (with each $M_i$ a singleton) now becomes $[C_{i \in I}$], where for each set $X, [X] = \{u: u = 0 \wedge \exists x. x \in X\}$ is the *canonical singleton* associated with $X$. Thinking of $X$ as a set, the singleton $[X]$ reflects the nonemptiness of $X$ in that $X$ has an element if and only if $[X]$ has 0 as its unique element. Thinking of $X$ as a proposition, the proposition $[X]$ reflects the provability of $X$ in that $X$ has a proof if and only if the proposition $[X]$ has 0 as its unique proof.

It follows that, under the propositions-as-monotypes interpretation, the proposition ${\forall i \,{\in}\, I}\ {\exists j \,{\in}\, J}\ M_{ij}$ is interpreted as the singleton

$$ \tag{1} \prod_{i \in I}[C_{j\in J} M_{ij}] $$

and the proposition ${\exists f \,{\in}\, J^I}\ {\forall i \,{\in}\, I}\ M_{if(i)}$ as the singleton

$$ \tag{2} [C_{f \in J^I} \prod_{i \in I} M_{if(i)}] $$

Under the propositions-as-monotypes interpretation *AC* would be construed as asserting the existence of an isomorphism between (1) and (2).

Now it is readily seen that to give an element of (1) amounts to no more than affirming that, for every $i\in I$, $\cup_{j\in J} M_{ij}$ is nonempty. But to give an element of (2) amounts to specifying maps $f\in J^I$ and $g$ with domain $I$ such that ${\forall i\,{\in}\, I}\ g(i)\in M_{if(i)}$. It follows that to assert the existence of an isomorphism between (1) and (2), that is, to assert *AC* under the propositions-as-monotypes interpretation, is tantamount to asserting *AC* in the form (\*\*), which in turn yields **ACL** and so the Law of Excluded Middle. This is in sharp contrast with *AC* under the propositions-as-types interpretation, where, as we have seen, its assertion is automatically correct and so has no nonconstructive consequences.

## Notes（原文脚注，引自主文）

[^note-sup1]: Dependent types were actually first studied in the late 1960s by de Bruijn and his colleagues at the University of Eindhoven in connection with the AUTOMATH project. CDTT has been employed as a basis for various computational devices employed for the verification of mathematical theories and of software and hardware systems in computer science.

[^note-sup2]: Analogous constructive versions of set theory, incorporating choice principles, have been developed by Peter Aczel. See Aczel 1978, 1982, 2005 and Aczel & Rathjen 2001.

[^note-sup3]: This idea was advanced by Curry and Feys 1958 and later by Howard 1980. As the *Curry-Howard correspondence* it has come to play an important role in theoretical computer science.

[^note-sup4]: For a complete specification of the operations and rules of DCTT, see Chapter 10 of Jacobs 1999 or Gambino & Aczel 2005.

[^note-sup5]: See §4.

[^note-sup6]: It is interesting to note that Ramsey 1926 also asserted the tautological character of *AC* but for quite different reasons. Like Zermelo, Ramsey construed—and accepted the truth of—*AC* as asserting the objective existence of choice functions, given extensionally and so independently of the manner in which they might be described. But the intensional nature of constructive mathematics, and, in particular, of **CDTT**, decrees that nothing is given completely independently of its description. This leads to a strong construal of the quantifiers which, as we have observed, essentially trivializes *AC* by rendering the antecedent of the implication constituting it essentially equivalent to the consequent. It is remarkable that *AC* can be considered tautological both from an extensional and from an intensional point of view.

[^note-sup7]: While in classical set theory each singleton in this sense is either empty or a one-element set, in intuitionistic set theory there are many additional “intermediate” sets qualifying as singletons.
