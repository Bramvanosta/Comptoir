import { spawnSync } from "node:child_process";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { failingInOneLine } from "../architecture/fault.ts";
import { checkBundle } from "./bundle.ts";

/** Where the interface is built for the check, kept when it fails so that its files can be read. */
const BUNDLE = "node_modules/.comptoir/bundle";

// Builds the interface of the repository the command is run from, as the desktop application
// bundles it (`vite build` of `apps/web`, its configuration and target), into its own folder, then
// checks the JavaScript and the CSS of that bundle against the target: prints one line per finding
// and fails when there is one, prints nothing otherwise.
await failingInOneLine(async () => {
  const root = process.cwd();
  const build = spawnSync(
    "pnpm",
    [
      ..."--silent --filter @comptoir/web exec vite build".split(" "),
      ...["--outDir", join(root, BUNDLE), "--emptyOutDir", "--logLevel", "error"],
    ],
    { cwd: root, encoding: "utf8" },
  );
  if (build.status !== 0) {
    console.log(`${build.stdout}${build.stderr}`.trim() || "the build of the interface failed");
    process.exitCode = 1;
    return;
  }
  const refused = await checkBundle(root, BUNDLE);
  for (const line of refused) {
    console.log(line);
  }
  if (refused.length > 0) {
    process.exitCode = 1;
    return;
  }
  await rm(join(root, BUNDLE), { recursive: true, force: true });
});
