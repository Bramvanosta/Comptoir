import process from "node:process";
import { startTheShell, stopOnEndSignals } from "./global-setup.ts";

// A run of the journeys reduced to its setup, for global-setup.test.ts, which ends it from
// outside: it starts the shell as the setup does, says the folder and the pid of the shell on its
// output, one line, and runs until it is ended.
const [binary = "", webFolder = "", temporaryFolder = ""] = process.argv.slice(2);
const shell = await startTheShell(binary, webFolder, temporaryFolder);
stopOnEndSignals(shell.stop);
process.stdout.write(`${JSON.stringify({ dataFolder: shell.dataFolder, pid: shell.pid })}\n`);
setInterval(() => undefined, 60_000);
