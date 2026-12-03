<!-- Copied unchanged from the rules of the Paddock method on 2026-11-30. -->

# Clean code

Naming, small functions, one level of abstraction, no duplication, and the common rules of TypeScript code.

## Naming

- A name says what a thing is or does, in the domain's words, and needs no comment to be read.
- Files in kebab case; English in code, docs and commits.
- A boolean reads as a fact (`isOverdue`), a function as an action or a question (`renewLoan`, `loansOf`).
- No abbreviation the domain does not use, no `data`, `info`, `manager` or `helper` as a whole name.

## Functions

- About 30 lines and two levels of indentation at most, with early returns rather than nested branches.
- One level of abstraction per function: it either tells the steps or does one of them.
- Beyond two parameters, one object parameter with named fields.
- No nested ternary. No flag parameter that makes a function do two things.

## Values and types

The common layer of every project:

- TypeScript strict with `noUncheckedIndexedAccess`: no `any`, no cast but `as const`, no non-null assertion.
- Enums over free strings for a closed list; `import type` for a type.
- No magic value: a number or a text with a meaning gets a named constant.
- A type is fixed at its source, not cast where it is used.

## Duplication and size

- Search before creating: the function may already exist.
- Factor at the second occurrence, not before: a guess at a pattern is a wrong abstraction.
- Remove what serves nothing: dead code, an unused export, a parameter no caller gives.
- Code is not built in advance for a need nobody has.

## Comments

- Few, in English, only for a constraint the code cannot show: a vendor's quirk, an order that matters, a bound chosen and why.
- A comment that paraphrases the code goes; a function that needs one to be read is renamed or split.
- A public entry has one short doc comment per export: what it gives and what it throws.

## Errors and output

- An expected refusal is a value with a message; a fault is thrown, with one line that says why.
- A message names the thing, what is wrong, and what was expected: "`max` needs a whole number of B, KB or MB, such as `1 MB`".
- Output written for an agent: nothing when everything passes, otherwise the file, the line and the message of what fails.

## What the reviewer judges

- A misleading name, or two names for one thing.
- A wrong abstraction: a function or a type shared by cases that are not the same.
- A comment that paraphrases, or a doc comment that no longer says what the code does.

An example, on the fictional project Larkspur: `function check(l: Loan, f: boolean)` becomes `function isOverdue(loan: Loan, today: CivilDate)`, the flag replaced by the date it stood for.
