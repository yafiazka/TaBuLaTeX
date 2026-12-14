<script lang="ts">
  import { Check, Plus, StickyNote, X } from 'lucide-svelte';
  import { createFile, readSectionFile, writeSectionFile } from '../backend';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { NoteFile } from '../types';

  interface Props {
    locale: Locale;
    open: boolean;
    notes: NoteFile[];
    requestedNotePath?: string | null;
    onNotesMutated: () => void;
    onClose: () => void;
  }

  let { locale, open, notes, requestedNotePath = null, onNotesMutated, onClose }: Props = $props();

  let selectedNote = $state<NoteFile | null>(null);
  let noteContent = $state('');
  let saveState = $state<'idle' | 'saved'>('idle');
  let creatingNote = $state(false);
  let newNoteName = $state('catatan.md');

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  async function selectNote(note: NoteFile) {
    selectedNote = note;
    saveState = 'idle';
    if (note.is_markdown) {
      noteContent = await readSectionFile(note.absolute_path);
    } else {
      noteContent = '';
    }
  }

  async function handleNoteInput(value: string) {
    noteContent = value;
    if (!selectedNote || !selectedNote.is_markdown) return;
    await writeSectionFile(selectedNote.absolute_path, value);
    saveState = 'saved';
  }

  async function submitCreateNote() {
    const raw = newNoteName.trim();
    if (!raw) return;
    const filename = raw.endsWith('.md') ? raw : `${raw}.md`;
    const relPath = `notes/${filename}`;
    creatingNote = false;
    await createFile(relPath, `# ${filename.replace(/\.md$/, '')}\n\n`);
    onNotesMutated();
  }

  $effect(() => {
    if (!open) return;
    if (requestedNotePath) {
      const target = notes.find((n) => n.relative_path === requestedNotePath);
      if (target && selectedNote?.relative_path !== target.relative_path) {
        void selectNote(target);
        return;
      }
    }
    if (!selectedNote && notes.length > 0) {
      void selectNote(notes[0]);
    }
  });
</script>

{#if open}
  <aside class="notes-panel" aria-label={t('notes.title')}>
    <div class="notes-header">
      <div class="notes-title">
        <StickyNote size={15} />
        <span>{t('notes.title')}</span>
      </div>
      <div class="notes-actions">
        <button
          type="button"
          class="nbtn"
          onclick={() => {
            newNoteName = 'catatan.md';
            creatingNote = !creatingNote;
          }}
          title={t('notes.newNote')}
        >
          <Plus size={14} />
        </button>
        <button type="button" class="nbtn" onclick={onClose} aria-label={t('settings.close')}>
          <X size={14} />
        </button>
      </div>
    </div>

    <p class="notes-sub">{t('notes.subtitle')}</p>

    {#if creatingNote}
      <form
        class="new-note-form"
        onsubmit={(e) => {
          e.preventDefault();
          void submitCreateNote();
        }}
      >
        <input type="text" bind:value={newNoteName} placeholder="catatan.md" />
        <button type="submit" class="ok-btn" aria-label="Create note"><Check size={13} /></button>
        <button
          type="button"
          class="cancel-btn"
          onclick={() => (creatingNote = false)}
          aria-label="Cancel"
        >
          <X size={13} />
        </button>
      </form>
    {/if}

    {#if notes.length === 0}
      <div class="notes-empty">{t('notes.empty')}</div>
    {:else}
      <div class="notes-tabs">
        {#each notes as note (note.relative_path)}
          <button
            type="button"
            class="note-pill"
            class:active={selectedNote?.relative_path === note.relative_path}
            onclick={() => selectNote(note)}
          >
            {note.name}
          </button>
        {/each}
      </div>

      {#if selectedNote}
        {#if selectedNote.is_markdown}
          <textarea
            class="note-editor"
            value={noteContent}
            oninput={(e) => handleNoteInput(e.currentTarget.value)}
            spellcheck="true"
          ></textarea>
          {#if saveState === 'saved'}
            <div class="note-status">{t('toolbar.saved')}</div>
          {/if}
        {:else}
          <div class="notes-empty">
            {t('notes.nonMarkdown', { path: selectedNote.relative_path })}
          </div>
        {/if}
      {/if}
    {/if}
  </aside>
{/if}

<style>
  .notes-panel {
    width: 310px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background-color: var(--color-page-subtle);
    border-left: 1px solid var(--color-border);
    color: var(--color-text);
  }

  .notes-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem var(--space-3);
    background-color: var(--color-tab-cream);
    border-bottom: 1px solid var(--color-border);
  }

  .notes-title {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-xs);
    font-weight: 700;
  }

  .notes-actions {
    display: flex;
    gap: 4px;
  }

  .nbtn {
    padding: 3px;
    background: transparent;
    border: none;
    color: var(--color-text);
  }

  .notes-sub {
    margin: 0;
    padding: 0.45rem var(--space-3);
    font-size: 0.72rem;
    color: var(--color-text-muted);
    border-bottom: 1px solid var(--color-border);
  }

  .new-note-form {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0.4rem var(--space-3);
    border-bottom: 1px solid var(--color-border);
  }

  .new-note-form input {
    flex: 1;
    min-width: 0;
    padding: 0.25rem 0.45rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page);
    font-family: var(--font-mono);
    font-size: 0.75rem;
  }

  .ok-btn {
    padding: 0.25rem 0.4rem;
    background-color: var(--color-outer);
    color: var(--color-tab-mint);
    border: none;
  }

  .cancel-btn {
    padding: 0.25rem 0.35rem;
    background: transparent;
    border: 1px solid var(--color-border);
  }

  .notes-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--color-border);
  }

  .note-pill {
    padding: 0.2rem 0.5rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page);
    font-family: var(--font-mono);
    font-size: 0.7rem;
  }

  .note-pill.active {
    background-color: var(--color-outer);
    border-color: var(--color-outer);
    color: var(--color-tab-cream);
  }

  .note-editor {
    flex: 1;
    border: none;
    resize: none;
    outline: none;
    padding: var(--space-3);
    background-color: var(--color-page);
    font-family: var(--font-mono);
    font-size: 0.8rem;
    line-height: 1.55;
  }

  .note-status {
    padding: 0.25rem var(--space-3);
    font-size: 0.68rem;
    color: var(--color-success);
    border-top: 1px solid var(--color-border);
  }

  .notes-empty {
    padding: var(--space-4);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }
</style>
