# The gaps of the channels and their prices with their mockups

Every gap between a screen of epic 13 and its Prune A mockup that a ticket could not or should not
close. Each follows Claude's recommendation for now, and Bram reviews them all at the acceptance of
the milestone, where he may reverse any ([`../../decisions.md`](../../decisions.md), "The gaps of
the redesign follow the recommendation"). Each entry names the mockup and the screenshot of what was
built, both under this folder, which the page of the gaps shows side by side.

Format of an entry, read by the script that draws the page: a heading `### G-<ticket>-<n>`, then
the lines `- Ticket:`, `- Gap:`, `- Followed:`, `- Mockup:` and `- Built:`.

## CPT-13.5, the screen Canaux

### G-13.5-1
- Ticket: CPT-13.5
- Gap: The mockup lists the products of Marché as the tart, the flan, the cookie, the financier and the lemonade; the screen lists the tart first, then the cookie, the financier, the flan and the lemonade, as the core answers them: those to look at first, then the others in the order of their names.
- Followed: Keep the core's order, the one of every list of margins (Q-403).
- Mockup: assets/13.5/mockup-channels-default-light-1280.png
- Built: evidence/13.5/channels-default-light-1280.png

### G-13.5-2
- Ticket: CPT-13.5
- Gap: A few figures differ by a cent or a tenth of a point from the mockups, which were drawn before the reference cases of CPT-14.9: the cookie's margin is 0,92 € at 44,3 % (0,93 € at 44,4 % drawn), the financier 43,5 % (43,3 %), the flan 42,4 % (42,5 %); without VAT, the tart 16,5 % (16,6 %), the flan 45,4 % (45,5 %), the cookie 47,2 % (47,3 %), the financier 46,5 % (46,3 %).
- Followed: Show the core's figures, those of the reference cases; the tart's 11,9 % and every other figure the mockups and the cases share are as drawn.
- Mockup: assets/13.5/mockup-channels-without-vat-light-1280.png
- Built: evidence/13.5/channels-without-vat-light-1280.png

### G-13.5-3
- Ticket: CPT-13.5
- Gap: The lemonade's badge is the bottle of the article's own icon in the catalogue, where the mockup draws a cup with a straw.
- Followed: Show the icon the article has, as every list of the application does.
- Mockup: assets/13.5/mockup-channels-default-light-1280.png
- Built: evidence/13.5/channels-default-light-1280.png

### G-13.5-4
- Ticket: CPT-13.5
- Gap: The row "Vendre une recette ou un article revendu sur ce canal" is drawn as in the mockups but opens nothing yet.
- Followed: Keep the row in place; selling from it is CPT-13.10, which the ticket leaves out.
- Mockup: assets/13.5/mockup-channels-empty-channel-light-1280.png
- Built: evidence/13.5/channels-empty-channel-light-1280.png

### G-13.5-5
- Ticket: CPT-13.5
- Gap: The mockup of the empty channel shows "10 %" being typed in "TVA par défaut"; the screen shows the channel just created, each setting empty under its unit, as AC4 asks.
- Followed: Show the channel as created; a rate typed there is sent as AC2 sends the target.
- Mockup: assets/13.5/mockup-channels-empty-channel-light-1280.png
- Built: evidence/13.5/channels-empty-channel-light-1280.png

### G-13.5-6
- Ticket: CPT-13.5
- Gap: The sidebar shows no status card and no pill on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart; the content holds no sentence under the settings, which the mockup `Canaux` draws.
- Followed: As G-11.6-5 follows for the sidebar; the sentence is left out by the scope of the ticket, the settings following the mockups of `screens-m2.mjs`. The "4" beside Canaux is shown, from the core.
- Mockup: assets/13.5/mockup-channels-default-light-1280.png
- Built: evidence/13.5/channels-default-light-1280.png
