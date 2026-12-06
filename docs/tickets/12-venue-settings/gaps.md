# The gaps of the venue settings with their mockups

Every gap between a screen of epic 12 and its Prune A mockup that a ticket could not or should not
close. Each follows Claude's recommendation for now, and Bram reviews them all at the acceptance of
the milestone, where he may reverse any ([`../../decisions.md`](../../decisions.md), "The gaps of
the redesign follow the recommendation"). Each entry names the mockup and the screenshot of what was
built, both under this folder, which the page of the gaps shows side by side.

Format of an entry, read by the script that draws the page: a heading `### G-<ticket>-<n>`, then
the lines `- Ticket:`, `- Gap:`, `- Followed:`, `- Mockup:` and `- Built:`.

## CPT-12.6, Rentabilité in the sidebar and the venue's name

### G-12.6-1
- Ticket: CPT-12.6
- Gap: The mockup writes "4" beside Canaux and Appareils; the sidebar shows no count there, since the core counts neither the channels nor the appliances in the read of the sidebar yet.
- Followed: The screens of Canaux (CPT-13.5) and Appareils (CPT-11.6) add their counts to the read of the sidebar, as the ticket leaves them. Closed for Appareils by CPT-11.6: the core counts the appliances in the read of the sidebar (`profitability.appliancesShown`, CPT-11.10), and every screen of Rentabilité shows the count beside Appareils, none for nothing; the count beside Canaux waits for CPT-13.5. Closed by CPT-13.5: every screen of Rentabilité shows the count of the channels beside Canaux, read from `profitability.channelsShown` of the read of the sidebar (CPT-13.11), none for nothing.
- Mockup: assets/12.6/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.6/profitability-venue-sidebar-light-1280.png

### G-12.6-2
- Ticket: CPT-12.6
- Gap: The mockup draws the card "Assistant exemple connecté" at the foot of the sidebar and the pill "1" on Activité; neither shows.
- Followed: No status card (P-13); the pill of Activité comes with the requests to validate in M3.
- Mockup: assets/12.6/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.6/profitability-venue-sidebar-light-1280.png

### G-12.6-3
- Ticket: CPT-12.6
- Gap: Beside the sidebar, Établissement shows its toolbar and an empty state that says what it will hold, where the mockup draws the venue, the work, the hourly cost of the workshop and the fixed charges.
- Followed: Keep the empty state until CPT-12.4 (the venue and the work) and CPT-12.9 (its inspector) build the screen; the ticket compares the sidebar alone.
- Mockup: assets/12.6/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.6/profitability-venue-sidebar-light-1280.png

## CPT-12.4, Établissement: the venue and the work

### G-12.4-1
- Ticket: CPT-12.4
- Gap: The mockup draws the inspector beside the content, "Coût horaire de l'atelier" and "Charges fixes", the content 648 wide; the screen has no inspector yet, so its panels take the width of the window and "Changer à partir d'une date" stands at its right edge, the sheet then leaving the button of "Le travail" uncovered.
- Followed: CPT-12.9 adds the inspector beside the content, the screen being split already, and the content takes the width the mockup draws.
- Mockup: assets/12.4/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.4/profitability-venue-default-light-1280.png

### G-12.4-2
- Ticket: CPT-12.4
- Gap: The mockup of the sheet (`Rentabilite-taux-date`) draws the venue without the hint of the time zone and "Le travail" without its sentence, which the mockup of the screen (`Etablissement`) draws and the ticket asks for; the screen shows both under the sheet too.
- Followed: Keep the hint and the sentence in every state, as the ticket's scope and the mockup of the screen give them.
- Mockup: assets/12.4/mockup-profitability-venue-rate-from-a-date-light-1280.png
- Built: evidence/12.4/profitability-venue-rate-from-a-date-light-1280.png

### G-12.4-3
- Ticket: CPT-12.4
- Gap: The focused rate in the sheet shows the components' dark outline, where the mockup draws a halo of the accent, as G-25.21-10 says of every field.
- Followed: Align the ring in packages/ui later, as G-25.21-10 follows.
- Mockup: assets/12.4/mockup-profitability-venue-rate-from-a-date-light-1280.png
- Built: evidence/12.4/profitability-venue-rate-from-a-date-light-1280.png

### G-12.4-4
- Ticket: CPT-12.4
- Gap: The sidebar shows no "4" beside Canaux and Appareils, no status card and no pill on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart, as on the screenshot of CPT-12.6.
- Followed: As G-12.6-1 and G-12.6-2 follow; the spacing is Prune A's tokens, as the evidence of CPT-12.6 says.
- Mockup: assets/12.4/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.4/profitability-venue-default-light-1280.png

## CPT-12.9, Établissement: the hourly cost of the workshop and the fixed charges

### G-12.9-1
- Ticket: CPT-12.9
- Gap: The mockup lists the charges from "Loyer du laboratoire" to "Banque et terminal" in an order of its own; the screen lists them in the order of their names, "Abonnements" first and "Loyer du laboratoire" last, as the core answers them.
- Followed: Keep the order of the names, which the core gives and which finds a charge among many; a new charge takes its place by its name.
- Mockup: assets/12.9/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.9/profitability-venue-inspector-light-1280.png

### G-12.9-2
- Ticket: CPT-12.9
- Gap: The mockup draws the lightning on "Électricité" and the euro on "Banque et terminal", the house on the others; every charge shows the slate house.
- Followed: A charge has no icon of its own, so every charge carries the same badge, as the ticket says; an icon chosen per charge would be a field of the core first.
- Mockup: assets/12.9/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.9/profitability-venue-inspector-light-1280.png

### G-12.9-3
- Ticket: CPT-12.9
- Gap: The mockup writes "hors appareils : éclairage, froid" under "Électricité" and "téléphone, logiciels" under "Abonnements"; the screen writes "depuis le 1er sept. 2026" under both.
- Followed: A charge has no note: the screen writes its dates as the core does, as the ticket says.
- Mockup: assets/12.9/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.9/profitability-venue-inspector-light-1280.png

### G-12.9-4
- Ticket: CPT-12.9
- Gap: "Nouvelle charge": the mockup scrolls the inspector 330 points and leaves an empty space under the form; the inspector is scrolled to its end, the form at its foot, so the charges show from "Abonnements" and the empty space is not there.
- Followed: Bring the form into view whole when it opens and scroll no further than the inspector's end, which no scroll can pass.
- Mockup: assets/12.9/mockup-profitability-venue-new-charge-light-1280.png
- Built: evidence/12.9/profitability-venue-new-charge-light-1280.png

### G-12.9-5
- Ticket: CPT-12.9
- Gap: The mockup of the new charge (`Rentabilite-charge-nouvelle`) draws the venue without the hint of the time zone and "Le travail" without its sentence, which the mockup of the screen draws; the screen shows both.
- Followed: Keep the hint and the sentence in every state, as G-12.4-2 follows.
- Mockup: assets/12.9/mockup-profitability-venue-new-charge-light-1280.png
- Built: evidence/12.9/profitability-venue-new-charge-light-1280.png

### G-12.9-6
- Ticket: CPT-12.9
- Gap: The focused "Nom" of the new charge shows the components' dark outline, where the mockup draws a halo of the accent.
- Followed: Align the ring in packages/ui later, as G-25.21-10 and G-12.4-3 follow.
- Mockup: assets/12.9/mockup-profitability-venue-new-charge-light-1280.png
- Built: evidence/12.9/profitability-venue-new-charge-light-1280.png

### G-12.9-7
- Ticket: CPT-12.9
- Gap: The sidebar shows no "4" beside Canaux and Appareils, no status card and no pill on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart.
- Followed: As G-12.4-4 follows.
- Mockup: assets/12.9/mockup-profitability-venue-default-light-1280.png
- Built: evidence/12.9/profitability-venue-inspector-light-1280.png
