import { describe, expect, it } from 'vitest';
import en from './en.json';
import id from './id.json';
import { detectSystemLocale, resolveLocale, translate } from './index';

function extractPlaceholders(value: string): string[] {
  const matches = value.match(/\{[a-zA-Z0-9_]+\}/g) ?? [];
  return [...new Set(matches)].sort();
}

describe('i18n locales', () => {
  const enKeys = Object.keys(en).sort();
  const idKeys = Object.keys(id).sort();

  it('has identical key sets across en and id', () => {
    const missingInId = enKeys.filter((k) => !(k in id));
    const missingInEn = idKeys.filter((k) => !(k in en));
    expect(missingInId).toEqual([]);
    expect(missingInEn).toEqual([]);
  });

  it('has non-empty values and matching placeholders for every key', () => {
    for (const key of enKeys) {
      const enVal = en[key as keyof typeof en];
      const idVal = id[key as keyof typeof id];
      expect(enVal.trim().length, `empty en value for ${key}`).toBeGreaterThan(0);
      expect(idVal.trim().length, `empty id value for ${key}`).toBeGreaterThan(0);
      expect(
        extractPlaceholders(idVal),
        `mismatched placeholders for ${key}`
      ).toEqual(extractPlaceholders(enVal));
    }
  });

  it('detects OS locale and applies manual overrides', () => {
    expect(detectSystemLocale('id-ID')).toBe('id');
    expect(detectSystemLocale('en-US')).toBe('en');
    expect(resolveLocale('auto', 'id')).toBe('id');
    expect(resolveLocale('en', 'id-ID')).toBe('en');
    expect(resolveLocale('id', 'en-US')).toBe('id');
  });

  it('interpolates parameters cleanly', () => {
    expect(translate('en', 'pdf.pageOf', { current: 2, total: 10 })).toBe('Page 2 of 10');
    expect(translate('id', 'pdf.pageOf', { current: 2, total: 10 })).toBe('Halaman 2 dari 10');
  });
});
