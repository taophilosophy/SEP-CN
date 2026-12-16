# possible-worlds — semantics-extensionality（supplement）

> （《possible-worlds》词条补充材料，源：plato.stanford.edu/entries/possible-worlds/semantics-extensionality.html）

## Supplement to Possible Worlds

## The Extensionality of Possible World Semantics

As noted, possible world semantics does not make modal logic itself extensional; the substitutivity principles all remain invalid for modal languages under (basic) possible worlds semantics. Rather, it is the semantic theory itself — more exactly, the logic in which the theory is expressed — that is extensional. Specifically, basic possible world semantics for a given modal language ℒ, when formalized, is expressed in a (non-modal) first-order language ℒ<sub>PWS</sub> that contains the set membership predicate ‘∈’ supplemented with dedicated predicates, function symbols, and constants, as well as mechanisms for talking about the expressions of ℒ and their possible world interpretations, notably:

<table cellpadding="0" cellspacing="0" border="0" width="0"> <tr> <td align="right"><i>World</i>(<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td><i>w</i> is a world</td> </tr> <tr> <td align="right"><i>T</i>(&phi;,<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>(formula) &phi; is true at (world) <i>w</i></td> </tr> <tr> <td align="right"><i>dom</i>(<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>the domain of world <i>w</i></td> </tr> <tr> <td align="right"><i>ext</i>(&pi;,<i>w</i>):</td> <td>&nbsp;&nbsp;</td> <td>the extension of (<i>n</i>-place predicate) &pi; at world <i>w</i></td> </tr> <tr> <td align="right"><i>den</i>(&tau;):</td> <td>&nbsp;&nbsp;</td> <td>the denotation of (constant or variable) &tau;</td> </tr> <tr> <td align="right">@:</td> <td>&nbsp;&nbsp;</td> <td>the actual world</td> </tr> </table>

Thus, for example, by formalizing the definition of truth simpliciter as truth in the actual world:

* *True*(φ) =<sub>*def*</sub> *T*(φ,\@)

the complete statement of the truth conditions for (6), expressed more formally in ℒ<sub>PWS</sub>, take on the following form:

* *True*(‘◻∀*x*(*Px* → *Mx*)’) ↔ ∀*w*∀*x*((*World*(*w*) ∧ *x* ∈ *dom*(*w*)) → (*x* ∉ *ext*(‘ *P*’,*w*) ∨ *x* ∈ *ext*(‘*M*’,*w*))).

The semantic theory for this language ℒ<sub>PWS</sub>, of course, is just our Tarskian semantics above. Thus, the logic of possible world semantics is simply an extensional first-order logic in a dedicated language. It is in this clear sense that basic possible world semantics is an extensional semantic theory for modal languages. It can therefore be said that modal logic with a basic possible world semantics is itself extensional in a derivative sense: the logic that gives full expression to the meanings of modal sentences is extensional in the primary sense that, in that logic, all substitutivity principles are valid.

Return to the article “Possible Worlds”
