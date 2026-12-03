<!-- Copied unchanged from the rules of the Paddock method on 2026-11-30. -->

# Testing

What a test is for, at which level it sits, and how it is written so it reads in a few lines.

## What earns a test

- A test protects a behaviour that can durably break. Each expected behaviour has one test, at the lowest level that proves it.
- An edge case stays only when it can really happen, such as a file without front matter or a dependency that loops. A variant nothing produces goes.
- No test of an internal function, no test that proves again at a higher level what a lower one proves, no test of the project's own configuration.
- A test fails when its behaviour breaks: break the code once and see it fail before trusting it.
- A test checks the behaviour a caller sees, never the implementation: not which private function ran, not how many times.

## The levels

- **Domain**: unit tests, pure, no IO, fast.
- **Use cases**: with in-memory adapters of their ports.
- **Adapters**: one contract suite per port, run on the fake and on the real adapter, so the fake stays true.
- **End to end**: only when the behaviour crosses a process boundary, such as a command run as a process and judged on its output and its exit code.
- **Architecture**: checked by a tool that reads the project's declaration, not by tests written by hand.
- **Mutation**: measured on the changed domain files and shown to the reviewers, without blocking, after M1.

## Builders and matchers

- Test data comes from one builder per aggregate, a small class with methods in the domain's language, valid by default and changed by one call: `aLoan().overdueBy(3).build()`.
- A dedicated assertion is a custom matcher (`expect.extend` in Vitest) with a typed declaration, so the test reads as its intent: `expect(report).toHaveViolation(rule, "src/loans/domain/loan.ts", 3)`.
- Builders and matchers live in a `testing/` folder of their package, which production code never imports. No shared base class until a pattern repeats between two builders.

## Files, processes and time

- A test that needs files writes them in a folder of its own under the system's temporary directory, deleted after it; a fake git repository is built the same way, from commits the test describes.
- No assertion on a format a tool may change between versions: git dates are read as Unix timestamps (`%ct`, `%at`), never in a human-readable form.
- The clock, randomness and identifiers are given to the code, so a test fixes them.

## Writing one

- Named after the behaviour, with the criterion it covers: `AC2: refuses a loan past its limit`.
- Arrange, act, assert, in a few lines, one behaviour per test.
- A refusal is asserted with its message: the message is part of the behaviour.
- A disabled test carries its reason. An unstable test is retried once and reported in the inbox, then fixed; it is never retried until it passes.

An example, on the fictional project Larkspur:

```ts
it("AC2: refuses a loan past its limit", () => {
  const member = aMember().withLoans(5).build();

  expect(borrow(member, aBook().build())).toBeRefusedWith("the member has 5 loans, the limit");
});
```
