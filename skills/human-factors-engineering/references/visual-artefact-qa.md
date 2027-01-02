# Visual artefact design and QA

Use for posters, diagrams, slide decks, dashboards, themed documents and design handoffs. It applies the same task-first thinking as interfaces: the reader must find, understand and act on the message with the least effort and error.

## 1. Composition checklist
- **Hierarchy**: one primary message per page or slide; size, weight, position and contrast rank the elements in reading order. Squint test: blur the artefact and check that the primary element still dominates.
- **Alignment and grid**: place elements on a shared grid; align edges and baselines; avoid near-misses (elements almost but not quite aligned).
- **Spacing**: use a small spacing scale (for example multiples of one base unit); related items sit closer together than unrelated ones; keep consistent margins.
- **Palette**: a limited set of colours with a stated role for each (text, background, accent, status). Colour is never the only carrier of meaning; pair it with labels, shape or pattern.
- **Contrast**: text meets at least 4.5:1 against its background, or 3:1 for large text; graphical objects needed to understand content and interface component boundaries meet 3:1. Measure, do not judge by eye.
- **Typography**: at most two families; a size scale with clear steps; line length roughly 45 to 75 characters for body text; no text over busy imagery without a backing panel.
- **Density**: remove decoration that does not carry information; label data directly rather than through distant legends where possible.

## 2. Render and inspect before delivery
- **Should:** Render the final artefact in its delivery format (PDF, PNG, the presentation application, the target browser) and inspect every page or slide before handing it over. Source files and previews lie about overflow, font substitution, clipping and layering.
- Check for text overflow and clipping, overlapping elements, missing or substituted fonts, broken images, wrong page size or aspect ratio, unreadable small text at the intended viewing distance, and contrast failures.
- Inspect at the size it will be seen: projected slides from the back of the room, mobile screenshots at phone size, print at print size.
- Record what was inspected and how (renderer, version, pages checked) with the deliverable.

## 3. Slide decks
**Narrative**: write the storyline first as a list of action titles (each a full-sentence takeaway); reading only the titles should tell the story. One idea per slide; supporting detail goes in notes or an appendix.

**Templates**: start from the organisation's template and its layouts rather than restyling slides by hand. Use layout placeholders for titles and body text so that outline view, reading order and theme changes work. Do not paste content as images of text.

**Editing the file format safely** (PresentationML in Office Open XML, a ZIP package of XML parts linked by relationship files):
- The presentation part lists slides; each slide references a layout, each layout a master, and the master a theme. Relationship IDs and content types must stay consistent when adding, copying or removing parts.
- Prefer a maintained library or the application's own API over editing XML text. If editing parts directly, change only the elements you mean to change, keep namespaces, and update relationships and content types together.
- **Should:** Validate the edited package against the schema (for example with the Open XML SDK validator) and then open and render it in the target application before delivery. A file that opens in one viewer can still be repaired or rejected by another.
- Check reading order and alternative text for every non-decorative image, chart and diagram.

## 4. Themes and design tokens
- Express a theme as named design tokens (colour, typography, spacing, radius, elevation) with a type and value, and refer to tokens by name rather than copying raw values. Aliases let a semantic token (for example `color.text.primary`) point to a base token so a theme change flows everywhere.
- Apply tokens to every element in the artefact; after applying, search for hard-coded values that escaped the theme.
- **Should:** Before applying a new or changed theme to someone else's artefact, show a preview (a representative page or slide in the new theme alongside the current one, with contrast results) and get the owner's agreement. Applying a theme rewrites many elements at once and is tedious to undo.
- Keep the previous theme or a copy of the original so the change can be reversed.

## 5. Evidence labels and accessible handoff
Label each design decision or finding in research summaries and handoff notes:

| Label | Meaning |
|---|---|
| Observed | Seen in usability testing, analytics or field study; cite the session or data |
| Reported | Said by users or stakeholders but not observed |
| Assumed | A working assumption not yet tested; state how it will be tested |
| Standard | Required by an accessibility, brand or regulatory standard |

Handoff to engineering or production includes:
- Tokens and components used, with states (default, hover, focus, active, disabled, error) and responsive behaviour.
- Reading and focus order, headings structure, landmarks, accessible names and alternative text for images and icons.
- Contrast results for text and non-text elements, and target sizes for interactive controls.
- Motion and timing (with a reduced-motion alternative), error messages and recovery paths.
- Open questions and assumptions still to test, using the labels above.

See `accessibility-engineering` for conformance testing and assistive technology checks.
