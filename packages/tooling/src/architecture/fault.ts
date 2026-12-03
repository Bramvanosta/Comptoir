/** What stops the check before it can judge the repository, said in one line. */
export class CheckFault extends Error {}

/**
 * Runs a command of the checks: what stops it before it can judge the repository is one line on
 * the error output and a failure, anything else is thrown.
 */
export async function failingInOneLine(command: () => Promise<void>): Promise<void> {
  try {
    await command();
  } catch (error) {
    if (!(error instanceof CheckFault)) {
      throw error;
    }
    console.error(error.message);
    process.exitCode = 1;
  }
}
