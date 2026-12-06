<script lang="ts">
  import { onMount } from 'svelte';
  import {
    applyColorScheme,
    getSavedColorScheme,
    type ColorSchemePreference
  } from '$lib/theme';

  let scheme = $state<ColorSchemePreference>('system');

  onMount(() => {
    scheme = getSavedColorScheme();
  });

  function selectScheme(next: ColorSchemePreference) {
    scheme = next;
    applyColorScheme(next);
  }
</script>

<section style="display: flex; flex-direction: column; gap: 1.5rem; max-width: 820px;">
  <header>
    <h1 style="margin: 0; font-size: 1.6rem;">Paramètres & Moteurs</h1>
    <p style="margin: 0.25rem 0 0; color: var(--rt-muted);">
      Apparence et configuration des adaptateurs de l'architecture duale.
    </p>
  </header>

  <div class="rt-card">
    <h2 style="margin-top: 0; font-size: 1.1rem;">Thème d'affichage</h2>
    <p style="color: var(--rt-muted); font-size: 0.9rem;">
      Par défaut, l'interface suit automatiquement la préférence de votre système.
    </p>
    <div role="radiogroup" aria-label="Choix du thème" style="display: flex; gap: 0.75rem;">
      {#each [
        { id: 'system', label: 'Système (auto)' },
        { id: 'light', label: 'Clair' },
        { id: 'dark', label: 'Sombre' }
      ] as opt}
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-primary={scheme === opt.id}
          class:uk-button-default={scheme !== opt.id}
          aria-pressed={scheme === opt.id}
          onclick={() => selectScheme(opt.id as ColorSchemePreference)}
        >
          {opt.label}
        </button>
      {/each}
    </div>
  </div>

  <div class="rt-card">
    <h2 style="margin-top: 0; font-size: 1.1rem;">Moteurs configurables (Sprints 4 & 6)</h2>
    <ul class="uk-list uk-list-divider" style="margin-bottom: 0;">
      <li><strong>Recherche Full-Text :</strong> Tantivy (Desktop embarqué) / Meilisearch (Podman)</li>
      <li><strong>Dictée Vocale (STT) :</strong> Whisper (auto-hébergé) / Sherpa-ONNX ou Vosk (auto-hébergé)</li>
      <li><strong>Assistant IA :</strong> Ollama (local) / OpenAI / Anthropic</li>
    </ul>
  </div>
</section>
