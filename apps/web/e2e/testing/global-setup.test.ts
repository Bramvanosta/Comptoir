import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, chmod, mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it, onTestFinished } from "vitest";
import { buildTheLoader, buildTheShell, type RunningShell, startTheShell } from "./global-setup.ts";

// The first build of the binary compiles the workspace with the feature `journeys`: minutes on a
// machine that never built it, nothing once it has.
const BUILD_TIME_LIMIT_IN_MILLISECONDS = 600_000;
const TIME_LIMIT_IN_MILLISECONDS = 30_000;
const A_RUN = fileURLToPath(new URL("./a-run-of-the-journeys.ts", import.meta.url));
// An example of a page, served by the shell in place of the built interface.
const EXAMPLE_PAGE = "<!doctype html><title>Exemple</title><p>Une page d'exemple.</p>";

let binary = "";
let loader = "";
let folderOfTheTest = "";
let webFolder = "";
let temporaryFolder = "";

beforeAll(async () => {
  binary = await buildTheShell();
  loader = await buildTheLoader();
  folderOfTheTest = await mkdtemp(join(tmpdir(), "comptoir-setup-test-"));
  webFolder = join(folderOfTheTest, "web");
  temporaryFolder = join(folderOfTheTest, "temporary");
  await mkdir(webFolder);
  await mkdir(temporaryFolder);
  await writeFile(join(webFolder, "index.html"), EXAMPLE_PAGE);
}, BUILD_TIME_LIMIT_IN_MILLISECONDS);

afterAll(async () => {
  if (folderOfTheTest !== "") {
    await rm(folderOfTheTest, { recursive: true, force: true });
  }
});

function isRunning(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

async function exists(path: string): Promise<boolean> {
  return access(path).then(
    () => true,
    () => false,
  );
}

/** Waits until the process of this pid no longer runs, or fails after the time limit. */
async function untilEnded(pid: number): Promise<void> {
  const deadline = Date.now() + TIME_LIMIT_IN_MILLISECONDS / 2;
  while (isRunning(pid)) {
    if (Date.now() > deadline) {
      throw new Error(`The process ${pid} still runs.`);
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

/** The pid of a process that ran and ended. */
async function aPidThatEnded(): Promise<number> {
  const ended = spawn(process.execPath, ["--eval", ""], { stdio: "ignore" });
  await once(ended, "close");
  if (ended.pid === undefined) {
    throw new Error("The process that ended had no pid.");
  }
  return ended.pid;
}

/** Starts a run of the journeys as a process, and answers it once its shell runs. */
async function startARun() {
  const run = spawn(process.execPath, [A_RUN, binary, webFolder, temporaryFolder], {
    stdio: ["ignore", "pipe", "inherit"],
  });
  const ended = once(run, "close");
  // A test that fails before it ends the run ends it here, and with it the shell, whose input
  // closes: neither outlives the test, which would hold the unit run open.
  onTestFinished(() => {
    if (run.exitCode === null && run.signalCode === null) {
      run.kill("SIGKILL");
    }
  });
  const [line] = await once(createInterface({ input: run.stdout }), "line");
  const started: unknown = JSON.parse(String(line));
  if (
    typeof started !== "object" ||
    started === null ||
    !("dataFolder" in started) ||
    typeof started.dataFolder !== "string" ||
    !("pid" in started) ||
    typeof started.pid !== "number"
  ) {
    throw new Error(`The run said ${String(line)}.`);
  }
  return { run, ended, dataFolder: started.dataFolder, shellPid: started.pid };
}

describe("the setup of the journeys", { timeout: TIME_LIMIT_IN_MILLISECONDS }, () => {
  it("CPT-05.10 AC2: starts the shell on a data folder of its own, and its stop ends the shell and removes the folder", async () => {
    const shell = await startTheShell(binary, webFolder, temporaryFolder);
    let stopped = false;
    try {
      expect(await readdir(shell.dataFolder)).toContain("comptoir.db");
      const page = await fetch(shell.address);
      expect(await page.text()).toBe(EXAMPLE_PAGE);
      const about = await fetch(new URL("/invoke/about", shell.address), {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: "{}",
      });
      expect(about.status).toBe(200);

      await shell.stop();
      stopped = true;

      expect(isRunning(shell.pid)).toBe(false);
      expect(await exists(shell.dataFolder)).toBe(false);
    } finally {
      if (!stopped) {
        await shell.stop();
      }
    }
  });

  it("CPT-08.3: a shell started with the example data finds the set the loader wrote into its folder, and its stop removes the folder", async () => {
    const shell = await startTheShell(binary, webFolder, temporaryFolder, {
      loader,
      day: "2026-11-30",
    });
    try {
      const suppliers = await fetch(new URL("/invoke/list_suppliers", shell.address), {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: "{}",
      });
      expect(suppliers.status).toBe(200);
      expect(await suppliers.json()).toMatchObject({ countShown: "6 fournisseurs" });
    } finally {
      await shell.stop();
    }
    expect(await exists(shell.dataFolder)).toBe(false);
  });

  it("CPT-08.3: a loader that refuses fails the start, naming what it said, and leaves no folder", async () => {
    const failure = await startTheShell(binary, webFolder, temporaryFolder, {
      loader: binary,
      day: "2026-11-30",
    }).then(
      () => "The shell started.",
      (error: unknown) => (error instanceof Error ? error.message : String(error)),
    );

    expect(failure).toMatch(/failed\.\ncomptoir-journeys: /u);
    expect(
      (await readdir(temporaryFolder)).filter((name) => name.startsWith("comptoir-journeys-")),
    ).toEqual([]);
  });

  it("CPT-05.10 AC2: a run that starts keeps the folder of a run still running", async () => {
    const shells: RunningShell[] = [];
    try {
      shells.push(await startTheShell(binary, webFolder, temporaryFolder));
      shells.push(await startTheShell(binary, webFolder, temporaryFolder));
      const [first, second] = shells;

      expect(await exists(first?.dataFolder ?? "")).toBe(true);
      expect(second?.dataFolder).not.toBe(first?.dataFolder);
    } finally {
      await Promise.all(shells.map((shell) => shell.stop()));
    }
  });

  it("CPT-05.10 AC2: a run that starts keeps the folder of a run of a process it may not signal", async () => {
    // The pid 1 runs and belongs to the system: the run is told it may not signal it (EPERM),
    // which says nothing of whether it runs.
    const folderOfAnotherUser = join(temporaryFolder, "comptoir-journeys-1-example");
    await mkdir(folderOfAnotherUser);
    try {
      const shell = await startTheShell(binary, webFolder, temporaryFolder);
      await shell.stop();

      expect(await exists(folderOfAnotherUser)).toBe(true);
    } finally {
      await rm(folderOfAnotherUser, { recursive: true, force: true });
    }
  });

  it("CPT-05.10 AC2: a run that starts leaves a folder of an ended run that it may not remove, and starts", async () => {
    const folderOfAnEndedRun = join(
      temporaryFolder,
      `comptoir-journeys-${await aPidThatEnded()}-example`,
    );
    const kept = join(folderOfAnEndedRun, "kept");
    await mkdir(kept, { recursive: true });
    await writeFile(join(kept, "example"), "");
    await chmod(kept, 0o500);
    try {
      const shell = await startTheShell(binary, webFolder, temporaryFolder);
      await shell.stop();

      expect(await exists(join(kept, "example"))).toBe(true);
    } finally {
      await chmod(kept, 0o700);
      await rm(folderOfAnEndedRun, { recursive: true, force: true });
    }
  });

  it.each([
    ["SIGTERM", 143],
    ["SIGHUP", 129],
  ] as const)(
    "CPT-05.10 AC2: a run ended by %s midway ends the shell and removes the folder",
    async (signal, exitCode) => {
      const { run, ended, dataFolder, shellPid } = await startARun();
      expect(isRunning(shellPid)).toBe(true);
      expect(await exists(dataFolder)).toBe(true);

      run.kill(signal);

      expect((await ended)[0]).toBe(exitCode);
      expect(isRunning(shellPid)).toBe(false);
      expect(await exists(dataFolder)).toBe(false);
    },
  );

  it("CPT-05.10 AC2: a run killed midway ends the shell at once, and the next run removes its folder", async () => {
    const { run, ended, dataFolder, shellPid } = await startARun();

    run.kill("SIGKILL");
    await ended;

    await untilEnded(shellPid);
    expect(await exists(dataFolder)).toBe(true);
    const next = await startTheShell(binary, webFolder, temporaryFolder);
    await next.stop();
    expect(await exists(dataFolder)).toBe(false);
  });
});
