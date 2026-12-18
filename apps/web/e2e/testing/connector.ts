import { spawn } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import process from "node:process";
import { createInterface } from "node:readline";

/** The name the assistant of the journeys declares to the connector, an example. */
export const ASSISTANT_NAME = "Assistant exemple";

// The variables a development build of `comptoir-mcp` reads (docs/mcp-tools.md, "What it opens").
const DATA_FOLDER_VARIABLE = "COMPTOIR_DATA_FOLDER";
const DAY_VARIABLE = "COMPTOIR_MCP_DAY";
/** The start of the name of every variable of Comptoir. */
const COMPTOIR_VARIABLES = "COMPTOIR_";

/** Where cargo writes the development build of the server, at the end of its path. */
const DEVELOPMENT_BUILD = join("target", "debug", "comptoir-mcp");

/** How long the server may take to stop once its session ends, before it is killed. */
const STOPPING_TIME = 5_000;

/** The version of MCP the journeys speak, one the connector answers (src-tauri/tests/mcp_server.rs). */
const PROTOCOL_VERSION = "2025-11-25";

/** A JSON object as the connector writes it. */
export type Json = Readonly<Record<string, unknown>>;

function isJson(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The object a value holds under `key`, or a failure that says what was read. */
export function objectOf(value: unknown, key: string): Json {
  const held = isJson(value) ? value[key] : undefined;
  if (!isJson(held)) {
    throw new Error(`No object under ${key} in ${JSON.stringify(value)}.`);
  }
  return held;
}

/** The text a value holds under `key`, or a failure that says what was read. */
export function textOf(value: unknown, key: string): string {
  const held = isJson(value) ? value[key] : undefined;
  if (typeof held !== "string") {
    throw new Error(`No text under ${key} in ${JSON.stringify(value)}.`);
  }
  return held;
}

/** The objects a value holds under `key`, or a failure that says what was read. */
export function objectsOf(value: unknown, key: string): readonly Json[] {
  const held = isJson(value) ? value[key] : undefined;
  if (!Array.isArray(held) || !held.every(isJson)) {
    throw new Error(`No list of objects under ${key} in ${JSON.stringify(value)}.`);
  }
  return held;
}

/** The development build of the local MCP server, started as the assistant's client starts it. */
export type Connector = {
  /** What a tool answered to the arguments, its JSON; a failure when the tool refused. */
  readonly call: (tool: string, args?: Json) => Promise<Json>;
  /** Every object a listing tool answers under `key`, page after page. */
  readonly listed: (tool: string, key: string) => Promise<readonly Json[]>;
  /** The identifier of the object of that name a listing tool answers under `key`. */
  readonly idOf: (tool: string, key: string, name: string) => Promise<string>;
  /** Closes its standard input, as a client that ends its session does, and waits for it to stop. */
  readonly close: () => Promise<void>;
};

/**
 * Starts the development build of `comptoir-mcp` on a data folder at noon of a day at the venue
 * (`COMPTOIR_DATA_FOLDER`, `COMPTOIR_MCP_DAY`), and opens its session as the client "Assistant
 * exemple": JSON-RPC written on its standard input and read on its standard output, a message a
 * line, without a client library. Its home and the folder of the applications' data are the data
 * folder too, so that nothing it opens can be the data of the machine. A build that is not a
 * development one is refused: a release ignores `COMPTOIR_DATA_FOLDER`. A server that does not
 * open its session is killed; a line it writes that is no JSON, or a standard input that fails,
 * fails every call under way and after.
 */
export async function connectTheAssistant(
  binary: string,
  dataFolder: string,
  day: string,
): Promise<Connector> {
  if (!binary.endsWith(DEVELOPMENT_BUILD)) {
    throw new Error(`The journeys drive a development build of comptoir-mcp alone, not ${binary}.`);
  }
  // No variable of Comptoir the run inherits reaches the server: only those named here.
  const inherited = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => !name.startsWith(COMPTOIR_VARIABLES)),
  );
  const server = spawn(binary, [], {
    env: {
      ...inherited,
      [DATA_FOLDER_VARIABLE]: dataFolder,
      [DAY_VARIABLE]: day,
      HOME: dataFolder,
      XDG_DATA_HOME: dataFolder,
    },
    stdio: ["pipe", "pipe", "pipe"],
  });
  // The code the server stopped with, null when a signal ended it or it never started: on its
  // exit, whatever still holds its pipes.
  const ended: Promise<number | null> = once(server, "exit").then(
    ([exitCode]: unknown[]) => (typeof exitCode === "number" ? exitCode : null),
    () => null,
  );
  // Once its output is read to its end too, so that an answer it wrote before it stopped is read.
  const closed = once(server, "close").then(
    () => undefined,
    () => undefined,
  );
  let said = "";
  server.stderr.on("data", (written: unknown) => {
    said += String(written);
  });
  type Waiting = {
    readonly answered: (message: Json) => void;
    readonly failed: (e: Error) => void;
  };
  const waiting = new Map<number, Waiting>();
  // What broke the session: it fails every request under way and every request after.
  let broken: Error | undefined;
  function breakTheSession(error: Error): void {
    broken ??= error;
    for (const { failed } of waiting.values()) {
      failed(error);
    }
    waiting.clear();
  }
  server.stdin.on("error", (error) => {
    breakTheSession(new Error(`comptoir-mcp's standard input failed: ${error.message}\n${said}`));
  });
  createInterface({ input: server.stdout }).on("line", (line) => {
    let message: unknown;
    try {
      message = JSON.parse(line);
    } catch {
      breakTheSession(new Error(`comptoir-mcp wrote a line that is no JSON: ${line}`));
      return;
    }
    // A notification of the server has no identifier and answers nothing the journeys asked.
    if (isJson(message) && typeof message.id === "number") {
      waiting.get(message.id)?.answered(message);
      waiting.delete(message.id);
    }
  });
  let lastId = 0;

  function send(message: Json): void {
    server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  }

  /** The result of a request, or a failure with what the server said, if it stopped. */
  async function request(method: string, params: Json): Promise<Json> {
    if (broken !== undefined) {
      throw broken;
    }
    lastId += 1;
    const id = lastId;
    const answer = new Promise<Json>((answered, failed) => waiting.set(id, { answered, failed }));
    send({ id, method, params });
    const message = await Promise.race([answer, closed]);
    if (message === undefined) {
      throw new Error(`comptoir-mcp stopped before it answered ${method}.\n${said}`);
    }
    if (!isJson(message.result)) {
      throw new Error(`comptoir-mcp answered ${method} with ${JSON.stringify(message)}.`);
    }
    return message.result;
  }

  /**
   * Ends the session by closing the standard input, as a client does; a server still running
   * after `STOPPING_TIME` is killed. Fails unless it stopped by itself with status 0.
   */
  async function close(): Promise<void> {
    server.stdin.end();
    let timer: NodeJS.Timeout | undefined;
    const late = new Promise<"late">((resolve) => {
      timer = setTimeout(() => resolve("late"), STOPPING_TIME);
    });
    const exitCode = await Promise.race([ended, late]);
    clearTimeout(timer);
    if (exitCode === "late") {
      server.kill("SIGKILL");
      await ended;
      throw new Error(`comptoir-mcp did not stop within ${STOPPING_TIME} ms: killed.\n${said}`);
    }
    if (exitCode !== 0) {
      throw new Error(`comptoir-mcp stopped with ${String(exitCode)}.\n${said}`);
    }
  }

  try {
    await request("initialize", {
      protocolVersion: PROTOCOL_VERSION,
      capabilities: {},
      clientInfo: { name: ASSISTANT_NAME, version: "1.0.0" },
    });
    send({ method: "notifications/initialized" });
  } catch (error) {
    server.kill("SIGKILL");
    await ended;
    throw error;
  }

  async function call(tool: string, args: Json = {}): Promise<Json> {
    const result = await request("tools/call", { name: tool, arguments: args });
    const [answer] = objectsOf(result, "content");
    if (result.isError === true || answer === undefined) {
      throw new Error(`${tool} refused: ${JSON.stringify(result)}`);
    }
    const json: unknown = JSON.parse(textOf(answer, "text"));
    if (!isJson(json)) {
      throw new Error(`${tool} answered no object: ${JSON.stringify(result)}`);
    }
    return json;
  }

  async function listed(tool: string, key: string): Promise<readonly Json[]> {
    const objects: Json[] = [];
    let after: unknown = null;
    do {
      const page = await call(tool, after === null ? {} : { after });
      objects.push(...objectsOf(page, key));
      after = page.next ?? null;
    } while (after !== null);
    return objects;
  }

  async function idOf(tool: string, key: string, name: string): Promise<string> {
    const found = (await listed(tool, key)).find((object) => object.name === name);
    return textOf(found, "id");
  }

  return { call, listed, idOf, close };
}
