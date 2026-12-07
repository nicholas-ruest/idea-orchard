import "./style.css";
import init, { contract_version, mutate_snapshot, restore_bundle, seed_bundle } from "./wasm/orchard_wasm.js";
import { CONTRACT_VERSION } from "./types";
import type { Analysis, Bundle, Project, VisualNode } from "./types";
import { shorten } from "./presentation";

const STORAGE_KEY = "idea-orchard.snapshot.v1";
const SVG_NS = "http://www.w3.org/2000/svg";
const appNode = document.querySelector<HTMLDivElement>("#app");
if (appNode === null) throw new Error("application root is missing");
const app: HTMLDivElement = appNode;

let bundle: Bundle;

void start();

async function start(): Promise<void> {
  try {
    await init();
    if (contract_version() !== CONTRACT_VERSION) throw new Error("Rust/TypeScript contract drift detected.");
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === null) {
      renderEmpty();
      return;
    }
    bundle = parseBundle(restore_bundle(stored));
    persistAndRender();
  } catch (error: unknown) {
    renderFatal(error);
  }
}

function renderEmpty(): void {
  app.replaceChildren();
  const main = element("main", "empty-state");
  main.id = "main";
  const eyebrow = element("p", "eyebrow");
  eyebrow.textContent = "No orchard yet";
  const heading = document.createElement("h1");
  heading.textContent = "Start with a guided Harbor Market workshop.";
  const text = document.createElement("p");
  text.textContent = "Your browser has no saved project. Explore the seeded sample locally, then replace it with your own evidence roots and ideas.";
  const action = actionButton("Start seeded sample", resetSeed);
  action.className = "primary-button";
  main.append(eyebrow, heading, text, action);
  app.append(main);
}

function parseBundle(value: string): Bundle {
  return JSON.parse(value) as Bundle;
}

function persistAndRender(): void {
  localStorage.setItem(STORAGE_KEY, bundle.snapshot);
  render();
}

function render(): void {
  app.replaceChildren();
  const shell = element("main", "shell");
  shell.id = "main";
  shell.append(header(), hero(), metricStrip(bundle.analysis));

  const workspace = element("section", "workspace");
  workspace.setAttribute("aria-label", "Idea orchard workspace");
  const orchardPanel = element("section", "orchard-panel");
  orchardPanel.append(panelHeading("The canopy", "Semantic families above, evidence roots below"));
  orchardPanel.append(renderOrchard(bundle.analysis));
  const side = element("aside", "side-panel");
  side.append(plantForm(bundle.project), ideaList(bundle.project));
  workspace.append(orchardPanel, side);
  shell.append(workspace, renewalCard(bundle), provenance(bundle), footer());
  app.append(shell);
}

function header(): HTMLElement {
  const headerNode = element("header", "topbar");
  const brand = element("a", "brand");
  brand.setAttribute("href", "#main");
  brand.textContent = "Idea Orchard";
  const actions = element("div", "top-actions");
  actions.append(actionButton("Export", exportSnapshot), importLabel(), actionButton("Start fresh", resetSeed));
  headerNode.append(brand, actions);
  return headerNode;
}

function hero(): HTMLElement {
  const section = element("section", "hero");
  const copy = element("div", "hero-copy");
  const eyebrow = element("p", "eyebrow");
  eyebrow.textContent = "Grow options, not echoes";
  const title = document.createElement("h1");
  title.textContent = "See when five ideas are really one idea wearing new leaves.";
  const body = document.createElement("p");
  body.textContent = bundle.analysis.summary;
  copy.append(eyebrow, title, body);
  const badge = element("div", bundle.analysis.renewalRequired ? "health-badge warning" : "health-badge healthy");
  badge.tabIndex = -1;
  badge.textContent = bundle.analysis.renewalRequired ? "Breadth needs renewal" : "Canopy is varied";
  section.append(copy, badge);
  return section;
}

function metricStrip(analysis: Analysis): HTMLElement {
  const strip = element("section", "metrics");
  strip.setAttribute("aria-label", "Canopy measures");
  strip.append(
    metric(analysis.baselineUniqueTitles.toString(), "visible titles"),
    metric(analysis.effectiveFamilies.toFixed(1), "effective families"),
    metric(`${Math.round(analysis.breadthRatio * 100)}%`, "breadth retained"),
  );
  return strip;
}

function metric(value: string, label: string): HTMLElement {
  const node = element("div", "metric");
  const strong = document.createElement("strong");
  strong.textContent = value;
  const span = document.createElement("span");
  span.textContent = label;
  node.append(strong, span);
  return node;
}

function panelHeading(title: string, description: string): HTMLElement {
  const node = element("div", "panel-heading");
  const heading = document.createElement("h2");
  heading.textContent = title;
  const text = document.createElement("p");
  text.textContent = description;
  node.append(heading, text);
  return node;
}

function renderOrchard(analysis: Analysis): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 1000 680");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-labelledby", "orchard-title orchard-desc");
  const title = document.createElementNS(SVG_NS, "title");
  title.id = "orchard-title";
  title.textContent = "Interactive idea canopy and source roots";
  const description = document.createElementNS(SVG_NS, "desc");
  description.id = "orchard-desc";
  description.textContent = "Idea cards are grouped into semantic families above a soil line and connected to evidence sources below it.";
  svg.append(title, description);
  const soil = document.createElementNS(SVG_NS, "path");
  soil.setAttribute("d", "M 30 392 Q 250 372 500 395 T 970 390");
  soil.setAttribute("class", "soil-line");
  svg.append(soil);
  const lookup = new Map(analysis.nodes.map((node) => [node.id, node]));
  for (const edge of analysis.edges) {
    const from = lookup.get(edge.from);
    const to = lookup.get(edge.to);
    if (from === undefined || to === undefined) continue;
    const path = document.createElementNS(SVG_NS, "path");
    path.setAttribute("d", edgePath(from, to));
    path.setAttribute("class", `edge ${edge.edgeType}${edge.highlighted ? " highlighted" : ""}`);
    svg.append(path);
  }
  for (const node of analysis.nodes) svg.append(svgNode(node));
  return svg;
}

function edgePath(from: VisualNode, to: VisualNode): string {
  const x1 = from.x * 10;
  const y1 = from.y * 6.8;
  const x2 = to.x * 10;
  const y2 = to.y * 6.8;
  const bend = (y1 + y2) / 2;
  return `M ${x1} ${y1} C ${x1} ${bend}, ${x2} ${bend}, ${x2} ${y2}`;
}

function svgNode(node: VisualNode): SVGGElement {
  const group = document.createElementNS(SVG_NS, "g");
  group.setAttribute("class", `node ${node.nodeType}${node.selected ? " selected" : ""}`);
  group.setAttribute("transform", `translate(${node.x * 10} ${node.y * 6.8})`);
  group.setAttribute("role", "button");
  group.setAttribute("tabindex", "0");
  group.setAttribute("aria-label", `${node.nodeType}: ${node.label}`);
  group.dataset.nodeId = node.id;
  if (node.nodeType === "idea") {
    const crown = document.createElementNS(SVG_NS, "circle");
    crown.setAttribute("r", node.selected ? "34" : "29");
    crown.setAttribute("class", `family-${node.family ?? 0}`);
    group.append(crown);
    group.addEventListener("click", () => void runCommand({ type: "selectIdea", ideaId: node.id }));
    group.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        void runCommand({ type: "selectIdea", ideaId: node.id });
      }
    });
  } else if (node.nodeType === "source") {
    const root = document.createElementNS(SVG_NS, "rect");
    root.setAttribute("x", "-10");
    root.setAttribute("y", "-10");
    root.setAttribute("width", "20");
    root.setAttribute("height", "20");
    root.setAttribute("rx", "4");
    group.append(root);
  } else {
    const reservoir = document.createElementNS(SVG_NS, "path");
    reservoir.setAttribute("d", "M -18 8 Q 0 -16 18 8 Z");
    group.append(reservoir);
  }
  const label = document.createElementNS(SVG_NS, "text");
  label.setAttribute("y", node.nodeType === "idea" ? "48" : "30");
  label.textContent = shorten(node.label, 24);
  group.append(label);
  return group;
}

function plantForm(project: Project): HTMLElement {
  const section = element("section", "plant-card");
  section.append(panelHeading("Plant an idea", "Pair it with a root; Rust will recalculate the canopy"));
  const form = document.createElement("form");
  const title = input("Idea title", "title", 96);
  const body = textarea("What makes it different?", "body", 800);
  const source = document.createElement("select");
  source.name = "source";
  source.id = "source";
  for (const item of project.sources) {
    const option = document.createElement("option");
    option.value = item.id;
    option.textContent = `${item.label} · ${item.category}`;
    source.append(option);
  }
  const sourceLabel = document.createElement("label");
  sourceLabel.htmlFor = "source";
  sourceLabel.textContent = "Evidence root";
  const submit = document.createElement("button");
  submit.type = "submit";
  submit.className = "primary-button";
  submit.textContent = "Plant and recalculate";
  form.append(title.label, title.control, body.label, body.control, sourceLabel, source, submit);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const titleValue = title.control.value.trim();
    const bodyValue = body.control.value.trim();
    if (titleValue.length === 0 || bodyValue.length === 0) return;
    void runCommand({
      type: "plantIdea",
      title: titleValue,
      body: bodyValue,
      sourceIds: [source.value],
      createdAt: new Date().toISOString(),
    });
  });
  section.append(form);
  return section;
}

function ideaList(project: Project): HTMLElement {
  const section = element("section", "idea-list");
  const heading = document.createElement("h2");
  heading.textContent = "Planted ideas";
  section.append(heading);
  for (const idea of project.ideas) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = idea.id === project.selectedIdeaId ? "idea-chip selected" : "idea-chip";
    const title = document.createElement("strong");
    title.textContent = idea.title;
    const roots = document.createElement("span");
    roots.textContent = `${idea.sourceIds.length} root${idea.sourceIds.length === 1 ? "" : "s"}`;
    button.append(title, roots);
    button.addEventListener("click", () => void runCommand({ type: "selectIdea", ideaId: idea.id }));
    section.append(button);
  }
  return section;
}

function renewalCard(value: Bundle): HTMLElement {
  const section = element("section", "renewal-card");
  const copy = element("div", "renewal-copy");
  const eyebrow = element("p", "eyebrow");
  eyebrow.textContent = "Lowest-cost renewal route";
  const heading = document.createElement("h2");
  const target = value.project.sources.find((source) => source.id === value.analysis.renewalTarget);
  heading.textContent = target === undefined ? "Add a new source reservoir" : `Reach beyond the current roots via ${target.label}`;
  const text = document.createElement("p");
  text.textContent = `BMSSP crosses typed reservoirs and source nodes at a total authored cost of ${value.analysis.renewalCost ?? "—"}. It is a creative prompt, not proof of novelty or market demand.`;
  const useRoute = actionButton("Use this route", () => useRenewalRoute(value));
  useRoute.className = "primary-button route-action";
  copy.append(eyebrow, heading, text, useRoute);
  const route = element("ol", "route");
  for (const id of value.analysis.renewalPath) {
    const item = document.createElement("li");
    item.textContent = value.project.sources.find((source) => source.id === id)?.label ?? id.replace("category:", "");
    route.append(item);
  }
  section.append(copy, route);
  return section;
}

function provenance(value: Bundle): HTMLElement {
  const section = element("section", "provenance");
  const heading = document.createElement("h2");
  heading.textContent = "Local receipt";
  const text = document.createElement("p");
  text.textContent = `This BLAKE3 identity binds the accepted project and its measured canopy. Automerge retains ${value.revision.automergeChanges} changes across ${value.revision.decisionRecords} decisions. Nothing leaves this browser.`;
  const code = document.createElement("code");
  code.textContent = value.analysis.receipt;
  const sourceHashes = document.createElement("details");
  const sourceSummary = document.createElement("summary");
  sourceSummary.textContent = "Source content hashes";
  sourceHashes.append(sourceSummary);
  for (const source of value.project.sources) {
    const item = document.createElement("p");
    item.textContent = `${source.label}: ${source.contentHash}`;
    sourceHashes.append(item);
  }
  const history = document.createElement("ol");
  history.className = "history";
  history.setAttribute("aria-label", "Decision history");
  for (const record of value.project.history) {
    const item = document.createElement("li");
    item.textContent = `${record.sequence}. ${record.action} · ${record.commandHash.slice(0, 12)}`;
    history.append(item);
  }
  section.append(heading, text, code, sourceHashes, history);
  return section;
}

function footer(): HTMLElement {
  const node = document.createElement("footer");
  node.textContent = "Idea Orchard · Rust/WASM · MIT · local-first";
  return node;
}

async function runCommand(command: object): Promise<void> {
  const focusedNodeId = document.activeElement instanceof SVGElement ? document.activeElement.dataset.nodeId : undefined;
  try {
    bundle = parseBundle(mutate_snapshot(bundle.snapshot, JSON.stringify(command)));
    persistAndRender();
    const restoredFocus = focusedNodeId === undefined
      ? document.querySelector<HTMLElement>(".health-badge")
      : document.querySelector<HTMLElement>(`[data-node-id="${CSS.escape(focusedNodeId)}"]`);
    restoredFocus?.focus();
  } catch (error: unknown) {
    showError(error);
  }
}

function useRenewalRoute(value: Bundle): void {
  const target = value.analysis.renewalTarget;
  if (target === null) return;
  const select = document.querySelector<HTMLSelectElement>("#source");
  const title = document.querySelector<HTMLInputElement>("#title");
  if (select !== null) select.value = target;
  title?.focus();
}

function resetSeed(): void {
  bundle = parseBundle(seed_bundle());
  persistAndRender();
}

function exportSnapshot(): void {
  const blob = new Blob([bundle.snapshot], { type: "application/vnd.idea-orchard.snapshot" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = "idea-orchard.orchard";
  anchor.click();
  URL.revokeObjectURL(url);
}

function importLabel(): HTMLLabelElement {
  const label = document.createElement("label");
  label.className = "secondary-button import-label";
  label.textContent = "Import";
  const inputNode = document.createElement("input");
  inputNode.type = "file";
  inputNode.accept = ".orchard,application/vnd.idea-orchard.snapshot";
  inputNode.addEventListener("change", () => void importSnapshot(inputNode));
  label.append(inputNode);
  return label;
}

async function importSnapshot(inputNode: HTMLInputElement): Promise<void> {
  const file = inputNode.files?.[0];
  if (file === undefined) return;
  if (file.size > 1_048_576) {
    showError(new Error("Import is larger than 1 MiB."));
    return;
  }
  try {
    bundle = parseBundle(restore_bundle(await file.text()));
    persistAndRender();
  } catch (error: unknown) {
    showError(error);
  }
}

function renderFatal(error: unknown): void {
  app.replaceChildren();
  const main = element("main", "fatal");
  const heading = document.createElement("h1");
  heading.textContent = "The Rust canopy engine could not start.";
  const detail = document.createElement("p");
  detail.textContent = message(error);
  const retry = actionButton("Retry", () => location.reload());
  main.append(heading, detail, retry);
  app.append(main);
}

function showError(error: unknown): void {
  document.querySelector(".error-banner")?.remove();
  const banner = element("div", "error-banner");
  banner.setAttribute("role", "alert");
  banner.textContent = message(error);
  app.prepend(banner);
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : "An unknown error occurred.";
}

function actionButton(label: string, action: () => void): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "secondary-button";
  button.textContent = label;
  button.addEventListener("click", action);
  return button;
}

function input(labelText: string, name: string, maxLength: number): { label: HTMLLabelElement; control: HTMLInputElement } {
  const label = document.createElement("label");
  label.htmlFor = name;
  label.textContent = labelText;
  const control = document.createElement("input");
  control.id = name;
  control.name = name;
  control.maxLength = maxLength;
  control.required = true;
  return { label, control };
}

function textarea(labelText: string, name: string, maxLength: number): { label: HTMLLabelElement; control: HTMLTextAreaElement } {
  const label = document.createElement("label");
  label.htmlFor = name;
  label.textContent = labelText;
  const control = document.createElement("textarea");
  control.id = name;
  control.name = name;
  control.maxLength = maxLength;
  control.required = true;
  control.rows = 4;
  return { label, control };
}

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = className;
  return node;
}
