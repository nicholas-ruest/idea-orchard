import { expect, test } from "@playwright/test";

const browserProblems = new WeakMap<object, string[]>();

test.beforeEach(async ({ page }, testInfo) => {
  const problems: string[] = [];
  browserProblems.set(page, problems);
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") {
      problems.push(`console.${message.type()}: ${message.text()}`);
    }
  });
  page.on("pageerror", (error) => problems.push(`pageerror: ${error.message}`));
  if (testInfo.title.includes("loading state")) {
    await page.route("**/*.wasm", async (route) => {
      await new Promise((resolve) => setTimeout(resolve, 500));
      await route.continue();
    });
  }
  await page.goto("./");
  if (testInfo.title.includes("loading state") || testInfo.title.includes("empty customer state")) return;
  await page.getByRole("button", { name: "Start seeded sample" }).click();
  await page.getByRole("button", { name: "Start fresh" }).click();
});

test.afterEach(async ({ page }) => {
  expect(browserProblems.get(page) ?? []).toEqual([]);
});

test("loading state is explicit and busy", async ({ page }) => {
  const loading = page.locator(".loading-shell");
  await expect(loading).toHaveAttribute("aria-busy", "true");
  await expect(loading).toContainText("Loading the Rust canopy engine");
  await expect(page.getByRole("heading", { name: /guided Harbor Market workshop/i })).toBeVisible();
});

test("empty customer state offers an accessible seeded start", async ({ page }) => {
  await expect(page.getByText("No orchard yet")).toBeVisible();
  const start = page.getByRole("button", { name: "Start seeded sample" });
  await expect(start).toBeVisible();
  await start.focus();
  await expect(start).toBeFocused();
  await start.press("Enter");
  await expect(page.getByRole("heading", { name: /five ideas are really one/i })).toBeVisible();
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

test("oversized import is rejected before replacing accepted state", async ({ page }) => {
  const before = await page.evaluate(() => localStorage.getItem("idea-orchard.snapshot.v1"));
  await page.locator('input[type="file"]').setInputFiles({
    name: "oversized.orchard",
    mimeType: "application/vnd.idea-orchard.snapshot",
    buffer: Buffer.alloc(1_048_577, 0x61),
  });
  await expect(page.getByRole("alert")).toHaveText("Import is larger than 1 MiB.");
  const after = await page.evaluate(() => localStorage.getItem("idea-orchard.snapshot.v1"));
  expect(after).toBe(before);
  await expect(page.getByRole("heading", { name: /five ideas are really one/i })).toBeVisible();
  await expect(page.locator(".idea-list .idea-chip")).toHaveCount(5);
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

test("keyboard selection restores focus and exposes semantic landmarks", async ({ page }) => {
  await expect(page.getByRole("main")).toBeVisible();
  await expect(page.getByRole("region", { name: "Idea orchard workspace" })).toBeVisible();
  const node = page.locator("g.node.idea").first();
  const id = await node.getAttribute("data-node-id");
  await node.focus();
  await node.press("Enter");
  await expect(page.locator(`[data-node-id="${id}"]`)).toBeFocused();
  await expect(page.getByRole("img", { name: /interactive idea canopy/i })).toBeVisible();
});

test("renewal route interaction selects its target root", async ({ page }) => {
  await page.getByRole("button", { name: "Use this route" }).click();
  await expect(page.getByLabel("Idea title")).toBeFocused();
  const target = await page.getByLabel("Evidence root").inputValue();
  expect(target).not.toBe("source-interviews");
  await expect(page.locator(".route li")).toHaveCount(4);
});

test("contrast, reduced motion, and mobile orchard overflow remain usable", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const transition = await page.locator(".primary-button").first().evaluate((node) => getComputedStyle(node).transitionDuration);
  expect(["0s", "0.00001s", "1e-05s"]).toContain(transition);
  const contrast = await page.locator(".primary-button").first().evaluate((node) => {
    const parse = (value: string): number[] => value.match(/\d+/g)?.slice(0, 3).map(Number) ?? [];
    const luminance = (rgb: number[]): number => {
      const channels = rgb.map((value) => { const normalized = value / 255; return normalized <= 0.03928 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4; });
      return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
    };
    const style = getComputedStyle(node); const foreground = luminance(parse(style.color)); const background = luminance(parse(style.backgroundColor));
    return (Math.max(foreground, background) + 0.05) / (Math.min(foreground, background) + 0.05);
  });
  expect(contrast).toBeGreaterThanOrEqual(4.5);
  const viewport = page.viewportSize();
  if (viewport !== null && viewport.width <= 560) {
    const panel = page.locator(".orchard-panel");
    expect(await panel.evaluate((node) => node.scrollWidth > node.clientWidth)).toBe(true);
    await panel.evaluate((node) => { node.scrollLeft = 200; });
    expect(await panel.evaluate((node) => node.scrollLeft)).toBeGreaterThan(0);
  }
});
