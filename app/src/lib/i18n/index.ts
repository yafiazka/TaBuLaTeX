import en from './en.json';
import id from './id.json';

export type Locale = 'en' | 'id';
export type LocalePreference = 'auto' | Locale;
export type MessageKey = keyof typeof en;

export const LOCALES: Record<Locale, Record<MessageKey, string>> = {
  en,
  id,
};

export function detectSystemLocale(navigatorLang?: string): Locale {
  const lang = (
    navigatorLang ??
    (typeof navigator !== 'undefined' ? navigator.language : 'en')
  ).toLowerCase();
  if (lang.startsWith('id')) {
    return 'id';
  }
  return 'en';
}

export function resolveLocale(preference: LocalePreference, navigatorLang?: string): Locale {
  if (preference === 'auto') {
    return detectSystemLocale(navigatorLang);
  }
  return preference;
}

export function translate(
  locale: Locale,
  key: MessageKey,
  params?: Record<string, string | number>
): string {
  const table = LOCALES[locale] ?? LOCALES.en;
  let template = table[key] ?? LOCALES.en[key] ?? key;
  if (params) {
    for (const [paramKey, value] of Object.entries(params)) {
      template = template.replaceAll(`{${paramKey}}`, String(value));
    }
  }
  return template;
}
