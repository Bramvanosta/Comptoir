import { checkArchitecture, formatViolation } from "./check-architecture.ts";
import { failingInOneLine } from "./fault.ts";

// Checks the repository the command is run from: prints one line per refused file or import and
// fails when there is one, prints nothing otherwise. What stops the check is one line too.
await failingInOneLine(async () => {
  const violations = await checkArchitecture(process.cwd());
  for (const violation of violations) {
    console.log(formatViolation(violation));
  }
  if (violations.length > 0) {
    process.exitCode = 1;
  }
});
