# possible-worlds — semantics-abstractionist-intensionality（supplement）

> （《possible-worlds》词条补充材料，源：plato.stanford.edu/entries/possible-worlds/semantics-abstractionist-intensionality.html）

## Supplement to Possible Worlds

## The Intensionality of Abstractionist Possible World Semantics

The intensionality of possible world semantics under an abstractionist ontology is vividly illustrated by extending the formal analysis provided in the supplementary document [The Extensionality of Possible World Semantics](possible-worlds.semantics-extensionality.md). Recall that the formalized first-order metalanguage in that document included the set membership predicate ∈ as well as some additional metalinguistic primitives. However, we will not need the world predicate ‘*World*’ or the constant ‘\@’ for the actual world, as these are definable for the abstractionist. Abstractionist semantics requires the following:

<table cellpadding="0" cellspacing="0" border="0" width="0"> <tr> <td align="right"><i>SOA</i>(<i>x</i>):</td> <td>&nbsp;&nbsp;</td> <td><i>x</i> is a state of affairs</td> </tr> <tr> <td align="right"><i>Ob(</i><i>s</i>):</td> <td>&nbsp;&nbsp;</td> <td>(state of affairs) <i>s</i> obtains</td> </tr> <tr> <td align="right"><i>T</i>(&phi;,<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>(formula) &phi; is true at (world) <i>w</i></td> </tr> <tr> <td align="right"><i>dom</i>(<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>the domain of world <i>w</i></td> </tr> <tr> <td align="right"><i>ext</i>(&pi;,<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>the extension of (<i>n</i>-place predicate) &pi; at world <i>w</i></td> </tr> <tr> <td align="right"><i>den</i>(&tau;):</td> <td>&nbsp;&nbsp;</td> <td>the denotation of (constant or variable) &tau;</td> </tr> </table>

We assume there are appropriate abstractionist axioms for these primitives, e.g., that only SOAs can obtain — ◻∀*x*(*Ob*(*x*) → *SOA*(*x*)) — that anything that could be an SOA is an SOA, ◻∀*x* (◇*SOA*(*x*) → *SOA*(*x*)) — and so on. To formalize the abstractionist notion of a possible world and to pick out the actual world, four auxiliary definitions are needed:

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> <i>Poss</i>(<i>s</i>) =<sub><i>def</i></sub> &#9671;<i>Ob</i>(<i>s</i>) </td> </tr> </table>

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> <i>Inc</i>(<i>s</i>,<i>t</i>) =<sub><i>def</i></sub> &#9723;(<i>Ob</i>(<i>s</i>) &rarr; <i>Ob</i>(<i>t</i>)) </td> </tr> </table>

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> <i>Pre</i>(<i>s</i>,<i>t</i>) =<sub><i>def</i></sub> &#9723;(<i>Ob</i>(<i>s</i>) &rarr; ~<i>Ob</i>(<i>t</i>)) </td> </tr> </table>

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> <i>Max</i>(<i>s</i>) =<sub><i>def</i></sub> &forall;<i>t</i>(<i>Inc</i>(<i>s</i>,<i>t</i>) &or; <i>Pre</i>(<i>s</i>,<i>t</i>)) </td> </tr> </table>

Given these we have:

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> <i>World</i>(<i>s</i>) =<sub><i>def</i></sub> <i>Poss</i>(<i>s</i>) &and; <i>Max</i>(<i>s</i>) </td> </tr> </table>

<table> <tr valign="baseline"> <td width="50" align="right"><b>&bull;</b></td> <td width="10"></td> <td> @ =<sub><i>def</i></sub> the <i>s</i>(<i>World</i>(<i>s</i>) &and; <i>Ob</i>(<i>s</i>)) </td> </tr> </table>

As before, truth can be defined as truth in the actual world:

* *True*(φ) =<sub>*def*</sub> *T*(φ,\@).

Now, recall that the formalized definition of truth in basic possible world semantics yielded the following clause for (6):

* *True*(‘◻∀*x*(*Px* → *Mx*)’) ↔ ∀*w*∀*x*((*World*(*w*) ∧ *x* ∈ *dom*(*w*)) → (*x* ∉ *ext*(‘*P*’,*w*) ∨ *x* ∈ *ext*(‘*M*’,*w*))).

Spelling out the '*World*' predicate according to our definition, then, we have:

* *True*(‘◻∀*x*(*Px* → *Mx*)’) ↔ ∀*w*∀*x*((*Poss*(*w*) ∧ *Max*(*w*) ∧ *x* ∈ *dom*(*w*)) → (*x* ∉ *ext*(‘*P*’,*w*) ∨ *x* ∈ *ext*(‘*M*’,*w*))).

And unpacking the definitions of '*Poss* and '*Max*' in turn yields:

* *True*(‘◻∀*x*(*Px* → *Mx*)’) ↔ ∀*w*∀*x*((◇*Ob*(*w*) ∧ (∀s◻(*Ob*(*s*) → *Ob*(*t*)) ∨ ∀s◻(*Ob*(*s*) → ~*Ob*(*t*))) ∧ *x* ∈ *dom*(*w*)) → (*x* ∉ *ext*(‘*P*’,*w*) ∨ *x* ∈ *ext*(‘*M*’,*w*))),

and the irreducibly intensional character of the truth condition becomes evident.

Return to the article “Possible Worlds”
