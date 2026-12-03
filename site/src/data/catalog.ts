import {
  guides as rawGuides,
  loadCatalog as loadRaw,
  rulesForAdapter as rulesRaw,
} from "../../scripts/catalog.mjs";

export interface Rule {
  id: string;
  description: string;
  action: "audit" | "block";
  agents: string[] | null;
  events: string[] | null;
  tool_pattern: string | null;
  path_pattern: string | null;
  content_pattern: string | null;
  pack: string;
  packTitle: string;
  sourcePath: string;
}

export interface Pack {
  slug: string;
  title: string;
  category: string;
  description: string;
  number: string;
  yaml: string;
  rules: Rule[];
  ids: string[];
  count: number;
}

export interface AdapterEvent {
  name: string;
  phase: string;
  enforceable: boolean;
}

export interface Adapter {
  id: string;
  name: string;
  summary: string;
  events: AdapterEvent[];
  enforceable: string[];
}

export interface TelemetrySource {
  id: string;
  name: string;
  scope: string;
  ingest: string;
  modes: string[];
  enforcement: "observe_only";
}

export interface Guide {
  slug: string;
  title: string;
  description: string;
}

export interface Catalog {
  packs: Pack[];
  rules: Rule[];
  adapters: Adapter[];
  telemetrySources: TelemetrySource[];
  guides: Guide[];
}

export function loadCatalog(): Catalog {
  return loadRaw() as Catalog;
}

export function rulesForAdapter(adapterId: string, rules: Rule[]): Rule[] {
  return rulesRaw(adapterId, rules) as Rule[];
}

export const guides = rawGuides as Guide[];
