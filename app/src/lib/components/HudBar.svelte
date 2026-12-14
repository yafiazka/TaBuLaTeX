<script lang="ts">
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { SectionFile } from '../types';

  interface Props {
    locale: Locale;
    activeSection: SectionFile | null;
    cursorLine: number;
    cursorCol: number;
  }

  let { locale, activeSection, cursorLine, cursorCol }: Props = $props();

  const isMac = typeof navigator !== 'undefined' && /mac/i.test(navigator.platform);
  const mod = isMac ? '⌘' : 'Ctrl+';

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const kindLabel = $derived.by(() => {
    if (!activeSection) return null;
    switch (activeSection.kind) {
      case 'front_matter':
        return t('tabs.frontMatter');
      case 'chapter':
        return t('tabs.chapter');
      case 'back_matter':
        return t('tabs.backMatter');
    }
  });
</script>

<footer class="hud-bar" aria-label="Contextual Prompts">
  <div class="hud-prompts">
    <span class="prompt-item">
      <kbd>{mod}E</kbd>
      <span>{t('hud.toggleMode')}</span>
    </span>
    <span class="sep" aria-hidden="true">·</span>
    <span class="prompt-item">
      <kbd>{mod}S</kbd>
      <span>{t('hud.saveCompile')}</span>
    </span>
    <span class="sep" aria-hidden="true">·</span>
    <span class="prompt-item">
      <kbd>{mod}B</kbd>
      <span>{t('hud.toggleExplorer')}</span>
    </span>
    <span class="sep" aria-hidden="true">·</span>
    <span class="prompt-item">
      <kbd>{mod}\</kbd>
      <span>{t('hud.togglePdf')}</span>
    </span>
    <span class="sep" aria-hidden="true">·</span>
    <span class="prompt-item">
      <kbd>{mod}⇧N</kbd>
      <span>{t('hud.toggleNotes')}</span>
    </span>
  </div>

  <div class="hud-meta">
    {#if activeSection && kindLabel}
      <span>{t('hud.sectionKind', { kind: kindLabel })}</span>
      <span class="sep" aria-hidden="true">·</span>
      <span class="mono">{t('editor.lineCol', { line: cursorLine, col: cursorCol })}</span>
    {/if}
  </div>
</footer>

<style>
  .hud-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    height: 32px;
    padding: 0 var(--space-4);
    background-color: var(--color-outer);
    border-top: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark-muted);
    font-family: var(--font-accent);
    font-size: var(--text-xs);
    flex-shrink: 0;
  }

  .hud-prompts,
  .hud-meta {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .prompt-item {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
  }

  kbd {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    padding: 0.1rem 0.35rem;
    background-color: var(--color-outer-elevated);
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
  }

  .sep {
    opacity: 0.45;
  }

  .mono {
    font-family: var(--font-mono);
  }

  @media (max-width: 900px) {
    .hud-meta {
      display: none;
    }
  }
</style>
