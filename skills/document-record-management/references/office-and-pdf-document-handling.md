# Office and PDF document handling

Use when creating, editing, converting, extracting from or assembling word-processing and PDF documents that will be delivered, filed as records or relied on by others. It is tool-neutral: pick any library or application that supports the operations below and can be verified. Retention, holds and migration are in the other reference files.

## 1. Word-processing packages (DOCX and similar)

A DOCX file is a ZIP package of XML parts with relationships and content types (Office Open XML, ECMA-376 / ISO/IEC 29500; the packaging rules are the Open Packaging Conventions).

- **Edit through a structure-aware tool** rather than text replacement on raw XML; text in one visible run can be split across several XML runs, and blind replacement breaks formatting, fields or the package.
- **Tracked changes integrity.** When a document is under review, keep tracked-change mode on for your edits, attribute them to the agreed author name, and never silently accept or reject other people's changes. Before delivery, check that: every insertion and deletion is attributed; comments are anchored to existing text; no changes were lost in conversion; and the "final" view reads correctly. Deliver a clean copy only when asked, and keep the tracked version.
- **Package validation** after any programmatic edit: the file opens as a ZIP; all parts referenced by relationships exist and there are no orphaned parts; the content-types list covers every part; XML is well-formed and, where a schema validator is available, valid; embedded media and fonts resolve; and the file opens without a repair prompt in at least one mainstream application.
- **Fields and references:** update tables of contents, cross-references, numbering and page counts before rendering; stale fields are a common error.
- **Metadata and hidden content:** review author, company, comments, hidden text, revision history and custom properties before external release; remove what should not leave.

## 2. PDF operations

| Task | Approach | Verify |
|---|---|---|
| Text extraction | Extract from the text layer in reading order; keep page numbers for traceability | Spot-check against the rendered page; ligatures, hyphenation, columns and headers or footers often come out wrong |
| Tables | Use a table-aware extractor or extract by coordinates; treat output as a draft | Reconcile row counts and totals with the rendered page |
| Scanned pages (OCR) | Detect pages with no text layer; OCR them with the correct language; keep the image with an invisible text layer so the visual stays authoritative | Record OCR confidence or sample accuracy; numbers, names and dates are checked by a person when they matter |
| Forms | Fill named fields programmatically; flatten only when no further editing is intended, and keep an unflattened copy | Each field value appears on the rendered page; required fields are complete |
| Merge and split | Preserve page order, rotation, bookmarks and links where needed; record the source file and page range of every output page | Page count and a page-by-page mapping match the plan |
| Metadata | Set title, author, subject and language; strip private metadata before external release | Read metadata back from the output |
| Protection | Use password encryption or permissions only when required, with keys managed outside the document; permissions flags are advisory for many readers and are not access control; redaction must remove content, not cover it | After redaction, search and extract text to prove the content is gone |
| Generation | Generate from a structured source (template plus data) rather than editing output PDFs; embed fonts; for archiving, produce an archival profile (PDF/A) when the records schedule requires it; for accessibility, produce tagged PDF with headings, reading order, alternative text, table markup and language | Validate against the chosen profile with a validator; check tags and reading order |

## 3. Render and inspect before delivery

**Should:** Render every delivered page (or, for very long documents, every page type plus a documented sample) to images and look at them, because a file can be structurally valid and still look wrong.

Check for:
- clipped or overflowing text, text running off the page or hidden behind images;
- tables split badly across pages, missing header rows, misaligned columns, wrong totals;
- missing or substituted glyphs (boxes, question marks), wrong fonts, broken ligatures or right-to-left text;
- inconsistent spacing, orphaned headings, blank pages, wrong page size or orientation;
- images missing, low resolution or mis-scaled; charts that do not match their data;
- headers, footers, page numbers, dates and version labels correct;
- for edited documents, compare the rendering before and after the edit and explain every visual difference.

Record what was inspected (pages, renderer used) with the delivery, and say which pages were not inspected.
