# frege-theorem — subproof2（supplement）

> （《frege-theorem》词条补充材料，源：plato.stanford.edu/entries/frege-theorem/subproof2.html）

## Supplement to Frege’s Theorem and Foundations for Arithmetic

## Proof of Hume's Principle from Basic Law V—*Grundgesetze*-Style

[Note: We use $\epsilon F$ to denote the extension of the concept $F$.]

Let $P,Q$ be arbitrarily chosen concepts. We want to show:

$\#P\,{=}\, \#Q \equiv P\,{\approx}\, Q$

$(\rightarrow)$ Assume $\#P = \#Q$ (to show: $P\approx Q$). Note that since $P\approx P$ (Fact 2, subsection on Equinumerosity), we know by the Lemma for Hume's Principle that $\epsilon P\in \#P$. But then, by identity substitution, $\epsilon P\in\#Q$. So, again by the Lemma for Hume's Principle, $P\approx Q$.

$(\leftarrow)$ Assume $P\approx Q$ (to show: $\#P = \#Q$). By definition of $\#$, we have to show $\epsilon P^{\approx} = \epsilon Q^{\approx}$. So, by Basic Law V, we have to show $\forall x(P^{\approx}x\equiv Q^{\approx}x)$. We pick an arbitrary object $b$ (to show: $P^{\approx}b \equiv Q^{\approx}b$).

$(\rightarrow)$ Assume $P^{\approx}b$. Then, by definition of $P^{\approx}$ and *λ*-Conversion, $\exists H(b\,{=}\, \epsilon H \mathbin{\&} H \,{\approx}\, P)$. Let $R$ be an arbitrary such concept; so $b\,{=}\, \epsilon R\mathbin{\&} R\,{\approx}\, P$. From the second conjunct and our initial hypothesis, it follows (by the transitivity of equinumerosity) that $R\,{\approx}\, Q$. So, reassembling what we know, it follows that $b\,{=}\, \epsilon R\mathbin{\&} R\,{\approx}\, Q$. By existential generalization, it follows that $\exists H(b\,{=}\, \epsilon H \mathbin{\&} H \,{\approx}\, Q)$. So by *λ*-Conversion,

$[\lambda x \, \exists H(x\,{=}\, \epsilon H\mathbin{\&} H\,{\approx}\, Q)]b$

It follows from this, by definition of $Q^{\approx}$, that $Q^{\approx}b$.

$(\leftarrow)$ (Exercise)
