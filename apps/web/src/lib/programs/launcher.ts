import { isTauriEnvironment } from '$lib/transport/client';

export const ALLOWED_PROGRAM_SCHEMES = [
  'vscode:',
  'cursor:',
  'zed:',
  'jetbrains:',
  'obsidian:',
  'ssh:',
  'rdp:',
  'vnc:',
  'slack:',
  'msteams:',
  'figma:',
  'iterm2:',
  'terminal:',
  'mailto:',
  'tel:',
  'file:',
  'https:',
  'http:'
] as const;

export interface ProgramPreset {
  id: string;
  label: string;
  prefix: string;
  placeholder: string;
}

export const PROGRAM_PRESETS: ProgramPreset[] = [
  { id: 'vscode', label: 'VS Code', prefix: 'vscode://file/', placeholder: 'vscode://file/Users/moi/projet' },
  { id: 'ssh', label: 'SSH Terminal', prefix: 'ssh://', placeholder: 'ssh://admin@192.168.1.10' },
  { id: 'rdp', label: 'Bureau à distance (RDP)', prefix: 'rdp://full%20address=s:', placeholder: 'rdp://full%20address=s:serveur.local' },
  { id: 'obsidian', label: 'Obsidian', prefix: 'obsidian://open?vault=', placeholder: 'obsidian://open?vault=MonCoffre' },
  { id: 'slack', label: 'Slack', prefix: 'slack://open', placeholder: 'slack://channel?team=T123&id=C456' },
  { id: 'teams', label: 'Microsoft Teams', prefix: 'msteams://', placeholder: 'msteams://l/chat/0/0' },
  { id: 'figma', label: 'Figma', prefix: 'figma://', placeholder: 'figma://file/abc123' },
  { id: 'mailto', label: 'Client Mail', prefix: 'mailto:', placeholder: 'mailto:equipe@domaine.fr' },
  { id: 'local', label: 'Application / Fichier local', prefix: 'file:///', placeholder: 'file:///Applications/Docker.app' }
];

export function isAllowedProgramTarget(target: string): boolean {
  const trimmed = target.trim();
  if (!trimmed || /\s/.test(trimmed)) return false;
  const lower = trimmed.toLowerCase();
  return ALLOWED_PROGRAM_SCHEMES.some((scheme) => lower.startsWith(scheme));
}

export function buildProgramMarkdown(label: string, target: string): string {
  const cleanTarget = target.trim();
  if (!isAllowedProgramTarget(cleanTarget)) {
    throw new Error('Schéma de programme non autorisé (ex: vscode://, ssh://, rdp://, file:///).');
  }
  const cleanLabel = (label.trim() || cleanTarget).replace(/[\[\]]/g, '');
  return `[🚀 ${cleanLabel}](${cleanTarget})`;
}

/**
 * Ouvre un programme ou un lien d'application :
 * - En mode Desktop Tauri 2 : appel natif `invoke('launch_program', { target })`
 * - En mode Web : déclenchement du gestionnaire de protocole OS du navigateur
 */
export async function launchProgram(target: string): Promise<void> {
  const trimmed = target.trim();
  if (!isAllowedProgramTarget(trimmed)) {
    throw new Error('Schéma de programme non autorisé.');
  }

  if (isTauriEnvironment()) {
    const tauriWindow = window as Window & {
      __TAURI_INTERNALS__?: {
        invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
    };
    await tauriWindow.__TAURI_INTERNALS__?.invoke('launch_program', { target: trimmed });
    return;
  }

  const a = document.createElement('a');
  a.href = trimmed;
  if (/^https?:\/\//i.test(trimmed)) {
    a.target = '_blank';
    a.rel = 'noopener noreferrer';
  }
  a.click();
}
