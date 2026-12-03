<!-- Copied unchanged from the rules of the Paddock method on 2026-11-30. -->

# Clean Architecture

Layers, the dependency rule, ports and adapters, and what the architecture check refuses.

## The layers

From the inside out:

- **domain**: entities, value objects, aggregates and domain events. Pure TypeScript: no IO, no framework, no clock, no `globalThis`, no `Reflect`, no `import.meta`.
- **application**: the use cases, as commands and queries, and the ports they need, declared in the project's terms. No IO either, no `globalThis`, no `Reflect`, no `import.meta`.
- **infrastructure**: the adapters of the ports: files, git, processes, databases, vendor SDKs, the network.
- **presentation**: what the outside calls, a public entry, a command line, an API route. It wires the adapters to the use cases.

## The dependency rule

- Dependencies point inward only. `domain` imports only its own domain; `application` only its own domain and application.
- A vendor SDK is imported in `infrastructure` alone. The domain and the use cases never name a vendor.
- `presentation` never re-exports `domain` or `infrastructure`, and `application` never re-exports `infrastructure`: what a caller may use goes through the application.
- Production code never imports test code, nor a development dependency, even for a type.
- A package is imported through the entries its `exports` name, never by a deep path or a relative path into its folder.

## Ports and adapters

- Every outside service or tool is reached through a port defined in the project's terms, with a contract suite and at least a fake adapter beside the real one.
- A port with one adapter still stays a port: the layering is the choice, not the number of adapters.
- A port's failure is a fault of its own type, such as `PortFailure`, carrying one line that says why, never a stack trace.
- A refusal of the rules is a value the use case returns; a fault of an adapter is thrown.
- One composition root meets the adapters; the rest of the code receives them.

## What the check refuses

The architecture check reads the project's declaration (`.paddock/architecture.yaml`: contexts, layers, paths, vendor SDKs, test packages) and refuses:

- an import that points outward, or into another context's domain or infrastructure;
- an import it cannot follow: a computed specifier, a path that leaves its root, a URL;
- a file outside a declared layer of a declared context;
- `require`, `eval`, `Function`, `declare global` and the like anywhere;
- a package without the `types`, `test` or `e2e` script its files call for, or whose `exports` point outside `presentation`.

## What the reviewer judges

- A use case doing infrastructure work: reading a file, building a command line, parsing a vendor's format.
- A domain that leaks into presentation, or a presentation that holds a rule.
- An adapter that decides what the domain should, or a port named after its vendor.

An example, on the fictional project Larkspur: `packages/larkspur/src/loans/application/borrow.ts` declares the port `Catalogue`, and `infrastructure/sqlite-catalogue.ts` implements it; `borrow.ts` never imports the SQLite driver.
