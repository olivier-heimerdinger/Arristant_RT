<script lang="ts">
  import { onMount } from 'svelte';
  import HybridEditor from '$lib/components/HybridEditor.svelte';
  import { buildFallbackDraft } from '$lib/ai/drafts';
  import { NotesRepositoryFacade } from '$lib/notes/store';
  import { TicketsRepositoryFacade } from '$lib/tickets/store';
  import {
    createTransportClient,
    type AiGeneratedDraft,
    type AiGenerationMode,
    type Project
  } from '$lib/transport/client';

  const transport = createTransportClient();
  const ticketStore = new TicketsRepositoryFacade();
  const noteStore = new NotesRepositoryFacade();

  let rawText = $state('');
  let projects = $state<Project[]>([]);
  let targetProjectId = $state<string>('');

  // Dictée navigateur (Web Speech API)
  let listeningBrowser = $state(false);
  let speechRecognition: unknown = null;

  // Enregistrement audio pour Whisper / Vosk auto-hébergé
  let recordingServer = $state(false);
  let mediaRecorder: MediaRecorder | null = null;
  let audioChunks: Blob[] = [];

  // Brouillon IA
  let generating = $state(false);
  let draft = $state<AiGeneratedDraft | null>(null);
  let draftTitle = $state('');
  let draftContent = $state('');
  let infoBanner = $state<string | null>(null);

  function startBrowserDictation() {
    const win = window as unknown as {
      SpeechRecognition?: new () => Record<string, unknown>;
      webkitSpeechRecognition?: new () => Record<string, unknown>;
    };
    const SpeechRec = win.SpeechRecognition ?? win.webkitSpeechRecognition;
    if (!SpeechRec) {
      infoBanner =
        'La dictée temps réel navigateur (Web Speech API) n’est pas supportée ici. Utilisez l’enregistrement Whisper / Vosk auto-hébergé.';
      return;
    }

    if (listeningBrowser && speechRecognition) {
      (speechRecognition as { stop: () => void }).stop();
      listeningBrowser = false;
      return;
    }

    const rec = new SpeechRec() as {
      lang: string;
      continuous: boolean;
      interimResults: boolean;
      onresult: (event: { results: ArrayLike<{ 0: { transcript: string }; isFinal: boolean }> }) => void;
      onerror: () => void;
      onend: () => void;
      start: () => void;
      stop: () => void;
    };
    rec.lang = 'fr-FR';
    rec.continuous = true;
    rec.interimResults = false;
    rec.onresult = (event) => {
      for (let i = 0; i < event.results.length; i++) {
        if (event.results[i].isFinal) {
          const spoken = event.results[i][0].transcript.trim();
          if (spoken) {
            rawText = rawText ? `${rawText}\n${spoken}` : spoken;
          }
        }
      }
    };
    rec.onerror = () => {
      listeningBrowser = false;
    };
    rec.onend = () => {
      listeningBrowser = false;
    };
    speechRecognition = rec;
    listeningBrowser = true;
    infoBanner = 'Dictée vocale en cours (fr-FR)… Parlez puis cliquez à nouveau pour arrêter.';
    rec.start();
  }

  async function toggleServerRecording() {
    if (recordingServer && mediaRecorder) {
      mediaRecorder.stop();
      recordingServer = false;
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      audioChunks = [];
      mediaRecorder = new MediaRecorder(stream);
      mediaRecorder.ondataavailable = (e) => {
        if (e.data.size > 0) audioChunks.push(e.data);
      };
      mediaRecorder.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop());
        const blob = new Blob(audioChunks, { type: 'audio/webm' });
        const buffer = await blob.arrayBuffer();
        const bytes = new Uint8Array(buffer);
        let binary = '';
        for (let i = 0; i < bytes.byteLength; i++) {
          binary += String.fromCharCode(bytes[i]);
        }
        const b64 = btoa(binary);
        infoBanner = 'Envoi de l’audio vers Whisper / Vosk auto-hébergé…';
        try {
          const res = await transport.sttTranscribe(b64, 'fr');
          rawText = rawText ? `${rawText}\n${res.text}` : res.text;
          infoBanner = `Transcrit via ${res.provider} en ${res.duration_ms} ms.`;
        } catch (err) {
          infoBanner = `Serveur STT auto-hébergé injoignable (${err instanceof Error ? err.message : 'erreur'}). Démarrez le profil Podman --profile stt (Whisper) ou --profile stt-alt (Vosk).`;
        }
      };
      mediaRecorder.start();
      recordingServer = true;
      infoBanner = 'Enregistrement audio en cours pour Whisper / Vosk… Cliquez à nouveau pour transcrire.';
    } catch {
      infoBanner = 'Accès au microphone refusé ou indisponible.';
    }
  }

  async function runGeneration(mode: AiGenerationMode) {
    if (!rawText.trim()) {
      infoBanner = 'Saisissez ou dictez d’abord vos notes brutes.';
      return;
    }
    generating = true;
    infoBanner = null;
    try {
      const res = await transport.aiGenerate(mode, rawText);
      draft = res;
      draftTitle = res.suggested_title;
      draftContent = res.content_md;
      infoBanner = `Brouillon généré via ${res.provider} (${res.model}). Vérifiez et ajustez avant publication.`;
    } catch {
      const fallback = buildFallbackDraft(mode, rawText);
      draft = fallback;
      draftTitle = fallback.suggested_title;
      draftContent = fallback.content_md;
      infoBanner =
        'Fournisseur IA (Ollama / API) non démarré : brouillon structuré généré localement pour validation.';
    } finally {
      generating = false;
    }
  }

  async function publishToKanban() {
    if (!targetProjectId || !draftTitle.trim()) return;
    const created = await ticketStore.createTicket({
      project_id: targetProjectId,
      title: draftTitle.trim(),
      description_md: draftContent,
      ticket_type: 'task',
      priority: 'medium'
    });
    infoBanner = `Ticket ${created.code} créé dans le Kanban !`;
  }

  async function publishToDocs() {
    const books = await noteStore.listNotebooks();
    let docBook = books.find((b) => b.is_documentation);
    if (!docBook) {
      docBook = await noteStore.createNotebook({
        title: 'Base Documentaire Technique',
        color: '#805ad5',
        is_documentation: true
      });
    }
    let secs = await noteStore.listSections(docBook.id);
    if (secs.length === 0) {
      secs = [
        await noteStore.createSection({
          notebook_id: docBook.id,
          title: 'Procédures IA',
          color: '#805ad5'
        })
      ];
    }
    await noteStore.createPage({
      section_id: secs[0].id,
      title: draftTitle.trim() || 'Documentation générée',
      content_md: draftContent,
      kind: 'doc'
    });
    infoBanner = 'Page publiée dans Documentation (/docs) !';
  }

  async function publishToNotes() {
    let books = await noteStore.listNotebooks();
    if (books.length === 0) {
      books = [await noteStore.createNotebook({ title: 'Pilotage Technique', is_documentation: false })];
    }
    let secs = await noteStore.listSections(books[0].id);
    if (secs.length === 0) {
      secs = [await noteStore.createSection({ notebook_id: books[0].id, title: 'Dictées & Notes' })];
    }
    await noteStore.createPage({
      section_id: secs[0].id,
      title: draftTitle.trim() || 'Note générée',
      content_md: draftContent,
      kind: 'note'
    });
    infoBanner = 'Page enregistrée dans Notes (/notes) !';
  }

  onMount(async () => {
    projects = await ticketStore.listProjects();
    if (projects.length > 0) targetProjectId = projects[0].id;
  });
</script>

<section style="display: flex; flex-direction: column; gap: 1.25rem; max-width: 1120px;">
  <header>
    <h1 style="margin: 0; font-size: 1.5rem;">Dictée Vocale & Assistant IA</h1>
    <p style="margin: 0.25rem 0 0; color: var(--rt-muted);">
      Dictez ou collez vos notes brutes, générez un ticket ou une documentation via Ollama / OpenAI / Anthropic, puis validez avant publication.
    </p>
  </header>

  {#if infoBanner}
    <div class="uk-alert-warning" style="padding: 0.75rem 1rem; border-radius: 8px;" role="status">
      {infoBanner}
    </div>
  {/if}

  <!-- Étape 1 : Capture vocale & saisie brute -->
  <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.75rem;">
    <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;">
      <h2 style="margin: 0; font-size: 1.05rem;">1. Dictée Vocale ou Notes Brutes</h2>
      <div style="margin-left: auto; display: flex; flex-wrap: wrap; gap: 0.45rem;">
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-danger={listeningBrowser}
          class:uk-button-default={!listeningBrowser}
          onclick={startBrowserDictation}
        >
          {listeningBrowser ? '⏹ Arrêter dictée live' : '🎙️ Dicter (Navigateur fr-FR)'}
        </button>
        <button
          type="button"
          class="uk-button uk-button-small"
          class:uk-button-danger={recordingServer}
          class:uk-button-default={!recordingServer}
          onclick={toggleServerRecording}
        >
          {recordingServer ? '⏹ Stop & Transcrire' : '🔴 Audio → Whisper / Vosk'}
        </button>
      </div>
    </div>

    <textarea
      class="uk-textarea"
      rows="6"
      placeholder="Dictez à la voix ou collez vos notes de réunion, observations techniques, logs d'incident…"
      bind:value={rawText}
    ></textarea>

    <div style="display: flex; flex-wrap: wrap; gap: 0.5rem;">
      <button
        type="button"
        class="uk-button uk-button-primary uk-button-small"
        disabled={generating}
        onclick={() => runGeneration('ticket')}
      >
        Générer un Ticket structuré
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={generating}
        onclick={() => runGeneration('doc')}
      >
        Rédiger une Documentation / Tuto
      </button>
      <button
        type="button"
        class="uk-button uk-button-default uk-button-small"
        disabled={generating}
        onclick={() => runGeneration('summary')}
      >
        Résumer & Extraire les Actions
      </button>
    </div>
  </div>

  <!-- Étape 2 : Prévisualisation & Validation Humaine -->
  {#if draft}
    <div class="rt-card" style="display: flex; flex-direction: column; gap: 0.85rem;">
      <div style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.5rem;">
        <h2 style="margin: 0; font-size: 1.05rem;">2. Prévisualisation & Validation Humaine</h2>
        <span class="rt-badge-soon">{draft.provider} · {draft.model}</span>
      </div>

      <input
        class="uk-input"
        type="text"
        bind:value={draftTitle}
        aria-label="Titre du brouillon généré"
        style="font-weight: 700;"
      />

      <HybridEditor value={draftContent} onchange={(next) => (draftContent = next)} />

      <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; justify-content: flex-end;">
        {#if projects.length > 0}
          <select class="uk-select uk-form-small" style="width: auto;" bind:value={targetProjectId}>
            {#each projects as p (p.id)}
              <option value={p.id}>{p.key} — {p.name}</option>
            {/each}
          </select>
          <button type="button" class="uk-button uk-button-primary uk-button-small" onclick={publishToKanban}>
            → Créer Ticket Kanban
          </button>
        {/if}
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={publishToDocs}>
          → Publier dans Documentation
        </button>
        <button type="button" class="uk-button uk-button-default uk-button-small" onclick={publishToNotes}>
          → Enregistrer en Note
        </button>
      </div>
    </div>
  {/if}
</section>
