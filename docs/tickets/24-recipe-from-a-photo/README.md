# 24 A recipe from a photo

A recipe read from a photo of its sheet becomes a draft, which the person checks and completes before it is created: the first use of AI inside the application and the first real test of Comptoir by the pastry chef ([`../../decisions.md`](../../decisions.md), "The order of the milestones after M1", "AI in the application, choices B to F", "IA1, a recipe from a photo").

Milestone: IA1, a recipe from a photo.

## Notes

The tickets are written in full, one file each, on the mockup validated by Bram on 2026-12-03 ([`../../../mockups/ia1.html`](../../../mockups/ia1.html)). The screens are those of the current design, not Prune A, whose redesign (milestone UI) comes after.

The order: the settings in the core (CPT-24.1) and their screen (CPT-24.2); the reading of a photo behind its port (CPT-24.3); the draft built by the core from what was read (CPT-24.4); the source of an entry of the journal (CPT-24.5); the creation of the recipe from its draft in one unit (CPT-24.6); the reading on the commands (CPT-24.7); then the screens, the photo and its reading (CPT-24.8), the draft and the creation (CPT-24.9). Each ticket is one branch stacked on the one before it, merged together on 2026-12-04 at Bram's word, so that the redesign's stack starts from a clean main.

What leaves the Mac is said in the Réglages and on the screen of the photo: the photo and the names of the articles and recipes, sent to Anthropic for a reading the person asked for. No price, no cost, no entry of the journal leaves. The key never enters the webview, the database or an export.

Left out of IA1: a recipe from a PDF or a pasted text, a capture from the camera or from the iPhone inside the application (decided by Bram on 2026-12-03: AirDrop then drop), a count or a cap of the readings of the month, the other uses of the analysis (milestone IA).
