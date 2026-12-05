import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.3 AC3: minus and plus ask their owner for a step, and the stepper shows the quantity it answers, never one it computed", async ({
  page,
}) => {
  const shown = await openView(page, { component: "stepper", state: "answered" });
  const stepper = shown.getByRole("group", { name: "Quantité de beurre doux" });
  const asked = shown.getByRole("status");

  await expect(stepper).toContainText("600 g");

  await stepper.getByRole("button", { name: "Ajouter 50 g" }).click();
  await expect(asked).toHaveText("up");
  // What the owner answered, written as the core writes it: not 650 g, which a sum would give.
  await expect(stepper).toContainText("0,65 kg");

  await stepper.getByRole("button", { name: "Retirer 50 g" }).click();
  await expect(asked).toHaveText("up down");
  await expect(stepper).toContainText("0,55 kg");
});
