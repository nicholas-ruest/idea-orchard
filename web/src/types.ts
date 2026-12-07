export const CONTRACT_VERSION = "idea-orchard.v2" as const;

export interface Idea {
  id: string;
  title: string;
  body: string;
  evidenceKind: "authored" | "observed" | "synthetic" | "inferred";
  sourceIds: string[];
  createdAt: string;
  assumptions: string[];
}

export interface Source {
  id: string;
  label: string;
  category: string;
  url: string;
  observedAt: string;
  renewalCost: number;
  contentHash: string;
}

export interface DecisionRecord {
  sequence: number;
  action: string;
  occurredAt: string;
  commandHash: string;
  commandJson: string;
}

export interface Ancestry {
  parentIdeaId: string;
  childIdeaId: string;
}

export interface RevisionInfo {
  automergeChanges: number;
  decisionRecords: number;
  heads: string[];
}

export interface Project {
  schema: string;
  name: string;
  updatedAt: string;
  ideas: Idea[];
  sources: Source[];
  ancestry: Ancestry[];
  selectedIdeaId: string;
  history: DecisionRecord[];
}

export interface Family {
  id: number;
  label: string;
  ideaIds: string[];
  weightedShare: number;
}

export interface VisualNode {
  id: string;
  label: string;
  nodeType: string;
  family: number | null;
  x: number;
  y: number;
  selected: boolean;
}

export interface VisualEdge {
  from: string;
  to: string;
  edgeType: string;
  highlighted: boolean;
}

export interface Analysis {
  contractVersion: string;
  projectName: string;
  baselineUniqueTitles: number;
  semanticFamilies: number;
  effectiveFamilies: number;
  breadthRatio: number;
  renewalRequired: boolean;
  summary: string;
  families: Family[];
  nodes: VisualNode[];
  edges: VisualEdge[];
  renewalPath: string[];
  renewalTarget: string | null;
  renewalCost: number | null;
  modelMse: number;
  receipt: string;
}

export interface MutationResult {
  project: Project;
  analysis: Analysis;
  snapshot: string;
  revision: RevisionInfo;
}

export type Bundle = MutationResult;
