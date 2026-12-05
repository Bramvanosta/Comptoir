import { writeTokens } from "./check-tokens.ts";
import { failingInOneLine } from "./fault.ts";

// Writes packages/ui/src/tokens.css, in the repository the command is run from, from the tokens of
// Prune A (docs/design/prune-a/build/tokens.mjs).
await failingInOneLine(() => writeTokens(process.cwd()));
