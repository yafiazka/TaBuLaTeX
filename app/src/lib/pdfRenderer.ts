// Legacy build: the system WebKit on macOS is older than the evergreen browsers pdf.js's modern build targets.
import * as pdfjsLib from 'pdfjs-dist/legacy/build/pdf.mjs';
import pdfWorkerUrl from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url';
import type { PDFDocumentProxy } from 'pdfjs-dist';
import type { FormatProfile, PdfLayoutMode, ViewGuides } from './types';

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

export interface RenderedPdfHandle {
  numPages: number;
  basePageWidth: number;
  basePageHeight: number;
  destroy: () => Promise<void>;
}

export interface PdfRenderOptions {
  scale: number;
  layout: PdfLayoutMode;
  guides: ViewGuides;
  formatProfile: FormatProfile;
  onPageClick?: (pageNum: number) => void;
}

// A4 dimensions in cm (21.0 x 29.7)
const A4_WIDTH_CM = 21.0;
const A4_HEIGHT_CM = 29.7;

/**
 * Render all pages of a PDF byte buffer into a container element using pdf.js,
 * optionally adding cm rulers, 1 cm alignment grid, and Format Profile margin guides.
 */
export async function renderPdfIntoContainer(
  container: HTMLElement,
  bytes: Uint8Array,
  options: PdfRenderOptions,
  isCancelled: () => boolean
): Promise<RenderedPdfHandle | null> {
  const dataCopy = new Uint8Array(bytes);
  const loadingTask = pdfjsLib.getDocument({ data: dataCopy });
  const doc: PDFDocumentProxy = await loadingTask.promise;

  if (isCancelled()) {
    await loadingTask.destroy();
    return null;
  }

  const firstPage = await doc.getPage(1);
  const baseViewport = firstPage.getViewport({ scale: 1 });
  const effectiveScale = options.layout === 'grid' ? Math.min(options.scale, 0.55) : options.scale;

  const fragment = document.createDocumentFragment();
  const dpr = window.devicePixelRatio || 1;

  for (let pageNum = 1; pageNum <= doc.numPages; pageNum++) {
    const page = pageNum === 1 ? firstPage : await doc.getPage(pageNum);
    if (isCancelled()) {
      await loadingTask.destroy();
      return null;
    }

    const viewport = page.getViewport({ scale: effectiveScale });
    const wrapper = document.createElement('div');
    wrapper.className = 'pdf-page-frame';
    wrapper.dataset.page = String(pageNum);
    wrapper.style.width = `${viewport.width}px`;
    wrapper.style.height = `${viewport.height}px`;

    if (options.layout === 'grid' && options.onPageClick) {
      wrapper.classList.add('grid-clickable');
      const targetPage = pageNum;
      wrapper.addEventListener('click', () => options.onPageClick?.(targetPage));
    }

    const canvas = document.createElement('canvas');
    canvas.width = Math.floor(viewport.width * dpr);
    canvas.height = Math.floor(viewport.height * dpr);
    canvas.style.width = `${viewport.width}px`;
    canvas.style.height = `${viewport.height}px`;

    await page.render({
      canvas,
      viewport,
      transform: dpr !== 1 ? [dpr, 0, 0, dpr, 0, 0] : undefined,
    }).promise;
    wrapper.appendChild(canvas);

    // 1 cm Grid overlay
    if (options.guides.showGrid && options.layout !== 'grid') {
      const grid = document.createElement('div');
      grid.className = 'pdf-overlay-grid';
      const cmPxX = viewport.width / A4_WIDTH_CM;
      const cmPxY = viewport.height / A4_HEIGHT_CM;
      grid.style.backgroundSize = `${cmPxX}px ${cmPxY}px`;
      wrapper.appendChild(grid);
    }

    // Format Profile Margin Guide overlay (exact % of A4)
    if (options.guides.showMargins && options.layout !== 'grid') {
      const margins = document.createElement('div');
      margins.className = 'pdf-overlay-margins';
      const topPct = (options.formatProfile.margin_top_cm / A4_HEIGHT_CM) * 100;
      const bottomPct = (options.formatProfile.margin_bottom_cm / A4_HEIGHT_CM) * 100;
      const leftPct = (options.formatProfile.margin_left_cm / A4_WIDTH_CM) * 100;
      const rightPct = (options.formatProfile.margin_right_cm / A4_WIDTH_CM) * 100;
      margins.style.top = `${topPct}%`;
      margins.style.bottom = `${bottomPct}%`;
      margins.style.left = `${leftPct}%`;
      margins.style.right = `${rightPct}%`;
      wrapper.appendChild(margins);
    }

    // Horizontal & Vertical cm Rulers
    if (options.guides.showRuler && options.layout !== 'grid') {
      const topRuler = document.createElement('div');
      topRuler.className = 'pdf-ruler-top';
      const cmPxX = viewport.width / A4_WIDTH_CM;
      for (let cm = 0; cm <= 21; cm++) {
        const tick = document.createElement('span');
        tick.className = 'pdf-tick-x';
        tick.style.left = `${cm * cmPxX}px`;
        if (cm % 2 === 0) tick.textContent = String(cm);
        topRuler.appendChild(tick);
      }
      wrapper.appendChild(topRuler);

      const leftRuler = document.createElement('div');
      leftRuler.className = 'pdf-ruler-left';
      const cmPxY = viewport.height / A4_HEIGHT_CM;
      for (let cm = 0; cm <= 29; cm++) {
        const tick = document.createElement('span');
        tick.className = 'pdf-tick-y';
        tick.style.top = `${cm * cmPxY}px`;
        if (cm % 2 === 0) tick.textContent = String(cm);
        leftRuler.appendChild(tick);
      }
      wrapper.appendChild(leftRuler);
    }

    // Page badge in Grid view
    if (options.layout === 'grid') {
      const badge = document.createElement('span');
      badge.className = 'pdf-grid-badge';
      badge.textContent = String(pageNum);
      wrapper.appendChild(badge);
    }

    fragment.appendChild(wrapper);
  }

  if (isCancelled()) {
    await loadingTask.destroy();
    return null;
  }

  container.replaceChildren(fragment);

  return {
    numPages: doc.numPages,
    basePageWidth: baseViewport.width,
    basePageHeight: baseViewport.height,
    destroy: () => loadingTask.destroy(),
  };
}
