import { failingInOneLine } from "../architecture/fault.ts";
import { checkStylesheets } from "./check-stylesheets.ts";

// Checks the stylesheets of the repository the command is run from against its target: prints one
// line per finding and fails when there is one, prints nothing otherwise.
await failingInOneLine(async () => {
  const refused = await checkStylesheets(process.cwd());
  for (const line of refused) {
    console.log(line);
  }
  if (refused.length > 0) {
    process.exitCode = 1;
  }
});
