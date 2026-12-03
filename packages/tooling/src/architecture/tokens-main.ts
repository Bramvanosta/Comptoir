import { checkTokens, formatFinding } from "./check-tokens.ts";
import { failingInOneLine } from "./fault.ts";

// Checks the repository the command is run from: prints one line per literal value written
// outside the tokens and per mockup that differs from them, and fails when there is one; prints
// nothing otherwise. What stops the check is one line too.
await failingInOneLine(async () => {
  const findings = await checkTokens(process.cwd());
  for (const finding of findings) {
    console.log(formatFinding(finding));
  }
  if (findings.length > 0) {
    process.exitCode = 1;
  }
});
