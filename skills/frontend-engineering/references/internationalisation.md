# Internationalisation

Build the interface so any supported locale can be added by translating catalogues, not by changing code. This reference covers the engineering side; translation quality and market fit need native-speaker review. Standards status last reviewed 2027-01-02 (CLDR 49 current).

## 1. Text, encoding and locale identifiers

- Use UTF-8 end to end: source files, HTML (`<meta charset="utf-8">` and the HTTP `Content-Type`), APIs, databases and logs. The HTTP header overrides the in-document declaration, so check both.
- Treat strings as Unicode text, not bytes or UTF-16 code units. Truncate, count and reverse by grapheme cluster (`Intl.Segmenter`), never with `slice` on arbitrary indices, or emoji and combining marks break.
- Normalise user input (usually NFC) before comparing or storing identifiers. See the normalisation notes below.
- Identify locales with BCP 47 language tags (`fr`, `pt-BR`, `zh-Hant-TW`, `sr-Latn`). Subtags come from the IANA Language Subtag Registry; use the shortest tag that carries the distinction you need. Conventional case is lowercase language, title-case script and uppercase region.
- Keep language, region, currency and time zone as separate settings. A user can read German, live in Switzerland, pay in euros and be in a different time zone today.
- Set `lang` on the root element, and on any inline content in another language, so screen readers, hyphenation and font selection work.

### Unicode normalisation and look-alikes

The same visible text can have several code-point sequences: `é` can be one precomposed code point or `e` followed by a combining acute accent. Unicode Standard Annex #15 defines four normalisation forms.

| Form | What it does | Use for |
|---|---|---|
| NFC | Canonical decomposition, then recomposition | Default for storing and comparing text; the form most keyboards and the web already produce |
| NFD | Canonical decomposition | Processing that strips or inspects combining marks, then convert back to NFC |
| NFKC | Compatibility decomposition, then recomposition; folds variants such as full-width letters, ligatures and superscripts | Identifiers, usernames and search keys, together with case folding |
| NFKD | Compatibility decomposition | Search indexing pipelines that then drop marks |

- Normalise at trust boundaries (form input, API input, import), compare normalised values, and keep the user's original text for display when compatibility folding would change meaning (for example `x²` becomes `x2` under NFKC).
- String length, hashing, sorting and uniqueness checks all change with the form, so pick one per field and apply it everywhere, including in the database unique index.
- Normalisation does not make look-alikes equal: Latin `a`, Cyrillic `а` and Greek `α` stay distinct. For usernames, domain-like names and anything used to impersonate, apply the confusable detection and mixed-script restrictions in Unicode Technical Standard #39 through a maintained library, not a hand-made table.
- `String.prototype.normalize("NFC")` is available in browsers and Node.js; server languages have equivalents (Java `Normalizer`, Python `unicodedata.normalize`, ICU). Keep the Unicode version of client and server libraries close, because new characters normalise only in versions that know them.

## 2. Locale negotiation

1. Start from an explicit user choice (account setting or locale in the URL path), then the browser's ordered `Accept-Language` or `navigator.languages`, then a default.
2. Match against the locales you actually ship, with fallback through parents (`pt-BR` to `pt` to the default), and never fall back silently to a different script.
3. Use the platform matchers rather than hand-written string comparison: canonicalise requested tags with `Intl.getCanonicalLocales`, check coverage with each formatter's `supportedLocalesOf`, and choose between the `lookup` matcher (predictable parent fallback) and `best fit` (implementation-defined, can pick a closer related locale). Honour the quality values in `Accept-Language`, and keep `-u-` extensions the user chose, such as numbering system (`-u-nu-latn`) or hour cycle (`-u-hc-h23`), when you pass the locale on.
4. Put the locale in the URL for public pages so links, caches and search engines see one language per URL; add `hreflang` alternates and `Vary: Accept-Language` only where responses really vary by header.
5. Pass the negotiated locale explicitly to every `Intl` call and server formatter. Omitting it uses the runtime default, which differs between server and browser and causes hydration mismatches.
6. Let users change the locale at any time; persist it and do not guess it from IP address alone.

## 3. Messages with ICU MessageFormat

- Externalise every user-visible string, including `alt`, `aria-label`, titles, validation errors, emails and notifications, into catalogues keyed by stable identifiers.
- Write each message as one translatable unit with named placeholders. Never build sentences by concatenating fragments, because translators must be able to reorder them.
- Use `plural` for counts and `select` for gender or other fixed choices. Put `select` outside and at most one `plural` inside, and write full sentences in every branch.
- Use `selectordinal` (or `Intl.PluralRules` with `type: "ordinal"`) for ranks such as 1st, 2nd and 3rd. Ordinal categories differ from cardinal ones: English ordinals use `one`, `two`, `few` and `other`, while English cardinals use only `one` and `other`.
- CLDR supplies plural rules, not grammatical gender rules. Gender of a person comes from data the user provided, never from a name guess; always provide an `other` branch worded neutrally. Grammatical gender of nouns (for example an item type in French or German) is handled by the translator with `select` on a key you pass, so expose the noun's identity as an argument rather than pre-translated fragments.
- Plural categories come from Unicode CLDR: `zero`, `one`, `two`, `few`, `many` and `other`. English needs only `one` and `other`, while Arabic uses all six. `other` is always required, and translators add the categories their language needs.
- Use `#` or a formatted argument for the number inside plural branches, and explicit `=0` branches only when the wording genuinely differs.
- Use the typographic apostrophe `’` in human-readable text; the ASCII apostrophe is a quoting character in ICU syntax.
- Give translators context: a description, the placeholders' meaning and maximum length, and a screenshot or story where layout is tight.
- MessageFormat 2 (MF2) is a stable part of the CLDR specification (Unicode Technical Standard #35, Part 9, "MessageFormat"): it moved from final candidate to stable in CLDR 47 (March 2025), under a stability policy that later versions will not make valid messages invalid. Some functions and options are still marked Draft in the specification, and library support varies: ICU documents its MF2 formatter as a technical preview, and the JavaScript `Intl.MessageFormat` API is a TC39 proposal rather than a shipped built-in. Use MF2 where your library supports it in production, keep MF1 catalogues working, and migrate per catalogue with the automated checks in section 10 extended to the new syntax.

MF2 expresses the same choice with declarations and a matcher. A self-written example, equivalent to the first MF1 entry below:

```text
.input {$count :number}
.match $count
0   {{Your basket is empty.}}
one {{You have {$count} item in your basket.}}
*   {{You have {$count} items in your basket.}}
```

The selector must be a declared variable with a function annotation (`:number` here), exact keys such as `0` are checked before plural categories, and `*` is the required catch-all. MF1 equivalents:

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
- Run visual regression and end-to-end tests under the pseudo-locales as well as the source locale (see `testing-engineering` [screenshot and visual regression](../../testing-engineering/references/screenshot-and-visual-regression.md)).
- Use the pseudo-locale tags your platform reserves so they never collide with real locales; Android, for example, ships `en-XA` (accented, expanded) and `ar-XB` (right-to-left) pseudo-locales.
- Generate pseudo-translations mechanically from the source catalogue on every build, keeping placeholders, plural keywords and markup untouched, so the pseudo build also proves the message syntax survives a round trip.

## 9. Translation workflow and release gates

1. **Source freeze:** set a string freeze date before each release; after it, source string changes need an explicit exception so translators are not chasing a moving target. Schedule it from the translation lead time per locale (vendor turnaround plus in-context review), not from the code freeze, and publish it on the release calendar.
   - A soft freeze blocks new keys but allows fixes; a hard freeze allows only approved exceptions, each recorded with the affected locales and the fallback if translation is late.
   - Enforce the freeze in CI by diffing the source catalogue against the frozen snapshot and failing on unapproved changes.
2. **Extraction:** extract messages automatically from code into the source catalogue; reject hard-coded literals with a lint rule.
3. **Change handling:** changing a source message's meaning requires a new key or invalidating its translations; fixing a typo should not. Never reuse a retired key for a different message, and keep translation memory so unchanged sentences are not paid for or reviewed twice.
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
- [ ] Identifiers are normalised consistently (NFC, or NFKC with case folding for usernames) and look-alike checks follow UTS #39 where impersonation matters.
- [ ] MF2 is used only where the production library supports it; MF1 and MF2 catalogues pass the same checks.
