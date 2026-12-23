# kochen-specker — proofvc1（supplement）

> （《kochen-specker》词条补充材料，源：plato.stanford.edu/entries/kochen-specker/proofvc1.html）

## Supplement to The Kochen-Specker Theorem

## Proof of VC1

We exploit two mathematical facts about projection operators *P*<sub>*i*</sub>:

> (A) *P*<sub>*i*</sub>² = *P*<sub>*i*</sub> (the *P*<sub>*i*</sub> are ‘idempotent’);
>
> (B) If H is a Hilbert space of denumerable dimension, and if the *P*<sub>*i*</sub> are operators projecting on *q*ᵢ, where the set {*q*<sub>*i*</sub>} forms an orthonormal basis of *H*, then Σ<sub>*i*</sub> *P*<sub>*i*</sub>=*I* (where *I* is the identity operator) (the *P*<sub>*i*</sub> form ‘a resolution of the identity’).

Consider now an arbitrary state |ψ> and an arbitrary nondegenerate operator *Q* on H₃, its eigenvectors |*q*₁>, |*q*₂>, |*q*₃>, and projection operators *P*₁, *P*₂, *P*₃ whose ranges are the rays spanned by these vectors. The eigenvectors form an orthonormal basis, thus, by (B):

> *P*₁ + *P*₂ + *P*₃ = *I*

Now, *P*₁, *P*₂, *P*₃ are compatible, so from assumption KS2 (a) (Sum Rule):

> *v*(*P*₁) + *v*(*P*₂) + *v*(*P*₃) = *v*(*I*)

Now, from KS2 (b) (Product Rule) and (A):

> <table> <tr> <td>&nbsp;&nbsp;&nbsp;</td> <td><em>v</em>(<em>P</em><sub><em>i</em></sub>)<sup>2</sup> = <em>v</em>(<em>P</em><sub><em>i</em></sub><sup>2</sup>) = <em>v</em>(<em>P</em><sub><em>i</em></sub>)</td> </tr> <tr> <td>&rArr;</td> <td><em>v</em>(<em>P</em><sub><em>i</em></sub>) = 1 or 0</td> </tr> </table>

Now, assume an observable *R* such that *v*(*R*) ≠ 0 in state |ψ>. From this assumption and KS2 (b) (Product Rule):

> <table> <tr> <td>&nbsp;&nbsp;&nbsp;</td> <td><em>v</em>(<em>R</em>) = <em>v</em>(<em>I</em> <em>R</em>) = <em>v</em>(<em>I</em>)&nbsp;<em>v</em>(<em>R</em>)</td> </tr> <tr> <td>&rArr;</td> <td><em>v</em>(<em>I</em>) = 1</td> </tr> </table>

Hence:

> (VC1)  *v*(*P*₁) + *v*(*P*₂) + *v*(*P*₃) = 1

where *v*(*P*<sub>*i*</sub>) = 1 or 0, for *i* = 1, 2, 3.

Return to The Kochen-Specker Theorem
