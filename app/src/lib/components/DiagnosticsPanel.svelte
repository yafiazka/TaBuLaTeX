<script lang="ts">
  import { AlertCircle, AlertTriangle, ChevronDown, ChevronUp, FileText } from 'lucide-svelte';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { CompileDiagnostic, CompileResult } from '../types';

  interface Props {
    locale: Locale;
    result: CompileResult | null;
    onJumpToDiagnostic: (diagnostic: CompileDiagnostic) => void;
  }

  let { locale, result, onJumpToDiagnostic }: Props = $props();

  let expanded = $state(false);
  let showRawLog = $state(false);

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const diagnostics = $derived(result?.diagnostics ?? []);
  const errorCount = $derived(diagnostics.filter((d) => d.severity === 'error').length);
  const warningCount = $derived(diagnostics.filter((d) => d.severity === 'warning').length);

  // Auto-expand only when errors exist; keep compact when only warnings exist.
  $effect(() => {
    if (result) {
      expanded = !result.success || errorCount > 0;
      showRawLog = false;
    }
  });
</script>

{#if result && (diagnostics.length > 0 || !result.success)}
  <section class="diagnostics-panel" aria-label={t('diagnostics.title')}>
    <div class="diagnostics-header">
      <button type="button" class="toggle-btn" onclick={() => (expanded = !expanded)}>
        {#if expanded}
          <ChevronDown size={15} strokeWidth={2} />
        {:else}
          <ChevronUp size={15} strokeWidth={2} />
        {/if}
        <span class="title">{t('diagnostics.title')}</span>
        {#if errorCount > 0}
          <span class="badge error">{t('diagnostics.errors', { count: errorCount })}</span>
        {/if}
        {#if warningCount > 0}
          <span class="badge warning">{t('diagnostics.warnings', { count: warningCount })}</span>
        {/if}
      </button>

      <button
        type="button"
        class="raw-btn"
        onclick={() => {
          showRawLog = !showRawLog;
          if (showRawLog) expanded = true;
        }}
      >
        <FileText size={13} strokeWidth={1.75} />
        <span>{showRawLog ? t('diagnostics.hideLog') : t('diagnostics.rawLog')}</span>
      </button>
    </div>

    {#if expanded}
      {#if showRawLog}
        <pre class="raw-log">{result.raw_log || '(empty log)'}</pre>
      {:else if diagnostics.length === 0}
        <p class="empty-msg">{t('diagnostics.none')}</p>
      {:else}
        <ul class="diag-list">
          {#each diagnostics as diag, idx (idx)}
            <li>
              <button
                type="button"
                class="diag-row"
                class:error={diag.severity === 'error'}
                class:warning={diag.severity === 'warning'}
                onclick={() => onJumpToDiagnostic(diag)}
              >
                <span class="diag-icon">
                  {#if diag.severity === 'error'}
                    <AlertCircle size={15} strokeWidth={2} />
                  {:else}
                    <AlertTriangle size={15} strokeWidth={2} />
                  {/if}
                </span>
                <span class="diag-body">
                  <span class="diag-msg">
                    {locale === 'id' ? diag.message_id : diag.message_en}
                  </span>
                  {#if diag.file || diag.line}
                    <span class="diag-loc">
                      {diag.file ?? ''}{diag.line ? ` · ${t('diagnostics.jumpToLine', { line: diag.line })}` : ''}
                    </span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .diagnostics-panel {
    border-top: 1px solid var(--color-border);
    background-color: var(--color-page-subtle);
    flex-shrink: 0;
  }

  .diagnostics-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.35rem var(--space-4);
    border-bottom: 1px solid var(--color-border);
  }

  .toggle-btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    background: none;
    border: none;
    padding: 0;
    font-size: var(--text-xs);
    font-weight: 600;
    color: var(--color-text);
  }

  .badge {
    padding: 0.1rem 0.45rem;
    font-size: 0.7rem;
    font-weight: 600;
  }

  .badge.error {
    background-color: var(--color-error-bg);
    color: var(--color-error);
  }

  .badge.warning {
    background-color: var(--color-warning-bg);
    color: var(--color-warning);
  }

  .raw-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.2rem 0.55rem;
    background: transparent;
    border: 1px solid var(--color-border);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  .diag-list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 160px;
    overflow-y: auto;
  }

  .diag-row {
    width: 100%;
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: 0.45rem var(--space-4);
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--color-border);
    text-align: left;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .diag-row:hover {
    opacity: 0.78;
  }

  .diag-row.error .diag-icon {
    color: var(--color-error);
  }

  .diag-row.warning .diag-icon {
    color: var(--color-warning);
  }

  .diag-icon {
    padding-top: 2px;
    flex-shrink: 0;
  }

  .diag-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .diag-msg {
    font-size: var(--text-xs);
    color: var(--color-text);
    line-height: 1.45;
  }

  .diag-loc {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    color: var(--color-text-muted);
  }

  .raw-log {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    max-height: 200px;
    overflow: auto;
    font-family: var(--font-mono);
    font-size: 0.72rem;
    line-height: 1.45;
    background-color: var(--color-outer);
    color: var(--color-text-on-dark);
    white-space: pre-wrap;
  }

  .empty-msg {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }
</style>
