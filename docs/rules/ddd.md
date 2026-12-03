<!-- Copied unchanged from the rules of the Paddock method on 2026-11-30. -->

# Domain-Driven Design

Bounded contexts, the ubiquitous language, aggregates, value objects and domain events.

## Bounded contexts

- A bounded context is a folder with its own model and its own language, such as `loans` and `returns` in Larkspur. A word means one thing inside it.
- Contexts talk through events or through each other's application API, never by importing another context's domain or infrastructure.
- A context that needs another's data reads it through a read port of its own, restated in its terms, or keeps what it needs by reacting to the other's events.
- Restating a type in each context is deliberate: the compiler checks where the two meet.
- What makes sense outside the product is not a context of it: it is a package of its own, used through its public entry.

## The ubiquitous language

- Code, tests, docs and the interface use the words of the domain, the same ones. A name that differs from the glossary is a defect.
- A concept gets one name. When a word changes, it changes everywhere in the same change.
- A closed list of the domain is an enum, never a free string.

## Aggregates

- An aggregate is the unit of consistency: its invariants hold after every change, and it is changed only through its own methods.
- An aggregate's invariants hold within one unit of work; another aggregate is referred to by its identifier, never held.
- An invariant checked outside its aggregate, in a use case or an adapter, belongs inside it.
- A rule's refusal is a value with a message, never an exception for an expected case.

## Value objects

- A value object is defined by its value, immutable, and valid when built: a size, a date, an amount with its currency.
- Parse at the edge into a value object, then work with the value, not the raw string.

## Domain events

- An aggregate emits domain events, named in the past tense for what happened: `loan.renewed`, never `renew-loan`.
- An event carries what its readers need, and is versioned: a change to its shape is a new version.
- Where state is event sourced, the events are the truth and the lists a screen reads are projections of them, rebuilt from the store when they change.
- A policy that acts on an event is idempotent: delivered twice, it writes once.

## What the reviewer judges

- Language that differs from the glossary, or two names for one concept.
- An invariant outside its aggregate, or an aggregate changed field by field from outside.
- A context too large, holding two models whose words disagree.
- An import of another context's domain, which the architecture check also refuses.

An example, on the fictional project Larkspur: the `loans` context records `loan.returned` when a book comes back; the `returns` context reacts to it to schedule the shelving, without importing the `Loan` aggregate.
