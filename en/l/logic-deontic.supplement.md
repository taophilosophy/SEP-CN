# logic-deontic — supplement（supplement）

> （《logic-deontic》词条补充材料，源：plato.stanford.edu/entries/logic-deontic/supplement.html）

## Supplement to Deontic Logic

## Supplements to Deontic Logic

Here is a list of the supplements that occur in this document:

* A. Mally and Symbolic Deontic Logic
* B. Von Wright’s 1951a System and SDL
* C. Alternative Axiomatization of SDL
* D. Two Counter-Models Regarding Additions to SDL
* E. Formalization for a Conditional Deontic Logic
* F. Non-Performance versus Refraining/Forbearing
* G. The Paradox of Epistemic Obligation (Åqvist 1967)
* H. Collapse of Conflicts into Impossible Obligations
* I. A Puzzle Surrounding Kant’s Law

### A. Mally and Symbolic Deontic Logic

Although it is with von Wright 1951a that symbolic deontic logic takes off as an on-going active academic area of study, we need to note that Mally 1926 was a significant earlier episode that, due at least in part, to serious technical problems, did not serve as a catalyst. Despite the problems with the system he found (notably and notoriously, the collapse of what ought to be into what is the case), Mally was an impressive pioneer of deontic logic. He was apparently uninfluenced by, and thus did not benefit from, early developments of alethic modal logic. This is quite opposed to the later trend in the 1950s when deontic logic reemerged, this time as a full-fledged discipline, deeply influenced by earlier developments in alethic modal logic. Mally was the first to found deontic logic on the syntax of propositional calculus explicitly, a strategy that others quickly returned to after a deviation from this strategy in the very first work of von Wright. Mally was the first in the twentieth century to employ deontic constants in symbolic deontic logic (reminiscent of Kanger and Anderson’s later use of deontic constants, but without their “reduction”; more below). He was also the first to attempt to provide an integrated account of non-conditional and conditional ought statements, one that provided an *analysis* of conditional *oughts* via a monadic deontic operator coupled with a material conditional (reminiscent of similar failed attempts in von Wright 1951a to analyze the dyadic notion of commitment), and allowing for a form of factual detachment (more in Section 4). All in all, this seems to be a remarkable achievement in retrospect. For more information on Mally’s system, including a diagnosis of the source of his main technical mistake, and a sketch of how he might have better avoided it, see the entry on [Mally’s deontic logic](../m/mally-deontic.md).

### B. Von Wright’s 1951a System and SDL

It is fair to say that von Wright 1951a launched deontic logic as an area of active research. There was a flurry of responses, and not a year has gone by since without published work in this area. Here, we briefly outline the main differences between von Wright’s 1951a system and SDL.

First, in von Wright’s 1951a system, variables ranged over *act types* instead of propositions. As a result, the deontic operator symbols (e.g., $\mathord{\textbf{O}\mathrm{B}}$) were interpreted as applying not to sentences, but to names of act types (cf. “to attend” or “attending”) to yield a sentence (e.g., “it is obligatory to attend” or “attending is obligatory”). Consequently, iterated deontic sequences (e.g., $\mathord{\textbf{O}\mathrm{B}} \mathord{\textbf{O}\mathrm{B}} A$) were not well-formed formulas and shouldn’t have been on his intended interpretation, since $\mathord{\textbf{O}\mathrm{B}} A$ (unlike $A)$ is a sentence, not an act description, so not suitable for having $\mathord{\textbf{O}\mathrm{B}}$ as a prefix to it (cf. “it is obligatory it is obligatory to run” or “running is obligatory is obligatory”). However, von Wright does think that there can be negations, disjunctions and conjunctions of act types, and so he uses standard connectives to generate not only complex normative sentences (e.g., $\mathord{\textbf{O}\mathrm{B}} A \mathbin{\&} \mathord{\textbf{P}\mathrm{E}} A)$, but complex act descriptions (e.g., $A \mathbin{\&} \neg B)$, and thus complex normative sentences involving them (e.g., $\mathord{\textbf{O}\mathrm{B}} (A \mathbin{\&} \neg B) \rightarrow \mathord{\textbf{P}\mathrm{E}} (A \mathbin{\&} \neg B))$. The standard connectives of PC are thus used in a systematically ambiguous way in von Wright’s initial system with the hope of no confusion, but a more refined approach (as he recognized) would call for the usual truth-functional operators and a second set of act-type-compounding analogues to these.[^note-98] Still in line with this different interpretation, mixed formulas (e.g., $A \rightarrow \mathord{\textbf{O}\mathrm{B}} A)$ were not well-formed in his 1951 system. (Cf. “If to run then it is obligatory to run”.) The standard violation condition for an obligation (e.g., $\mathord{\textbf{O}\mathrm{B}} p \mathbin{\&} \neg p)$ is also not expressible in his system. Finally, von Wright rejected NEC, but otherwise accepts analogues to the basic principles of SDL.

Researchers quickly opted for a syntactic approach where the variables and operators are interpreted propositionally as they are in PC (Prior 1955 [1962], Anderson 1956, Kanger 1957 [1971], and Hintikka 1957), and von Wright soon adopted this course himself in his key revisions of his “old system” (e.g. von Wright 1956, von Wright 1964, von Wright 1965, and the more widely read von Wright 1971 being essentially an amalgamation of the latter two articles). Note that this is essentially a return to the approach in Mally’s deontic logic of a few decades before.

### C. Alternative Axiomatization of SDL

The following alternative axiom system, which is provably equivalent to SDL, “breaks up” SDL into a larger number of “weaker parts” (SDL *à la carte*, as it were). This has the advantage of facilitating comparisons with other systems that reject one or more of SDL’s theses.[^note-99]

| SDL′ | All tautologous formulae of the language | (TAUT) |
| ---- | ---------------------------------------- | ------ |
| | $\mathord{\textbf{O}\mathrm{B}} (p \mathbin{\&} q) \rightarrow(\mathord{\textbf{O}\mathrm{B}} p \mathbin{\&} \mathord{\textbf{O}\mathrm{B}} q) $ | ($\mathord{\textbf{O}\mathrm{B}}$-M) |
| | $(\mathord{\textbf{O}\mathrm{B}} p \mathbin{\&} \mathord{\textbf{O}\mathrm{B}} q) \rightarrow \mathord{\textbf{O}\mathrm{B}} (p \mathbin{\&} q) $ | ($\mathord{\textbf{O}\mathrm{B}}$-C) |
| | $\neg \mathord{\textbf{O}\mathrm{B}} \bot $ | ($\mathord{\textbf{O}\mathrm{B}}$-OD) |
| | $\mathord{\textbf{O}\mathrm{B}} \top $ | ($\mathord{\textbf{O}\mathrm{B}}$-N) |
| | If $\vdash p$ and $\vdash p \rightarrow q$, then $\vdash q$ | (MP) |
| | If $\vdash p \leftrightarrow q$, then $\mathord{\textbf{O}\mathrm{B}} p\leftrightarrow \mathord{\textbf{O}\mathrm{B}} q $ | ($\mathord{\textbf{O}\mathrm{B}}$-RE) |

Regarding SDL’s expressive powers, advocates typically endorse the Traditional Definitional Scheme discussed in Section 1.2. So let us note here that given those definitions of the remaining operators, we can derive a variety of theorems and rules governing them, some suggestive of alternative axiomatizations. For example, given $\mathord{\textbf{P}\mathrm{E}} p \stackrel{\tiny\textit{def}}{=} \neg \mathord{\textbf{O}\mathrm{B}} \neg p$, it is easy to show that $\mathord{\textbf{O}\mathrm{B}}$-K is equivalent to

$$\neg \mathord{\textbf{P}\mathrm{E}} (p \mathbin{\&} \neg q) \rightarrow(\mathord{\textbf{P}\mathrm{E}} \neg q \rightarrow \mathord{\textbf{P}\mathrm{E}} \neg p),$$

NC is equivalent to $\neg \mathord{\textbf{P}\mathrm{E}} p \rightarrow \mathord{\textbf{P}\mathrm{E}} \neg p$, and $\mathord{\textbf{O}\mathrm{B}}$-NEC is equivalent to if $\vdash \neg p$, then $\vdash \neg \mathord{\textbf{P}\mathrm{E}} p$.[^note-100] In fact, we could have used any of our first four normative statuses ($\mathord{\textbf{O}\mathrm{B}}$, $\mathord{\textbf{P}\mathrm{E}}$, $\mathord{\textbf{I}\mathrm{M}}$, $\mathord{\textbf{O}\mathrm{M}}$) from the Traditional Scheme as primitive to given alternative characterizations of SDL, but using $\mathord{\textbf{O}\mathrm{B}}$ is more prevalent.

### D. Two Counter-Models Regarding Additions to SDL

We now provide a counter-model to show that $\mathord{\textbf{O}\mathrm{B}}$-U, $\mathord{\textbf{O}\mathrm{B}} (\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$, is indeed a genuine (non-derivable) addition to SDL:

![a graph of three dots: link to extended description below](../assets/logic-deontic/fig-graph-b.svg)

*Fig. D.1* [An extended description of figure D.1.]

Here, seriality holds, since each of the three worlds has at least one world acceptable to it (in fact, exactly one), but *secondary reflexivity* fails, since although $j$ is acceptable to $i, j$ is not acceptable to itself. Now look at the top annotations regarding the assignment of truth or falsity to $p$ at $j$ and $k$. The lower deontic formulae derive from this assignment and the acceptability relation. (The value of $p$ at $i$ won’t matter.) Since $p$ holds at $k$, which exhausts the worlds acceptable to $j, \mathord{\textbf{O}\mathrm{B}} p$ must hold at $j$, but then, since $p$ itself is false at $j$, $(\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$ must be false at $j$. But $j$ is acceptable to $i$, so not all $i$-acceptable worlds are ones where $(\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$ holds, so $\mathord{\textbf{O}\mathrm{B}} (\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$ must be false at $i$.[^note-101] We have already proven that seriality, which holds in all models, automatically validates NC. It is easy to show that the remaining ingredients of SDL hold here as well.[^note-102]

We proved above that $(\mathord{\textbf{O}\mathrm{B}} \mathord{\textbf{O}\mathrm{B}} p \rightarrow \mathord{\textbf{O}\mathrm{B}} p)$ is derivable from $\mathord{\textbf{O}\mathrm{B}}$-U. Here is a model that shows that the converse fails:

![a graph of four dots: link to extended description below](../assets/logic-deontic/fig-graph-c.svg)

*Fig. D.2* [An extended description of figure D.2.]

It is left to the reader to verify that given the acceptability relation and indicated assignments to $p$ at $j$ and $k, \mathord{\textbf{O}\mathrm{B}} \mathord{\textbf{O}\mathrm{B}} p \rightarrow \mathord{\textbf{O}\mathrm{B}} p$ must be (vacuously) true at $i$, while $\mathord{\textbf{O}\mathrm{B}} (\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$ must be false at $i$.

### E. Formalization for a Conditional Deontic Logic

A formal sketch of a sample system favoring factual detachment can be easily found in chapter 10 of Chellas’ book, *Modal Logic* (1980), which is widely available.

Here we sketch a system that favors deontic detachment over factual detachment. The main source is Goble 2003. We assume a classical propositional language extended with a dyadic construction, $\mathbf{OB}(\;/\;)$, taken as primitive. A monadic $\mathbf{OB}$ operator is then defined in the manner mentioned earlier: $\mathbf{OB}p \mathrel{\overset{\mathrm{def}}{=}}\mathbf{OB}(p/\top)$. We can also define permissibility and an ordering relation between propositions as follows:

$$\mathbf{PE}(p/q) \mathrel{\overset{\mathrm{def}}{=}}{\sim}\mathbf{OB}({\sim}p/q) \qquad\qquad p \geq q \mathrel{\overset{\mathrm{def}}{=}}\mathbf{PE}(p/p \lor q).$$

These say, respectively, that $p$ is *permissible given $q$* iff it is not obligatory that not-$p$ given $q$ and that $p$ is ranked at least as high as $q$ iff $p$ is permissible on the condition that either $p$ or $q$.

Here is an axiom system that is a dyadic analog to SDL, call it “Dyadic Standard Deontic Logic” (DSDL):

**A1:**

All instances of PC tautologies (TAUT)

**A2:**

$\mathbf{OB}(p \to q/r) \to \bigl(\mathbf{OB}(p/r) \to \mathbf{OB}(q/r)\bigr)$ ($\mathbf{OB}$-CK)

**A3:**

$\mathbf{OB}(p/q) \to {\sim}\mathbf{OB}({\sim}p/q)$ ($\mathbf{OB}$-CNC)

**A4:**

$\mathbf{OB}(\top/\top)$ ($\mathbf{OB}$-CN)

**A5:**

$\mathbf{OB}(q/p) \to \mathbf{OB}(q \mathbin{\&}p/p)$ ($\mathbf{OB}$-CO&)

**A6:**

$(p \geq q \mathbin{\&}q \geq r) \to p \geq r$ (Trans)

**R1:**

If $\vdash p$ and $\vdash p \to q$ then $\vdash q$ (MP)

**R2:**

If $\vdash p \leftrightarrow q$ then $\vdash \mathbf{OB}(r/p) \leftrightarrow \mathbf{OB}(r/q)$ ($\mathbf{OB}$-CRE)

**R3:**

If $\vdash p \to q$ then $\vdash \mathbf{OB}(p/r) \to \mathbf{OB}(q/r)$ ($\mathbf{OB}$-CRM)

A1–A4 and R1–R3 are conditional analogs of formulas or rules we have seen before in discussing axiomatizations of SDL itself. A5 and A6 are needed to generate a complete system relative to an ordering semantics of the following sort (merely sketched here).

Assume we have a set of worlds and a set of ordering relations, $\succsim_{i}$, for each world, $i$, where $j \succsim_{i} k$ is to be interpreted as saying that relative to $i$’s normative standards, $j$ is at least as good as $k$. Assume also that all of the ordering relations are non-empty: for each world $i$, there is a world $k$ and a world $m$ such that $k \succsim_{i} m$. Call this structure a “preference frame.” For any preference relation in a preference frame, let $F(\succsim_{i})$ represent the *field* of that relation: the set of all worlds that appear in some ordered pair constituting the relation, $\succsim_{i}$. As usual, a model on a frame is an assignment to each propositional variable of a set of worlds (those where it will be deemed true). We then define the basic dyadic operator’s truth-condition as follows:

$M, i \models \mathbf{OB}(p/q)$ iff there is a $j$ in $F(\succsim_{i})$ such that $M, j \models p \mathbin{\&}q$ and for each $k$ such that $k \succsim_{i} j$, $M, k \models q \to p$.

That is, at $i$, it is obligatory that $p$ given $q$ iff there is some world $j$ in the field of the world $i$’s preference relation where both $p$ and $q$ are true (so they must be compatible), and every world ranked at least as high as $j$ is a $(q \to p)$-world.

Call a preference frame *standard* iff all its preference relations are connected and transitive in their fields:

For each $i$-relative preference relation, $\succsim_{i}$, (1) if $j$ and $k$ are in $F(\succsim_{i})$, then either $j \succsim_{i} k$ or $k \succsim_{i} j$ (connectedness). (2) if $j$, $k$, and $m$ are in $F(\succsim_{i})$, then if $j \succsim_{i} k$ and $k \succsim_{i} m$, then $j \succsim_{i} m$ (transitivity).

Goble 2003 shows that the axiom system for dyadic obligation above is sound and strongly complete for the set of standard preference frames. It is also easy to derive SDL using the above dyadic axiom system and the definition given for the monadic obligation operator. Goble’s paper contains a number of other such results, for both monadic and dyadic systems, including generalizations that allow for conflicting obligations.

### F. Non-Performance versus Refraining/Forbearing

Another interesting operator can be defined via a condition involving embedding of “$\mathord{\textbf{B}\mathrm{A}}$”:

$$\mathord{\textbf{R}\mathrm{F}} p \stackrel{\tiny\textit{def}}{=} \mathord{\textbf{B}\mathrm{A}} \neg \mathord{\textbf{B}\mathrm{A}} p.$$

This expresses a widely endorsed analysis of refraining (or “forbearing”).[^note-103] In quasi-English, *it is a case of refraining by our agent that* $p$ if and only if our agent brings it about that she does not bring it about that $p$. The importance of this in agency theory is based on the assumption that refraining from doing something is distinct from simply not doing something. In the current agential framework, this boils down to the denial of the following claim:

$$*: \neg \mathord{\textbf{B}\mathrm{A}} p \rightarrow \mathord{\textbf{R}\mathrm{F}} p.$$

No agent brings about logical truths, but neither does an agent bring it about (by anything she does do) that she doesn’t bring about such logical truths. It has nothing to do with what she does. That \* can’t hold is easily proven given any consistent system with $\mathord{\textbf{B}\mathrm{A}}$-RE and $\mathord{\textbf{B}\mathrm{A}}$-NO. So refraining from $p$ is not equivalent to merely not bringing about $p$. Whether or not it is of great importance in deontic logic itself is a more controversial matter. It would hinge on matters like whether or not there is a difference between being obligated to not bring it about that $p$ and being obligated to bring it about that you don’t bring it about that $p$.

An alternative account sometimes given of refraining is that of inaction coupled with ability: to refrain from bringing it about that $p$ is to be *able* to bring it about that $p$ and to not bring it about that $p$. (See von Wright 1963, on “forbearance”.) This might be expressed as follows:

$$\mathord{\textbf{R}\mathrm{F}} p \stackrel{\tiny\textit{def}}{=} \neg \mathord{\textbf{B}\mathrm{A}} p \mathbin{\&} \mathord{\textbf{A}\mathrm{B}} p,$$

where “$\mathord{\textbf{A}\mathrm{B}}$” is interpreted as an agential *ability* operator, perhaps a compound operator of the broad form “$\Diamond \mathord{\textbf{B}\mathrm{A}} p$”, with “$\Diamond$“ suitably constrained (e.g., as what is now still possible or still possible relative to our agent). In some frameworks, the two proposed analysans of refraining are provably equivalent (e.g., Horty 2001).[^note-104] Informally one might argue that if I am able to bring it about that $p$ and don’t, then I don’t bring it about that $p$ by whatever it is that I do bring about instead, and so I refrain per the first analysis; and if I truly bring it about by what I do that I don’t bring it about that $p$, then I must have been able to bring it about that $p$ even though I didn’t, so I refrain per the second analysis.

### F. The Paradox of Epistemic Obligation (Åqvist 1967)

Consider:

**(1)**

The bank is being robbed.

**(2)**

It ought to be the case that Jones (the guard) knows that the bank is being robbed.

**(3)**

It ought to be the case that the bank is being robbed.

Let us symbolize “Jones knows that the bank is being robbed” by “K$_j$r”, and add the operator K$_j$ to SDL. Then it would appear that a correct way to symbolize (1)–(3) is:

**(1′)**

$r$

**(2′)**

$\mathord{\textbf{O}\mathrm{B}} K_j r$

**(3′)**

$\mathord{\textbf{O}\mathrm{B}} r$

But it is a logical truth that if one knows that $p$, then $p$ is the case—Jones knows the bank is being robbed only if it is being robbed. So $\vdash K_j r \rightarrow r$ would hold in any system augmented with a faithful logic of knowledge. So in such a system, it would follow by RM that $\vdash \mathord{\textbf{O}\mathrm{B}} K_j r \rightarrow \mathord{\textbf{O}\mathrm{B}} r$ and from this conditional and (2′), we can derive (3′) by MP.[^note-105] However, it hardly seems to follow from the fact that it is obligatory that the guard knows that the bank is being robbed, that it is likewise obligatory that the bank is being robbed. More generally, it seems that any plausible enrichment of SDL with a knowledge operator has the implausible property that, if an agent is obligated to know that a certain (impermissible) state of affairs obtains, then this state of affairs is itself also obligatory.[^note-106]

### G. Collapse of Conflicts into Impossible Obligations

We saw in Section 3 that Kant’s Law, when represented as $\mathord{\textbf{O}\mathrm{B}} p \rightarrow \Diamond p$, is a theorem of KT*d*. A weaker, and so more plausible, claim than that of Kant’s Law is that something cannot be obligatory unless it is at least *logically* possible. In SDL, this might be expressed by the rule:

If $\vdash \neg p$ then $\vdash \neg \mathord{\textbf{O}\mathrm{B}} p$.

This is easily derivable in SDL from $\mathord{\textbf{O}\mathrm{B}}$-NEC and NC. Claiming that Romeo is not obligated to square the circle even if he solemnly promised Juliet is a reasonable stance, and one essential to the vast majority of deontic systems, since they endorse $\mathord{\textbf{O}\mathrm{B}}$-OD (i.e., $\vdash \neg \mathord{\textbf{O}\mathrm{B}} \bot)$.[^note-107]

However, this points to another puzzle for SDL. The rule above is equivalent to $\vdash \mathord{\textbf{O}\mathrm{B}}$-OD in any system with $\mathord{\textbf{O}\mathrm{B}}$-RE, and in fact, in the context of SDL, these are both equivalent to NC. That is, we could replace the latter axiom with either $\mathord{\textbf{O}\mathrm{B}}$-OD or the preceding rule and have a system equivalent to SDL. In particular, in any system with K and RM, $(\mathord{\textbf{O}\mathrm{B}} p \mathbin{\&} \mathord{\textbf{O}\mathrm{B}} \neg p) \leftrightarrow \mathord{\textbf{O}\mathrm{B}} \bot $ is a theorem. The distinction between conflicts of obligation and logically impossible obligations collapses. Separating NC from $\mathord{\textbf{O}\mathrm{B}}$-OD is now quite routine in conflict-allowing deontic logics.[^note-108]

### H. A Puzzle About Kant’s Law

Consider:

**(1)**

I’m obligated to pay you back \$10 tonight.

**(2)**

I can’t pay you back \$10 tonight (e.g., I just gambled away my last dime).

Let us represent the above sentences in KT*d* (which includes SDL), but supplemented with our earlier agency operator:

**(1′)**

$\mathord{\textbf{O}\mathrm{B}} \mathord{\textbf{B}\mathrm{A}} p$

**(2′)**

${\sim}\Diamond \mathord{\textbf{B}\mathrm{A}} p$[^note-109]

(1) and (2) appear to be consistent. Often, people are unable to fulfill their financial obligations, yet it is a truism that financial obligations are obligations. However in KT*d*, it is a theorem that $\mathord{\textbf{O}\mathrm{B}} q \rightarrow \Diamond q$. So, with **B**A*p* as *q*, from (1)′, we derive $\Diamond \mathord{\textbf{B}\mathrm{A}} q$, contradicting (2)′.

For a variant of this example, consider:

**(1)**

I owe you ten dollars, but I can’t pay you back.

**(2)**

I’m obligated to pay you ten dollars, but I can’t.

(2) seems to follow from (1), and (1) hardly seems contradictory, since owing money clearly does not entail being able to pay the money owed. Thomason 1981b suggests a distinction between deliberative contexts of evaluation and judgmental contexts, where in the latter context evaluations such as (1) above need not satisfy Kant’s law since, roughly, we go back in time and evaluate the present in terms of where things would now be relative to optimal past options that were accessible but no longer are. For a more recent study of Ought Implies Can using deontic logic and logics of agency, see van Berkel 2026.

## Notes（原文脚注，引自主文）

[^note-98]: 98\. Cf. the deontic logic in Meyer 1988, where a set of operators for action (drawn from dynamic logic) are used along with a separate set of propositional operators.

[^note-99]: 99\. The interrelationships between the rules and axioms which constitute the equivalence between these systems is taken for granted in work on deontic logic, and is thus useful to know.

[^note-100]: 100\. By RE and some PC manipulations, $\mathord{\textbf{O}\mathrm{B}}$-K is equivalent to

$$\neg \neg \mathord{\textbf{O}\mathrm{B}} \neg(p \mathbin{\&} \neg q) \rightarrow(\neg \mathord{\textbf{O}\mathrm{B}} \neg \neg q \rightarrow \neg \mathord{\textbf{O}\mathrm{B}} \neg \neg p),$$

and then by definition of $\mathord{\textbf{P}\mathrm{E}}$, we get

$$\neg \mathord{\textbf{P}\mathrm{E}} (p \mathbin{\&} \neg q) \rightarrow(\mathord{\textbf{P}\mathrm{E}} \neg q \rightarrow \mathord{\textbf{P}\mathrm{E}} \neg p).$$

By PC, NC is equivalent to

$$\neg \neg \mathord{\textbf{O}\mathrm{B}} \neg \neg p \rightarrow \neg \mathord{\textbf{O}\mathrm{B}} \neg p,$$

and this is equivalent by definition to $\neg \mathord{\textbf{P}\mathrm{E}} \neg p \rightarrow \mathord{\textbf{P}\mathrm{E}} p$. Lastly, by PC, $\mathord{\textbf{O}\mathrm{B}}$-NEC is equivalent to if $\vdash \neg p$ then $\vdash \neg \neg \mathord{\textbf{O}\mathrm{B}} \neg p$, and this is equivalent by definition to: if $\vdash \neg p$ then $\vdash \neg \mathord{\textbf{P}\mathrm{E}} p$,

[^note-101]: 101\. Note that this is in contrast to $j$ itself, where the latter formula does hold, for the reader can easily verify that $(\mathord{\textbf{O}\mathrm{B}} p \rightarrow p)$ holds at $k$ in this model, and $k$ is the only world acceptable to $j$.

[^note-102]: 102\. The remaining items hold independently of seriality. Completing the proof amounts to both a proof of SDL’s soundness with respect to our semantics, and of $\mathord{\textbf{O}\mathrm{B}}$-U’s invalidity and so non-derivability in SDL.

[^note-103]: 103\. It has been most utilized by Belnap and coworkers. See Belnap et al. 2001, and its references to prior papers.

[^note-104]: 104\. But not so for the “achievement” agency operator in Belnap et al. 2001.

[^note-105]: 105\. The formula (1′) is not really essential here, it just helps to clarify that (2) does not express some strange standing obligation but a transient one that emerges as a result of the *de facto* robbery.

[^note-106]: 106\. Theoretically one could claim that we have a conflict of obligations here, but this seems quite implausible. The banks’ being robbed appears to be definitely non-obligatory.

[^note-107]: 107\. However see Da Costa & Carnielli 1986 which develops a paraconsistent deontic logic.

[^note-108]: 108\. Some early discussions and attempted solutions to this collapse can be found in Chellas 1980 and Schotch & Jennings 1981. They use non-normal modal logics for deontic logic. Brown 1996b uses a similar approach to Chellas’ for modeling conflicting obligations, but with the addition of an ordering relation on obligations to model the relative stringency of obligations, thus moving in the direction of a model addressing Plato’s Dilemma as well.

[^note-109]: 109\. Possibility is here interpreted as consistency with the implicit agent’s current abilities (and inabilities), so (2’) says it is consistent with her agential powers that she brings about *p.*
