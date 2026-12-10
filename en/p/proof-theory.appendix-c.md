# proof-theory — appendix-c（supplement）

> （《proof-theory》词条补充材料，源：plato.stanford.edu/entries/proof-theory/appendix-c.html）

## Supplement to Proof Theory

## C. Bar Induction, Spector’s Result, and the Ω-rule

Here we discuss the principle of bar induction, Spector’s proof and a relationship between bar induction and an infinitary proof rule devised by Buchholz.

* C.1 Bar induction
* C.2 An outline of Spector’s interpretation
* C.3 Bar induction and Buchholz’ Ω-rule

### C.1 Bar induction

The Bar Theorem is a theorem about trees. It occupies a prominent place in Brouwer’s development of intuitionist mathematics and has also played a central role in proof theory in the 1960s and 1970s. Here we will give a brief account of it since it is essential to Spector’s functional interpretation of second order arithmetic. Its proof-theoretic analysis provides a nice demonstration of Buchholz’ Ω-rule.

Definition C.1 Let $\mathbb{N}^*$ be the set of all finite sequences of natural numbers including the empty sequence $\langle\rangle$. $\mathbb{N}^*$ can be viewed as an infinite tree which grows from the root $\langle\rangle$ upwards. If $s\in\mathbb{N}^*$, $m\in\mathbb{N}$ and $s=\langle s_0,\ldots s_k\rangle$ then the immediate successor nodes or children of *s* are of the form $s*\langle m\rangle$ defined as $\langle s_0,\ldots,s_k,m\rangle$. *t* is a node *above* *s* if *t* is of the form $s*\langle k_0\rangle*\ldots*\langle k_r\rangle$.

A bar of $\mathbb{N}^*$ is a subclass *B* of $\mathbb{N}^*$ such that every infinite path through $\mathbb{N}^*$ goes through *B*; in Brouwer’s terminology, every infinite path is “barred” by *B*. More formally this is defined as follows. For a function $f:\mathbb{N}\to \mathbb{N}$ and $n\in\mathbb{N}$, $\bar{f}n$ denotes the sequence $\langle f(0),\ldots, f(n-1)\rangle (\bar{f}0= \langle\rangle)$. A *bar* *B* for $\mathbb{N}^*$ is a subclass of $\mathbb{N}^*$ such that for all $f:\mathbb{N}\to\mathbb{N}$ there exists $n\in\mathbb{N}$ such that $\bar fn\in B$.

Bar induction is the following principle:

$$ \tag*{\(\textbf{BI}_{\textit{gen}}\)} \textrm{Hyp 1}\land \textrm{Hyp 2}\land \textrm{Hyp 3}\land\textrm{Hyp 4} \to Q(\langle \rangle) $$

where

$$\begin{align} \tag{Hyp 1} & B \textrm{ is a bar}\\ \tag{Hyp 2} & \forall s\in \mathbb{N}^*\,\forall n\in\mathbb{N}\,(s\in B\rightarrow s*\langle n\rangle\in B)\\ \tag{Hyp 3} & \forall s\in \mathbb{N}^*\,(s\in B\to s\in Q) \\ \tag{Hyp 4} &\forall s\in\mathbb{N}^*\,[(\forall k\in\mathbb{N}\;s*\langle k\rangle \in Q)\to s\in Q]. \end{align}$$

Clause (Hyp 4) asserts that the property of being in *Q* propagates to a node *s* if all its children belong to *Q*. Since all nodes in the bar belong to *Q* by (Hyp 3), the intuitive idea behind this principle is that the clauses (Hyp 1–4) guarantee that membership in *Q* “percolates” from the bar all the way down to the root.[^note-51]

Brouwer’s justification for the Bar theorem (1927), that is, of the general validity of Bar Induction, rests on the idea that any canonical proof of (Hyp 1) in infinitary logic has a particular structure which allows one, when supplied with proofs of (Hyp 2–4), to transform it into a proof of $Q(\langle \rangle)$. With hindsight, one could say that Brouwer is assuming that a canonical proof is something like a cut-free proof in *ω*-logic.

The notions of Definition C.1 can be easily formalized in the language of second order arithmetic. If one doesn’t impose any restrictions on the complexity of the bar *B* and the predicate *Q* (i.e., allowing them to be expressed by any formula of the language), then $\textbf{BI}_{\textit{gen}}$ is surprisingly strong when classical logic is assumed as shown by Howard (1963, section 2.3).

Theorem C.2 $\textbf{BI}_{\textit{gen}}$ implies full second order comprehension ${\textbf{CA}}$ (actually $\textbf{AC}$) and is conservative over $\mathbf{Z}_2$ for $\Pi^1_4$ sentences.[^note-52] (Conservativity for $\Pi^1_4$ sentences is not shown in (Howard, 1963).)

On the other hand, when the ambient logic is intuitionist, $\textbf{BI}_{\textit{gen}}$ is much weaker than $\mathbf{Z}_2$. To obtain an intuitionist theory of that strength based on the idea of Bar Induction one needs to consider Bar Induction on higher types.

### C.2 An outline of Spector’s interpretation

In his 1960, Spector gave a consistency proof of $\mathbf{Z}_2$ by means of a functional interpretation. To find a class of functionals sufficient unto the task of lifting the D-interpretation to $\mathbf{Z}_2$, he defined the so-called bar recursive functionals. The crucial step in the interpretation is to furnish a functional interpretation of the negative translation of $\textbf{BI}_{\textit{gen}}$, which by Theorem C.2 gives rise to an interpretation of $\mathbf{Z}_2$. For this he extended intuitionist $\textbf{BI}_{\textit{gen}}$ to all finite types. Bar induction for type *σ*, $\textbf{BI}_{\sigma}$, is formulated similar to $\textbf{BI}_{\textit{gen}}$, the difference being that instead of just looking at the tree of all finite sequences of natural numbers $\mathbb{N}^*$, one takes the full tree of finite sequences $\langle F_1,\ldots,F_r\rangle$ of objects $F_i$ of type *σ*, $\mathcal{T}_{\sigma}$. A bar of the latter is defined in complete analogy to a bar of $\mathbb{N}^*$.

Instead of $\textbf{BI}_{\sigma}$, Spector’s extension of **T** has a scheme, $\textbf{BR}_{\sigma}$ for defining functionals by *bar recursion* on the tree $\mathcal{T}_{\sigma}$. The first step is to interpret the theory $\textbf{HA}^{\sharp}+\textbf{BI}_{\sigma}$ in Spector’s $\mathbf{T}+\textbf{BR}_{\sigma}$, where $\textbf{HA}^{\sharp}$ is the theory $\textbf{HA}^{\omega}$ augmented by the axioms

$$ \tag{c1}\label{D} A\leftrightarrow A^D $$

with $A^D$ being the Gödel Dialectica interpretation of *A*. A functional interpretation of $A\leftrightarrow A^D$ follows from observing that $(A\leftrightarrow A^D)^D$ is identical to $(A\leftrightarrow A)^D$. With this one can see that $\textbf{HA}^{\sharp}+\textbf{BI}_{\sigma}$ has a functional interpretation in $\mathbf{T}+ \textbf{BR}_{\sigma}$.

The next step, which furnishes the interpretation of classical $\textbf{BI}_{\textit{gen}}$ (and thereby of full ${\textbf{CA}}$) is to look at the negative interpretation of some instances of $\textbf{BI}_{\sigma}$ in $\textbf{HA}^{\sharp}+\textbf{BI}_{\sigma}$. The main task is to verify the negative interpretation of (Hyp 1) of special forms of $\textbf{BI}_{\sigma}$,

$$\tag{c2}\label{h1} \forall f\exists n\,P(\bar{f}n) $$

with the predicate $P(c)$ being of the form $\exists Z\,B(Z,c)$ where $B(Z,c)$ is quantifier free and *c* is of type *σ* (see Howard 1968, Lemma 4D). The negative translation of $(\ref{h1})$ is

$$ \forall f\,\neg\neg\exists n\, P(\bar{f}n)^N\mbox{; i.e., }\forall f\,\neg\neg \exists n\,\neg\neg \exists Z\,B(Z,\bar{f}n) $$

since $B(Z,c)$ is quantifier free. The *D*-translation of the latter formula is the same as that of $\forall f\exists n\neg\neg\exists Z\,B(Z,\bar{f}n)$. Note that a generalization of Markov’s principle is a consequence of ($\ref{D}$). As a result, $\forall f\neg\neg\exists n\,P(\bar{f}n)^N$ is equivalent in $\textbf{HA}^{\sharp}$ to $\forall f\exists n\,P(\bar{f}n)^N$, so (Hyp 1) has been restored. Spector was rather cautious not to claim that his theory $T+\textbf{BR}$ gives a constructive interpretation of $\mathbf{Z}_2$.

> The author believes that the bar theorem is itself questionable, and that until the bar theorem can be given a suitable foundation, the question of whether bar induction is intuitionistic is premature. (Spector 1962: 2)

The question of constructivity of bar recursion was also answered in the negative by Kreisel; cf. section 5.3. On closer inspection of the proof, one is left with the impression that logically complex comprehensions are traded in for inductions on highly complex higher type relations.[^note-53] That notwithstanding, Spector’s result is quite remarkable and his interpretation has been applied to extract computational information from classical proofs (Kohlenbach 2007).

### C.3 Bar induction and Buchholz’ Ω-rule

By Theorem C.2, $\textbf{BI}_{\textit{gen}}$ with classical logic is very strong. If the background logic is assumed to be just intuitionist, then is a lot weaker, namely of the same strength as the theory of non-iterated inductive definitions $\textbf{ID}_1$ (which has the Bachmann-Howard ordinal as its proof-theoretic ordinal; see section 5.3.1). So $\textbf{BI}_{\textit{gen}}$ is an example of a theory where the law of excluded middle makes an enormous difference. A classical theory of the same strength as intuitionist $\textbf{BI}_{\textit{gen}}$ is obtained by requiring the bar *B* to be a set. This theory is usually denoted by $\textbf{BI}$. An equivalent formalization of $\textbf{BI}$ is given by the schema of quantifier elimination (see Feferman 1970b):

$$ \tag{\(\forall^2\textrm{-E}\)} \forall X\,A(X) \to A(F) $$

for any arithmetical formula $A(X)$ and arbitrary $\mathcal{L}_2$-formula $F(u)$, where $A(F)$ arises from $A(X)$ by replacing all occurrences of the form $t\in X$ in the formula by $F(t)$.

Ever since the great successes with the *ω*-rule, which restored cut elimination in arithmetic, proof theorists were looking for stronger forms of infinitary proof rules that could bring about cut elimination for genuinely impredicative theories. Buchholz was the first who succeeded in finding such a rule. He introduced the Ω-rule in Buchholz 1977a, and extended versions of it are the central tool in Buchholz and Schütte 1988. A sequent calculus version of it was used in Rathjen and Weiermann 1993 to give a proof-theoretic bound on Kruskal’s theorem and this is the version we will briefly discuss. According to the intuitionist interpretation of an implication (called the Brouwer-Heyting-Kolmogorov (BHK) interpretation) the truth of an implication $C\to D$ is explained in terms of a construction that transforms any proof of *C* into a proof of *D*. This idea may serve as a first approach to the Ω-rule:

* $(\tilde{\Omega})$If for every cut free proof[^note-54] $\mathcal{D}$ of $\forall X A(X)$ we have $\mathcal{T}(\mathcal{D})\vdash\Theta\Rightarrow \Xi$, then $\mathcal{T}$ is considered to be a proof of $\Theta,\forall XF(X)\Rightarrow \Xi$.

Since any cut free proof of $\forall XA(X)$ can be transformed into a proof of $A(F)$, just by the operation $\mathcal{T}$ of substituting $F(t)$ for $t\in X$ in $A(X)$, this rule allows one to prove $(\forall^2\mbox{-E})$. However, $(\tilde{\Omega})$ is just too naive an approach since this rule does not behave well with respect to cut elimination, particularly since side formulae (assumptions) are not taken into account. So the actual Ω-rule takes a rather more involved form:

Definition C.3

* $(\Omega)$If for all finite sets of $\Sigma^1_1$-formulae *Γ* and $\Pi^1_1$-formulae $\Delta$, every cut free proof $\mathcal{D}$ of $$\Gamma\Rightarrow \Delta, \forall X A(X)$$ can be transformed into a proof $\mathcal{T}(\mathcal{D})$ of $\Gamma,\Theta\Rightarrow \Delta,\Xi$, then $\mathcal{T}$ is considered to be a proof of $\Theta,\forall XF(X)\Rightarrow \Xi$.

With the help of the Ω-rule one obtains an ordinal analysis of (**BI**.); see Buchholz and Schütte 1988 and Rathjen and Weiermann 1993. In view of Brouwer’s speculative justification of bar induction, it is perhaps gratifying to see that a proof-theoretic analysis of (**BI**) can be obtained via a rule that embodies transformations on infinite canonical proof trees.

## Notes（原文脚注，引自主文）

[^note-51]: 51\. Brouwer did not include (Hyp 2) among the hypothesis. It expresses the “monotonicity” of the bar. Classically it’s rather superfluous but intuitionistically it is essential as Kleene observed: $\textbf{BI}_{\textit{gen}}$ formulated without (Hyp 2) yields instances of excluded middle that are incompatible with Brouwer’s continuity principles (Kleene & Vesley 1965: 7.14).

[^note-52]: 52\. A bar *B* gives rise to a well-founded ordering $\prec$ on $\mathbb{N}^*$ where $t\prec s$ means that *t* is a node above *s* and $t\notin B$. Viewed in this way, $\textbf{BI}_{\textit{gen}}$ is a principle of transfinite induction along $\prec$. For the implication $\textbf{BI}_{\textit{gen}}\to{\textbf{CA}}$ to hold it is important that *B* can be of arbitrary complexity. Thus the moral drawable from this is that impredicative comprehension can be deduced from transfinite induction on impredicatively defined orderings.

[^note-53]: 53\. Girard is also very skeptical about the intuitionistic setting of Spector’s interpretation: “all these topics have *nothing to do* with intuitionism” (Girard 1987: 479).

[^note-54]: 54\. As a matter of clarification, cut free proofs are not allowed to contain other instances of $\tilde{\Omega}$.

### Notes to Appendix D
