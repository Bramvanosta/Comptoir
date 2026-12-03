import { writeTokensToMockups } from "./check-tokens.ts";
import { failingInOneLine } from "./fault.ts";

// Rewrites, in the repository the command is run from, the copy of the tokens each mockup carries.
await failingInOneLine(() => writeTokensToMockups(process.cwd()));
