import { describe, expect, it } from 'vitest';
import { flattenFolderTree, wouldCreateFolderCycle } from './store';
import type { Folder } from '$lib/transport/client';

function mkFolder(id: string, name: string, parent_folder_id: string | null = null): Folder {
  const now = '2026-12-07T10:00:00Z';
  return {
    id,
    workspace_id: '00000000-0000-0000-0000-000000000001',
    parent_folder_id,
    name,
    color: '#805ad5',
    position: 0,
    created_at: now,
    updated_at: now,
    deleted_at: null
  };
}

describe('folders hierarchy helpers', () => {
  it('détecte les cycles directs et imbriqués', () => {
    const folders = [
      mkFolder('a', 'Infra'),
      mkFolder('b', 'Podman', 'a'),
      mkFolder('c', 'Traefik', 'b')
    ];

    expect(wouldCreateFolderCycle(folders, 'a', 'a')).toBe(true);
    expect(wouldCreateFolderCycle(folders, 'a', 'b')).toBe(true);
    expect(wouldCreateFolderCycle(folders, 'a', 'c')).toBe(true);
    expect(wouldCreateFolderCycle(folders, 'c', null)).toBe(false);
    expect(wouldCreateFolderCycle(folders, 'c', 'a')).toBe(false);
  });

  it('aplatit arborescence avec profondeur et chemin complet', () => {
    const folders = [
      mkFolder('b', 'Podman', 'a'),
      mkFolder('a', 'Infra', null),
      mkFolder('d', 'Sécurité', null),
      mkFolder('c', 'Traefik', 'b')
    ];

    const flat = flattenFolderTree(folders);
    expect(flat.map((n) => [n.folder.id, n.depth, n.pathLabel])).toEqual([
      ['a', 0, 'Infra'],
      ['b', 1, 'Infra / Podman'],
      ['c', 2, 'Infra / Podman / Traefik'],
      ['d', 0, 'Sécurité']
    ]);
  });
});
