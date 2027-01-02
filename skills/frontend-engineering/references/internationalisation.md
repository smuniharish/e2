# Internationalisation

Build the interface so any supported locale can be added by translating catalogues, not by changing code. This reference covers the engineering side; translation quality and market fit need native-speaker review.

## 1. Text, encoding and locale identifiers

- Use UTF-8 end to end: source files, HTML (`<meta charset="utf-8">` and the HTTP `Content-Type`), APIs, databases and logs. The HTTP header overrides the in-document declaration, so check both.
- Treat strings as Unicode text, not bytes or UTF-16 code units. Truncate, count and reverse by grapheme cluster (`Intl.Segmenter`), never with `slice` on arbitrary indices, or emoji and combining marks break.
- Normalise user input (usually NFC) before comparing or storing identifiers.
- Identify locales with BCP 47 language tags (`fr`, `pt-BR`, `zh-Hant-TW`, `sr-Latn`). Subtags come from the IANA Language Subtag Registry; use the shortest tag that carries the distinction you need. Conventional case is lowercase language, title-case script and uppercase region.
- Keep language, region, currency and time zone as separate settings. A user can read German, live in Switzerland, pay in euros and be in a different time zone today.
- Set `lang` on the root element, and on any inline content in another language, so screen readers, hyphenation and font selection work.

## 2. Locale negotiation

1. Start from an explicit user choice (account setting or locale in the URL path), then the browser's ordered `Accept-Language` or `navigator.languages`, then a default.
2. Match against the locales you actually ship, with fallback through parents (`pt-BR` to `pt` to the default), and never fall back silently to a different script.
3. Put the locale in the URL for public pages so links, caches and search engines see one language per URL; add `hreflang` alternates and `Vary: Accept-Language` only where responses really vary by header.
4. Pass the negotiated locale explicitly to every `Intl` call and server formatter. Omitting it uses the runtime default, which differs between server and browser and causes hydration mismatches.
5. Let users change the locale at any time; persist it and do not guess it from IP address alone.

## 3. Messages with ICU MessageFormat

- Externalise every user-visible string, including `alt`, `aria-label`, titles, validation errors, emails and notifications, into catalogues keyed by stable identifiers.
- Write each message as one translatable unit with named placeholders. Never build sentences by concatenating fragments, because translators must be able to reorder them.
- Use `plural` for counts and `select` for gender or other fixed choices. Put `select` outside and at most one `plural` inside, and write full sentences in every branch.
- Plural categories come from Unicode CLDR: `zero`, `one`, `two`, `few`, `many` and `other`. English needs only `one` and `other`, while Arabic uses all six. `other` is always required, and translators add the categories their language needs.
- Use `#` or a formatted argument for the number inside plural branches, and explicit `=0` branches only when the wording genuinely differs.
- Use the typographic apostrophe `’` in human-readable text; the ASCII apostrophe is a quoting character in ICU syntax.
- Give translators context: a description, the placeholders' meaning and maximum length, and a screenshot or story where layout is tight.
- The MessageFormat 2 syntax is being standardised. Stay on the library's supported syntax and plan migration deliberately.

```js
// Catalogue entry (en)
// "cart.summary": "{count, plural, =0 {Your basket is empty.} one {You have # item in your basket.} other {You have # items in your basket.}}"
// Catalogue entry (en), gender outside, plural inside
// "share.invite": "{gender, select, female {{name} shared {count, plural, one {# photo} other {# photos}} with you on her album.} male {{name} shared {count, plural, one {# photo} other {# photos}} with you on his album.} other {{name} shared {count, plural, one {# photo} other {# photos}} with you on their album.}}"
```

## 4. Formatting with `Intl`

| Need | API | Notes |
|---|---|---|
| Numbers, percentages, units, compact numbers | `Intl.NumberFormat` | Grouping and decimal separators and digits vary; never hand-format. |
| Money | `Intl.NumberFormat` with `style: "currency"` and an explicit `currency` | Currency comes from the data, not the user's locale. Keep amounts in minor units or decimals, not floats. |
| Dates and times | `Intl.DateTimeFormat` with `dateStyle`/`timeStyle` or component options, and `timeZone` | Use an IANA zone name. The default is the runtime's zone, which on a server is rarely the user's. |
| Relative times | `Intl.RelativeTimeFormat` | "in 3 days", "yesterday" with `numeric: "auto"`. |
| Plural category selection outside messages | `Intl.PluralRules` | `select()` returns a CLDR category; `type: "ordinal"` for 1st, 2nd. |
| Lists | `Intl.ListFormat` | Conjunctions and separators differ by language. |
| Names of languages, regions, currencies | `Intl.DisplayNames` | Do not maintain your own translated tables. |
| Sorting and searching | `Intl.Collator` | Order differs by language (German sorts `ä` with `a`, Swedish after `z`); use `sensitivity: "base"` for accent- and case-insensitive matching. |
| Word, sentence and grapheme breaks | `Intl.Segmenter` | Needed for scripts without spaces, such as Thai and Japanese. |
| Locale parsing and canonicalising | `Intl.Locale` | Reads script, region and `-u-` extensions such as calendar and numbering system. |

- Create formatter instances once per locale and option set and reuse them; construction is comparatively expensive.
- Parse user-entered numbers and dates with a locale-aware parser or a structured input, not `parseFloat` on a localised string.
- Format on the server and client with the same locale, zone and ICU data version, or render timestamps on the client only.

## 5. Time zones

- Store and transmit instants in UTC (ISO 8601 with offset); store the IANA zone name alongside any future local-time event, such as a meeting at 09:00 in `Europe/Paris`.
- Convert to local time only at display, using the user's chosen zone.
- Never store fixed offsets for future events; daylight-saving rules change.
- Backend handling of zones, DST gaps and overlaps is in `backend-engineering` (date, time and time zones reference).

## 6. Bidirectional text and RTL layout

- Set `dir="rtl"` and `lang` on the root element for right-to-left locales such as Arabic, Hebrew, Persian and Urdu. Set direction with the `dir` attribute, not CSS `direction`, and do not infer direction from the language tag alone.
- Use CSS logical properties and values (`margin-inline-start`, `padding-inline-end`, `inset-inline-start`, `text-align: start`) instead of left and right, so the layout mirrors without a separate stylesheet.
- Wrap user-supplied or run-time inserted text whose direction is unknown in `<bdi>` or an element with `dir="auto"`, and use `dir="auto"` on text inputs and textareas. Opposite-direction phrases that start or end with punctuation or numbers are the usual source of garbled display.
- Mirror directional icons (back, forward, progress) but not icons that represent real objects or media controls with a physical meaning; review each icon.
- Test with real RTL strings, including mixed-direction content such as URLs, product codes and phone numbers inside RTL sentences.

## 7. Layout for expansion and scripts

- Translated text is usually longer than English. Short strings expand the most; labels under about 10 characters can double or triple. Compound words in German, Finnish and Dutch may not wrap.
- Let text wrap and containers grow; avoid fixed widths, fixed heights and text in images. Test truncation with an accessible full value (tooltip or expandable region) rather than clipping.
- Chinese, Japanese and Korean text needs suitable fonts, line heights and line-breaking rules; vertical text, if supported, needs `writing-mode`.
- Do not embed assumptions about name order, address formats, phone formats, first day of the week, calendars or number systems in forms or validation.

## 8. Pseudo-localisation

Run a pseudo-locale in development and CI before real translations exist.

- Replace ASCII letters with accented look-alikes to reveal hard-coded strings (anything unaccented was not externalised) and encoding faults.
- Pad each string by roughly 30 to 50 percent, more for short strings, to expose clipping and overflow.
- Wrap strings in visible delimiters such as `[` and `]` to expose truncation and concatenation.
- Provide an RTL pseudo-locale that applies `dir="rtl"` and reverses or mirrors text to test layout mirroring.
- Run visual regression and end-to-end tests under the pseudo-locales as well as the source locale.

## 9. Translation workflow and release gates

1. **Source freeze:** set a string freeze date before each release; after it, source string changes need an explicit exception so translators are not chasing a moving target.
2. **Extraction:** extract messages automatically from code into the source catalogue; reject hard-coded literals with a lint rule.
3. **Change handling:** changing a source message's meaning requires a new key or invalidating its translations; fixing a typo should not.
4. **Translation:** send catalogues with context to the translation system; use professional or native-speaker review for legal, financial, medical and marketing text.
5. **Import and checks:** run the automated checks below in CI on every import.
6. **Review in context:** check translated builds on real screens, including RTL and the longest locale.
7. **Release decision:** the release owner decides whether to ship with untranslated strings falling back to the default locale, or to hold the locale.

## 10. Automated catalogue checks

| Check | Fails when |
|---|---|
| Completeness | A key in the source catalogue is missing from a shipped locale, or a locale has stale keys no longer in the source. Report the missing percentage per locale. |
| Syntax | A message does not parse as ICU MessageFormat. |
| Placeholder integrity | The set of placeholder names differs between source and translation, or a translation adds unknown arguments. |
| Plural coverage | A plural message lacks `other`, or lacks a category that `new Intl.PluralRules(locale).resolvedOptions().pluralCategories` reports for that locale. |
| Markup integrity | Rich-text tags in the translation do not match the source. |
| Length | A translation exceeds a declared maximum length for a constrained slot. |
| Runtime missing key | A test renders key screens in each locale with the library's missing-message handler set to throw, so missing keys fail tests instead of showing raw identifiers. |

```ts
// Placeholder and plural coverage check (sketch; use the ICU parser your i18n library ships)
import { parse, TYPE, type MessageFormatElement } from "@formatjs/icu-messageformat-parser";

function collect(els: MessageFormatElement[], names = new Set<string>(), plurals: Record<string, string>[] = []) {
  for (const el of els) {
    if ("value" in el && el.type !== TYPE.literal) names.add(String(el.value)); // arguments and tag names
    if (el.type === TYPE.plural) plurals.push(Object.fromEntries(Object.keys(el.options).map((k) => [k, k])));
    if ("options" in el) for (const o of Object.values(el.options)) collect(o.value, names, plurals);
    if (el.type === TYPE.tag) collect(el.children, names, plurals);
  }
  return { names, plurals };
}

export function checkMessage(locale: string, key: string, source: string, target: string): string[] {
  const s = collect(parse(source)), t = collect(parse(target));
  const errors: string[] = [];
  for (const n of s.names) if (!t.names.has(n)) errors.push(`${locale}:${key} missing {${n}}`);
  for (const n of t.names) if (!s.names.has(n)) errors.push(`${locale}:${key} unknown {${n}}`);
  const needed = new Intl.PluralRules(locale).resolvedOptions().pluralCategories;
  for (const p of t.plurals) {
    if (!("other" in p)) errors.push(`${locale}:${key} plural lacks other`);
    for (const c of needed) if (!(c in p)) errors.push(`${locale}:${key} plural lacks ${c}`);
  }
  return errors;
}
```

Rich-text tag names are collected with the arguments, so mismatched tags are reported too. Treat the sketch as a starting point: verify the parser's element types against the installed version, and skip the category check for plural branches that use only exact `=n` matches by design.

## 11. Review checklist

- [ ] No hard-coded user-visible strings; pseudo-locale shows every string accented and padded.
- [ ] Every message is a full sentence with named placeholders; no concatenation.
- [ ] Plurals and gender use ICU `plural` and `select`; catalogue checks pass for every locale.
- [ ] Numbers, currency, dates, lists and sorting use `Intl` with the negotiated locale and explicit time zone.
- [ ] `lang` and `dir` set correctly; logical CSS properties; `bdi` or `dir="auto"` around unknown-direction text.
- [ ] Layouts tolerate expansion and RTL; visual tests run under pseudo-locales.
- [ ] Locale in the URL for public content; server and client use the same locale and zone.
- [ ] String freeze, translation context and release decision for incomplete locales are documented.
