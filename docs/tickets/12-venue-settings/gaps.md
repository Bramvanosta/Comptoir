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
- Followed: The screens of Canaux (CPT-13.5) and Appareils (CPT-11.6) add their counts to the read of the sidebar, as the ticket leaves them.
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
