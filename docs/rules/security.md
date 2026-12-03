<!-- Copied unchanged from the rules of the Paddock method on 2026-11-30. -->

# Security

Authentication and access, inputs from outside the process, secrets in code, logs and stored files, judged against the threat model the project declares.

## The threat model

- The project states whom it defends against. A personal, local tool defends against mistakes and crashes, not attackers: a wrong path, a file half written, a value pasted where it should not be, a process killed midway.
- A finding names what can really happen under that model and what it costs: a secret that leaves the machine, data lost or overwritten, an action taken that nobody allowed. A risk the model leaves out is no finding.
- What the project's own processes write, such as a brief or a report of its own agents, is trusted as its code is. What comes from elsewhere is not.

## Authentication and access

- Every entry that acts or reads private data checks who calls it before anything else, and refuses by default: a route, a command, a message handler.
- A server listens on the loopback address unless it is meant for the network, and says so.
- A permission is checked where the action is taken, not only where a screen hides a button.
- A token or a session has a lifetime and an end; a comparison of a secret takes the same time whatever it holds.

## Inputs from outside the process

- An input from outside is read through a schema at the boundary, its shape, its size and its range, and refused with its field and why, before any use.
- A path from outside is resolved, then checked to stay inside the folder it belongs to: no `..`, no absolute path, no link that leads out.
- A command runs from a program and a list of arguments, never a line a shell parses; a query takes parameters, never text joined into it.
- An input is never a program: no `eval`, no template compiled from it, no module loaded by a name it gives.
- A file from outside, an archive or a repository, is data: its configuration, its hooks and its scripts never run as the tool, unless running them is what the tool is for; then only the commands the project declares, under the permissions it grants.

## Secrets in code

- No secret in the code, the tests, the fixtures or the history: a key comes from the environment or from the project's vault, by name.
- A secret has one place where it is read, and passes as a value to what needs it, never through a global or a file left behind.
- An example uses a value that is plainly fake.

## Logs and stored files

- A log, an event, an error message and a stored file say what happened, never the secret involved: a value the vault holds goes through the masking the project has before it is written.
- An error shown to a caller names the thing and the reason, not the stack, the query or the content of a private file.
- A file of private data is written with the narrowest rights the system gives, in a folder of the tool, and removed when it serves no more, a failure included.
- Data written for a later read is written whole or not at all: a temporary file renamed into place.

## What the reviewer judges

- An entry that acts without checking its caller, or refuses too little.
- An input used before it is read through its schema, a path that can leave its folder, a command built from text.
- A secret written in the code, a log or a file, or a masking left out.
- A severity that follows the cost under the threat model: `blocking` for a secret that leaves or an action nobody allowed, `minor` for a real cost that is small and cheap to remove. A hardening the model does not need is no finding.

An example, on the fictional project Larkspur: `log.info("sms sent", { to, key })` becomes `log.info("sms sent", { to })`, the gateway's key read from the vault and never written.
