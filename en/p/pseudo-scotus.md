# Pseudo-Scotus

**First published Thu Dec 10, 2026**

*Schuman, Boaz Faraday*

Though we don’t know who he was, Pseudo-Scotus stands out as one of the most original logicians of the later Middle Ages. In the Modern Era, he has drawn interest and praise from generations of scholars and logicians: Benson Mates calls him one of the “principal logicians of the fourteenth century”, along with Ockham, Buridan, and Albert of Saxony (1972: 221). In their landmark study, Kneale and Kneale remark that he is “obviously a logician of great ability” (1978: 283). And even a prominent critic of his syllogistic logic notes that he is “one of the best-known medieval logicians” (Lagerlund 2000: 166)[^lagerlund-2000]. Surprisingly, he is just as well if not better known among modern logicians than among historians of philosophy: Łukasiewicz adopted one of Pseudo-Scotus’s theorems as a cornerstone of his own system, which in turn influenced how we now commonly think about derivation rules for negation (Łukasiewicz, Trybus, and Linsky 2020; see §3.3, below). And more recently, paraconsistent logicians have taken up his paradox of validity as an argument by *reductio* against the classical account of logical consequence (Priest and Routley 1982; §3.2)[^priest-1982].

The influence (and influences) of Pseudo-Scotus in his own day are more difficult to trace. But at one point, Albert of Saxony appears to reply to him (Read 2001: 188)[^read-2001]; Wadding’s edition points to parallel passages in Ockham—arguably an influence. And commentators have noted “striking” similarities between Pseudo-Scotus and Buridan, though on key points the two differ (Lagerlund 2000)[^lagerlund-2000]. The Kneales suggest he influenced Ralph Strode and point out that one of his formulations of the concept of logical consequence reappears a century later, in Paul of Venice (1978: 293). The present entry notes parallels along the way, paying particular attention to those between Pseudo-Scotus and Buridan, which—while often noted in the literature—have not yet been gathered into one place.

Pseudo-Scotus’s greatest contributions deal with the foundations of logic, the Principle of Explosion, modality, and the grounds of inductive reasoning. To pave the way to these, this entry examines propositions as the bearers of truth: what they are (§2.1) and how they do it (§2.2). We then turn to the definition of logical consequence (§3.1), where we examine the paradox of validity and its modern interpretations and responses. Following this, we’ll see how Pseudo-Scotus distinguishes formal consequence from its material counterpart (§3.2). The definition and the distinction come together, in the proofs of a series of theorems that have struck commentators as strongly reminiscent of the paradoxes of strict implication (§3.3). Next is his modal logic: modal propositions (§4.1) and modal syllogistic (§4.2). We then turn to his account of the validity of induction, comparing his inductive logic with the deductive logic so far surveyed (§5). Finally, the entry concludes (§6) with avenues for further research: promising directions noted here and in the secondary literature, which have not yet been followed up on.

But first, the historical enigma.

## 1. Background and Sources

What we have of Pseudo-Scotus we owe, in significant part, to the Irish independence movement. Fr. Luke Wadding, OFM (1588–1657) was a near-exact contemporary of Oliver Cromwell (1599–1658) and lived during the brutal Wars of the Three Kingdoms (1639–1653). A native of Waterford, Wadding was a fierce proponent of the Irish cause and came to see the Scotsman John Duns Scotus as a distant compatriot (Ní Chinnéide, 1955/1956: 85). And so, as head of St. Isidore’s College (Rome), Wadding—along with his subordinates—poured a massive amount of time and energy into editing Scotus’s work, which he published as the *Opera Omnia* in 1639. This is the so-called Wadding edition, reprinted with updated orthography by Vivès (1891; henceforth, references are to pages and columns (a, b) of this later, more accessible edition). There, we find Pseudo-Scotus’s *Questions on the “Prior Analytics”*. And only there: whatever manuscript tradition Wadding based his edition of it on is now lost. Thus, it is thanks to the Wadding edition—thanks to Wadding’s patriotism and his confusion about the scope of John Duns’s work—that we know about the remarkable innovations of this anonymous logician.

In the early 20th century, cracks began to show in the Wadding edition. In particular, Martin Grabmann (1875–1949) deserves credit for painstakingly reassessing many works included in the edition that are not—cannot be—the work of John Duns Scotus. Among these spurious works are two question-commentaries, one on the *Prior Analytics* (*QAPr*) and the other on the *Posterior* (*QAPo*). Arguments about the spuriousness of these and other texts are many, and some have been around for quite a while (see, e.g., Gölz 1931–33, and Bocheński 1938, who cites private correspondence with Longpré: 688)[^bocheński-1938][^gölz-1931]. But perhaps the most decisive one is this (from Bendiek 1952: 205–206)[^bendiek-1952]: the author of the *QAPr* criticizes the theory of *complexe* *significabilia* (more on this below). But this theory was only introduced in Paris by Gregory of Rimini in 1344, well after the death of John Duns Scotus (in 1308). For this and other reasons, the consensus since at least Gilson (1952)[^gilson-1952] has been that the author of these works is not John Duns. Accordingly, they are now standardly described as the work of a Pseudo-Scotus.

Three questions now arise. First, if Pseudo-Scotus isn’t Scotus, then who is he? Second, are both works written by the same author? Third, when were the works composed?

To the first: as Lohr (1971: 278)[^lohr-1971] notes, a manuscript of the *QAPo* attributes the text to a John of Cornwall (—ironic, if an Englishman’s work was rescued and promulgated by a patriotic Irishman who mistook him for a Scot). But we still have no direct information on the *QAPr*. More evidence could come to light: perhaps the author of the *QAPr* really is this John of Cornwall. But as of this writing, direct evidence is scant.

To the second: if it is true that both works are by the same author, then the *QAPo* sheds important light on Pseudo-Scotus’s metaphysics and epistemology—subjects not covered in the same detail in the *QAPr*. The *QAPo* would accordingly give depth to the anti-realist views, and the account of epistemic logic, presented in the *QAPr* (for which views, see §2.1 and §4.1, below). Some commentators (e.g., Bäck 1996)[^bäck-1996] are content to presuppose that both works are by the same author. Some treat only the author of the *QAPr*, without comment (Thom 1982)[^thom-1982].

Still others have made the case for identity: McDermott (1972: 274)[^mcdermott-1972], for example, argues that the two corroborate each other on many points, even to the point of redundancy. But she also notes minor stylistic differences between the two. In addition to the two, McDermott tentatively attributes a third to Pseudo-Scotus: the *Questions on the “Sophistici Elenchi”*, also included by Wadding (vol. 1: 224–272; Vivès vol. 2: 1–80). Even so, she also expresses doubt about this attribution (1972: 277–278). Judging by the direction of the literature (with the exception of Lenzen 2024)[^lenzen-2024], this third text is probably a bridge too far—though that, too, may change.

Against McDermott, other commentators are agnostic: Bos (1993)[^bos-1993] for instance notes, not unfairly, that identity claims are not always substantiated, and sets the question aside. Read (2001)[^read-2001] is skeptical: our best account of the rather sketchy details of the life of John of Cornwall (Emden 1959: col. 1626; cited by Read 2001: 184)[^emden-1959][^read-2001] have him teaching in Paris in 1310–1315, far too early for the later date of the *QAPr* assigned on the basis of *complexe* *significabilia*. And indeed, the University of Paris saw a dramatic reduction in Englishmen like John during the Hundred Years’ War (1337–1453; see Courtenay 2009: 118)[^courtenay-2009]—an interval that includes the heyday of these *significabilia* in Paris. Even so, Gál (1977)[^gál-1977] suggests Pseudo-Scotus’s treatment of *significabilia* actually *anticipates* Gregory of Rimini. If this is true, then the text may be earlier than has been supposed. But probably still not early enough: the theory of *complexe* *significabilia* originated with Adam Wodeham (ca. 1295–1358), likely too late for Emden’s dates for John of Cornwall’s stay in Paris. Assuming, then, that Emden’s dates are right, Read’s skepticism is warranted. Notably, *complexe* *significabilia* are never mentioned in the *QAPo*.

In any case, whatever the answer to the second question is, the philosophical secondary literature deals almost exclusively with the *QAPr*, leaving the *QAPo* largely untouched. This entry will do the same, at least until more evidence comes to light.

To the third question, regarding the date of composition: Lagerlund (2000: 165)[^lagerlund-2000] argues that the *QAPr* was probably composed between 1331 and 1335 (cf. Read 2001, 184)[^read-2001]; even so, some commentators (Bendiek 1952: 206)[^bendiek-1952] have suggested as late as the 1340s, mainly on the basis of the discussion of *complexe* *significabilia* just discussed. Again, given the anonymity of the author, dating with precision is especially hard.

One final preliminary thing: there are other works beyond those just mentioned, whose attribution to Scotus is spurious, and which are now described as works of this or that pseudo-Scotus, though not the one examined here (see, e.g., Hoffmann 2022: 400–401; Bos 1991: 78–79)[^bos-1991][^hoffmann-2022]. These other works are set aside: the present entry is not about a host of spurious Scotuses, but specifically about the anonymous logician who wrote the *QAPr*. In other words, *Pseudo-Scotus* is here treated as a rigid designator, akin to *Jack the Ripper*, and not a mere description.

## 2. Propositions

### 2.1 Syntax and Ontology

For Pseudo-Scotus, propositions are divided into categorical and hypothetical. Hypothetical propositions are those that contain categoricals as parts; we will examine them in a moment. Categoricals are divided into affirmations and negations. Affirmative categoricals affirm a predicate of a subject, whereas negations deny it. Consider first the four canonical types of categoricals, as presented in the traditional Square of Opposition (for which see Parsons and Ciola 2025)[^parsons-2025]:

| **A**: | universal affirmative: | *Every S is P* |
| ------ | ---------------------- | -------------- |
| **I**: | particular affirmative: | *Some S is P* |
| **E**: | universal negative: | *No S is P* |
| **O**: | particular affirmative: | *Some S is not P* |

A- and I-type propositions are affirmative; E- and O-type are negative. Canonically, every categorical proposition will thus be either affirmative or negative.

Of course, natural language is a much messier affair than the canonical picture, as Pseudo-Scotus is well aware. How, for example, are we to think about affirmation and negation in propositions like the following?

**(1)**

A non-human is running (87b)

**(2)**

Socrates, who is not arguing, is white (87a)

**(3)**

I contradict you (87a)

To analyze (1) and (2), Pseudo-Scotus provides an account of what we would now call negative scope. In a categorical proposition, a negative sign (Latin *non*, which corresponds to both “not” and “non-” in English) can act in one of two ways. The first is on the copula: a predicative verb like *is* or *are*. A copula is present, either explicitly or implicitly, in any categorical proposition:

* Implicit: “Socrates runs”
* Explicit: “Socrates is running”

These two propositions are equivalent. Having isolated the copula, we can now see how the negative word ( “not”) acts on—or, in Pseudo-Scotus’s phrasing, “falls on” (*cadere* *super*)—it:

Socrates isn’t running

When the negation acts on the copula in this way, it negates the entire proposition, and so it straightforwardly contradicts “Socrates is running”. (I have used the contracted form “isn’t” to emphasize that this is what is going on).

The second way a negation can act is not on the copula of a categorical, but instead on one of its terms:

**(1)**

A non-human is running (87b)

Here, *non-* does not act on the copula, and therefore it does not have propositional scope. As a result, a proposition like (1) is actually affirmative. As can be readily seen, it does not contradict “Every human is running” (cf. Buridan, *Summulae* 4.3.7.2–3).

What about (2)? Here things are a bit trickier: there are two copulae, but the main one is the second, as can be seen from the fact that the first appears in a subordinate clause. Since the negative sign in the subordinate clause does not act on the main copula, (2) is also affirmative.

To explain (3), Pseudo-Scotus distinguishes explicit from implicit negation. In contrast with the explicit cases, where the negative word acts on the copula, in cases like (3) it is merely implied. Pseudo-Scotus lists several examples, including the following (87a):

**(4)**

I’ve never been to Rome

Although (4) does not feature an explicit “not”, it is in fact a negative proposition. Though Pseudo-Scotus doesn’t say, presumably the negation sign could, like the copula, be made explicit, for instance:

**(4′)**

I have not ever been to Rome

Hence the criterion for being a negative categorical, according to Pseudo-Scotus, is having a negation, implicit or explicit, that applies to the copula (which itself may also be implicit or explicit). Any categorical proposition that does not have such a negation is affirmative. So much, then, for affirmation and negation in categoricals.[^note-1]

Things get more complex with hypothetical propositions (*propositiones* *hypotheticae*). These propositions contain other propositions as their proper parts: they include conjunctions, disjunctions, conditionals, and so forth. As with categoricals, Pseudo-Scotus is especially concerned to show how hypotheticals are to be classified in terms of affirmation and negation. And in much the same way that a categorical containing a negation will be affirmative or negative depending on what the negation acts or “falls” on, so too a hypothetical containing a negation. Such a hypothetical will only be negative if the negation acts on its main connective—the *if*, for example, in a conditional. In this way, the main connective of a hypothetical ‘falls under’ negation in roughly the same way the copula does in a negative categorical.

In light of these considerations, take the following conditional (87a):

**(5)**

*Non animal currit si homo currit*

(Literally “Not an animal runs if a human runs”)

As Pseudo-Scotus tells us, there are two ways of reading a conditional like (5). The first way is as follows:

**(5′)**

Not: an animal runs if a human runs (That is: it is not the case that, if a human runs, an animal runs)

—which is negative, since the negation acts on the conditional sign “if”. Remarkably, Pseudo-Scotus speaks of a negative “if”, just as he speaks of the negative copula.

But (5) can also be read a second way, taking the negation to operate only on one of the categorical propositions the hypothetical contains:

**(5″)**

An animal does not run if a human runs

In which case, though its consequent is negative, the whole hypothetical is affirmative—similar to the affirmative categorical that contained a negation applying only to one of its terms.

Here, then, we find an important development in the history of thinking about negative conditionals, of the sort examined by Martin (2007)[^martin-2007]. Notably, Pseudo-Scotus does not belong to the historical camp of connexive logicians (see McCall 2012)[^mccall-2012], for whom the denial of $(\phi \rightarrow \psi)$ is $(\phi \rightarrow \neg\psi).$ In Pseudo-Scotus we find the framework for propositional-scope negation of conditionals (and other hypotheticals), that roughly parallels how we now (classically) think of them.

An upshot of this account of negative scope, recognized by Pseudo-Scotus, is that metalogical considerations about contradiction do not always apply at the level of hypotheticals. With categoricals, contradictory pairs have exactly one affirmative and one negative. But with hypotheticals, it is not so. Pseudo-Scotus gives the following example:

$$ \begin{gather} \phi \lor \psi\\ \neg \phi \land \neg \psi \\ \end{gather} $$

Neither of these hypotheticals contains a negation with propositional scope—i.e. one that applies to the main connective ‘$\land$’ or ‘$\lor$’. Therefore, they are both affirmative. Yet they also contradict each other. Hence it is possible for two affirmatives to contradict each other. Pseudo-Scotus is, however, nonplussed: against an objection, he notes that the second hypothetical is equivalent with

$\neg(\varphi \lor \psi)$

and moves on. Here we have a conspicuous difference between Pseudo-Scotus and Buridan: the latter is adamant that affirmatives do not have negative equipollents (see, e.g., *QPH* 2.2) and even treats equipollence with a negative as evidence that a proposition, if not obviously so, is itself also negative. (For a discussion of how this works with multiple negations in Buridan, see Schuman 2022b)[^schuman-2022b].

The propositional logic developed by Pseudo-Scotus stands in stark contrast to the strictly terminist logic he inherited from Aristotle (for an account of the distinction, see Frede 1974)[^frede-1974]. Accordingly, to many commentators, it has seemed that there is a strongly Stoic flavor to at least this fragment of his logic (Bocheński 1938: 97–98; McDermott 1972: 273–275)[^bocheński-1938][^mcdermott-1972]. Even so, Pseudo-Scotus’s logic also deals at some length with terms. For a hybrid account, see Thom (1982)[^thom-1982].

One final observation to conclude this section: Pseudo-Scotus is implicitly not a realist about propositions. For him they are apparently nothing like Walter Burley’s propositions with objective being (for which, see Conti 2024: §5)[^conti-2024], or the mind-independent entities of Frege (see Burge 1992)[^burge-1992]. Instead, they are apparently much more like the token mental acts of Buridan (for which see Klima 2009: 210–216)[^klima-2009]. In the Buridanian picture, propositions are thoughts in people’s minds; whenever they stop thinking them, the propositions cease to exist. Some version of this view must also be Pseudo-Scotus’s, since one of the counterexamples we will see in §3.1 only makes sense if propositions can come into being and also cease to be. Still, his exact view on this issue is never explicitly stated in the *QAPr*. This is likely due to the fact that the *Prior Analytics* is usually placed later in the *Organon* (the traditional canon of logical texts). Questions about the status of propositions are more likely to come up in the *Peri Hermeneias*, which is traditionally placed at or near the beginning of the curriculum.

### 2.2 Semantics

In the fourteenth century, there was a major controversy at the University of Paris about the causes of propositional truth. One apparently popular view—ascribed by Pseudo-Scotus to *multi* (99b), “many people”—was that propositions correspond to real, extra-mental things-that-can-be-signified in a complex way (*complexe* *significabilia*; singular: *complexe* *significabile*). This view apparently originated in Oxford with Adam Wodeham, though in Paris it was more closely associated with Gregory of Rimini (Zupko 1994)[^zupko-1994]. In a nutshell, here is how it works: propositions, being complex structures, signify similarly structured things in the extra-mental world; these complexly-signified things, in turn, serve as truthmakers. “God exists” for instance is true because to it there corresponds something that it signifies, namely *that God exists* (referred to by the Latin accusative-infinitive construction *deum* *esse*; for an overview see Nuchelmans 1973: 227–242)[^nuchelmans-1973].

It’s controversial what exactly Gregory of Rimini took these *significabilia* to be (see especially Schabel and Girard 2022: §4)[^schabel-2022]. But whatever the answer, it is clear that their main explanatory role is epistemic, especially in the context of theological and scientific knowledge. The *complexe* *significabilia* are mind-independent, necessary truths—such truths as are dealt with in the sciences (including theology). As such, these *significabilia* allow us to explain how facts exist prior to our discovery of them—and would also, presumably, continue to exist even if they were forgotten.

But although *complexe* *significabilia* were meant to fill this important epistemic role, many logicians were having none of it. Buridan repeatedly heaps scorn on the view, telling us that its proponents have “fallen into hardships and errors” (*QM* 6.12), even though “they believe they argue very shrewdly” (*Sophismata* 1, 5th sophism). For his part Pseudo-Scotus presents two sustained and detailed arguments against the view (for which *vide infra*). He then lets loose with a barrage of one-liners, at one point asking sarcastically whether *complexe* *significabilia* could fill a vacuum—itself an impossibility in Aristotelian physics (Aristotle, *Physics* IV.6–9: 213ᵃ11–216ᵇ28). Notably, this jab anticipates the later Humanist gambit about angels dancing on the head of a pin (for the medieval history of which, see Martin 2016)[^martin-2016]—or even Rabelais’s “most subtle” question, whether a chimera, farting in a vacuum, can eat second intentions (*Pantagruel* 2.7; thank you to Gyula Klima for bringing this to my attention). But why, of all the then-current theories of all sorts of things, did the theory of *complexe* *significabilia* in particular draw the ire of these logicians? It is an interesting question that merits further attention.

In contrast with his sarcastic jab, Pseudo-Scotus’s two main arguments present serious problems for the theory. These arguments differ in important ways from the objections of Buridan (for which see Nuchelmans 1973: 243–250, in addition to the primary sources cited above)[^nuchelmans-1973]. An in-depth comparative study of the two logicians’ accounts of what goes wrong with *complexe* *significabilia* has not, as of this writing, been done. Done right, it would be a valuable contribution, worthy of publication.

Both of Pseudo-Scotus’s arguments proceed by *reductio*. The first one runs as follows (99b). Suppose that there is a *complexe* *significabile*, *that God exists*, corresponding to the proposition “God exists”. Call this *significabile* “*G*”. The proof then proceeds by cases: either (i) *G* is independent of God, or (ii) *G* is dependent on Him. Suppose (i) that *G* is independent. Then *G* is the first in a hierarchical order of *significabilia*, where higher *significabilia* are presumably the causes of lower ones. Pseudo-Scotus’s example is that *that the sun shines* is the cause of *that the moon shines*. Now either these regress infinitely, or they terminate somewhere. But an infinite regress is impossible; therefore, there must be some highest *significabile*. But there seems to be no better candidate than *G*. So *G* is another First Cause, independent of God—which is absurd.

Next, suppose (ii) that *complexe* *significabilia* like *G* are dependent on God. Then it follows that (ii-a) God can annihilate any one of them, keeping other things intact, and also that (ii-b) God can annihilate other things, keeping any *significabile* intact. As an example of (ii-b), Pseudo-Scotus points out that it is possible for God to remove the whiteness from Socrates, even while keeping the corresponding *significabile*, namely *that Socrates is white*, intact. But since the *significabile* is a truthmaker, it follows that “Socrates is white” is still true, even though there is no longer any whiteness in Socrates—which is absurd.

Now Pseudo-Scotus does not give an example of (ii-a), but it’s easy enough to give one. Suppose that God annihilated *G*, the truthmaker for “God exists”. In that case, God would continue to exist, since the *significabile* is dependent on Him, and not the other way around. But then it follows that “God exists” is false, even though God still exists—which is, once again, absurd. Thus, supposing that *complexe* *significabilia* exist, then whether we take them to be dependent on or independent from God (a disjunction that exhausts the possibilities), absurdity follows. Therefore, there are no *complexe* *significabilia*. QED.

The second main argument runs as follows (99b–100a). Suppose that in order for “Socrates is white” to be true, there needs to be some further way of being (*modus se habendi*) apart from Socrates and apart from his whiteness, namely *that Socrates is white*. Then this way of being—the *complexe* *significabile*—will be related in one way to Socrates, and in another way to whiteness. Let

$$R_1^1(\textit{cs}, S)$$

be the first relation, and

$$R^{1}_{2}(\textit{cs}, w)$$

the second (the reason for superscripts will become clear in a moment, but for now please bear in mind that this is not an example of the notation used for listing predicates and indicating their arities). The question then is, how are $R^{1}_{1}(\textit{cs}, S)$ and $R^{1}_{2}(\textit{cs}, w)$ related? Either through themselves, or through a third relation. Importantly, Pseudo-Scotus thinks that if they are merely related in themselves, the picture of the *complexe* *significabilia* collapses: that Socrates’s whiteness “inheres in him without any added disposition” (99b)—that is, without a *significabile*.

On the other hand, suppose there is some higher relation that holds between the two of them,

$$R^{2}_{1}\left[R^{1}_{1}(\textit{cs}, S), R^{1}_{2}(\textit{cs}, w)\right].$$

But then this will be related differently to $R^{1}_{1}(\textit{cs}, S)$ and $R^{1}_{2}(\textit{cs}, w),$ so now we need a third layer of relations:

$$R^{3}_{1}\left[(R^{2}_{1}, R^{1}_{1}(\textit{cs}, S)), (R^{2}_{1}, R^{1}_{2}(\textit{cs}, w))\right].$$

And on and on, in the endless blooming of relations that is characteristic of Third-Man-style arguments. Thus, in Pseudo-Scotus, we get a version of the Third Man, with respect to what we could roughly characterize as a medieval version of the problem of the unity of the proposition. But ultimately he rejects all these relations: there is no infinite regress, because there is no *complexe significabile*, namely *that Socrates is white*, over and above Socrates and his whiteness. QED.

So much for Pseudo-Scotus’s negative views about propositional truth. To see how his positive view works, first distinguish assertoric (*de inesse*) propositions from modal ones (we will return to modals in §4.1). Assertorics then divide into those about the present, those about the past, and those about the future, each of which calls for different causes of truth (88a; for a discussion of Pseudo-Scotus’s tense logic, see McDermott 1972: 278–287)[^mcdermott-1972]. Here, as in the secondary literature, the primary focus is on those about the present.

Now Pseudo-Scotus is eager to show that signification is neither necessary nor sufficient for the truth of assertorics. That it isn’t necessary is shown by the following:

**(6)**

No chimera is a goat-stag

The terms *chimera* and *goat-stag* by definition cannot signify anything, because they are impossible combinations. This is not to say they are totally meaningless, like Buridan’s *bu* *ba* (*Summulae* 4.1.2) or the *biltrix* of the *Ars Meliduna* (*Logica Modernorum* vol. 2, part 1, p. 294; see also Kirk 2022)[^kirk-2022]. Conceptually, they are closer to Frege’s “square circle” (1884: para. 74) that recurs so frequently in modern discussions: they simply cannot pick out anything in the world. And yet in spite of this failure of signification, (6) is true (see Parsons and Ciola 2025: §5.2)[^parsons-2025]. Signification is therefore not necessary for truth.

Nor is signification sufficient for truth: in contrast with (6), the terms of the following do signify things in the world, namely humans and donkeys:

**(7)**

A human is a donkey

And yet (7) is obviously false.

But if signification is not the crux of truth, then what is? Pseudo-Scotus’s answer is as follows:

> For the truth of an affirmative categorical assertoric about the present, it is necessary and sufficient that things are however the proposition signifies them to be (88b).

Now in light of the considerations on this section up to now, this formulation is a bit baffling. We have just been told that the propositional complex does not signify anything, and also that signification is neither necessary nor sufficient for truth. So, there is a bit of a puzzle to be worked out here.

Helpfully, a similar formulation is discussed by Buridan in *TC* (1.1–3). There, Buridan tells us that while the formulation is technically incorrect, it can be used as a shorthand for a more complex semantics of terms. In such a semantics, an affirmative is true if its terms stand for the same thing(s), and a negative is true if its terms do not. Importantly, this then gets worked out in greatest detail in treatments of the semantics of terms—for Buridan, in the *Summulae* *de Suppositionibus* and parts of the *QM* (6.7–8). As McDermott notes, such an account of supposition is conspicuously absent from Pseudo-Scotus’s *Questions on “Prior Analytics*” (1972: 277). Then again, given the subject matter of Pseudo-Scotus’s work, and the fragmentary nature of his commentary on the Aristotelian *Organon*, it may well be that such a semantics was worked out by him, but elsewhere, in a work we do not have.

Even so, there is evidence that Pseudo-Scotus has a more nuanced view, as becomes clear in his account of negative truth:

> Note that since, for any affirmative proposition there is a single contradictory negative, the cause of the truth of the affirmative will be the same as that of the falsity of the negative—that is, the negative contradictory. Hence for the truth of a negative categorical assertoric proposition about the present, it is sufficient that things are *not* as they are signified to be by the contradictory affirmative (89a).

Whatever causes an affirmative to be true also causes its contradictory to be false. By parity of reasoning, whatever causes an affirmative to be false causes its contradictory to be true. Hence all we need is an account of the cause(s) of truth and falsity for affirmatives; the Principle of Non-Contradiction handles the rest (cf. Buridan *QM* 6.7: fols 38ra–va).

We are now in a position to explain the relative roles of truth and signification in examples (6) and (7), above. Lack of signification was no bar to the truth of a negative proposition like (6), because the affirmative that contradicts it is false:

**(6<sub>C</sub>)**

Some chimera is a goat-stag

The cause, so to speak, of the falsity of (6<sub>C</sub>) is that, as an affirmative, it has existential import. And yet its terms stand for nothing, and so it is false.

In contrast, the terms of (7) do signify, but things are not as the proposition says they are. Accordingly, the cause of its falsity is the cause of the truth of the negative that contradicts it, namely:

**(7<sub>C</sub>)**

No human is a donkey

In sum, an assertoric proposition about the present is true if, roughly speaking, things are as it says they are. This does not always mean that its terms have to signify, nor does having terms that do signify guarantee truth. But emphatically, saying that things are so does not require some third thing in addition to what’s being talked about: “Socrates is white” is true because Socrates is white, not because there is some structure out there in the world, *that Socrates is white*, to be signified by a propositional complex.

With the foregoing in place, many things that Pseudo-Scotus says about the concept of logical consequence become clear.

## 3. Foundations of Logic

### 3.1 Consequence and the Validity Paradox

Syntactically, consequences (*consequentiae*) are for Pseudo-Scotus a type of hypothetical proposition. What distinguishes them from other hypotheticals is that their main connective is a particle like *if* or *therefore* (104b–105a). The role of this particle is to indicate (*denotare*) that one of the propositions in question follows from the other—a key point we’ll return to near the end of this section.

Now this conflation of conditionals (*if \(\phi\) then \(\psi\)*) with arguments (*φ* *therefore* *ψ*) might strike the modern audience as odd. Mates for instance claims that *consequentiae* are, for Pseudo-Scotus, “something […] intermediate between an argument and a conditional” (1965: 133); elsewhere, in connection with Stoic logic, he speaks in dramatic terms of the “mayhem” that would be unleashed if one failed to distinguish the two (1953: 90). In a similar vein, Ivan Boh remarks that medieval logicians often “disconcertingly” lump them together (1982: 300). But the rationale for grouping them in this way, a commonplace in fourteenth-century logic, is *syntactic*: conditionals and arguments—in contrast with other hypotheticals like conjunctions and disjunctions—are non-commutative. For instance, because ‘or’ is commutative, the following are equivalent:

$$ \begin{gather} \phi \mathbin{\textrm{or}} \psi\\ \psi \mathbin{\textrm{or}} \phi \\ \end{gather}$$

Not so with:

$$\begin{gather} \phi \mathbin{\textrm{if}} \psi\\ \psi \mathbin{\textrm{if}} \phi\\ \end{gather}$$

or:

$$\begin{gather} \phi \mathbin{\textrm{therefore}} \psi \\ \psi \mathbin{\textrm{therefore}} \phi \\ \end{gather}$$

Thus when it comes to consequences, fourteenth century logicians stress above all that order is what matters (Schuman 2026)[^schuman-2026]; a consequence is a *process* (Ciola 2026)[^ciola-2026] with a specific direction.

Now the point in Pseudo-Scotus’s discussion of logical consequence that has drawn the most attention over the years is sometimes dubbed “Pseudo-Scotus’s Paradox” (Jacquette 1996)[^jacquette-1996]. The present section builds to it. In what follows in this section, I use Yrjönsuuri (2001), a translation of Pseudo-Scotus’s main and fairly long discussion of consequence (*QAPr* 1.10: 103a–108a). As of this writing, it is the only stand-alone passage of Pseudo-Scotus’s work available in English.

Informally, a consequence is valid (in Pseudo-Scotus’s terms, *bona*, “good”) just in case the premises cannot be true while the conclusion is false. That is to say, in a valid argument it is *impossible* to go from truth to falsity (a rough formulation still current today: see McKeon 2010: 5–6)[^mckeon-2010]. Now there are various competing ways of cashing out the terms in this account, and Pseudo-Scotus examines three. To each one, he poses a counterexample, in light of which it calls for replacement or modification (for a seminal analysis see Bocheński 1938)[^bocheński-1938]. Here is the first:

> The first way is [to say] that for the validity of a consequence it is necessary and sufficient that it be impossible that the antecedent is true and the consequent false (103b; Yrjönsuuri 226).

But this won’t do, says Pseudo-Scotus, since it renders the following consequence invalid (104a, Yrjönsuuri 227):

* Every proposition is affirmative.
* $\therefore$ No proposition is negative.

Yet this consequence *should* be valid, as can be seen from the fact that it has a valid contrapositive:

* Some proposition is negative
* $\therefore$ Not every proposition is affirmative

The problem with “No proposition is negative” is that it is self-falsifying. Recall from the end of §2.1, above, that for Pseudo-Scotus propositions are not necessary, mind-independent items, as they are for thinkers like Frege. Instead, propositions come and go. Accordingly, it is entirely possible for all the propositions—all the thoughts—in existence to be affirmatives. God could, for example, annihilate every negative proposition, leaving only affirmatives intact. In that case, both the antecedent and the consequent of the first argument would have to be true. But the moment someone thought the (negative) consequent, that very thought would render itself (as well as the antecedent) immediately false: there would now be at least one negative proposition, namely “No proposition is negative”.

Thus, in this case the consequent is possible—it describes a way that things can be—but it is not possibly *true* (to adopt the terminology Prior (1969)[^prior-1969] uses to describe a remarkably similar passage in Buridan, *TC* 1.3). The lesson, then, is that we need to focus on the ways things can or must *be*, not on truth as an attribute of propositions. So much for the first formulation.

The second formulation attempts to make up for the defect of the first by shifting the focus to signification:

> The second way is to say that for the validity of a consequence it is necessary and sufficient that it be impossible that the case is as is signified by the antecedent without the case being as is signified by the consequent (104a, Yrjönsuuri 226).

But again, this won’t do, says Pseudo-Scotus: it runs aground on the following counterexample (104a, Yrjönsuuri 227):

* No chimera is a goat-stag
* $\therefore$ A man is a donkey

In contrast with the first counterexample, this argument must be invalid: the antecedent is true, whereas the conclusion is obviously false. Yet Pseudo-Scotus takes it that the second formulation must grant that it is valid.

Now to some commentators (Mates 1965: 135)[^mates-1965], the case here has seemed a bit baffling. Why does the shift from truth to signification mean that the above argument counts as a counterexample? The answer seems to turn on impossible objects, and the causes of negative truth that we saw in §2.2. If we interpret the signification requirement as meaning that there must be something in the world signified by the terms of any proposition in order for it to be true, then the lack of significates (*chimera, goat-stag*) means that the antecedent is necessarily false. It is impossible for things to be as they are signified by the antecedent, because it is impossible for chimeras and goat-stags to exist. And since its antecedent is necessarily false, the consequence is valid—at least by this second, flawed definition.

The third definition reverts to truth, but adds to the first definition the requirement that the propositions involved in the consequence must be formulated at the same time (*simul*):

> The third way is [to say] that for the validity of a consequence it is necessary and sufficient that it be impossible that when the antecedent and the consequent are formed simultaneously, the antecedent is true and the consequent false (104, Yrjönsuuri 226).

This added requirement avoids the problem of self-falsifying propositions that was given as a counterexample to the first definition, as Pseudo-Scotus explicitly confirms later on in book II (182a). Returning to the original counterexample:

* Every proposition is affirmative
* $\therefore$ No proposition is negative

We can see that, if the consequent is formulated at the same time as the antecedent, both the antecedent and the consequent are falsified, and so we do not go from a true antecedent to a false consequent. Therefore, the above argument is valid, as it should be. Problem solved.

But against this third definition, Pseudo-Scotus gives a final counterexample, which is widely regarded as a bona fide paradox (104a–b; Yrjönsuuri 227):

* God exists
* $\therefore$ This argument is invalid

For Pseudo-Scotus, “God exists” is a necessary truth; some later formulations have replaced this antecedent with the more theologically neutral “1 = 1” or “2 + 2 = 4” (see, e.g., Read 2001: 185)[^read-2001]. In any case, call the above argument *P*. Now either *P* is valid, or it is invalid. Suppose first that *P* is valid. But then it has a true premise and a false conclusion, since the conclusion wrongly claims that it is invalid. So, it is invalid. But then if it is invalid, the conclusion claiming that it is invalid is true—indeed necessarily so, since it cannot ever be valid. Therefore, *P* is valid.

Pseudo-Scotus’s analysis of the problem is as follows. The role of the particle *therefore* is to indicate (*denotare*) that the conclusion follows from the premise(s). But then the conclusion says that it does not; thus, they are in conflict. In this way, Pseudo-Scotus’s approach is similar to Buridan’s approach to the Liar: in “This sentence is false”, the predicate *false* is in conflict with the copula *is*. The latter virtually implies that the proposition is true, whereas the former says that it is not (Buridan, *Sophismata* 8; for analysis see Hughes 1982, Klima 2008, Benétreau-Dupin 2015)[^benétreau-dupin-2015][^klima-2008].

In light of this analysis, Pseudo-Scotus gives his final formulation. In order for a consequence to be valid, it must:

> be impossible that when the antecedent and the consequent are formed simultaneously, the antecedent is true and the consequent false, except in one case, namely when the signification of the consequent is incompatible with [*repugnat*] the signification of the sign of consequence (104b; Yrjönsuuri 228).

In effect, Pseudo-Scotus’s solves the paradox by banishing *P*: so long as we don’t face a conflict as he analyzed it, we should be good to go. Hence Pseudo-Scotus adds a semantic constraint into his definition of validity.

In the secondary literature, this solution is broadly considered unsatisfactory. And there is also general agreement that *P* poses a serious problem. Accordingly, it has attracted a good deal of attention, and several competing interpretations and solutions. To some, *P* has seemed to be another version of the Liar paradox, involving as it does self-reference. But Jacquette (1996)[^jacquette-1996] rejects Kleene’s (1983)[^kleene-1983] attempt to rule such examples out through a rigid Tarskian hierarchy. Read (1979)[^read-1979] compares *P* in detail with Rosser’s (1936)[^rosser-1936] proof of Gödel’s theorem. Priest and Routley (1982), and following them Parisoli (2005, 2012)[^parisoli-2005][^parisoli-2012], recast the paradox as a *reductio* argument against the traditional formulation of logical consequence, in favor of their paraconsistent logic. Against them, Read is adamant that *P* is not uniquely a problem for the classical account. Rather, “paradox is rife here” (2001: 189): there are variations on *P* that wreak havoc for everyone. There is a good deal more to be said in the literature about Pseudo-Scotus’s Paradox; in particular, a careful comparison between Pseudo-Scotus and Curry’s Paradox—and attempted solutions to it—would be a valuable contribution.

### 3.2 The Taxonomy of Consequences

Having settled on an account of logical consequence, Pseudo-Scotus goes on to give a taxonomy of consequences. This taxonomy will serve a key metalogical role in the theorems he goes on to prove (§3.3).

First, some consequences are material, others are formal. Pseudo-Scotus defines formal consequence as follows:

> Formal consequence holds in all terms, retaining a similar arrangement and form […] And in the present inquiry, I call *terms* the *subject* and the *predicate* of the propositions […] But all the syncategoremes included in the consequence pertain to its form: for instance, connectives, universal and particular signs, negations, and things of the sort (105a; cf. Buridan *TC* 1.4).

Words can thus be divided into *terms*—subjects and predicates—and *syncategoremes*. The latter are typically set apart from the former by pointing out that they do not signify anything in isolation: for instance, the syncategoremes *not* and *is* and *all* do not signify in a stand-alone way, like terms like *horse* and *human* do (MacFarlane 2017: §1; cf. Buridan, *Summulae* 4.2.3)[^macfarlane-2017].

In a formally valid consequence, we can uniformly swap out any of the terms. So long as the type and arrangement of the syncategoremes remain the same, the result will always be valid by the definition given in §3.1. For instance, consider the following schema:

* Every *A* is *B*
* No *C* is *B*
* $\therefore$ No *C* is *A*

Try as you may, you cannot find a way of uniformly substituting terms for *A*, *B*, and *C* such that the premises will be true and the conclusion false. Any argument that has the above structure is thus formally valid.

Formally valid arguments divide into two types: those “whose antecedent is a single (*una*) categorical proposition” (105a), and those whose antecedent is a hypothetical. The former sort, Pseudo-Scotus tells us (105b), include conversions, such as:

* Some *A* is *B*
* $\therefore$ Some *B* is *A*

Pseudo-Scotus does not provide an example of a formally valid argument whose antecedent is a hypothetical. And indeed, the distinction is puzzling at first blush: it seems to face two serious obstacles. First, *modus ponens* should straddle this divide, containing as it does both a hypothetical and a categorical. Second, categorical syllogisms will apparently be neither from a single categorical, nor from a hypothetical, and so they will fit nowhere. And yet as a distinction, the divide between these two types of formally valid consequence should be jointly exhaustive and mutually exclusive.

A solution can be found by examining how Pseudo-Scotus handles an objection to an altogether different problem. Given the definition of logical consequence set out in §3.1, it should be impossible to validly go from possible premises to an impossible conclusion. But then what are we to think of the following?

* It is possible that everything running is a donkey (T)
* It is possible that every human is running (T)
* $\therefore$ It is possible that every human is a donkey (F)

This syllogism is obviously invalid, and yet its premises are both possible. In response, Pseudo-Scotus appeals to the incompossibility of the two premises:

> If the antecedent in a syllogism is a conjunction of two incompossible premises, then a possible conclusion cannot also follow (148b).

Hence the solution is to treat the premises as a single conjunction, since from $(\Diamond\phi \land \Diamond\psi)$ it does not follow that $\Diamond(\phi \land \psi).$ Because the premises are incompossible, the resulting conjunction is impossible. The impossibility of the conclusion is therefore no longer a problem (cf. Buridan *TC* 1.8, which generalizes the point: the antecedent of *every* syllogism is a single conjunction of its premises).

This move solves the problem of syllogisms like the one just above. It needs only slight adaptation to accommodate *modus ponens* within the distinction in question. For *modus ponens* will now have the following form:

* $(\phi \rightarrow \psi ) \land \phi$
* $\therefore \psi $

Thus, syllogisms and *modus ponens* belong to the type of formal consequence that has a hypothetical premise. So, too, will any other argument with multiple premises, which will now belong to those with a hypothetical antecedent (as, for that matter, will simplification: $\phi \land \psi \vdash \phi$). The rest, which have categorical antecedents, will all belong to the other side of the division. The division is therefore jointly exhaustive and mutually exclusive, as it should be.

So much for formally valid arguments. In contrast with these, materially valid arguments meet the validity criterion, but do not always survive substitution of their terms. Pseudo-Scotus’s example is the following (105b):

* A human runs
* $\therefore$ An animal runs

Since all humans are necessarily animals, it is impossible for the antecedent to be true while the consequent is false. But we can replace the terms to get an argument that is obviously invalid, to wit:

* A teacher reads
* $\therefore$ A donkey reads

Like their formal counterparts, materially valid consequences divide into two types: those that are valid without qualification (*simpliciter*), and those that are merely valid ‘as of now’ (*ut* *nunc*). A material consequence that is valid *simpliciter* can be made formally valid by the addition of a necessary premise. For instance:

* A human runs
* All humans are animals
* $\therefore$ An animal runs

Material consequences valid *ut* *nunc*, in contrast, can be made formally valid by the addition of a true contingent premise. Pseudo-Scotus gives the following example (where the contingent premise to be added is marked off with square brackets):

* Socrates runs
* [Socrates is white]
* $\therefore$ A white thing runs

Following Kneale and Kneale (1978: 279)[^kneale-1978], we can diagram this taxonomy as follows:

![A tree diagram, link to extended description in caption](../assets/pseudo-scotus/figure1.svg)

*Figure 1*. [An extended description of figure 1 is in the supplement.]

These distinctions play a crucial role in what follows.

### 3.3 Key Theorems

From the definition of consequence (§3.1) and the taxonomy (§3.2), Pseudo-Scotus derives a series of important theorems. These are set out and compared with other Scholastic doctrines by Bocheński (1938)[^bocheński-1938], discussed at length in Kneale and Kneale (1978: 281*ff*), and systematically formalized by McDermott (1972)[^mcdermott-1972]. Here we will examine the ones that have received the most attention in the secondary literature.

The first and most important of these is the proof of $(\phi \land \neg \phi \vdash_{F} \psi)$—that is, Explosion as a formal principle. By formal Explosion, any proposition whatsoever follows formally from a formal contradiction (106a–b; Yrjönsuuri 231). Here is Pseudo-Scotus’s proof, reconstructed line-by-line in a Fitch-style cascade:

![A fitch proof, link to extended description in caption](../assets/pseudo-scotus/figure2.svg)

*Figure 2*. [An extended description of figure 2 is in the supplement.]

The argument is formal because it holds no matter what the terms in the propositions are. It is valid because every intermediate conclusion must be true if its antecedent is true—including line 4, since if a proposition is true, so is its disjunction with any other. Pseudo-Scotus also recognizes informal versions of this theorem, namely that from an impossible proposition (“A human is a donkey”), any other proposition follows materially *simpliciter* (106b; Yrjönsuuri 231), and that from a false proposition (“Socrates is moving” when Socrates is not), any other proposition follows materially *ut* *nunc* (107a; Yrjönsuuri 232).

In the 20th century, no less an authority than Łukasiewicz adopted the formal version of the theorem $(\phi \land \neg \phi \vdash_{F} \psi)$ into his logic, noting its connection with the author of *QAPr* (Łukasiewicz, Trybus and Linsky 2020: 167). Thanks in part to Łukasiewicz’s influence, we now often tend to treat the theorem’s result as a derivation rule—$\mathord{\perp}$ -elim or its equivalent—rather than a theorem derived from prior definitions of logical form and consequence.

The second derived theorem has reminded commentators of the so-called paradoxes of strict implication (McDermott 1972, Lenzen 2024)[^lenzen-2024][^mcdermott-1972]—that is, the apparent paradox, first set out in the 20th century by Lewis and Langford (1932), that necessary propositions follow from anything:

> From any proposition, a necessary proposition follows in a valid simple [material] consequence, but with the exception of the aforesaid case, where what is signified by the consequent conflicts with [*repugnat*] what is signified by the sign of consequence (*nota consequentiae*; 106b; Yrjönsuuri 231).

The reason for this rule is straightforward: if in a valid consequence it is not possible to go from a true premise to a false conclusion, then given that a necessary proposition can never be false, the argument

$$ \phi \vdash_M \mathord{\top} $$

will always hold (taking ‘⊤’ to stand for any necessary proposition). But Pseudo-Scotus goes on to prove it by appealing to the material version of the first theorem. For if anything follows materially from an impossible proposition, and if the contradiction of an impossible proposition is a necessary one, then we can run the following contraposition:

$$ \begin{gather} \mathord{\perp} \vdash_M \phi \\ \neg \phi \vdash_M \mathord{\top} \end{gather} $$

But since *φ* is arbitrary, so is its negation. This can be seen by the fact that, if we had wanted to derive ⊤ from $\neg \phi,$ we could have done the following instead:

$$ \begin{gather} \mathord{\perp} \vdash_M \neg \phi \\ \neg\neg\phi \vdash_M \mathord{\top} \end{gather}$$

Hence a necessary truth follows from any proposition. Pseudo-Scotus goes on to give an *ut* *nunc* version: a true proposition follows ‘as of now’ from any other (107a–b; Yrjönsuuri 233).

## 4. Modal Logic

### 4.1 Modal Propositions

A modal proposition is one governed by a mode—an adverb like *possibly, necessarily*, and so on. As with negation, in order for a mode to have wide scope it must apply to the copula (144a). Contrast the following:

* Socrates is possibly running
* *That Socrates is running* is possible

The first of these is called *divided* and the second *composite* (divided because the modal adverb comes between subject and predicate). Only divided modals are true modals. Composites in fact are assertorics, with a *dictum* standing for a proposition (“Socrates is running”) as one term, and a modal adjective as the other. In these composites, the main copula remains an assertoric copula, unaffected by the mode (142a). Like most medieval logicians, Pseudo-Scotus focuses primarily on divided modals, and here we will follow him. (For an overview of composite modality in Pseudo-Scotus, see Lagerlund 2000: 167–170)[^lagerlund-2000].

As Pseudo-Scotus recognizes, the alethic modal operators are dual. That is, they are interdefinable by means of negation. Hence the following are equivalent:

* *possibly* ⇔ *not necessarily not*
* *necessarily* ⇔ *not possibly not*

By modal duality, the subject matter of all modal propositions must be the same: all divided modals, whether about necessity, possibility, or something else, are about the same subject matter. Accordingly, anything we say about one mode can be appropriately generalized to the others.

What then are modals about? Assertorics, for their part, deal with what is. Modals, in contrast, are about not only what is but what *can be*. Hence whether or not a horse is running, a horse *can* run. And this need not be limited to what horses there are: even if no horses were presently in existence, any possible but non-existent horse is a possible runner. Hence the truth of modals does not depend on what things presently are (or are doing), or even whether this or that thing presently exists. (What these non-existent possible items are is not clarified in Pseudo-Scotus’s *QAPr*, but see Schuman (2022a)[^schuman-2022a] for an analysis of a parallel notion in Buridan).

Thus, modals are about not only what is possible (necessary, etc.) among the things that exist, but also what is possible (necessary) among the things that do not exist but are possible. In light of this modal semantics, Pseudo-Scotus tells us that they are equivalent with a specific type of hypotheticals, so that

*A* is possibly *B*

is equivalent with the following disjunctive:

What is *A* is possibly *B*, or what is possibly *A* is possibly *B* (143b–144a)

As Lagerlund notes, this reading of modals stands in stark contrast with Buridan’s (*TC* 2.4), which treats modals as equivalent with categoricals with disjunctive *subjects*:

What is or can be *A* can be *B*

And indeed, Buridan responds negatively to Pseudo-Scotus’s view—or anyway a view just like it—in *TC* 2.4 (for a discussion see Lagerlund 2000: 171–172; Knuuttila 1993: 162–175, especially 171–172)[^knuuttila-1993][^lagerlund-2000].

One possible rationale for Pseudo-Scotus’s position on this question has to do with the phenomenon of restriction. Modals deal not only with what is but also with what can be but is not. If we want to restrict what our modals deal with to merely what exists at present, we can use a “What is” or “That which is” (*quod* *est*) construction. For:

A human is possibly running

is equivalent with:

What is a human is possibly running, or what can be a human is possibly running

In contrast:

What is a human is possibly running

is plainly equivalent with the left-hand disjunct of above hypothetical. Thus, the “What is” construction has the effect of limiting the truth conditions of the restricted modal to those of the left conjunct of its unrestricted counterpart. And so, the reading of unrestricted modals as disjunctive propositions (rather than as categorical propositions with a disjunctive term) gives a ready way for accounting how they differ from unrestricted modals. As we will see in the next section, Pseudo-Scotus employs this distinction and its corresponding reading to explain what goes wrong with certain modal syllogisms.

Pseudo-Scotus goes on to distinguish three main types of necessity (144a). Here are the first two, with the sample propositions he provides of each:

**Conditional Necessity**: A vacuum, if it exists, is of necessity a place

**Necessity ‘When’** (*quando*): A grammarian, when s/he exists, is necessarily a human

The conditional necessity is true. As a conditional, it is a kind of consequence (§3.1), and so it will be false only if it goes from a true antecedent to a false consequent. But its antecedent can never be true since, as we have already seen, a vacuum is impossible in Aristotelian physics. The necessary ‘when’ proposition is true whenever a grammarian exists: it is possible for all grammarians to cease to exist. But any time grammarians do exist, they will be humans, since only humans are capable of obtaining knowledge of grammar.

The third main type of necessity divides in two: necessity *simpliciter* ‘just for now’ (*ut* *nunc solum*), and necessity *simpliciter* for all time (*pro semper*):

**Necessity ‘Just for Now’**: The now-shining thing is necessarily the Moon

**Necessity For All Time**: God is necessarily just

The first of these, says Pseudo-Scotus, is sometimes true and sometimes false (144a). But, presumably whenever this proposition about the Moon is true, it is necessarily so, in the simple sense that it could not be otherwise.

But then what is the difference between necessity ‘just for now’ and necessity ‘when’, above? Pseudo-Scotus does not say. I submit that the difference lies in the persistence of the subject: for necessity ‘when’, the only way to make the predicate no longer apply to the subject, and so to falsify the proposition, is by the destruction of the subject: a grammarian who ceases to be a human simply ceases to be. In contrast, the moon does not cease to exist when it is no longer shining—for instance, to draw on a condition applied by Pseudo-Scotus, during an eclipse (144a). This reading is corroborated by another example of necessity just for now that Pseudo-Scotus gives, in the course of showing why the following conversion between propositions necessary ‘just for now’ does not hold (144b):

* The one creating, of necessity, is God [true in the first way]
* God is of necessity creating [false when God is not creating]

God would not cease to be God when He would not be creating, the way a grammarian ceases to be a grammarian when he or she is no longer human.

In any case, the above modal scale has been treated by Lagerlund (2000: 172–175)[^lagerlund-2000], who suggests it may have been influenced by Buridan’s *Questions on the “Prior Analytics”*. And notably, Buridan’s view on this modal scale changes between this apparently earlier work and a later one which, like Pseudo-Scotus, also recognizes a fourth kind as likewise applying—judging by the examples given—to astronomical objects (*Summulae* 8.6.2). As of this writing, the three modal scales and the examples given have not been compared in detail, though doing so would likely be a fruitful undertaking.

### 4.2 Modal Syllogistic

In the secondary literature on modal syllogisms, it is common to refer to propositions about necessity as L, those about possibility as M, and assertorics as X. At the same time, the letters used in §2.1 for the different quantities and qualities (affirmation and negation) are combined in names for the various syllogistic moods (see Lagerlund 2026)[^lagerlund-2026]. Thus Barbara LLL (three A-type propositions, all about necessity) looks like this:

* Every *A* is necessarily *B*
* Every *B* is necessarily *C*
* $\therefore$ Every *A* is necessarily *C*

According to Pseudo-Scotus, this is a valid mood. To give another example of the notation: here is Ferio LXL, which Pseudo-Scotus also accepts as valid:

* No *A* is necessarily *B*
* Some *C* is *A*
* $\therefore$ Some *C* is not necessarily *B*

Now Pseudo-Scotus makes systematic use of the distinctions examined in §4.1, above, to account for the validity and invalidity of several syllogistic moods. For example, Camestres LXL does not hold with a restricted major premise that is necessary ‘just for now’. Against it, we are given the following counterexample (156a):

* Everything that is (*quod* *est*) shining on our hemisphere is necessarily the Sun
* No Moon is the Sun
* $\therefore$ Every moon is necessarily not shining on our hemisphere

The minor premise is obviously true. Assuming only the sun is shining on our hemisphere at the moment, the major premise is also true. But in any case the conclusion is false: although the moon is not presently shining on our hemisphere, nevertheless it is not necessarily so—as seen from the fact that it has in the past, and in the future it will again.

In contrast, LXL holds in Camestres where the major is unrestricted, so that the terms stand not only for what is but also for what can be, so long as the minor premise expresses a necessary truth. Again, the concern seems to be with necessities ‘just for now’, but Pseudo-Scotus gives only a schematic example (156b):

* Every *B* is necessarily *A*
* No *C* is *A*
* $\therefore$ Every *C* is necessarily not *B*

As can be seen, if we reuse the terms from the above example (*Moon, Sun*, etc.), the major premise is obviously false. Thus, the fact that the conclusion is false no longer invalidates the argument. Hence Pseudo-Scotus gives us a way of carving up modal and mixed modal syllogisms that is fine-grained enough to account for different kinds of modality and restriction, and to speak generally about which syllogisms hold in what ways.

For all its sophistication, however, Pseudo-Scotus’s modal logic seems at points to go seriously awry. For example, he takes the following, namely Disamis LXL, to be valid (157a):

* Some *B* is necessarily *A*
* Every *B* is *C*
* $\therefore$ Some *C* is necessarily *A*

The proof of Disamis LXL, as reconstructed by Lagerlund (2000: 181)[^lagerlund-2000], is by expository syllogism:

* Take some individual *b* that is *B*
* $\therefore$ *b* is necessarily *A* (by the major premise)
* $\therefore$ *b* is *C* (by the minor)
* $\therefore$ Some *C* is necessarily *A* (QED)

The problem, as Lagerlund rightly points out, is that the two instances of *b* need not be the same *b*. The proof thus rests on a fallacy.

This and other flaws in Pseudo-Scotus’s modal logic have not gone unnoticed: Lagerlund identifies “several strange passages” in his treatment of modal logic (2000: 166). Bendiek thinks Pseudo-Scotus’s logic must be prior to Ockham’s simply because it is inferior: surely Pseudo-Scotus would have preferred Ockham’s logic had he known of it (1952: 205). On the other hand, the Kneales praise Pseudo-Scotus as giving an “ingenious discussion of modal logic” (1978: 242–3). As we saw in the preceding section, the Kneales are probably right about Pseudo-Scotus’s account of modality and modal propositions, though not the modal syllogistic.

Lagerlund, for his part, lists those syllogisms that Pseudo-Scotus correctly recognized as valid in an appendix (2000: 240). The next step, though one that has not yet been taken, would be to catalogue all the syllogisms Pseudo-Scotus recognizes as valid, in a study after the spirit of those in Thom (2003)[^thom-2003]—though bearing firmly in mind Pseudo-Scotus’s insistence that divided modals characteristically have modal copulae, not terms. Such a study would include and flag the syllogistic forms Lagerlund disqualifies, and determine exactly where the error lies. The difficulty in separating the wheat from the chaff in *QAPr*’s modal logic in this way is however compounded by the fact that we do not know where and how error crept in: is Pseudo-Scotus confused? Are the manuscripts confused? Is Wadding’s edition confused? None of these possibilities are mutually exclusive: any and all of them could be true. And since, as noted in §1, the manuscript tradition is now lost, which of them it is is especially hard to adjudicate.

## 5. Inductive Logic

In the second book of *QAPr*, Pseudo-Scotus gives an account of induction: the process by which we come to universal generalizations on the basis of a survey of singulars. Problems related to induction are well known and, especially in the modern era, much discussed (see Henderson 2024)[^henderson-2024]. And in the view of some commentators, Pseudo-Scotus’s account of the problems of induction comes much closer to our modern notion than many of his predecessors and contemporaries (Bos 1993: 569)[^bos-1993]; it is truly a remarkable (*bemerkenswert*) accomplishment (Bos 1991: 72)[^bos-1991]. The main problem with induction, as Pseudo-Scotus notes, is that it is possible to proceed inductively from true premises to a false conclusion (195b). But in that case, inductive arguments are not valid by the strict standard seen in §3.1, above. And so, a consequence that proceeds by induction is not, necessarily, a good one (*bona*).

To address this problem, Pseudo-Scotus distinguishes two types of induction. Commentators have since referred to these as *closed* and *open* (Bos 1993; see also Bos 1991; these are sometimes called *complete* and *incomplete*; see Psillos 2015)[^bos-1991][^bos-1993][^psillos-2015]. In open induction, the survey of singulars is incomplete: to give a modern example, one sees several white swans and concludes that all swans are white. Or, alternatively, one observes that several stars radiate heat and light through thermonuclear fusion and concludes that all stars work that way. As can be gathered from the swans example, in open induction the truth of the conclusion is by no means guaranteed—something Pseudo-Scotus also admits. They are, however, probable, and capable of persuading or producing probable opinion (196a).

But then how many singulars are a sufficient basis for reaching an inductive conclusion in this open way? Pseudo-Scotus raises the problem, but thinks no number can be given that is appropriate to every subject matter:

> If it is asked how many singulars one must survey in an induction, the answer is that a specific number cannot be given. Rather, sometimes one must survey more, and sometimes fewer, in accordance with different [subject] matters, and in accordance with the understanding of the intellect (*intellectio* *intellectus*)—which has to assent to the universal [conclusion]. (196b).

If the aim is probable opinion, then two things must be taken into account for the success of an inductive argument: what the subject matter is, and also the mind and its capacity for assent. The latter is ambiguous: whether Pseudo-Scotus is speaking of the mind of the audience one is addressing an open inductive argument to, or whether he is speaking of the human mind in general, is not fully settled by the text. If it is the former, then the number of singulars needed will vary with context as well as subject matter: a class of students, for instance, will presumably need a larger stock of singulars than a gathering of experts. (For an overall study of Pseudo-Scotus on this probable reasoning, see Alt 2018)[^alt-2018].

With closed induction, in contrast, the truth of the conclusion is guaranteed. This is because a closed induction concludes only from a survey of all the singulars in question. As for persuasion, Pseudo-Scotus tells us that, in order to be evident (*evidens*), the inductive argument must also include a (true) premise that states that all the singulars have been listed. Here is his example:

* Socrates runs, and Plato runs, and Cicero runs
* Every human is Socrates, Plato, Cicero
* $\therefore$ Every human runs

Assuming that Socrates, Plato and Cicero are the only people who exist—assuming, that is, that the minor premise is true—the above closed induction guarantees the truth of the conclusion.

Thus, Pseudo-Scotus’s final formulation of induction accounts for both types, open and closed:

> Induction is a progression to a universal conclusion, on the basis of some of the singulars, or on the basis of all of them, sufficiently enumerated.

Notably, Buridan also discusses the possibility of surveying all the singulars in the closed way and also adding a clause “…and so on for the rest” (*Summulae* 6.1.5). There, he notes a problem also raised by Pseudo-Scotus in an opening objection (195a): how can we perform an induction when the singulars are infinite? These problems of induction thus seem to have received special attention at the University of Paris in the first half of the fourteenth century, though a study surveying this development is yet to be produced.

## 6. Conclusion

*Qua* Pseudo-Scotus, Pseudo-Scotus has attracted the attention of leading logicians and historians for almost a century now. Still, there is plenty of work to be done, as I hope the foregoing presentation has shown. A systematic and thoughtful treatment of any of the identified avenues for further research would constitute an important contribution worthy of publication. Perhaps most valuable of all would be a recovery and new edition of one or more of the manuscripts from the tradition Wadding based his edition of *QAPr* on—if indeed any manuscripts are out there to be found.

## References（引用注释）

> 原文参考文献已转为脚注引用：文内“作者-年份”引用组后附 [^key] 标记，完整条目见本文末脚注定义。

### Primary Literature

### Secondary Literature

## Academic Tools

> <table class="vert-top"> <tr> <td><img src="../../symbols/sepman-icon.jpg" alt="sep man icon" /></td> <td><a href="https://plato.stanford.edu/cgi-bin/encyclopedia/archinfo.cgi?entry=pseudo-scotus" target="other">How to cite this entry</a>.</td> </tr> <tr> <td><img src="../../symbols/sepman-icon.jpg" alt="sep man icon" /></td> <td><a href="https://leibniz.stanford.edu/friends/preview/pseudo-scotus/" target="other">Preview the PDF version of this entry</a> at the <a href="https://leibniz.stanford.edu/friends/" target="other">Friends of the SEP Society</a>.</td> </tr> <tr> <td><img src="../../symbols/inpho.png" alt="inpho icon" /></td> <td><a href="https://www.inphoproject.org/entity?sep=pseudo-scotus&amp;redirect=True" target="other">Look up topics and thinkers related to this entry</a> at the Internet Philosophy Ontology Project (InPhO).</td> </tr> <tr> <td><img src="../../symbols/pp.gif" alt="phil papers icon" /></td> <td><a href="https://philpapers.org/sep/pseudo-scotus/" target="other">Enhanced bibliography for this entry</a> at <a href="https://philpapers.org/" target="other">PhilPapers</a>, with links to its database.</td> </tr> </table>

## Other Internet Resources

* [15 Medieval Paradoxes That Will Make You Think](https://www.medievalists.net/2026/11/medieval-paradoxes/), at Medievalists.net

## Related Entries

[Buridan, John \[Jean\]](../b/buridan.md) | [consequence, medieval theories of](../c/consequence-medieval.md) | [dialetheism](../d/dialetheism.md) | [Gregory of Rimini](../g/gregory-rimini.md) | [liar paradox](../l/liar-paradox.md) | [logical consequence](../l/logical-consequence.md) | [logical form](../l/logical-form.md) | [Łukasiewicz, Jan](../l/lukasiewicz.md) | [modality: medieval theories of](../m/modality-medieval.md)

### Acknowledgments

I am grateful for the feedback and suggestions of Jan Heylen, Peter King, Gyula Klima, and Leander Vignero, thanks to whom this entry is much improved. The underlying research was supported by the Research Foundation – Flanders (FWO), under the postdoctoral project “Assertion in Indirect Proof” (12AAT25N).

## Notes（原文脚注）

[^note-1]: In connection with his views about negation, Pseudo-Scotus distinguishes the notions of *refutation* and *rejection*. McDermott mentions these in passing (295, 297), noting it is absent from conventional systems of modern logic like that of Łukasiewicz. This is another aspect of Pseudo-Scotus that likely offers a fruitful avenue for future research, especially in connection with more recent thinking about assertion and assertability conditions.

[^anonymous-1639]: Anonymous [Pseudo-Scotus], *In Librum Primum Priorum Analyticorum Aristotelis Quaestiones*, in Luke Wadding (ed.), *Opera Omnia* (Volume 1), Lyons: L. Durand, 1639; reprinted in 1891. [Vivès vol. 2, 81–177].

[^anonymous-1639-2]: –––, *In Librum Secundum Priorum Analyticorum Aristotelis Quaestiones*, in Luke Wadding (ed.), *Opera Omnia* (Volume 1), Lyons: L. Durand, 1639; reprinted in 1891. [Vivès vol. 2, 179–197].

[^anonymous-1639-3]: –––, *In Librum Primum Posteriorum Analyticorum Aristotelis Quaestiones*, in *Opera Omnia* (Volume 1), Luke Wadding (ed.), Lyons: L. Durand, 1639; reprinted in 1891. [Vivès vol. 2, 199–321].

[^anonymous-1639-4]: –––, *In Librum Secundum Posteriorum Analyticorum Aristotelis Quaestiones*, in Luke Wadding (ed.), *Opera Omnia* (Volume 1), Lyons: L. Durand, 1639; reprinted in (1891). [Vivès vol. 2, 323–347].

[^anonymous-2001]: –––, “*Questions on Aristotle’s ‘Prior Analytics’*: Question X: Whether in Every Valid Consequence the Opposite of the Antecedent Can be Inferred from the Opposite of the Consequent?”, Mikko Yrjönsuuri (trans.), in Mikko Yrjönsuuri (ed.), *Medieval Formal Logic: Obligations, Insolubles and Consequences*, London: Kluwer, 2001, pp. 225–234.

[^aristotle-1957]: Aristotle, *Physics, Volume I: Books 1–4* (Loeb Classical Library 228), P.H. Wickstead and F.M. Cornford (trans.), Cambridge, MA: Harvard University Press, 1957.

[^john-1964]: John Buridan, *Quaestiones in Aristotelis Metaphysicam: Kommentar zur Aristotelischen Metaphysik*, Paris, 1518; reprinted, Frankfurt–am–Main: Minerva, 1964. [QM].

[^john-1976]: –––, *Tractatus de Consequentiis*, Hubert Hubien (ed.), Louvain: Publications Universitaires, 1976. [*TC*].

[^john-1977]: –––, *Sophismata*, T.K. Scott (ed.), Stuttgart: Frommann-Holzboog, 1977.

[^john-1982]: –––, *John Buridan on Self-Reference: Chapter Eight of Buridan’s Sophismata*, G.E. Hughes (trans.), New York: Cambridge University Press, 1982.

[^john-1983]: –––, *Quaestiones longe super librum Perihermeneias*, Ria van der Lecq (ed.), Nijmegen: Ingenium Publishers, 1983. [*QPH*].

[^john-1985]: –––, *John Buridan’s Logic: The Treatise on Supposition, The Treatise on Consequences*, P. King (trans.), New York: Springer, 1985.

[^john-2001]: –––, *Summulae de Dialectica*, Gyula Klima (trans.), New Haven: Yale University Press, 2001.

[^john-2015]: –––, *Treatise on Consequences*, Stephen Read (trans.), New York: Fordham University Press, 2015.

[^john-1987]: John Duns Scotus. *Philosophical Writings*, Allan Wolter (ed.), Cambridge: Hackett Publishing Company, 1987.

[^john-2014]: –––, *Duns Scotus on Time and Existence: The Questions on Aristotle’s ‘De interpretatione’*, Edward Buckner and Jack Zupko (trans.), Washington, DC: Catholic University of America Press, 2014.

[^alt-2018]: Alt, Guido, 2018, “Syllogizing *ad probabilem* in Pseudo-Scotus”, *Intuitio*, 11(1): 77–85.

[^bäck-1996]: Bäck, Allan, 1996, *On Reduplication: Logical Theories of Qualification*, Leiden: Brill.

[^benétreau-dupin-2015]: Benétreau-Dupin, Yann, 2015, “Buridan’s Solution to the Liar Paradox”, *History and Philosophy of Logic*, 36(1): 18–28.

[^bendiek-1952]: Bendiek, Johannes, 1952, “Die Lehre von den Konsequenzen bei Pseudo-Scotus”, *Franziskanische Studien*, 34: 205–34.

[^bocheński-1936]: Bocheński, Józef Maria, 1936, “Notiones Historiae Logicae Formalis”, *Angelicum*, 13(1): 109–123.

[^bocheński-1937]: –––, 1937, “Notes historiques sur les propositiones modales”, *Revue des sciences* *philosophiques et théologiques*, 26: 673–99.

[^bocheński-1938]: –––, 1938, “De consequentiis scholasticorum earumque origine”, *Angelicum*, 15: 92–109.

[^boh-1982]: Boh, Ivan, 1982, “Consequences”, in Norman Kretzmann, Anthony Kenny, and Jan Pinborg (eds), *The Cambridge History of Later Medieval Philosophy*, Cambridge: Cambridge UP, pp. 300–314.

[^bos-1991]: Bos, E.P., 1991, “Pseudo-Johannes Duns Scotus über Induktion”, in Burkhard Mojsisch and Olaf Pluta (eds) *Historia Philosophiae Medii Aevi: Studien zur Geschichte der Philosophie des Mittelalters*, Amsterdam: B.R. Grüner Publishing Company, pp. 71–103.

[^bos-1993]: –––, 1993, “A Contribution to the History of Theories of Induction in the Middle Ages”. in Klaus Jacobi (ed.), *Argumentationstheorie*: *Scholastische Forschungen zu den logischen und semantischen Regeln korrekten Folgerns*, Leiden: Brill, pp. 553–576.

[^burge-1992]: Burge, Tyler, 1992, “Frege on Knowing the Third Realm”, *Mind*, 101(404): 633–650.

[^ciola-2026]: Ciola, Graziana, 2026, “John Buridan on the Ontology of *Consequentiae*: A Reading Guide”, in Graziana Ciola, Milo Crimi, and Calvin Normore (eds), *Validity Throughout History*, Munich: Philosophia Verlag, pp. 269–337.

[^conti-2024]: Conti, Alessandro, “Walter Burley”, *The Stanford Encyclopedia of Philosophy* (Summer 2024 Edition), Edward N. Zalta & Uri Nodelman (eds), URL = <[https://plato.stanford.edu/archives/sum2024/entries/burley/](../b/burley.md)>.

[^courtenay-2009]: Courtenay, William, 2009, *Parisian Scholars in the Early Fourteenth Century: A Social Portrait*, Cambridge: Cambridge University Press.

[^de-1967]: De Rijk, Lambertus M., 1967, *Logica Modernorum: A Contribution to the History of Early Terminist Logic* (Volume 2, Part 1: *The Origin and Early Development of the Theory of Supposition*), Assen: Van Gorcum.

[^emden-1959]: Emden, A. B., 1959, *A Bibliographical Register of the University of Oxford to A.D. 1500* (Volume 3), Oxford: Oxford UP.

[^frede-1974]: Frede, Michael, 1974, “Stoic vs. Aristotelian Syllogistic”, *Archiv für Geschichte der Philosophie*, 56(1): 1–32.

[^frege-1884]: Frege, Gottlob, 1884, *Die Grundlagen der Arithmetik: Eine logisch-mathematische Untersuchung über den Begriff der Zahl*, Breslau: Wilhelm Koebner.

[^gál-1977]: Gál, Gedeon, 1977, “Adam of Wodeham’s Question on the ‘Complexe Significabile’ as the Immediate Object of Scientific Knowledge”, *Franciscan Studies*, 37(1): 66–102.

[^gilson-1952]: Gilson, Étienne, 1952, *Jean Duns Scot*, Paris: Vrin.

[^gölz-1931]: Gölz, B., 1931–1933, “Die echten und unechten Werke des Duns Scotus nach dem gegenwärtigen Stand der Forschung”, *Lektorenkonferenz der deutschen Franziskaner für Philosophie und Theologie*, 6–7: 53–60.

[^grabmann-1909]: Grabmann, Martin, 1909–1911, *Die Geschichte der scholastischen Methode*, 2 vols., Freiburg im Breisgau: Herder.

[^henderson-2024]: Henderson, Leah, “The Problem of Induction”, *The Stanford Encyclopedia of Philosophy* (Winter 2024 Edition), Edward N. Zalta & Uri Nodelman (eds), URL = <https://plato.stanford.edu/archives/win2024/entries/induction-problem/>.

[^hoffmann-2022]: Hoffmann, Tobias, 2022, “Duns Scotus Bibliography: From 1950 to the Present”, 10th edition. [[Hoffman 2022 available online](https://abelard.hypotheses.org/files/2022/09/Scotus-Bibliography.pdf)]

[^jacquette-1996]: Jacquette, Dale, 1996, “The Validity Paradox in Modal S5”, *Synthese*, 109(1): 47–62.

[^kirk-2022]: Kirk, Jordan, 2022, “Buba, Biltrix, Bufbaf: The Medieval Theory and Practice of Nonsense”, in Anna Barton and James Williams (eds), *The Edinburgh Companion to Nonsense*, Edinburgh: Edinburgh University Press, pp. 13–30.

[^kleene-1983]: Kleene, G.B., 1983, “Self-Referent Inference and the Liar Paradox”, *Mind*, 29: 430–433.

[^klima-2009]: Klima, Gyula, 2009, *John Buridan*, New York: Oxford University Press.

[^klima-2008]: –––, 2008, “Logic Without Truth: Buridan on the Liar”, in Shahid Rahman, Tero Tulenheimo and Emmanuel Genot (eds), *Unity, Truth and the Liar: The Modern Relevance of Medieval Solutions to the Liar Paradox*, Berlin: Springer, pp. 87–112.

[^kneale-1978]: Kneale, William, and Martha Kneale, 1978, *The Development of Logic*, 3rd ed, Oxford: Clarendon Press.

[^knuuttila-1993]: Knuuttila, Simo, 1993, *Modalities in Medieval Philosophy*, New York: Routledge.

[^lagerlund-2000]: Lagerlund, Henrik, 2000, *Modal Syllogistic in the Middle Ages*, Leiden: Brill.

[^lagerlund-2026]: –––, “Medieval Theories of the Syllogism”, *The Stanford Encyclopedia of Philosophy* (Spring 2026 Edition), Edward N. Zalta & Uri Nodelman (eds), URL = <https://plato.stanford.edu/archives/spr2026/entries/medieval-syllogism/>.

[^lenzen-2024]: Lenzen, Wolfgang, 2024, “Even in Logic, Laws May Admit of Exceptions: A Survey of Some Important Medieval Insights”, *Problemos*: 27–44.

[^lewis-1932]: Lewis, C.I., and C.H. Langford, 1932, *Symbolic Logic*, New York: Century Company; reprinted, New York: Dover Publications, 2nd edition, 1959.

[^jan-2020]: Łukasiewicz, Jan, Adam Trybus, and Bernard Linsky, 2020, “The Principle of Contradiction and Symbolic Logic”. *History and Philosophy of Logic*, 41(2): 154–182.

[^lohr-1971]: Lohr, Charles H., 1971, “Medieval Latin Aristotle Commentaries, Authors: Johannes de Kanthi – Myndogus”, *Traditio*, 27: 251–351.

[^macfarlane-2017]: MacFarlane, John, “Logical Constants”, *The Stanford Encyclopedia of Philosophy* (Winter 2017 Edition), Edward N. Zalta (ed.), URL = <https://plato.stanford.edu/archives/win2017/entries/logical-constants/>.

[^martin-2007]: Martin, Christopher, 2007, “Denying Conditionals: Abaelard and the Failure of Boethius’ Account of the Hypothetical Syllogism”, in John Marenbon (ed.), *The Many Roots of Medieval Logic*, Leiden: Brill, pp. 23–38.

[^martin-2016]: –––, 2016, “Angels and Needles”, *Notes and Queries*, 63(3): 374–375.

[^mates-1953]: Mates, Benson, 1953, *Stoic Logic*, Berkeley/Los Angeles: University of California Press.

[^mates-1965]: –––, 1965, “Pseudo-Scotus on the Soundness of *Consequentiae*”, in Anna-Teresa Tymieniecka and Charles Parsons (eds), *Contributions to Logic and Methodology in Honor of J.M. Bocheński*, Amsterdam: North Holland Publishing Company, pp. 132–141.

[^mates-1972]: –––, 1972, *Elementary Logic*, 2nd ed., New York: Oxford University Press.

[^mccall-2012]: McCall, Storrs, 2012, “A History of Connexivity”, in D.M. Gabbay et al. (eds), *Handbook of the History of Logic*, vol. 11, Amsterdam: Elsevier, pp. 415–449.

[^mcdermott-1972]: McDermott, Agnes Charlene Senape, 1972, “Notes on the Assertoric and Modal Propositional Logic of the Pseudo-Scotus”, *Journal of the History of Philosophy*, 10(3): 273–306.

[^mckeon-2010]: McKeon, Matthew, 2010, *The Concept of Logical Consequence*, New York: Peter Lang.

[^ní-1955]: Ní Chinnéide, Síle, 1955/1956, “Luke Wadding, 1588–1657: Tercentenary Lecture”, *Journal of the Galway Archaeological and Historical Society*, 26(3/4): 81–93.

[^nuchelmans-1973]: Nuchelmans, Gabriël, 1973, *Theories of the Proposition: Ancient and Medieval Conceptions of the Bearers of Truth and Falsity*, Amsterdam: North Holland Publishing Company.

[^parisoli-2005]: Parisoli, Luca, 2005, *La contraddizione vera. Giovanni Duns Scoto tra le necessità della metafisica e il discorso della filosofia pratica*, Rome: Istituto Storico dei Cappuccini.

[^parisoli-2012]: –––, 2012, “Paraconsistenza scotista: Pseudo-Scoto e Duns Scoto”, in Alessandro Musco, Carla Compagno, Salvatore D’Agostino, and Giuliana Musotto (eds), *Universalità della ragione. Pluralità delle filosofie nel medioevo*, vol. II.2, Palermo: Officina di Studi Medievali, pp. 989–996.

[^parsons-2025]: Parsons, Terence and Graziana Ciola, “The Traditional Square of Opposition”, *The Stanford Encyclopedia of Philosophy* (Summer 2025 Edition), Edward N. Zalta & Uri Nodelman (eds.), URL = <https://plato.stanford.edu/archives/sum2025/entries/square/>.

[^priest-1982]: Priest, Graham, and Richard Routley, 1982, “Lessons from Pseudo Scotus”, *Philosophical Studies*, 42(2): 189–199.

[^prior-1969]: Prior, Arthur Norman, 1969, “The Possibly–True and the Possible”, *Mind*, 78(312): 481–92.

[^psillos-2015]: Psillos, Stathis, 2015, “Induction and Natural Necessity in the Middle Ages”, *Philosophical Inquiry*, 39(1): 92–134.

[^read-1979]: Read, Stephen, 1979, “Self-Reference and Validity”, *Synthese*, 42(2): 265–274.

[^read-2001]: –––, 2001, “Self-Reference and Validity Revisited”, in Mikko Yrjönsuuri (ed.), *Medieval Formal Logic: Obligations, Insolubles and Consequences*, Kluwer, pp. 183–196.

[^rosser-1936]: Rosser, Barkley, 1936, “Extensions of Some Theorems of Gödel and Church”, *Journal of Symbolic Logic*, 1: 87–91.

[^schabel-2022]: Schabel, Christopher and Charles Girard, “Gregory of Rimini”, *The Stanford Encyclopedia of Philosophy* (Fall 2022 Edition), Edward N. Zalta & Uri Nodelman (eds.), URL = <[https://plato.stanford.edu/archives/fall2022/entries/gregory-rimini/](../g/gregory-rimini.md)>.

[^schuman-2022a]: Schuman, Boaz Faraday, 2022a, “Lewisian Worlds and Buridanian Possibilia”, *Dialectica*, 76(4): 623–649.

[^schuman-2022b]: –––, 2022b, “Multiple Generality in Scholastic Logic”, *Oxford Studies in Medieval Philosophy*, 10: 215–282.

[^schuman-2026]: –––, 2026, “John Buridan on Logical Consequence”, in Graziana Ciola & Milo Crimi (eds), *Validity Throughout History*, Munich: Philosophia Verlag, pp. 337–367.

[^thom-1982]: Thom, Paul, 1982, “Conversion of Propositions Containing Singular or Quantified Terms in Pseudo-Scotus”, *History and Philosophy of Logic*, 3(2): 129–149.

[^thom-2003]: –––, 2003, *Medieval Modal Systems*, Aldershot: Ashgate.

[^zupko-1994]: Zupko, Jack, 1994, “How it Played in the Rue de Fouarre: The Reception of Adam Wodeham’s Theory of the *Complexe Significable* in the Arts Faculty at Paris in the Mid-Fourteenth Century”, *Franciscan Studies*, 54(1): 211–225.
