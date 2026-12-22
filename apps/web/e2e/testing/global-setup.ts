import { type ChildProcessByStdio, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { fileURLToPath } from "node:url";
import { APPLICATION_ADDRESS_VARIABLE, BUILT_VARIABLES } from "./application.ts";
import { SCREENSHOTS_FOLDER } from "./screen.ts";

const WEB_APPLICATION = fileURLToPath(new URL("../..", import.meta.url));
const RUST_WORKSPACE = fileURLToPath(new URL("../../../../src-tauri", import.meta.url));
// Where `build:journeys` of the web application writes (apps/web/package.json).
const WEB_APPLICATION_FOR_THE_JOURNEYS = fileURLToPath(
  new URL("../../../../node_modules/.comptoir/journeys", import.meta.url),
);
const BINARY = "comptoir-journeys";
const LOADER = "load-example-data";
const CONNECTOR = "comptoir-mcp";

/**
 * The start of the name of a data folder of the journeys, followed by the pid of the run that
 * created it: a run finds the folders of the runs that ended without removing theirs.
 */
const DATA_FOLDER_PREFIX = "comptoir-journeys-";
const DATA_FOLDER_NAME = /^comptoir-journeys-(\d+)-/u;

// The signals that end a run from outside and that Playwright does not hear, with the code a
// process ended by each exits with. Playwright hears SIGINT itself and then runs the stop it was
// given.
const END_SIGNALS = [
  { signal: "SIGTERM", exitCode: 143 },
  { signal: "SIGHUP", exitCode: 129 },
] as const;

type Stop = () => Promise<void>;

/** The journeys' shell started by a run, and how to stop it. */
export type RunningShell = {
  /** The address it serves the interface and the commands on. */
  readonly address: string;
  /** The folder of its SQLite, removed by `stop`. */
  readonly dataFolder: string;
  readonly pid: number;
  /** Stops the shell, by closing its input, then removes its data folder. */
  readonly stop: Stop;
};

/** The process groups of the builds running, each led by the command `run` started. */
const runningBuilds = new Set<number>();

/**
 * Ends the builds still running, each with every process of its group (`node --run` does not
 * pass a signal on to its script). Synchronous, so that it also runs when the process exits.
 */
function endTheBuilds(): void {
  for (const group of runningBuilds) {
    try {
      process.kill(-group, "SIGTERM");
    } catch {
      // The group ended meanwhile.
    }
  }
  runningBuilds.clear();
}

/**
 * Runs a command of the repository in a process group of its own, ended with this process
 * whatever ends it but SIGKILL, and fails with what it wrote when it fails. What it writes on
 * its output is returned; its error output is shown only on a failure.
 */
async function run(command: string, args: readonly string[], cwd: string): Promise<string> {
  const child = spawn(command, args, { cwd, detached: true, stdio: ["ignore", "pipe", "pipe"] });
  const ended = once(child, "close");
  const { pid } = child;
  if (pid !== undefined) {
    runningBuilds.add(pid);
  }
  let output = "";
  let errors = "";
  child.stdout.on("data", (written: unknown) => {
    output += String(written);
  });
  child.stderr.on("data", (written: unknown) => {
    errors += String(written);
  });
  try {
    const [exitCode] = await ended;
    if (exitCode !== 0) {
      throw new Error(`${command} ${args.join(" ")} failed.\n${errors}`);
    }
    return output;
  } finally {
    if (pid !== undefined) {
      runningBuilds.delete(pid);
    }
  }
}

/**
 * Builds a binary of the app crate with its feature alone (no WebKit), and answers where cargo
 * wrote it, read from what cargo says of its build.
 */
async function buildTheBinary(binary: string, feature: string): Promise<string> {
  const said = await run(
    "cargo",
    [
      "build",
      "--quiet",
      "--locked",
      "--no-default-features",
      "--features",
      feature,
      "--bin",
      binary,
      "--message-format=json-render-diagnostics",
    ],
    RUST_WORKSPACE,
  );
  for (const line of said.split("\n")) {
    if (line.includes(`"executable"`)) {
      const message: unknown = JSON.parse(line);
      if (
        typeof message === "object" &&
        message !== null &&
        "executable" in message &&
        typeof message.executable === "string" &&
        message.executable.endsWith(`/${binary}`)
      ) {
        return message.executable;
      }
    }
  }
  throw new Error(`cargo built no ${binary}.`);
}

/** Builds `comptoir-journeys` as the journeys run it, and answers where cargo wrote it. */
export function buildTheShell(): Promise<string> {
  return buildTheBinary(BINARY, "journeys");
}

/**
 * Builds the development build of `comptoir-mcp`, the local MCP server, which the journeys of the
 * assistant drive (CPT-16.14), and answers where cargo wrote it. It needs no feature: built with
 * the shell's, it shares the shell's build of the app crate, which a build without would make
 * again.
 */
export function buildTheConnector(): Promise<string> {
  return buildTheBinary(CONNECTOR, "journeys");
}

/**
 * Builds `load-example-data` (CPT-05.2) beside the shell, with the feature `example-data` alone,
 * and answers where cargo wrote it.
 */
export function buildTheLoader(): Promise<string> {
  return buildTheBinary(LOADER, "example-data");
}

/**
 * Builds the web application for the journeys (`vite build --mode journeys`), whose page sends its
 * commands to the shell that serves it, and answers its folder.
 */
export async function buildTheWebApplication(): Promise<string> {
  // `node --run` runs the script with the binaries of the package; the node that runs the
  // journeys runs it.
  await run(process.execPath, ["--run", "build:journeys"], WEB_APPLICATION);
  return WEB_APPLICATION_FOR_THE_JOURNEYS;
}

/** Whether a process of this pid runs, whoever it belongs to. */
function isRunning(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return !(error instanceof Error && "code" in error && error.code === "ESRCH");
  }
}

/**
 * Removes the data folders that runs ended without removing (a run killed with SIGKILL has no
 * chance to): those whose run no longer runs. The folder of a run still running is kept, and so
 * is a folder of a pid this user may not signal, a run of another user.
 */
async function removeTheFoldersOfEndedRuns(temporaryFolder: string): Promise<void> {
  const names = await readdir(temporaryFolder);
  await Promise.all(
    names.map(async (name) => {
      const pid = DATA_FOLDER_NAME.exec(name)?.[1];
      if (pid !== undefined && !isRunning(Number(pid))) {
        // A folder this user may not remove (another user's, in a shared temporary folder) is
        // not this run's to remove: it is left.
        await rm(join(temporaryFolder, name), { recursive: true, force: true }).catch(
          () => undefined,
        );
      }
    }),
  );
}

type ShellProcess = ChildProcessByStdio<Writable, Readable, Readable>;

/** Answers the address the shell writes once it listens, or fails with what it wrote. */
async function addressOf(shell: ShellProcess, ended: Promise<unknown>): Promise<string> {
  let errors = "";
  shell.stderr.on("data", (written: unknown) => {
    errors += String(written);
  });
  const lines = createInterface({ input: shell.stdout });
  const address = await Promise.race([
    once(lines, "line").then(([line]: unknown[]) => String(line)),
    ended.then(() => undefined),
  ]);
  if (address === undefined) {
    throw new Error(`The shell of the journeys did not start.\n${errors}`);
  }
  // What it writes afterwards is read and dropped, so that it is never held by a full pipe.
  lines.on("line", () => undefined);
  return address;
}

/** The example data a shell is started on: the loader that writes it, and the set's today. */
export type ExampleData = {
  /** `load-example-data`, as `buildTheLoader` answers it. */
  readonly loader: string;
  /** The day the shell's clock starts on, the set's today, `YYYY-MM-DD`. */
  readonly day: string;
  /** The options the loader is given before the folder (`--without-forecast`, `--without-vat`); none by default. */
  readonly options?: readonly string[];
};

/**
 * Creates a data folder in the temporary folder and starts the shell on it, on a free port of the
 * loopback, with the interface of the web folder; with example data, the loader writes it into
 * the folder before the shell starts, and the shell's clock starts on its day. Its input is a pipe
 * this process holds: the shell stops when it closes, which the system does when this process
 * ends, whatever ended it. A loader that refuses or a shell that does not start fails with what it
 * wrote, its folder removed.
 */
export async function startTheShell(
  binary: string,
  webFolder: string,
  temporaryFolder: string,
  exampleData?: ExampleData,
): Promise<RunningShell> {
  await removeTheFoldersOfEndedRuns(temporaryFolder);
  const dataFolder = await mkdtemp(join(temporaryFolder, `${DATA_FOLDER_PREFIX}${process.pid}-`));
  try {
    const day: string[] = [];
    if (exampleData !== undefined) {
      await run(exampleData.loader, [...(exampleData.options ?? []), dataFolder], temporaryFolder);
      day.push("--day", exampleData.day);
    }
    const shell = spawn(binary, ["--data", dataFolder, "--web", webFolder, ...day], {
      stdio: ["pipe", "pipe", "pipe"],
    });
    const ended = once(shell, "close");
    const address = await addressOf(shell, ended);
    const { pid } = shell;
    if (pid === undefined) {
      throw new Error("The shell of the journeys has no pid.");
    }
    return {
      address,
      dataFolder,
      pid,
      stop: async () => {
        try {
          shell.stdin.end();
          await ended;
        } finally {
          await rm(dataFolder, { recursive: true, force: true });
        }
      },
    };
  } catch (error) {
    await rm(dataFolder, { recursive: true, force: true });
    throw error;
  }
}

/** Runs the stop, then exits, when the run is ended by SIGTERM or SIGHUP. */
export function stopOnEndSignals(stop: Stop): void {
  for (const { signal, exitCode } of END_SIGNALS) {
    process.once(signal, () => stop().finally(() => process.exit(exitCode)));
  }
}

/**
 * Run once by Playwright before the journeys: empties the folder of the screenshots, builds the
 * shell, the connector, the loader of the example data and the web application for the journeys,
 * leaves where for the journeys that start a shell of their own on the example data
 * (`example-data.ts`) and for the journeys of the assistant (`connector.ts`), and
 * starts the shell of an empty station on a data folder of its own in the system's temporary
 * folder. What it returns is run once after the journeys, whether
 * they passed or failed: it stops the shell, then removes the folder. A run ended by SIGTERM or
 * SIGHUP, from the start of the builds on, ends the builds and does the same before it exits,
 * and a run that exits during the builds ends them. A run ended with no chance to act (SIGKILL),
 * or ended while the shell starts, stops the shell all the same, its input closed, and leaves
 * its folder to the next run, which removes it.
 */
export default async function startTheApplication(): Promise<Stop> {
  let stopTheShell: Stop = async () => undefined;
  stopOnEndSignals(async () => {
    endTheBuilds();
    await stopTheShell();
  });
  process.once("exit", endTheBuilds);
  await rm(SCREENSHOTS_FOLDER, { recursive: true, force: true });
  // A build that fails ends the other one, rather than leaving it to run on. The three binaries
  // share cargo's folder of builds, which cargo builds into one at a time.
  const [[binary, connector, loader], webFolder] = await Promise.all([
    buildTheShell().then(
      async (shell) => [shell, await buildTheConnector(), await buildTheLoader()] as const,
    ),
    buildTheWebApplication(),
  ]).catch((error: unknown) => {
    endTheBuilds();
    throw error;
  });
  process.env[BUILT_VARIABLES.shell] = binary;
  process.env[BUILT_VARIABLES.connector] = connector;
  process.env[BUILT_VARIABLES.loader] = loader;
  process.env[BUILT_VARIABLES.webFolder] = webFolder;
  const shell = await startTheShell(binary, webFolder, tmpdir());
  stopTheShell = shell.stop;
  process.env[APPLICATION_ADDRESS_VARIABLE] = shell.address;
  return shell.stop;
}
