# kochen-specker — sfderiv（supplement）

> （《kochen-specker》词条补充材料，源：plato.stanford.edu/entries/kochen-specker/sfderiv.html）

## Supplement to The Kochen-Specker Theorem

## Derivation of STAT FUNC

The result is proved for a pure state and a non-degenerate discrete observable *A* with eigenvalues *a*<sub>*i*</sub>.

We first rewrite the statistical algorithm for projection operators:

> (1) prob(*v*(*A*)<sup>| ψ></sup> = *a*<sub>*k*</sub>) = Tr(*P*<sub>| *a*<sub>*k*</sub>></sub> · *P*<sub>| ψ></sub>)

For an arbitrary function f: **R** → **R** (where **R** is the set of real numbers) we define the function of an observable *A* as:

> *f*(*A*) =<sub>df</sub> Σ<sub>*i*</sub> *f*(*a*<sub>*i*</sub>) *P*<sub>| *a*<sub>*i*</sub>></sub>

Moreover, we introduce the characteristic function χ<sub>*a*</sub> as:

> | χ<sub>*a*</sub>(*x*) | = 1 for *x* = *a* |
> | -------------------- | ----------------- |
> | | = 0 for *x* ≠ *a* |

As a result, we can rewrite a project operator *P*<sub>| *a*<sub>*k*</sub>></sub> as:

> (2) *P*<sub>| *a*<sub>*k*</sub>></sub> = χ<sub>*a*<sub>*k*</sub></sub>(*A*)

and thus the statistical algorithm as:

> prob(*v*(*A*)<sup>| ψ></sup>=*a*<sub>*k*</sub>) = Tr(χ<sub>*a*<sub>*k*</sub></sub>(*A*) · *P*<sub>| ψ></sub>)

We also use a simple mathematical property of characteristic functions:

> χ<sub>*a*</sub>(*f*(*x*)) = χ<sub>*f*<sup>−1</sup>(*a*)</sub>(*x*)

whence we can also write:

> (3) χ<sub>*a*</sub>(*f*(*A*)) = χ<sub>*f*<sup>−1</sup>(*a*)</sub>(*A*)

Then:

> | prob(*v*(*f*(*A*))<sup>\| φ></sup> = *b*) | = | Tr(*P*<sub>\| *b*></sub> · *P*<sub>\| *φ*></sub>) | (by (1)) |
> | ----------------------------------------- | - | ------------------------------------------------- | -------- |
> | | = | Tr(χ<sub>*b*</sub>(*f*(*A*)) · *P*<sub>\| *φ*></sub>) | (by (2)) |
> | | = | Tr(χ<sub>*f*<sup>−1</sup>(*b*)</sub>(*A*) · *P*<sub>\| *φ*></sub>) | (by (3)) |
> | | = | Tr(*P*<sub>\| *f*<sup>−1</sup>(*b*)></sub> · *P*<sub>\| *φ*></sub>) | (by (2)) |
> | | = | prob(*v*(*A*)<sup>\| φ></sup> = *f*<sup>−1</sup>(*b*)) | (by (1)) |

Hence:

> prob(*v*(*f*(*A*))<sup>| φ></sup> = *b*)    =    prob(*v*(*A*)<sup>| φ></sup> = *f*<sup>−1</sup>(*b*))

Now since

> *v*(*A*) = *f*<sup>−1</sup>(*b*)    ⇔    *f*(*v*(*A*)) = *b*,

we have

> prob(*v*(f(*A*))<sup>| φ></sup> = b)    =    prob(*f*(v(*A*))<sup>| φ></sup> = b)

which is STAT FUNC.

Return to The Kochen-Specker Theorem
