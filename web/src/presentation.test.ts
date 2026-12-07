import { describe, expect, it } from "vitest";

import { shorten } from "./presentation";

describe("shorten", () => {
  it("preserves labels inside the SVG bound", () => {
    expect(shorten("Chef radio", 24)).toBe("Chef radio");
  });

  it("marks a clipped label", () => {
    expect(shorten("A deliberately long orchard branch", 12)).toBe("A deliberat…");
  });
});
