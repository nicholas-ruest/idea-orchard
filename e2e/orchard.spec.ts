import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("./");
  await page.getByRole("button", { name: "Start fresh" }).click();
});

test("happy path plants an independently rooted idea", async ({ page }) => {
  await expect(page.getByRole("heading", { name: /five ideas are really one/i })).toBeVisible();
  await page.getByLabel("Idea title").fill("Night market story radio");
  await page.getByLabel("What makes it different?").fill("Invite cooks to narrate one ingredient live while visitors tune pocket radios.");
  await page.getByLabel("Evidence root").selectOption("source-chef");
  await page.getByRole("button", { name: "Plant and recalculate" }).click();
  await expect(page.locator(".idea-list").getByRole("button", { name: /Night market story radio/ })).toBeVisible();
  await expect(page.getByText(/effective option families|effective families/i).first()).toBeVisible();
});

test("adversarial import preserves the last accepted snapshot", async ({ page }) => {
  const before = await page.evaluate(() => localStorage.getItem("idea-orchard.snapshot.v1"));
  await page.locator('input[type="file"]').setInputFiles({
    name: "corrupt.orchard",
    mimeType: "application/vnd.idea-orchard.snapshot",
    buffer: Buffer.from("not-an-automerge-snapshot"),
  });
  await expect(page.getByRole("alert")).toBeVisible();
  const after = await page.evaluate(() => localStorage.getItem("idea-orchard.snapshot.v1"));
  expect(after).toBe(before);
  await expect(page.getByText("Harbor Market launch").or(page.getByText(/Idea Orchard/)).first()).toBeVisible();
});

test("restart restores the accepted orchard", async ({ page }) => {
  await page.getByLabel("Idea title").fill("Lantern repair table");
  await page.getByLabel("What makes it different?").fill("Repair one weathered harbor lantern with a local maker and preserve its story.");
  await page.getByLabel("Evidence root").selectOption("source-chef");
  await page.getByRole("button", { name: "Plant and recalculate" }).click();
  await expect(page.locator(".idea-list").getByRole("button", { name: /Lantern repair table/ })).toBeVisible();
  await page.reload();
  await expect(page.locator(".idea-list").getByRole("button", { name: /Lantern repair table/ })).toBeVisible();
});
