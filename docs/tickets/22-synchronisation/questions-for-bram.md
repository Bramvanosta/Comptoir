# Questions for Bram, milestone S

The choices the framing study of S ([`README.md`](README.md)) cannot make alone, written on 2026-12-23. Each gives its context in two lines, its options with Claude's recommendation first, and why.

**Answered by Bram on 2026-12-23**: "Oui, tes recos". Every recommendation, option A of each question, is decided and written in [`../../decisions.md`](../../decisions.md), "The choices of the synchronisation (S)". The plan of ChatGPT the venue uses, asked with question 8, is not answered yet: it stays open in [`../../questions.md`](../../questions.md), and the design does not depend on it.

## 1. "The last write wins": per field or per object?

Two Macs change the same recipe while apart. Per field, each change of a different field is kept and only the same field is decided by time; per object, the later write takes the whole recipe.

- **A. Per field (recommended).** A name changed on one Mac and a yield on the other are both kept; the same quantity changed on both keeps the later one, and Activité says the other was written over. The journal already keeps one value per field, a quantity with its unit as one.
- B. Per object. The later write of the recipe keeps every field as its Mac saw it: one of the two changes is lost though they touched different fields.
- C. Per write. The coarsest: a whole write wins over fields it did not even change.

Why A: it loses the least, and it is what the proposal `S-activite-ecrase` already draws.

## 2. What becomes of a write that breaks a rule once both Macs meet?

Two Macs create "Beurre doux" offline, or one deletes a recipe while the other adds an ingredient to it. A field cannot settle these: a rule of the core refuses the second.

- **A. Made to fit when it can, otherwise refused and said (recommended).** A name taken is kept with the name made distinct ("Beurre doux (2)"), and the merge of articles of M3 joins them; a change of something deleted since is dropped, the deletion undone from Activité if wanted; a place taken (two prices of one offer on one day) or a cycle of recipes refuses the write, which Activité says with why.
- B. Always refused and said. Simpler, but an article typed offline on the second Mac disappears from it until typed again.
- C. Both versions kept, a sheet asks which stays. A lock in disguise, which "No lock for now" refused.

Why A: nothing typed is lost silently, and the tools to clean up (merge, undo) already exist.

## 3. How does a second station join the server?

The station needs a secret of its own to speak to the server; how it gets it is what the person does once per Mac (and later per phone).

- **A. A key made on a linked station (recommended).** The server prints a key once at its first start, for the first Mac; then a linked Mac makes in Réglages a key for the next station, valid ten minutes and once, as text and as a QR code for the phone. Each station is removed alone.
- B. A key made on the server, by a command. Needs a shell on the server for each new Mac.
- C. One password for the server. Nothing removes one station; a password to keep somewhere.

Why A: no password anywhere, and the phone of Mobile scans the code, as its mockup draws.

## 4. A Mac that already has data joins: what happens to its data?

The first Mac fills the server. The second may have typed its own articles before being linked.

- **A. Its data is replaced by the server's, a copy kept (recommended).** As the proposal `S-rejoindre` draws: a confirmation that counts what is replaced, then the import that exists today, the copy of the Mac kept beside its data.
- B. Its data is merged into the server's. Nothing lost, but two venues, two forecasts and duplicate articles to sort out at once.
- C. Only an empty Mac may join. The person exports and empties first by hand.

Why A: it reuses the import and its copy, and the venue stays one.

## 5. Stations and server at two versions

The application updates itself one Mac before the other; the server is updated by whoever runs it.

- **A. One version of the data for all (recommended).** When a release changes the database, the server is updated first; a Mac at another version stops exchanging, keeps working offline and says which side to update ("Le serveur doit être mis à jour", an example).
- B. A newer Mac's writes kept unapplied by an older one until it updates. No waiting, but every future migration must read the writes of the next, which is costly and fragile.

Why A: simple, safe, and the wait is short since the updates are automatic on the Macs.

## 6. Where does the server run?

It must be reachable over HTTPS for ChatGPT, so not on a Mac behind the venue's box (a tunnel was refused on 2026-12-02). This answers the open line of questions.md.

- **A. A small VPS of yours, in a container behind Caddy (recommended).** A Docker image of the server published on GitHub with each release, a compose file with Caddy, which handles the certificate. You asked for "une image docker en sortie sur github" on 2026-11-30.
- B. A platform that runs containers (Fly.io, Railway, Render). Less to maintain, an account and a bill at a provider.
- C. Tell me where: a machine you already have.

Why A: the smallest cost and the most control, and the image serves anyone else who runs Comptoir.

## 7. The backups of the server

The decision of 2026-11-30 (Q-510, Q-605) was made for a server: daily, off the server, thirty days, object storage at a provider, restore tried at each milestone. Each linked Mac also holds the whole data.

- **A. Keep that decision (recommended).** A daily encrypted copy to an object storage (the provider presented in its ticket), thirty days, the restore tried at the acceptance of S.
- B. A copy on the server's disk, thirty days. No provider; a lost server loses its copies, the Macs remain.
- C. The Macs alone, with their export. Nothing to build; a Mac offline for a week rebuilds a server a week late.

Why A: it was decided already, it costs a few cents a month, and it is the only option that survives the loss of the server and of a Mac.

## 8. How does ChatGPT on the web sign in to the server?

ChatGPT asks for OAuth (or nothing). The server has no account; someone must say "yes, this ChatGPT may read and write the venue's data". Also: on which ChatGPT plan is the venue? OpenAI's pages say custom connectors write on Business and Enterprise, and some say Plus and Pro reach them in read only.

- **A. A small OAuth server inside the Comptoir server, approved by a code from a Mac (recommended).** ChatGPT opens a page of the server, in French, which asks for a six-digit code made in Réglages on a linked Mac (ten minutes, once). Each access granted is listed in Réglages and revoked there. No password anywhere.
- B. A separate identity service beside the server (Keycloak, Authelia, a hosted one). Standard, but a second service to deploy and maintain.
- C. No sign-in, a secret address. Whoever finds the address reads and writes the data; nothing revokes one assistant. Not recommended.

Why A: the person approves from a Mac they already trust, and the proposal `S-assistant-web` is redrawn with accesses instead of keys. Please say the plan, so the writes through ChatGPT are checked against it before they are built.

## 9. Personal data on the server: may an entry of the journal be erased?

The journal refuses any erasure, and it keeps the names and notes of suppliers. The open question of questions.md says it blocks "the first deployment with real people's data", which the server is.

- **A. An erasure on request, itself journaled, without a time limit on keeping (recommended).** A supplier who asks is erased from the entries that name them (their name replaced by "Fournisseur effacé", an example), the erasure journaled, on the server and on every Mac by the synchronisation. Entries are kept as long as the venue keeps its data.
- B. Nothing erased, and no personal data in notes. Simplest, but it relies on what people type.
- C. Entries kept for a limited time (for example three years), then removed. Answers the question of keeping, not of a request to erase.

Why A: it answers a request when one comes, at the cost of one migration, and keeps the history of the costs.

## 10. MCP elicitation with the assistant on the web

On 2026-12-03 you put off the questions the server asks the person through the assistant (elicitation) "avec l'ouverture du MCP au serveur". The pages of ChatGPT read today do not say whether it supports them.

- **A. Out of S, checked when the endpoint is built (recommended).** The assistant keeps asking its questions in the conversation, as today; if ChatGPT and Claude support it then, it becomes a ticket of its own.
- B. In S, for the clients that support it.

Why A: S is already the largest epic after M4, and elicitation depends on clients that are not settled.

# Second round, the tickets of S

**Answered by Bram on 2026-12-23**: "Oui, tes recos". Every recommendation, option A of each question, is decided and written in [`../../decisions.md`](../../decisions.md), "The second round of the synchronisation (S)"; questions 3, 12 and 14 amend choices 3, 5 and 8. The 21 mockups are validated the same day.

The points the decisions of 2026-12-23 and the redrawn mockups leave open, written with the tickets the same day and rewritten after an independent review of them. Each gives its options with Claude's recommendation first; the answers go to `decisions.md` with their date. Questions 3, 12 and 14 would amend a decision taken today (choices 3, 5 and 8): each says so.

## 1. Where do the server and its backups live?

The server needs a small VPS, a name that points to it, and the backups an object storage at a provider (Q-605: "the provider is presented in the ticket that plugs it in", CPT-22.11 and CPT-22.12).

- **A. One European provider for both, a VPS and its object storage in another region, a name under a domain of yours (recommended).** One account, a bill of a few euros a month; the backups go through the S3 API, so the provider can change without a line of code. You tell me which provider and which name.
- B. Two providers, the VPS at one and the storage at the other. A lost account loses only one of the two, at the cost of a second account.
- C. A provider you already use, if it offers an S3-compatible storage.

Why A: the smallest thing to run, and the copies are off the server already.

## 2. How are the backups encrypted?

A copy of the venue's data leaves the server each day.

- **A. To a public key, the private key kept by you off the server (recommended).** The server can write a backup and never read one: a stolen server gives no old copy. The private key lives in your password manager and on paper; the restore asks for it.
- B. With a passphrase kept in the server's environment. Simpler, but whoever takes the server takes the copies too.

Why A: the only option where the copies are safe from the server itself, for no more work at restore.

## 3. The first link key (amends choice 3)

Choice 3 has the server print a key at its first start. In a container that line lands in the container's log, which keeps it, and the key has no end.

- **A. The first start prints how to get a key, and `comptoir-server link-key`, run in the server's terminal (`docker compose exec`), prints one valid ten minutes and once, there alone, while no station is linked (recommended).** Nothing secret in a log; a lost key is just made again.
- B. Keep choice 3 as it is, the key printed at first start, valid until used.

Why A: the same one command for the first key and for a lost one, and no secret left in a log.

## 4. A station removed while it has writes waiting

"Retirer" on another Mac refuses that Mac at once (CPT-22.7). It may hold writes made offline that never reached the server.

- **A. Its writes are refused and stay on it, and its Réglages say it was removed, with "Exporter" (recommended).** Nothing is lost silently: the person exports what it holds, then links it again with a new key as a joining station.
- B. Its waiting writes are still taken once, then it is refused.

Why A: a removal is how a lost or sold Mac is cut off; taking its writes would defeat it.

## 5. Unlinking, then linking again, with writes waiting

A Mac unlinks ("Se délier") while it holds writes the server never took, then links again: as a joining station, its data is replaced by the server's (choice 4), and those writes with it.

- **A. "Se délier" with writes waiting asks first: export them, or let them go, said with their count; linking again then replaces the data as for any joining station (recommended).**
- B. Linking again is refused while writes wait, until the person exports.
- C. The waiting writes are sent once more before the data is replaced.

Why A: the person decides once, knowing what is at stake; C would bring back writes made while the Mac was not part of the venue.

## 6. The erasure of a person: what, from where, and against later writes

Choice 9 decided an erasure on request, journaled. Only suppliers name a person in the journal today (their name, their notes, later their contacts). A station offline may still rename that supplier or add a note after the erasure; the backups keep thirty days of copies.

- **A. A supplier is erased: its name becomes "Fournisseur effacé", its notes and contacts are emptied, in its row and in every entry that held them; the erasure wins over every write of that supplier, earlier or later in time; asked from the menu of the supplier, "Effacer à sa demande", with an alert; it cannot be undone; the backups keep the erased values until their thirty days pass, which the docs say (recommended, CPT-22.21).** Its offers and prices stay, so the costs of the recipes do not move.
- B. The supplier and its offers are deleted, the entries keeping only "Fournisseur effacé". The history of the costs loses its prices.
- C. Only the journal is erased, the supplier kept as it is today.

Why A: it answers the request and keeps every cost; the entry of the menu is drawn and shown to you before it is built.

## 7. The switch "Écritures à valider" of the assistant on the web

The proposal of 2026-12-03, kept in `S-assistant-web`, draws a switch "Écritures à valider". Q-209 says deletions and bulk writes are always validated in the application.

- **A. No switch: a line says that deletions and bulk writes wait in Activité, "À valider", as Q-209 holds for every assistant (recommended).**
- B. Keep the switch, off meaning the assistant on the web deletes and writes in bulk without asking. A change of Q-209 for this assistant alone.

Why A: one rule for every assistant.

## 8. How long does an access of the assistant on the web last?

The tokens are short (one hour) and renewed by a refresh token, rotated at each use (CPT-22.17).

- **A. Until it is revoked, or after 90 days without a request (recommended).** ChatGPT used every week never asks again; an access forgotten ends on its own.
- B. 30 days, then the code of a Mac again.
- C. Until it is revoked, with no end.

Why A: it asks nothing while the assistant is in use, and closes what nobody uses.

## 9. Two stations with one name

A station is named when it is linked, the Mac's name by default. Two Macs may carry the same name.

- **A. The server refuses a name a linked station already holds, said under "Nom de ce poste" (recommended).**
- B. The second is made distinct, "Mac du comptoir (2)", as a name taken in the data is.

Why A: the person chooses a name that means something, once, rather than reading "(2)" for ever.

## 10. A Mac whose clock is wrong

"The last write wins" by the time of the write. A Mac a day ahead would win for ever; one ten minutes behind would lose to a write made after it.

- **A. Each exchange measures the Mac's offset to the server's clock, every write is dated by the server's time corrected by it, and the Mac says so when it is more than five minutes off (recommended, CPT-22.2).**
- B. Only a time ahead of the server is brought back; a clock behind keeps its time.
- C. The order of reception at the server, whatever the clocks.

Why A: "the last" is then what the person lived, whatever the Macs' clocks, and a clock far off is seen and fixed.

## 11. A request decided on two Macs

A request of an assistant is accepted on one Mac and refused on the other, one of them offline. Today a decision is final at once and cannot be undone.

- **A. A decision is final once the server takes it; until then the request says "décidée, en attente d'envoi", and the first decision the server receives wins, the other said not kept (recommended, CPT-22.28).**
- B. A decision is final at once on its Mac, and the second Mac's is undone by a write of its own when it meets the first.

Why A: no Mac ever shows a decision that later turns out not to hold without saying it waits.

## 12. An update that changes the data (amends choice 5)

Choice 5: one version of the data for all, the server updated first. The Macs update themselves in the background, and may install a release whose data the server does not read yet; the writes a Mac holds unsent were made under the older version.

- **A. A Mac's updater waits to install a release that changes the data until its server runs that release, and says so in Mises à jour; the server's image of each release is published with it (recommended).** No Mac ever runs ahead of its server; the waiting is as short as updating the server.
- B. Choice 5 as it is: the Mac installs, stops exchanging until the server is updated, and every write keeps the version of the data it was made under, the core reading the previous version.
- C. The Mac sends its unsent writes before installing, and installs only once they are taken.

Why A: the simplest rule to hold, and the one where no write ever crosses two versions.

## 13. "Synchroniser automatiquement"

`S-reglages-relie` draws a switch "Synchroniser automatiquement", which nothing decided does: a linked Mac sends after each write and every five minutes.

- **A. No switch: a linked Mac always synchronises, "Synchroniser maintenant" staying for the impatient (recommended).**
- B. Keep it, off meaning the Mac exchanges only on "Synchroniser maintenant".

Why A: a Mac that forgets to synchronise is the source of the conflicts S is built to avoid.

## 14. Which assistants may sign in (amends choice 8)

Choice 8 names Client ID Metadata Documents and dynamic registration. ChatGPT uses a metadata document (`https://chatgpt.com/oauth/client.json`); dynamic registration lets any program register itself, which is more to guard.

- **A. Metadata documents only, any assistant whose document is served over HTTPS, the page of consent showing its name and the host it sends back to; no dynamic registration (recommended).** ChatGPT and Claude both fit; nothing registers itself.
- B. Metadata documents only, from a list of known hosts (chatgpt.com, claude.ai), extended by a release.
- C. Choice 8 as it is, dynamic registration kept, limited in number and expiring.

Why A: the person approves each access with a code from a Mac, and sees who asks; a list would need a release for each new assistant.

## 15. Exporting the forecast from ChatGPT

The local assistant exports the forecast into the Mac's Téléchargements (CPT-27.34). On the server, that folder is nobody's, and each export takes the server's time.

- **A. The tools that export the forecast are not served to the assistant on the web (recommended, CPT-22.16).** It reads the forecast; the files are made on a Mac.
- B. Served, the file returned in the answer to the assistant, limited in size.

Why A: nothing on the server is left for nobody, and the exports stay where the person is.
