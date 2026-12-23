# logic-temporal — axiomatic-fotl-varying（supplement）

> （《logic-temporal》词条补充材料，源：plato.stanford.edu/entries/logic-temporal/axiomatic-fotl-varying.html）

## Supplement to Temporal Logic

## Supplement: Axiomatic System **FOTL(VD)** for the Minimal FOTL with Varying Domain Semantics

The axiomatic system below is an adaptation of similar axiomatic systems that can be found in Rescher and Urquhart (1971, Chapter XX) and McArthur (1976, Chapter 4).

I. **Axiom schemes:**

1. All axioms of the minimal propositional temporal logic $\mathbf{K}_{t}$
1. Restricted Universal Instantiation ($\forall$-Elimination): $\forall y(\forall x \varphi(x) \rightarrow \varphi[y/x])$, for any $y$ free for substitution for $x$ in *φ*
1. Vacuous Generalization: $\forall x \varphi \leftrightarrow \varphi$, if $x$ does not occur free in *φ*
1. $\forall$-Distributivity: $\forall x (\varphi \rightarrow \psi) \rightarrow (\forall x \varphi \to \forall x \psi)$
1. $\forall$-Permutation: $\forall x \forall y \varphi \rightarrow \forall y \forall x \varphi$
1. Reflexivity of equality: $\forall x (x = x)$
1. Extensionality: $\forall x \forall y (x = y \rightarrow (\varphi[x/z] \rightarrow \varphi[y/z]))$
1. Necessity of non-equality: $\forall x\forall y(x \neq y \rightarrow A (x \neq y))$ (Recall that $A \varphi = H \varphi \land \varphi \land G \varphi$.)

II. **Inference rules**  (where $\vdash_{\mathrm{VD}}$ denotes derivability in **FOTL(VD)**):

1. Modus Ponens: If $\vdash_{\mathrm{VD}} \varphi \rightarrow \psi$ and $\vdash_{\mathrm{VD}} \varphi$, then $\vdash_{\mathrm{VD}} \psi$
1. $G$-Necessitation: If $\vdash_{\mathrm{VD}} \varphi$, then $\vdash_{\mathrm{VD}} G \varphi$
1. $H$-Necessitation: If $\vdash_{\mathrm{VD}} \varphi$, then $\vdash_{\mathrm{VD}} H \varphi$
