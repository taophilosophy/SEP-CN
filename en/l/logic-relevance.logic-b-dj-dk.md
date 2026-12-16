# logic-relevance — logic-b-dj-dk（supplement）

> （《logic-relevance》词条补充材料，源：plato.stanford.edu/entries/logic-relevance/logic-b-dj-dk.html）

## Supplement to Relevance Logic

## The Logics $\mathbf{B}, \mathbf{DJ}$, and $\mathbf{DK}$

Here is a Hilbert-style axiomatisation of the logic $\mathbf{B}$ (for “Base Logic”). The implication, conjunction, and disjunction fragment of $\mathbf{B}$ is the weakest system that can be given a Routley-Meyer semantics.

<table class="cellpad-med-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Axiom Scheme</em></td> <td><em>Axiom Name</em></td> </tr> <tr> <td>1.</td> <td>$A\rightarrow A$ </td> <td>Identity</td> </tr> <tr> <td>2.</td> <td>$A\rightarrow(A\vee B)$; $B\rightarrow(A\vee B)$</td> <td>Or-Intro.</td> </tr> <tr> <td>3.</td> <td>$((A\rightarrow B) \mathbin{\&}(A\rightarrow C))\rightarrow(A\rightarrow(B \mathbin{\&} C))$</td> <td>And-Intro.</td> </tr> <tr> <td>4.</td> <td>$((A\rightarrow C) \mathbin{\&}(B\rightarrow C))\rightarrow((A\vee B)\rightarrow C)$</td> <td>Or-Elim.</td> </tr> <tr> <td>5.</td> <td>$(A \mathbin{\&} B)\rightarrow A$; $(A \mathbin{\&} B) \rightarrow B$</td> <td>And-Elim.</td> </tr> <tr> <td>6.</td> <td>$(A \mathbin{\&}(B\vee C))\rightarrow((A \mathbin{\&} B)\vee(A \mathbin{\&} C))$ </td> <td>Distribution</td> </tr> <tr> <td>7.</td> <td>$\neg \neg A\rightarrow A$ </td> <td>Double Negation-Elim.</td> </tr> </table>

<table class="cellpad-med-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Rule</em></td> <td><em>Name</em></td> </tr> <tr> <td>1.</td> <td>$A \rightarrow B, A \vdash B$</td> <td>Modus Ponens</td> </tr> <tr> <td>2.</td> <td>$A \rightarrow B \vdash(B \rightarrow C) \rightarrow(A \rightarrow C)$</td> <td>Rule Suffixing</td> </tr> <tr> <td>3.</td> <td>$B \rightarrow C \vdash(A \rightarrow B) \rightarrow(A \rightarrow C)$</td> <td>Rule Prefixing</td> </tr> <tr> <td>4.</td> <td>$A \rightarrow$ <em>$\neg$B</em> $\vdash B \rightarrow$ <em>$\neg$A</em></td> <td>Rule Contraposition</td> </tr> </table>

The logic $\mathbf{DJ}$ is obtained from adding to $\mathbf{B}$ the conjunctive syllogism axiom: $((A\rightarrow B) \mathbin{\&}(B\rightarrow C))\rightarrow(A\rightarrow C)$. The logic $\mathbf{DK}$ is obtained by adding the law of excluded middle $(A\vee \neg A)$ to $\mathbf{DJ}$.

The use of “D” in the names of these logics stands for “dialectical”, and is so used because these logics are particularly useful for dealing with paradoxes and other usual sources of contradictions. Although the original intended connection with 19th Century dialectial theories has been largely disregarded in the contemporary literature, the traditional names have been retained.
