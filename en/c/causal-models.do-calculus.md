# causal-models — do-calculus（supplement）

> （《causal-models》词条补充材料，源：plato.stanford.edu/entries/causal-models/do-calculus.html）

## Supplement to Causal Models

## Supplement 2. The *do-*calculus

The *do*-calculus is an axiomatic system for replacing probability formulas containing the *do* operator with ordinary conditional probabilities. It consists of three axiom schemas that provide graphical criteria for when certain substitutions may be made.

Where $\mathbf{G}$ is the ADMG on variable set $\mathbf{V}$, and P satisfies (MC – *d*-separation), the rules are:

Rule 1 (Insertion/deletion of observations)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{Z}, \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{W})$ if $\mathbf{Y}$ and $\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{W}$ in $\mathbf{G}^*$, the graph obtained from $\mathbf{G}$ by removing all arrows pointing into variables in $\mathbf{X}$.

Rule 2 (Action/observation exchange)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \textit{do}(\mathbf{Z}), \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{Z}, \mathbf{W})$ if $\mathbf{Y}$ and $\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{W}$ in $\mathbf{G}^{\dagger}$, the graph obtained from $\mathbf{G}$ by removing all arrows pointing into variables in $\mathbf{X}$ and all arrows pointing out of variables in $\mathbf{Z}$.

Rule 3 (Insertion/deletion of actions)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \textit{do}(\mathbf{Z}), \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{W})$ if $\mathbf{Y}$ and $\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{W}$ in $\mathbf{G}^{\ddagger}$, the graph obtained from $\mathbf{G}$ by first removing all the arrows pointing into variables in $\mathbf{X}$ (thus creating $\mathbf{G}^*$) and then removing all of the arrows pointing into variables in $\mathbf{Z}$ that are not ancestors of any variable in $\mathbf{W}$ in $\mathbf{G}^*$.

These are the rules as presented in Pearl 2009: 85–86. Pearl 1995: 686 presents an alternate formulation that is provably equivalent. Some find this formulation to be more intuitive and easier to work with. This formulation employs explicit intervention variables. If $X$ is a variable in a causal model, its corresponding intervention variable $I_X$ is an exogenous variable with one arrow pointing into $X$. The range of $I_X$ is the same as the range of $X$, with one additional value we can call “off”. When $I_X$ is off, the value of $X$ is determined by its other parents in the causal model. When $I_X$ takes any other value, $X$ takes the same value as $I_X$, regardless of the value of $X$’s other parents. If $\mathbf{X}$ is a set of variables, then $I_\mathbf{X}$ will be the set of corresponding intervention variables. We can re-write our three rules as follows:

Rule 1 (Insertion/deletion of observations)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{Z}, \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{W})$ if $\mathbf{Y}$ and $\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{W}$ in $\mathbf{G}^*$, the graph obtained from $\mathbf{G}$ by removing all arrows pointing into variables in $\mathbf{X}$.

Rule 2 (Action/observation exchange)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \textit{do}(\mathbf{Z}), \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{Z}, \mathbf{W})$ if $\mathbf{Y}$ and $I_\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{Z} \cup \mathbf{W}$ in $\mathbf{G}^{\dagger}$, the graph obtained from $\mathbf{G}$ by removing all arrows pointing into variables in $\mathbf{X}$ and all arrows pointing out of variables in $\mathbf{Z}$.

Rule 3 (Insertion/deletion of actions)

$\mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \textit{do}(\mathbf{Z}), \mathbf{W}) = \mathrm{P}(\mathbf{Y}\mid \textit{do}(\mathbf{X}), \mathbf{W})$ if $\mathbf{Y}$ and $I_\mathbf{Z}$ are *d*-separated by $\mathbf{X} \cup \mathbf{W}$ in $\mathbf{G}^*$, the graph obtained from $\mathbf{G}$ by removing all arrows pointing into variables in $\mathbf{X}$.

Huang & Valtorta (2006) and Shpitser & Pearl (2006) have independently proven this calculus to be complete, so that it characterizes all of the post-intervention probabilities that can be expressed in terms of simple conditional probabilities.

While the *do*-calculus requires at least a partial causal model, Zhang (2008) and Hyttinen et al. (2015) develop weaker versions that do not require knowledge of the causal structure. In essence, these calculi only appeal to causal structure that can be reliably inferred from the original probabilities.
