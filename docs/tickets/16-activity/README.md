# 16 Activity and control of the assistant

The Activity page gains what M1 left out: the requests of the assistant to validate on top, and the undo of a journaled write (Q-209, Q-416). Its read-only list exists since M1 (CPT-09.3).

Milestone: M3, suppliers and control of the assistant.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M3, built from [`../../design/prune-a/build/screens-m3.mjs`](../../design/prune-a/build/screens-m3.mjs); Bram validated them on 2026-12-04; the tickets are written in full when M3 approaches (Q-603). The screens are those of Prune A, so the epic comes after milestone UI.

The tickets, only titled until M3 approaches:

- **CPT-16.1 Undo of a journaled write.** "Annuler ce changement ?" says what comes back and how many recipes change cost. A write that a later write builds on no longer undoes, and says which to undo first. Depends on CPT-09.1. Mockups `Activite-annuler`, `Activite-annule`, `Activite-plus-annulable`. The undo of a deletion came early, at the acceptance of 0.2.0-rc.1 ([`../../decisions.md`](../../decisions.md), "A deletion written at once, undone from the journal"): the core restores what a deletion removed, read from the journal, with the same identifiers, and journals the restore (`undo_deletion`, the "Annuler" of the banner); this ticket builds on it for a deletion undone from Activité.
- **CPT-16.2 Requests to validate.** Deletions and bulk changes asked by the assistant wait for a person (Q-209), a whole recipe written in one call among them ([`../../decisions.md`](../../decisions.md), "What the assistant's connector adds"). Each says what it would change before it is accepted or refused; a refused request stays in the journal, having changed nothing.
- **CPT-16.3 Deletion and bulk tools of the connector.** Depends on CPT-16.2 and CPT-10.3.
- **CPT-16.4 Activity screen.** The requests on top, then the journal, filtered by who wrote. With the counter in the toolbar and in the navigation; carries the journey "an assistant write and its undo" of Q-503. Depends on CPT-16.1, CPT-16.3 and CPT-05.1. Mockups `Activite-demandes`, `Activite-demande-suppression`, `Activite-demande-lot`, `Activite-demande-recette`, `Activite-demande-refusee`.
- **CPT-16.5 Reading tools of M3.** The assistant reads the supplier report and the journal of changes (Q-704). Depends on CPT-15.2 and CPT-09.1.

Settled by Bram on 2026-12-04: a single price change asked by the assistant is applied at once, as Q-209 says, and sits in the journal; the requests keep the deletion, the 6 prices of a supplier and the recipe written in one call (`Activite-demandes`).
