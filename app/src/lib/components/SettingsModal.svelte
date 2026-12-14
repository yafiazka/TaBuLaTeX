<script lang="ts">
  import { X } from 'lucide-svelte';
  import type { Locale, LocalePreference, MessageKey } from '../i18n';
  import { translate } from '../i18n';

  interface Props {
    locale: Locale;
    open: boolean;
    localePreference: LocalePreference;
    autoCompile: boolean;
    inputRulesEnabled: boolean;
    onLocaleChange: (pref: LocalePreference) => void;
    onAutoCompileChange: (enabled: boolean) => void;
    onInputRulesChange: (enabled: boolean) => void;
    onClose: () => void;
  }

  let {
    locale,
    open,
    localePreference,
    autoCompile,
    inputRulesEnabled,
    onLocaleChange,
    onAutoCompileChange,
    onInputRulesChange,
    onClose,
  }: Props = $props();

  const t = (key: MessageKey) => translate(locale, key);
</script>

{#if open}
  <div class="modal-backdrop" role="presentation" onclick={onClose}>
    <div
      class="modal-card"
      role="dialog"
      aria-modal="true"
      aria-label={t('settings.title')}
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        if (e.key === 'Escape') onClose();
      }}
    >
      <div class="modal-header">
        <h2>{t('settings.title')}</h2>
        <button type="button" class="close-btn" onclick={onClose} aria-label={t('settings.close')}>
          <X size={16} />
        </button>
      </div>

      <div class="modal-body">
        <div class="field">
          <label for="lang-select">{t('settings.language')}</label>
          <select
            id="lang-select"
            value={localePreference}
            onchange={(e) => onLocaleChange((e.currentTarget.value as LocalePreference) ?? 'auto')}
          >
            <option value="auto">{t('settings.languageAuto')}</option>
            <option value="en">{t('settings.languageEn')}</option>
            <option value="id">{t('settings.languageId')}</option>
          </select>
        </div>

        <label class="checkbox-field">
          <input
            type="checkbox"
            checked={autoCompile}
            onchange={(e) => onAutoCompileChange(e.currentTarget.checked)}
          />
          <span>{t('settings.autoCompile')}</span>
        </label>

        <label class="checkbox-field">
          <input
            type="checkbox"
            checked={inputRulesEnabled}
            onchange={(e) => onInputRulesChange(e.currentTarget.checked)}
          />
          <span>{t('settings.inputRules')}</span>
        </label>

        <div class="licenses-box">
          <h3>{t('settings.licenses')}</h3>
          <ul>
            <li><strong>TaBuLaTeX</strong> — GPL-3.0-or-later</li>
            <li><strong>Notebook Tabs (DESIGN.md)</strong> — CC BY 4.0</li>
            <li><strong>Bodoni Moda, DM Sans, JetBrains Mono</strong> — SIL OFL 1.1</li>
            <li><strong>TeX</strong> (Donald E. Knuth) · <strong>LaTeX</strong> (LaTeX Project) — LPPL 1.3c · <strong>XeTeX</strong> — MIT</li>
            <li><strong>Tectonic, Svelte 5, KaTeX, Tiptap, CodeMirror</strong> — MIT</li>
            <li><strong>Tauri 2</strong> — Apache-2.0 OR MIT · <strong>pdf.js</strong> — Apache-2.0 · <strong>Lucide</strong> — ISC</li>
          </ul>
          <p class="licenses-note">{t('settings.licensesNote')}</p>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background-color: rgba(26, 26, 26, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: var(--z-modal);
    padding: var(--space-4);
  }

  .modal-card {
    width: 100%;
    max-width: 460px;
    background-color: var(--color-page);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-paper);
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-4) var(--space-5);
    border-bottom: 1px solid var(--color-border);
  }

  .modal-header h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-h2);
    font-weight: 700;
  }

  .close-btn {
    background: transparent;
    border: none;
    padding: 0.25rem;
    color: var(--color-text-muted);
  }

  .modal-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .field label {
    font-size: var(--text-sm);
    font-weight: 500;
  }

  .field select {
    padding: 0.5rem 0.65rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page);
    font-size: var(--text-sm);
  }

  .checkbox-field {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
    cursor: pointer;
  }

  .licenses-box {
    padding-top: var(--space-3);
    border-top: 1px solid var(--color-border);
  }

  .licenses-box h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-text-muted);
  }

  .licenses-note {
    margin: 0.5rem 0 0;
    font-size: 0.8rem;
    opacity: 0.8;
  }
  .licenses-box ul {
    margin: 0;
    padding-left: 1.1rem;
    font-size: 0.74rem;
    line-height: 1.6;
    color: var(--color-text-muted);
  }
</style>
