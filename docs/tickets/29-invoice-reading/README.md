# 29 Invoice reading

A supplier invoice, a PDF or a photo, read by the AI into its lines; since the acceptance of 0.3.0-rc.1, any document of a supplier that gives prices of articles is read so, whatever its kind ([`../../decisions.md`](../../decisions.md), "Any document that gives prices"). The core matches each line to an article and an offer, and nothing is written before the person confirms. The prices are recorded as dated prices of their offers at the invoice's date, and the preferred offer never moves. The invoices recorded give the real spending per supplier ([`../../decisions.md`](../../decisions.md), Q-109, Q-316, Q-602; [`../../product/catalog.md`](../../product/catalog.md), "Suppliers and purchases").

Milestone: M5, invoice reading.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M5, built from [`../../design/prune-a/build/screens-m5.mjs`](../../design/prune-a/build/screens-m5.mjs), which Bram validated on 2026-12-04. M5 comes right after M3, before M4 ([`../../decisions.md`](../../decisions.md), "Invoice reading before the forecast", 2026-12-18). Invoices are an entry of Achats, "Factures".

The tickets are written in full, one file each, on 2026-12-18 for the Rust core and the Prune A mockups, each mockup a capture of the reference taken with `docs/design/prune-a/build/shot.mjs` (`M5-factures`, `M5-deposer`, `M5-ouvrir`, `M5-lecture`, `M5-ligne-inconnue`, `M5-hausse`, `M5-prix-enregistres`, `M5-depenses`). Their criteria use the figures of the core's example data; where a mockup draws others (the crème liquide 35 %, eleven invoices of November, 1 284,60 €, "2 centimes"), the ticket says so and its evidence compares what both show.

The reading stands on what epic 24 brings for the recipe from a photo: the key in the Keychain, the photo made ready, the client of Anthropic's API and its failures, the readings by AI kept with their cost, the source of an entry of the journal, the reading held off the thread of the window and the file dropped on the window. An invoice sends its file and the names of the articles and suppliers, never a cost or a margin. Invoices belong to Purchasing, `comptoir-purchasing`, which holds the suppliers, the offers and their dated prices.

The order inside the epic:

1. The example data and the reference cases of M5, CPT-29.11: ten invoices recorded that agree with the prices of the set, the invoice to read, EX-2041, and the case of the butter at 9,60 €.
2. The core on in-memory adapters: the invoice, its file and its states, CPT-29.1; its reading behind the AI port, with a PDF sent as a document, CPT-29.2; the lines matched, CPT-29.3; the prices recorded in one write and undone at once, CPT-29.4; the real spending per supplier, CPT-29.5.
3. SQLite: the tables, the file kept, the source `invoice` of the journal and the invoices of the example data loaded, CPT-29.12.
4. The operations and the commands: the reading of the files chosen or dropped, waiting for the network, and the list, CPT-29.13; an invoice reviewed, its preview, its corrections, links and creations, CPT-29.14; an invoice recorded, what a line's price changes, the source of a price and the undo, CPT-29.17; the spending, CPT-29.15.
5. The screens: the invoices and their reading, CPT-29.6; an invoice read, CPT-29.7; the prices recorded on Articles, CPT-29.8; the spending on Fournisseurs, CPT-29.9.
6. The tools of the assistant and the export of the data, CPT-29.10.
7. The journey, CPT-29.16.
8. The remarks of Bram of 2027-01-02 on an invoice under review, CPT-48 to CPT-53 of Retouche, and the panel he validated that day ([`../../decisions.md`](../../decisions.md), "The review of an invoice, one panel for every line"). The rules first: the price printed by the kilogram, CPT-29.18, and the articles an invoice creates shared by its lines, CPT-29.19; one offer per format, CPT-29.20; what a line gives kept until the recording, CPT-29.21; two lines of one article and its first variants, CPT-29.22; the lines understood at the reading, CPT-29.23. Then their words on the commands, CPT-29.24. Then the screens: the list, CPT-29.25; the panel, CPT-29.26; its questions and the journey, CPT-29.27; "Ignorer la ligne" everywhere, CPT-29.28.

The titled list of 2026-12-04 was split by layer, as M2 and M3 were: CPT-29.1 to CPT-29.5 kept the core on in-memory adapters, and gave SQLite to CPT-29.12 and the commands to CPT-29.13, CPT-29.14, CPT-29.17 and CPT-29.15; CPT-29.6 to CPT-29.9 kept their screens; CPT-29.10 kept the tools and the export. CPT-29.11 is new for the example data, as CPT-15.5 was in M3, CPT-29.16 for the journey, and CPT-29.17, split from CPT-29.14 after an independent read of the tickets on 2026-12-18, for the recording on the commands. No ticket was canceled.

The tickets were read by an independent agent on 2026-12-18 and rewritten on its findings; the points that were a choice were decided by Bram the same day ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5"), and each ticket names the decisions it builds on. The gaps from the mockups are in [`gaps.md`](gaps.md).

Settled on 2026-12-04 ([`../../decisions.md`](../../decisions.md), "The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5"):

- **VAT.** The price kept follows the venue: including VAT for a venue without VAT, excluding VAT otherwise.
- **A photo from the iPhone.** By AirDrop then a drop on the window, as in IA1; the menu holds "Choisir un fichier…" alone.
- **The files.** Kept with the data and carried by the export of the data, as the proof of each price; amended on 2026-12-18: a BLOB in a table of its own in the database ("The choices of the tickets of M5", 1).

Left out of M5: the invoices sent by e-mail and read from the mailbox, the delivery notes as documents of their own (one that gives its prices is read as an invoice), the payment of the invoices, and the accounting export; credit notes ("The choices of the tickets of M5", 8); an invoice read or recorded by the assistant, whose tools read the invoices and the spending alone; the pages of a long PDF read as several messages.
