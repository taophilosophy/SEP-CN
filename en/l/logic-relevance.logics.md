# logic-relevance — logics（supplement）

> （《logic-relevance》词条补充材料，源：plato.stanford.edu/entries/logic-relevance/logics.html）

## Supplement to Relevance Logic

## The Logic S

Here is a Hilbert-style axiomatisation of the logic $\mathbf{S}$ (for “syllogism”).

Our language contains propositional variables, parentheses and one connective: implication.

<table class="cellpad-small-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Axiom Scheme</em></td> <td><em>Axiom Name</em></td> </tr> <tr> <td>1.</td> <td>$(B\rightarrow C) \rightarrow((A\rightarrow B) \rightarrow(A\rightarrow C))$</td> <td>Prefixing</td> </tr> <tr> <td>2.</td> <td>$(A\rightarrow B) \rightarrow((B\rightarrow C) \rightarrow(A\rightarrow C))$</td> <td>Suffixing</td> </tr> </table>

<table class="cellpad-small-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Rule</em></td> <td><em>Name</em></td> </tr> <tr> <td>1.</td> <td>$A \rightarrow B, B \rightarrow C \vdash A \rightarrow C$</td> <td>Transitivity</td> </tr> <tr> <td>2.</td> <td>$A \rightarrow B \vdash(B \rightarrow C) \rightarrow(A \rightarrow C)$</td> <td>Rule Suffixing</td> </tr> <tr> <td>3.</td> <td>$B \rightarrow C \vdash(A \rightarrow B) \rightarrow(A \rightarrow C)$</td> <td>Rule Prefixing</td> </tr> </table>

The logic **T-W** is $\mathbf{S}$ with the addition of the identity axiom $(A\rightarrow A)$. Martin’s theorem is that no instance of the identity axiom is a theorem of $\mathbf{S}$. It is a corollary of Martin’s theorem that in **T-W** if both $A\rightarrow B$ and $B\rightarrow A$ are provable, then $A$ and $B$ are the same formula (see Anderson, Belnap, and Dunn (1992) §66).
