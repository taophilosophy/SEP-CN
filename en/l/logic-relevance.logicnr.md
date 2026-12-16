# logic-relevance — logicnr（supplement）

> （《logic-relevance》词条补充材料，源：plato.stanford.edu/entries/logic-relevance/logicnr.html）

## Supplement to Relevance Logic

## The Logic NR

Here is a Hilbert-style axiomatisation of the logic $\mathbf{NR}$.

Our language contains propositional variables, parentheses, necessity, negation, conjunction, and implication. In addition, we use the following defined connectives:

$$\begin{align} A\vee B &=_{df} \neg(\neg A \mathbin{\&} \neg B) \\ A \leftrightarrow B &=_{df} (A \rightarrow B) \mathbin{\&}(B \rightarrow A) \end{align}$$

<table class="cellpad-med-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Axiom Scheme</em></td> <td><em>Axiom Name</em></td> </tr> <tr> <td>1.</td> <td> $A \rightarrow A$</td> <td>Identity</td> </tr> <tr> <td>2.</td> <td> $(A \rightarrow B) \rightarrow((B \rightarrow C) \rightarrow(A \rightarrow C))$</td> <td>Suffixing</td> </tr> <tr> <td>3.</td> <td>$A \rightarrow((A \rightarrow B) \rightarrow B)$</td> <td>Assertion</td> </tr> <tr> <td>4.</td> <td>$(A \rightarrow(A \rightarrow B)) \rightarrow(A \rightarrow B)$</td> <td>Contraction</td> </tr> <tr> <td>5.</td> <td>$(A \mathbin{\&} B) \rightarrow A,(A \mathbin{\&} B) \rightarrow B$</td> <td> &amp; -Elimination</td> </tr> <tr> <td>6.</td> <td>$A \rightarrow(A\vee B), B \rightarrow(A\vee B)$</td> <td>$\vee$-Introduction</td> </tr> <tr> <td>7.</td> <td>$((A \rightarrow B) \mathbin{\&}(A \rightarrow C)) \rightarrow(A \rightarrow(B \mathbin{\&} C))$</td> <td>&amp; -Introduction</td> </tr> <tr> <td>8.</td> <td>$((A\vee B) \rightarrow C)\leftrightarrow((A \rightarrow C) \mathbin{\&}(B \rightarrow C))$</td> <td>$\vee$-Elimination</td> </tr> <tr> <td>9.</td> <td>$(A \mathbin{\&}(B\vee C)) \rightarrow((A \mathbin{\&} B)\vee(A \mathbin{\&} C))$</td> <td>Distribution</td> </tr> <tr> <td>10.</td> <td>$(A \rightarrow \neg B) \rightarrow(B \rightarrow \neg A)$</td> <td>Contraposition</td> </tr> <tr> <td>11.</td> <td>$\neg \neg A \rightarrow A$</td> <td>Double Negation</td> </tr> <tr> <td>12.</td> <td>$\Box(A \rightarrow B) \rightarrow(\Box A \rightarrow \Box B)$</td> <td>K</td> </tr> <tr> <td>13.</td> <td>$(\Box A \mathbin{\&} \Box B) \rightarrow \Box(A \mathbin{\&} B)$</td> <td>K&amp;</td> </tr> </table>

<table class="cellpad-med-dense vert-top wid85 avoid-break"> <tr> <td class="wid10"></td> <td class="wid50"><em>Rule</em></td> <td><em>Name</em></td> </tr> <tr> <td>1.</td> <td>$A \rightarrow B, A \vdash B$</td> <td>Modus Ponens</td> </tr> <tr> <td>2.</td> <td> $A, B \vdash A \mathbin{\&} B$</td> <td>Adjunction</td> </tr> <tr> <td>3.</td> <td> $A \vdash \Box A$</td> <td>Necessitation</td> </tr> </table>
