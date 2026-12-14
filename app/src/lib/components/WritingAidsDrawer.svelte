<script lang="ts">
  import {
    BookMarked,
    Camera,
    CheckCircle2,
    History,
    MessageSquarePlus,
    ShieldCheck,
    SpellCheck,
    Target,
    Trash2,
    X,
  } from 'lucide-svelte';
  import {
    addDictionaryWord,
    attachRevision,
    checkSpellAndPuebi,
    checkSubmission,
    cleanResolvedRevisions,
    compareWithSnapshot,
    deleteSavedSnapshot,
    getAbbreviations,
    getRevisions,
    getSnapshots,
    getWritingGoals,
    restoreFromSnapshot,
    saveSnapshot,
    toggleRevisionStatus,
    updateAbbreviations,
    updateWritingGoals,
  } from '../backend';
  import type { Locale } from '../i18n';
  import { translate } from '../i18n';
  import type {
    AbbreviationEntry,
    GoalsProgress,
    Project,
    RevisionItem,
    SnapshotFileDiff,
    SnapshotInfo,
    SubmissionIssue,
    WritingSuggestion,
  } from '../types';

  export type AidsTab = 'snapshots' | 'revisions' | 'abbreviations' | 'spell' | 'goals' | 'check';

  interface Props {
    locale: Locale;
    open: boolean;
    activeTab: AidsTab;
    project: Project;
    activeFileRelative: string | null;
    activeFileContent: string;
    onTabChange: (tab: AidsTab) => void;
    onJumpToFileLine: (filePath: string, line: number) => void;
    onApplyTextReplacement: (oldText: string, newText: string) => void;
    onProjectMutated: () => void;
    onClose: () => void;
  }

  let {
    locale,
    open,
    activeTab,
    project,
    activeFileRelative,
    activeFileContent,
    onTabChange,
    onJumpToFileLine,
    onApplyTextReplacement,
    onProjectMutated,
    onClose,
  }: Props = $props();

  // Snapshots (#54)
  let snapshots = $state<SnapshotInfo[]>([]);
  let newSnapName = $state('');
  let diffs = $state<SnapshotFileDiff[]>([]);
  let comparingSnapId = $state<string | null>(null);

  // Revisions (#58)
  let revisions = $state<RevisionItem[]>([]);
  let revFilter = $state<'all' | 'open' | 'resolved'>('all');
  let newRevAuthor = $state('Pembimbing 1');
  let newRevComment = $state('');

  // Abbreviations (#57)
  let abbrs = $state<AbbreviationEntry[]>([]);
  let newAbbrShort = $state('');
  let newAbbrLong = $state('');

  // Spell & PUEBI (#55, #56)
  let suggestions = $state<WritingSuggestion[]>([]);

  // Goals (#61)
  let goalsProgress = $state<GoalsProgress | null>(null);
  let targetWords = $state(12000);
  let targetPages = $state(60);
  let deadline = $state('2026-06-30');

  // Submission Check (#60)
  let submissionIssues = $state<SubmissionIssue[]>([]);
  let statusMsg = $state<string | null>(null);

  async function refreshActiveTab() {
    statusMsg = null;
    if (!open) return;
    if (activeTab === 'snapshots') {
      snapshots = await getSnapshots();
    } else if (activeTab === 'revisions') {
      revisions = await getRevisions();
    } else if (activeTab === 'abbreviations') {
      abbrs = await getAbbreviations();
    } else if (activeTab === 'spell') {
      suggestions = await checkSpellAndPuebi(activeFileContent);
    } else if (activeTab === 'goals') {
      const gp = await getWritingGoals();
      goalsProgress = gp;
      targetWords = gp.goals.target_words || 12000;
      targetPages = gp.goals.target_pages || 60;
      deadline = gp.goals.deadline || '2026-06-30';
    } else if (activeTab === 'check') {
      submissionIssues = await checkSubmission();
    }
  }

  $effect(() => {
    if (open) {
      void activeTab;
      void refreshActiveTab();
    }
  });

  async function handleCreateSnapshot() {
    if (!newSnapName.trim()) return;
    await saveSnapshot(newSnapName.trim());
    newSnapName = '';
    snapshots = await getSnapshots();
    statusMsg = 'Snapshot saved.';
  }

  async function handleCompareSnapshot(id: string) {
    comparingSnapId = id;
    diffs = await compareWithSnapshot(id);
  }

  async function handleRestoreSnapshot(id: string, onlyFile: string | null = null) {
    await restoreFromSnapshot(id, onlyFile);
    onProjectMutated();
    snapshots = await getSnapshots();
    statusMsg = 'Restored (previous state saved as Snapshot).';
  }

  async function handleAddRevision() {
    if (!activeFileRelative || !newRevComment.trim()) return;
    const today = new Date().toISOString().slice(0, 10);
    await attachRevision({
      relativePath: activeFileRelative,
      byteStart: 0,
      byteEnd: Math.min(activeFileContent.length, 80),
      author: newRevAuthor.trim() || 'Supervisor',
      date: today,
      comment: newRevComment.trim(),
    });
    newRevComment = '';
    onProjectMutated();
    revisions = await getRevisions();
  }

  async function handleAddAbbreviation() {
    if (!newAbbrShort.trim() || !newAbbrLong.trim()) return;
    const next: AbbreviationEntry[] = [
      ...abbrs,
      {
        id: newAbbrShort.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-'),
        short: newAbbrShort.trim(),
        long: newAbbrLong.trim(),
        long_en: '',
      },
    ];
    await updateAbbreviations(next);
    abbrs = next;
    newAbbrShort = '';
    newAbbrLong = '';
    onProjectMutated();
  }

  async function handleSaveGoals() {
    await updateWritingGoals({
      target_words: Number(targetWords) || 0,
      target_pages: Number(targetPages) || 0,
      deadline,
      chapter_targets: goalsProgress?.goals.chapter_targets ?? {},
    });
    goalsProgress = await getWritingGoals();
    statusMsg = 'Goals saved.';
  }

  const filteredRevisions = $derived(
    revisions.filter((r) => revFilter === 'all' || r.status === revFilter)
  );
</script>

{#if open}
  <aside class="aids-drawer" aria-label={translate(locale, 'aids.title')}>
    <div class="aids-head">
      <span>{translate(locale, 'aids.title')}</span>
      <button type="button" class="xbtn" onclick={onClose} aria-label="Close">
        <X size={15} />
      </button>
    </div>

    <div class="aids-tabs">
      <button type="button" class:active={activeTab === 'snapshots'} onclick={() => onTabChange('snapshots')} title={translate(locale, 'aids.snapshots')}>
        <History size={13} />
      </button>
      <button type="button" class:active={activeTab === 'revisions'} onclick={() => onTabChange('revisions')} title={translate(locale, 'aids.revisions')}>
        <MessageSquarePlus size={13} />
      </button>
      <button type="button" class:active={activeTab === 'abbreviations'} onclick={() => onTabChange('abbreviations')} title={translate(locale, 'aids.abbreviations')}>
        <BookMarked size={13} />
      </button>
      <button type="button" class:active={activeTab === 'spell'} onclick={() => onTabChange('spell')} title={translate(locale, 'aids.spell')}>
        <SpellCheck size={13} />
      </button>
      <button type="button" class:active={activeTab === 'goals'} onclick={() => onTabChange('goals')} title={translate(locale, 'aids.goals')}>
        <Target size={13} />
      </button>
      <button type="button" class:active={activeTab === 'check'} onclick={() => onTabChange('check')} title={translate(locale, 'aids.check')}>
        <ShieldCheck size={13} />
      </button>
    </div>

    <div class="aids-body">
      {#if statusMsg}
        <div class="ok-msg">{statusMsg}</div>
      {/if}

      {#if activeTab === 'snapshots'}
        <h3>{translate(locale, 'aids.snapshots')}</h3>
        <div class="row-form">
          <input type="text" bind:value={newSnapName} placeholder="e.g. Sent to supervisor, 14 Dec" />
          <button type="button" class="btn-primary sm" onclick={() => void handleCreateSnapshot()}>
            <Camera size={12} /> Save
          </button>
        </div>
        <div class="list-col">
          {#each snapshots as snap (snap.id)}
            <div class="item-card">
              <div class="item-title">{snap.name}</div>
              <div class="item-meta">{snap.file_count} files</div>
              <div class="item-actions">
                <button type="button" class="mini-btn" onclick={() => void handleCompareSnapshot(snap.id)}>Compare</button>
                <button type="button" class="mini-btn" onclick={() => void handleRestoreSnapshot(snap.id)}>Restore</button>
                <button type="button" class="mini-btn danger" onclick={() => void deleteSavedSnapshot(snap.id).then(refreshActiveTab)}>
                  <Trash2 size={11} />
                </button>
              </div>
            </div>
          {/each}
        </div>
        {#if comparingSnapId}
          <div class="diff-box">
            <strong>Changed files ({diffs.length})</strong>
            {#each diffs as d (d.relative_path)}
              <div class="diff-file">
                <span>{d.relative_path} ({d.status})</span>
                <button type="button" class="mini-btn" onclick={() => void handleRestoreSnapshot(comparingSnapId!, d.relative_path)}>
                  Restore file
                </button>
              </div>
            {/each}
          </div>
        {/if}
      {:else if activeTab === 'revisions'}
        <h3>{translate(locale, 'aids.revisions')}</h3>
        <div class="filter-row">
          <button type="button" class="mini-btn" class:sel={revFilter === 'all'} onclick={() => (revFilter = 'all')}>All</button>
          <button type="button" class="mini-btn" class:sel={revFilter === 'open'} onclick={() => (revFilter = 'open')}>Open</button>
          <button type="button" class="mini-btn" class:sel={revFilter === 'resolved'} onclick={() => (revFilter = 'resolved')}>Resolved</button>
          <button type="button" class="mini-btn" onclick={() => void cleanResolvedRevisions().then(() => { onProjectMutated(); return refreshActiveTab(); })}>
            Remove resolved
          </button>
        </div>
        {#if activeFileRelative}
          <div class="col-form">
            <input type="text" bind:value={newRevAuthor} placeholder="Supervisor" />
            <textarea rows={2} bind:value={newRevComment} placeholder="Attach feedback to current Section File..."></textarea>
            <button type="button" class="btn-primary sm" onclick={() => void handleAddRevision()}>Attach Revision</button>
          </div>
        {/if}
        <div class="list-col">
          {#each filteredRevisions as rev (rev.id + rev.file_path)}
            <div class="item-card" class:resolved={rev.status === 'resolved'}>
              <div class="item-title">{rev.id} · {rev.author} ({rev.date})</div>
              <div class="item-body">{rev.comment}</div>
              <div class="item-actions">
                <button type="button" class="mini-btn" onclick={() => onJumpToFileLine(rev.file_path, rev.line)}>
                  {rev.file_path}:{rev.line}
                </button>
                <button
                  type="button"
                  class="mini-btn"
                  onclick={() =>
                    void toggleRevisionStatus(
                      rev.file_path,
                      rev.id,
                      rev.status === 'open' ? 'resolved' : 'open'
                    ).then(() => {
                      onProjectMutated();
                      return refreshActiveTab();
                    })}
                >
                  {rev.status === 'open' ? 'Resolve' : 'Reopen'}
                </button>
              </div>
            </div>
          {/each}
        </div>
      {:else if activeTab === 'abbreviations'}
        <h3>{translate(locale, 'aids.abbreviations')}</h3>
        <div class="col-form">
          <input type="text" bind:value={newAbbrShort} placeholder="Short (e.g. API)" />
          <input type="text" bind:value={newAbbrLong} placeholder="Full form (e.g. Application Programming Interface)" />
          <button type="button" class="btn-primary sm" onclick={() => void handleAddAbbreviation()}>Add Abbreviation</button>
        </div>
        <div class="list-col">
          {#each abbrs as a (a.id)}
            <div class="item-card">
              <div class="item-title">{a.short} — {a.long}</div>
              <div class="item-meta">{`\\ac{${a.id}}`}</div>
            </div>
          {/each}
        </div>
      {:else if activeTab === 'spell'}
        <h3>{translate(locale, 'aids.spell')}</h3>
        <button type="button" class="btn-secondary sm" onclick={() => void refreshActiveTab()}>
          Re-check active file
        </button>
        <div class="list-col">
          {#each suggestions as s, idx (idx)}
            <div class="item-card">
              <div class="item-title">Line {s.line} · {s.word}</div>
              <div class="item-body">{locale === 'id' ? s.message_id : s.message_en}</div>
              <div class="item-actions">
                {#if s.replacement}
                  <button
                    type="button"
                    class="mini-btn"
                    onclick={() => onApplyTextReplacement(s.word, s.replacement!)}
                  >
                    Apply: {s.replacement}
                  </button>
                {/if}
                <button
                  type="button"
                  class="mini-btn"
                  onclick={() =>
                    void addDictionaryWord(s.word).then(() => refreshActiveTab())}
                >
                  Add to dictionary
                </button>
              </div>
            </div>
          {/each}
        </div>
      {:else if activeTab === 'goals'}
        <h3>{translate(locale, 'aids.goals')}</h3>
        {#if goalsProgress}
          <div class="goal-stat">
            <strong>{goalsProgress.total_chapter_words}</strong> / {targetWords} words
            ({Math.min(100, Math.round((goalsProgress.total_chapter_words / Math.max(1, targetWords)) * 100))}%)
          </div>
        {/if}
        <div class="col-form">
          <label class="lbl">Target words <input type="number" bind:value={targetWords} /></label>
          <label class="lbl">Target pages <input type="number" bind:value={targetPages} /></label>
          <label class="lbl">Defence date <input type="date" bind:value={deadline} /></label>
          <button type="button" class="btn-primary sm" onclick={() => void handleSaveGoals()}>Save Goals</button>
        </div>
        {#if goalsProgress}
          <div class="list-col">
            {#each project.section_files.filter((s) => s.kind === 'chapter') as ch (ch.id)}
              <div class="item-card">
                <div class="item-title">{ch.title}</div>
                <div class="item-meta">{goalsProgress.chapter_words[ch.relative_path] ?? 0} words</div>
              </div>
            {/each}
          </div>
        {/if}
      {:else if activeTab === 'check'}
        <h3>{translate(locale, 'aids.check')}</h3>
        <button type="button" class="btn-primary sm" onclick={() => void refreshActiveTab()}>
          Run Check Now
        </button>
        {#if submissionIssues.length === 0}
          <div class="ok-msg"><CheckCircle2 size={14} /> Ready to submit! No issues found.</div>
        {:else}
          <div class="list-col">
            {#each submissionIssues as iss, idx (idx)}
              <button
                type="button"
                class="item-card clickable"
                onclick={() => onJumpToFileLine(iss.file_path, iss.line)}
              >
                <div class="item-title">[{iss.severity}] {iss.file_path}:{iss.line}</div>
                <div class="item-body">{locale === 'id' ? iss.message_id : iss.message_en}</div>
              </button>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
  </aside>
{/if}

<style>
  .aids-drawer {
    width: 320px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background-color: var(--color-page-subtle);
    border-left: 1px solid var(--color-border);
    color: var(--color-text);
  }

  .aids-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem var(--space-3);
    background-color: var(--color-outer);
    color: var(--color-text-on-dark);
    font-size: var(--text-xs);
    font-weight: 600;
  }

  .xbtn {
    background: transparent;
    border: none;
    color: var(--color-text-on-dark-muted);
  }

  .aids-tabs {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    border-bottom: 1px solid var(--color-border);
    background-color: var(--color-page);
  }

  .aids-tabs button {
    padding: 0.45rem;
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--color-text-muted);
  }

  .aids-tabs button.active {
    color: var(--color-text);
    border-bottom-color: var(--color-outer);
    background-color: var(--color-tab-mint);
  }

  .aids-body {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .aids-body h3 {
    margin: 0;
    font-family: var(--font-display);
    font-size: 1.05rem;
  }

  .row-form {
    display: flex;
    gap: 5px;
  }

  .row-form input,
  .col-form input,
  .col-form textarea {
    flex: 1;
    padding: 0.35rem 0.5rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: var(--text-xs);
  }

  .col-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .lbl {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 0.72rem;
  }

  .filter-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .list-col {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .item-card {
    padding: 0.45rem 0.55rem;
    background-color: #ffffff;
    border: 1px solid var(--color-border);
    display: flex;
    flex-direction: column;
    gap: 3px;
    text-align: left;
  }

  .item-card.resolved {
    opacity: 0.65;
  }

  .item-card.clickable:hover {
    border-color: var(--color-outer);
  }

  .item-title {
    font-size: 0.74rem;
    font-weight: 600;
  }

  .item-meta {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-text-muted);
  }

  .item-body {
    font-size: 0.72rem;
    color: var(--color-text-muted);
    line-height: 1.4;
  }

  .item-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 2px;
  }

  .mini-btn {
    padding: 0.18rem 0.4rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page-subtle);
    font-size: 0.68rem;
  }

  .mini-btn.sel {
    background-color: var(--color-outer);
    color: var(--color-tab-mint);
  }

  .mini-btn.danger {
    color: var(--color-error);
  }

  .diff-box {
    padding: var(--space-2);
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: 0.72rem;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .diff-file {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 4px;
  }

  .ok-msg {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0.4rem 0.55rem;
    background-color: var(--color-success-bg);
    color: var(--color-success);
    font-size: var(--text-xs);
  }

  .goal-stat {
    padding: var(--space-2);
    background-color: var(--color-tab-cream);
    border: 1px solid var(--color-border);
    font-size: var(--text-xs);
  }

  .btn-primary.sm,
  .btn-secondary.sm {
    padding: 0.3rem 0.6rem;
    font-size: var(--text-xs);
  }
</style>
