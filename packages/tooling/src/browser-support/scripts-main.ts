import { failingInOneLine } from "../architecture/fault.ts";
import { checkScripts } from "./check-scripts.ts";

// Checks the scripts of the interface in the repository the command is run from against its
// target and the interface that only shows: prints one line per finding and fails when there is
// one, prints nothing otherwise.
await failingInOneLine(async () => {
  const refused = await checkScripts(process.cwd());
  for (const line of refused) {
    console.log(line);
  }
  if (refused.length > 0) {
    process.exitCode = 1;
  }
});
