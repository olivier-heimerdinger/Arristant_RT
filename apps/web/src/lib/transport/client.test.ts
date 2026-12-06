import { describe, expect, it, vi } from 'vitest';
import { HttpTransportClient, TauriTransportClient } from './client';

describe('TransportClient (Architecture Duale)', () => {
  it('HttpTransportClient appelle GET /health et retourne SystemHealth', async () => {
    const mockHealth = {
      status: 'ok',
      version: '0.1.0',
      runtime: 'webservice (axum)',
      database_engine: 'postgres',
      search_engine: 'meilisearch (podman)',
      storage_backend: 'rustfs (s3)',
      stt_provider: 'whisper (self-hosted)',
      ai_provider: 'ollama (local)'
    };

    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => mockHealth
    }) as unknown as typeof fetch;

    const client = new HttpTransportClient('http://localhost:8080/api/v1', fetchMock);
    const result = await client.getHealth();

    expect(client.mode).toBe('http-rest');
    expect(result.database_engine).toBe('postgres');
    expect(fetchMock).toHaveBeenCalledWith('http://localhost:8080/api/v1/health');
  });

  it('TauriTransportClient appelle la commande IPC create_project', async () => {
    const mockProject = {
      id: '01945000-0000-7000-8000-000000000001',
      key: 'INFRA',
      name: 'Infrastructure',
      description: null,
      color: '#1e87f0',
      created_at: '2026-12-05T10:00:00Z',
      updated_at: '2026-12-05T10:00:00Z',
      deleted_at: null
    };

    const invokeMock = vi.fn().mockResolvedValue(mockProject);
    const client = new TauriTransportClient(invokeMock);
    const created = await client.createProject({ key: 'INFRA', name: 'Infrastructure' });

    expect(client.mode).toBe('tauri-ipc');
    expect(created.key).toBe('INFRA');
    expect(invokeMock).toHaveBeenCalledWith('create_project', {
      input: { key: 'INFRA', name: 'Infrastructure' }
    });
  });
});
