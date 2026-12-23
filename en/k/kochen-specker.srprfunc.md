# kochen-specker — srprfunc（supplement）

> （《kochen-specker》词条补充材料，源：plato.stanford.edu/entries/kochen-specker/srprfunc.html）

## Supplement to The Kochen-Specker Theorem

## Derivation of Sum Rule and Product Rule from FUNC

The three principles, in full detail, are:

> **FUNC:** Let **A** be a self-adjoint operator associated with observable *A*, let *f*: **R**→**R** be an arbitrary function, such that **f(A)** is a self-adjoint operator, and let | φ> be an arbitrary state; then **f(A)** is associated uniquely with an observable *f*(*A*) such that:
>
> > *v*(*f*(*A*))<sup>|φ></sup> = *f*(*v*(*A*))<sup>|φ></sup>
>
> **Sum Rule:** If **A** and **B** are commuting self-adjoint operators corresponding to observables *A* and *B*, respectively, then *A* + *B* is the unique observable corresponding to the self-adjoint operator **A + B** and
>
> > *v*(*A* + *B*)<sup>|φ></sup> = *v*(*A*)<sup>|φ></sup> + *v*(*B*)<sup>|φ></sup>
>
> **Product Rule:** If **A** and **B** are commuting self-adjoint operators corresponding to observables *A* and *B*, respectively, then if *A* · *B* is the unique observable corresponding to the self-adjoint operator **A** · **B** and
>
> > *v*(*AB*)<sup>|φ></sup> = *v*(*A*)<sup>|φ></sup> · *v*(*B*)<sup>|φ></sup>

In order to derive Sum Rule and Product Rule from FUNC, we use the following mathematical fact: Let **A** and **B** be commuting operators, then there is a maximal operator **C** and there are functions *f*, *g* such that **A** = *f*(**C**) and **B** = *g*(**C**).

So, for two commuting operators **A**, **B**:

> Since **A** = *f*(**C**) and **B** = *g*(**C**), there is a function *h* = *f*+*g*, such that **A + B** = *h*(**C**).

Therefore:

> <table> <tr> <td valign="middle"><em>v</em>(<em>A</em> + <em>B</em>)<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>h</em>(<em>v</em>(<em>C</em>)<sup>&#124;&phi;&gt;</sup>)</td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(by FUNC)</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>f</em>(<em>v</em>(C)<sup>&#124;&phi;&gt;</sup>) + <em>g</em>(<em>v</em>(C)<sup>&#124;&phi;&gt;</sup>)</td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">&nbsp;</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>v</em>(<em>f</em>(<em>C</em>))<sup>&#124;&phi;&gt;</sup> + <em>v</em>(<em>g</em>(<em>C</em>))<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(by FUNC)</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>v</em>(<em>A</em>)<sup>&#124;&phi;&gt;</sup> + <em>v</em>(<em>B</em>)<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(Sum Rule)</td> </tr> </table>

Similarly:

> Since **A** = *f*(**C**) and **B** = *g*(**C**), there is a function *k* = *f*·*g*, such that **A**·**B** = *k*(**C**).

Therefore:

> <table> <tr> <td valign="middle"><em>v</em>(<em>A</em> &middot; <em>B</em>)<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>k</em>(<em>v</em>(<em>C</em>)<sup>&#124;&phi;&gt;</sup>)</td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(by FUNC)</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>f</em>(<em>v</em>(<em>C</em>)<sup>&#124;&phi;&gt;</sup>) &middot; <em>g</em>(<em>v</em>(<em>C</em>)<sup>&#124;&phi;&gt;</sup>)</td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">&nbsp;</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>v</em>(<em>f</em>(<em>C</em>))<sup>&#124;&phi;&gt;</sup> &middot; <em>v</em>(<em>g</em>(<em>C</em>))<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(by FUNC)</td> </tr> <tr> <td valign="middle">&nbsp;</td> <td valign="middle">&nbsp; = &nbsp;</td> <td valign="middle"><em>v</em>(<em>A</em>)<sup>&#124;&phi;&gt;</sup> &middot; <em>v</em>(<em>B</em>)<sup>&#124;&phi;&gt;</sup></td> <td valign="middle">&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;</td> <td valign="middle">(Product Rule)</td> </tr> </table>

Return to The Kochen-Specker Theorem
