# 25 The interface on Prune A

The interface of the macOS application redesigned on Prune A: the Mac frame (a plum sidebar under the traffic lights, a unified toolbar, an inspector), the tokens, the type, the icons and the components of the design system, every screen of M1 and of IA1 rebuilt on them, the menus, the Réglages window and the dark appearance ([`../../decisions.md`](../../decisions.md), "Prune A for the macOS application", "The redesign on Prune A, lot 12"; the specification [`../../design/prune-a/redesign.md`](../../design/prune-a/redesign.md)).

Milestone: UI, the redesign on Prune A.

## Notes

The tickets are written in full on 2026-12-04, on the Prune A reference that Bram validated as the mockup of the milestone and on his answers to lot 12. Each mockup is a screen of the reference taken with `docs/design/prune-a/build/shot.mjs`. Where Prune A drew a screen with figures of M2 or M3, the ticket says what the version of M1 shows (the specification, section 2), and its evidence compares the screenshot with the mockup on what both show.

The tickets the core needs are in this epic, since a ticket's milestone is its epic's (tickets/README.md): CPT-25.7 (the icon catalogue and the icon of an article), CPT-25.8 (the hues and icons of a category), CPT-25.9 (the icon of a recipe), CPT-25.10 (the counts of the sidebar), CPT-25.11 (the count of each actor), CPT-25.12 (a day typed in French), CPT-25.13 (an article with its first offer), CPT-25.14 (the export and the import from a page), CPT-25.15 (the search of "Aller à…"). Each is built layer by layer in the crates of its context.

Every stylesheet holds the rules of epic 23 from its first line: no entry is added to the allowlist of the check of the stylesheets. The native shell (the title bar, the menus, the Réglages window) is not seen by the journeys: it is held by Rust tests on its description and checked once on the Mac.

Every gap between a screen and its mockup follows Claude's recommendation and is entered in [`gaps.md`](gaps.md), with the mockup and the screenshot of what was built, for Bram to review at the acceptance (decisions.md, "The gaps of the redesign follow the recommendation").

The order is in [`../milestones.md`](../milestones.md). Each ticket is one branch stacked on the one before it, the first on `cpt-24.9`; none is merged before R1 (decisions.md, "When IA1 and the redesign are merged").
