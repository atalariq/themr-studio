import type { Palette } from '../palette/types';
import { base16Yaml, base24Yaml } from './base16';
import { designMd, promptMd } from './docs';
import { base24Json, shadcnCss, terminalColors, tokensCss } from './targets';

export interface Target {
  id: string;
  label: string;
  filename: (p: Palette) => string;
  language: 'css' | 'yaml' | 'json' | 'md' | 'txt';
  render: (p: Palette, notes?: string) => string;
}

const slug = (s: string) =>
  s
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

export const TARGETS: Target[] = [
  {
    id: 'base16',
    label: 'base16 (YAML)',
    filename: (p) => `${slug(p.name)}-${p.mode}.base16.yaml`,
    language: 'yaml',
    render: (p) => base16Yaml(p),
  },
  {
    id: 'base24',
    label: 'base24 (YAML)',
    filename: (p) => `${slug(p.name)}-${p.mode}.base24.yaml`,
    language: 'yaml',
    render: (p) => base24Yaml(p),
  },
  {
    id: 'base24-json',
    label: 'base24 (JSON)',
    filename: (p) => `${slug(p.name)}-${p.mode}.base24.json`,
    language: 'json',
    render: (p) => base24Json(p),
  },
  {
    id: 'shadcn',
    label: 'shadcn/ui (Tailwind v4)',
    filename: () => `shadcn-theme.css`,
    language: 'css',
    render: (p) => shadcnCss(p),
  },
  {
    id: 'css',
    label: 'CSS custom properties',
    filename: (p) => `${slug(p.name)}-${p.mode}.css`,
    language: 'css',
    render: (p) => tokensCss(p),
  },
  {
    id: 'terminal',
    label: 'Terminal ANSI 16',
    filename: (p) => `${slug(p.name)}-${p.mode}.terminal.conf`,
    language: 'txt',
    render: (p) => terminalColors(p),
  },
  {
    id: 'design',
    label: 'DESIGN.md',
    filename: () => 'DESIGN.md',
    language: 'md',
    render: (p, notes) => designMd(p, notes),
  },
  {
    id: 'prompt',
    label: 'PROMPT.md',
    filename: () => 'PROMPT.md',
    language: 'md',
    render: (p) => promptMd(p),
  },
];

export function renderTarget(id: string, p: Palette, notes?: string): string {
  const t = TARGETS.find((x) => x.id === id);
  if (!t) throw new Error(`unknown target: ${id}`);
  return t.render(p, notes);
}
