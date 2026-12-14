<script lang="ts">
  import {
    ChevronLeft,
    ChevronRight,
    Columns2,
    FileText,
    Grid3x3,
    LayoutGrid,
    Maximize2,
    Minimize2,
    Ruler,
    Square,
    SquareDashed,
    X,
    ZoomIn,
    ZoomOut,
  } from 'lucide-svelte';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import { renderPdfIntoContainer, type RenderedPdfHandle } from '../pdfRenderer';
  import type { FormatProfile, PdfLayoutMode, ViewGuides } from '../types';

  interface Props {
    locale: Locale;
    open: boolean;
    expanded: boolean;
    pdfBytes: Uint8Array | null;
    isStale: boolean;
    width: number;
    formatProfile: FormatProfile;
    guides: ViewGuides;
    onGuidesChange: (next: ViewGuides) => void;
    onWidthChange: (width: number) => void;
    onToggleExpand: () => void;
    onClose: () => void;
  }

  let {
    locale,
    open,
    expanded,
    pdfBytes,
    isStale,
    width,
    formatProfile,
    guides,
    onGuidesChange,
    onWidthChange,
    onToggleExpand,
    onClose,
  }: Props = $props();

  let zoom = $state(1.2);
  let layout = $state<PdfLayoutMode>('single');
  let numPages = $state(0);
  let currentPage = $state(1);
  let basePageWidth = $state(595);
  let basePageHeight = $state(842);
  let canvasHost = $state<HTMLDivElement | null>(null);
  let scrollContainer = $state<HTMLDivElement | null>(null);
  let isResizing = $state(false);
  let activeHandle: RenderedPdfHandle | null = null;
  let renderTicket = 0;
  let didAutoFit = false;

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  function computeFitWidthScale(): number {
    if (!scrollContainer) return 1.2;
    const avail = Math.max(240, scrollContainer.clientWidth - 48);
    const cols = layout === 'spread' ? 2 : 1;
    const perPage = (avail - (cols - 1) * 16) / cols;
    return Math.max(0.5, Math.min(2.6, +(perPage / basePageWidth).toFixed(2)));
  }

  function computeFitPageScale(): number {
    if (!scrollContainer) return 1.0;
    const availW = Math.max(240, scrollContainer.clientWidth - 48);
    const availH = Math.max(240, scrollContainer.clientHeight - 48);
    const byW = availW / basePageWidth;
    const byH = availH / basePageHeight;
    return Math.max(0.4, Math.min(2.6, +Math.min(byW, byH).toFixed(2)));
  }

  function fitWidth() {
    zoom = computeFitWidthScale();
  }

  function fitPage() {
    zoom = computeFitPageScale();
  }

  async function renderAllPages(
    bytes: Uint8Array,
    scale: number,
    layoutMode: PdfLayoutMode,
    activeGuides: ViewGuides,
    profile: FormatProfile
  ) {
    if (!canvasHost) return;
    const ticket = ++renderTicket;
    const savedScrollTop = scrollContainer?.scrollTop ?? 0;

    const handle = await renderPdfIntoContainer(
      canvasHost,
      bytes,
      {
        scale,
        layout: layoutMode,
        guides: activeGuides,
        formatProfile: profile,
        onPageClick: (pageNum) => {
          layout = 'single';
          requestAnimationFrame(() => scrollToPage(pageNum));
        },
      },
      () => ticket !== renderTicket
    );
    if (!handle) return;

    if (activeHandle) {
      await activeHandle.destroy();
    }
    activeHandle = handle;
    numPages = handle.numPages;
    basePageWidth = handle.basePageWidth;
    basePageHeight = handle.basePageHeight;

    if (!didAutoFit && scrollContainer) {
      didAutoFit = true;
      const fitted = computeFitWidthScale();
      if (Math.abs(fitted - zoom) > 0.08) {
        zoom = fitted;
        return;
      }
    }

    if (currentPage > handle.numPages) {
      currentPage = handle.numPages;
    }
    if (scrollContainer) {
      scrollContainer.scrollTop = savedScrollTop;
    }
  }

  $effect(() => {
    if (open && pdfBytes && canvasHost) {
      void renderAllPages(pdfBytes, zoom, layout, guides, formatProfile);
    }
  });

  function scrollToPage(pageNum: number) {
    const clamped = Math.max(1, Math.min(numPages, pageNum));
    currentPage = clamped;
    const target = canvasHost?.querySelector<HTMLElement>(`[data-page="${clamped}"]`);
    target?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function handleScroll() {
    if (!scrollContainer || !canvasHost) return;
    const frames = canvasHost.querySelectorAll<HTMLElement>('[data-page]');
    const containerTop = scrollContainer.getBoundingClientRect().top;
    let closest = currentPage;
    let minDistance = Infinity;
    for (const frame of frames) {
      const dist = Math.abs(frame.getBoundingClientRect().top - containerTop);
      if (dist < minDistance) {
        minDistance = dist;
        closest = Number(frame.dataset.page ?? '1');
      }
    }
    currentPage = closest;
  }

  function startResize(event: PointerEvent) {
    if (expanded) return;
    isResizing = true;
    const startX = event.clientX;
    const startWidth = width;
    const maxWidth = Math.max(640, Math.floor(window.innerWidth * 0.8));

    const onMove = (e: PointerEvent) => {
      const delta = startX - e.clientX;
      const next = Math.max(320, Math.min(maxWidth, startWidth + delta));
      onWidthChange(next);
    };

    const onUp = () => {
      isResizing = false;
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }
</script>

{#if open}
  <aside
    class="pdf-drawer"
    class:expanded
    class:resizing={isResizing}
    style="--drawer-width: {width}px"
    aria-label={t('pdf.title')}
  >
    {#if !expanded}
      <div
        class="resize-handle"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize PDF Drawer"
        onpointerdown={startResize}
      ></div>
    {/if}

    <div class="drawer-header">
      <div class="drawer-title">
        <span>{t('pdf.title')}</span>
        {#if numPages > 0}
          <span class="page-counter">
            {t('pdf.pageOf', { current: currentPage, total: numPages })}
          </span>
        {/if}
      </div>

      <div class="drawer-controls">
        {#if numPages > 0}
          <button
            type="button"
            class="ctrl-btn"
            onclick={() => scrollToPage(currentPage - 1)}
            disabled={currentPage <= 1}
            aria-label="Previous page"
          >
            <ChevronLeft size={15} />
          </button>
          <button
            type="button"
            class="ctrl-btn"
            onclick={() => scrollToPage(currentPage + 1)}
            disabled={currentPage >= numPages}
            aria-label="Next page"
          >
            <ChevronRight size={15} />
          </button>

          <span class="divider"></span>

          <button
            type="button"
            class="ctrl-btn"
            onclick={() => (zoom = Math.max(0.4, +(zoom - 0.15).toFixed(2)))}
            aria-label={t('pdf.zoomOut')}
            title={t('pdf.zoomOut')}
          >
            <ZoomOut size={15} />
          </button>
          <span class="zoom-val">{Math.round(zoom * 100)}%</span>
          <button
            type="button"
            class="ctrl-btn"
            onclick={() => (zoom = Math.min(3.0, +(zoom + 0.15).toFixed(2)))}
            aria-label={t('pdf.zoomIn')}
            title={t('pdf.zoomIn')}
          >
            <ZoomIn size={15} />
          </button>
          <button type="button" class="ctrl-text-btn" onclick={fitWidth} title={t('pdf.fitWidth')}>
            {t('pdf.fitWidth')}
          </button>
          <button type="button" class="ctrl-text-btn" onclick={fitPage} title={t('pdf.fitPage')}>
            {t('pdf.fitPage')}
          </button>
        {/if}

        <span class="divider"></span>

        <button
          type="button"
          class="ctrl-btn"
          onclick={onToggleExpand}
          aria-label={expanded ? t('pdf.collapse') : t('pdf.expand')}
          title={expanded ? t('pdf.collapse') : t('pdf.expand')}
        >
          {#if expanded}
            <Minimize2 size={15} />
          {:else}
            <Maximize2 size={15} />
          {/if}
        </button>

        <button
          type="button"
          class="ctrl-btn"
          onclick={onClose}
          aria-label={t('pdf.close')}
          title={t('pdf.close')}
        >
          <X size={15} />
        </button>
      </div>
    </div>

    <div class="drawer-subbar">
      <div class="subbar-group">
        <button
          type="button"
          class="sub-btn"
          class:active={layout === 'single'}
          onclick={() => (layout = 'single')}
          title={t('pdf.layoutSingle')}
        >
          <Square size={13} />
          <span>{t('pdf.layoutSingle')}</span>
        </button>
        <button
          type="button"
          class="sub-btn"
          class:active={layout === 'spread'}
          onclick={() => (layout = 'spread')}
          title={t('pdf.layoutSpread')}
        >
          <Columns2 size={13} />
          <span>{t('pdf.layoutSpread')}</span>
        </button>
        <button
          type="button"
          class="sub-btn"
          class:active={layout === 'grid'}
          onclick={() => (layout = 'grid')}
          title={t('pdf.layoutGrid')}
        >
          <LayoutGrid size={13} />
          <span>{t('pdf.layoutGrid')}</span>
        </button>
      </div>

      <div class="subbar-group">
        <button
          type="button"
          class="sub-btn"
          class:active={guides.showRuler}
          onclick={() => onGuidesChange({ ...guides, showRuler: !guides.showRuler })}
          title={t('pdf.ruler')}
        >
          <Ruler size={13} />
          <span>{t('pdf.ruler')}</span>
        </button>
        <button
          type="button"
          class="sub-btn"
          class:active={guides.showGrid}
          onclick={() => onGuidesChange({ ...guides, showGrid: !guides.showGrid })}
          title={t('pdf.grid')}
        >
          <Grid3x3 size={13} />
          <span>{t('pdf.grid')}</span>
        </button>
        <button
          type="button"
          class="sub-btn"
          class:active={guides.showMargins}
          onclick={() => onGuidesChange({ ...guides, showMargins: !guides.showMargins })}
          title={t('pdf.margins')}
        >
          <SquareDashed size={13} />
          <span>{t('pdf.margins')}</span>
        </button>
      </div>
    </div>

    {#if isStale && pdfBytes}
      <div class="stale-banner">{t('pdf.staleNotice')}</div>
    {/if}

    <div class="drawer-body" bind:this={scrollContainer} onscroll={handleScroll}>
      {#if !pdfBytes}
        <div class="pdf-empty">
          <FileText size={32} strokeWidth={1.4} />
          <p>{t('pdf.empty')}</p>
        </div>
      {:else}
        <div
          class="pdf-pages"
          class:layout-spread={layout === 'spread'}
          class:layout-grid={layout === 'grid'}
          bind:this={canvasHost}
        ></div>
      {/if}
    </div>
  </aside>
{/if}

<style>
  .pdf-drawer {
    position: relative;
    display: flex;
    flex-direction: column;
    width: var(--drawer-width);
    flex-shrink: 0;
    background-color: var(--color-outer-elevated);
    border-left: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
    z-index: var(--z-base);
  }

  .pdf-drawer.expanded {
    flex: 1;
    width: 100%;
    border-left: none;
  }

  .resize-handle {
    position: absolute;
    left: -3px;
    top: 0;
    bottom: 0;
    width: 6px;
    cursor: col-resize;
    z-index: 4;
  }

  .drawer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: 0.4rem var(--space-3);
    border-bottom: 1px solid var(--color-outer-border);
    flex-shrink: 0;
    flex-wrap: wrap;
  }

  .drawer-subbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: 0.3rem var(--space-3);
    background-color: var(--color-outer);
    border-bottom: 1px solid var(--color-outer-border);
    flex-shrink: 0;
    flex-wrap: wrap;
  }

  .subbar-group {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .sub-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0.2rem 0.45rem;
    background: transparent;
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark-muted);
    font-size: 0.7rem;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .sub-btn:hover {
    opacity: 0.9;
  }

  .sub-btn.active {
    background-color: var(--color-tab-mint);
    border-color: var(--color-tab-mint);
    color: var(--color-text);
    font-weight: 600;
  }

  .drawer-title {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
    font-weight: 600;
  }

  .page-counter {
    font-weight: 400;
    color: var(--color-text-on-dark-muted);
  }

  .drawer-controls {
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .divider {
    width: 1px;
    height: 14px;
    background-color: var(--color-outer-border);
    margin: 0 3px;
  }

  .ctrl-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0.25rem;
    background: transparent;
    border: 1px solid transparent;
    color: var(--color-text-on-dark);
  }

  .ctrl-text-btn {
    padding: 0.18rem 0.4rem;
    background: transparent;
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark-muted);
    font-size: 0.68rem;
  }

  .ctrl-btn:hover:not(:disabled),
  .ctrl-text-btn:hover {
    opacity: 0.8;
  }

  .ctrl-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .zoom-val {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    min-width: 36px;
    text-align: center;
    color: var(--color-text-on-dark-muted);
  }

  .stale-banner {
    padding: 0.35rem var(--space-3);
    background-color: var(--color-warning-bg);
    color: var(--color-warning);
    font-size: var(--text-xs);
    font-weight: 500;
    border-bottom: 1px solid var(--color-border);
  }

  .drawer-body {
    flex: 1;
    overflow: auto;
    padding: var(--space-5);
  }

  .pdf-empty {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    color: var(--color-text-on-dark-muted);
    text-align: center;
    padding: var(--space-5);
    font-size: var(--text-sm);
  }

  .pdf-pages {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-5);
  }

  .pdf-pages.layout-spread {
    display: grid;
    grid-template-columns: repeat(2, max-content);
    justify-content: center;
    gap: var(--space-4);
  }

  .pdf-pages.layout-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, max-content));
    justify-content: center;
    gap: var(--space-4);
  }

  .pdf-pages :global(.pdf-page-frame) {
    position: relative;
    background-color: var(--color-page);
    box-shadow: var(--shadow-paper);
    line-height: 0;
  }

  .pdf-pages :global(.pdf-page-frame.grid-clickable) {
    cursor: pointer;
    transition: transform var(--duration-hover) var(--ease-out);
  }

  .pdf-pages :global(.pdf-page-frame.grid-clickable:hover) {
    transform: translateY(-2px);
  }

  .pdf-pages :global(.pdf-overlay-grid) {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background-image:
      linear-gradient(to right, rgba(45, 45, 45, 0.14) 1px, transparent 1px),
      linear-gradient(to bottom, rgba(45, 45, 45, 0.14) 1px, transparent 1px);
  }

  .pdf-pages :global(.pdf-overlay-margins) {
    position: absolute;
    pointer-events: none;
    border: 1.5px dashed rgba(199, 184, 234, 0.95);
    box-shadow: inset 0 0 0 1px rgba(45, 45, 45, 0.25);
  }

  .pdf-pages :global(.pdf-ruler-top) {
    position: absolute;
    top: -16px;
    left: 0;
    right: 0;
    height: 15px;
    background-color: var(--color-outer);
    border-bottom: 1px solid var(--color-outer-border);
    pointer-events: none;
    overflow: hidden;
  }

  .pdf-pages :global(.pdf-tick-x) {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: 1px solid var(--color-text-on-dark-muted);
    padding-left: 2px;
    font-family: var(--font-mono);
    font-size: 9px;
    line-height: 14px;
    color: var(--color-text-on-dark-muted);
  }

  .pdf-pages :global(.pdf-ruler-left) {
    position: absolute;
    top: 0;
    bottom: 0;
    left: -18px;
    width: 17px;
    background-color: var(--color-outer);
    border-right: 1px solid var(--color-outer-border);
    pointer-events: none;
    overflow: hidden;
  }

  .pdf-pages :global(.pdf-tick-y) {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px solid var(--color-text-on-dark-muted);
    padding-top: 1px;
    font-family: var(--font-mono);
    font-size: 8px;
    line-height: 10px;
    color: var(--color-text-on-dark-muted);
    text-align: center;
  }

  .pdf-pages :global(.pdf-grid-badge) {
    position: absolute;
    bottom: 6px;
    right: 6px;
    padding: 2px 6px;
    background-color: var(--color-outer);
    color: var(--color-tab-mint);
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 1.2;
  }

  @media (max-width: 768px) {
    .pdf-drawer {
      position: fixed;
      inset: 48px 0 32px 0;
      width: 100%;
      z-index: var(--z-overlay);
    }

    .resize-handle {
      display: none;
    }
  }
</style>
