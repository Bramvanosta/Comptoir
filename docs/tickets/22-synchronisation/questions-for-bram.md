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
