# Technical SEO patterns

Implementation patterns for crawl control, indexing directives, canonicalisation, redirects, sitemaps, internationalisation and migrations. Examples use `example.com`. Search-engine-specific limits are marked with a freshness line.

## 1. Crawl control with robots.txt

Placement and scope:
- One file per scheme, host and port at `/robots.txt`. `https://www.example.com/robots.txt` does not govern `https://shop.example.com/` or `http://www.example.com/`.
- Plain UTF-8 text. Lines are `field: value`; `#` starts a comment.
- Within the group that matches a crawler, the longest matching `allow` or `disallow` path wins; when an allow and a disallow match with equal specificity, allow wins. `*` matches any sequence of characters and `$` anchors the end of the URL path.
- A crawler uses only the single most specific `user-agent` group that matches it; groups are not merged with the `*` group unless several groups name the same agent.

Pattern:
```text
# Applies to all crawlers without a more specific group
User-agent: *
Disallow: /cart/
Disallow: /search?
Disallow: /*?sessionid=
Allow: /search?category=

Sitemap: https://www.example.com/sitemap-index.xml
```
Reading it: `/search?q=boots` is blocked, `/search?category=boots` is allowed (longer match), `/cart/` and everything below is blocked, any URL containing `?sessionid=` is blocked.

Rules of thumb:
- Never disallow CSS, JavaScript, images or API endpoints that rendering needs.
- Never use robots.txt to hide sensitive URLs or staging sites; use authentication. The file is public.
- Disallow prevents fetching, so any `noindex` on that URL will never be read.
- Status handling matters: if robots.txt returns server errors for a long period, a major engine pauses crawling of the host; a 404 is treated as "no restrictions".
- Fields such as `crawl-delay` are not supported by every engine; control crawl rate through the engine's own tools or by returning 429/503 briefly during overload.

Freshness: one major engine documents a 500 KiB processing limit for robots.txt and caches it for up to about 24 hours; check current search-engine documentation; last reviewed 2026-12.

## 2. Indexing directives

| Need | HTML | HTTP header (any file type) |
|---|---|---|
| Keep out of index, follow links | `<meta name="robots" content="noindex, follow">` | `X-Robots-Tag: noindex` |
| Do not show a snippet | `<meta name="robots" content="nosnippet">` | `X-Robots-Tag: nosnippet` |
| Remove after a date | `<meta name="robots" content="unavailable_after: 2027-06-30">` | `X-Robots-Tag: unavailable_after: 2027-06-30` |
| Target one crawler | `<meta name="googlebot" content="noindex">` | `X-Robots-Tag: googlebot: noindex` |

Header form is the only option for PDFs and other non-HTML files. For directive support and accepted date formats beyond `noindex`, confirm in each engine's documentation.

Use `noindex` for: internal search results, thin tag archives, thank-you pages, logged-in areas that are publicly reachable, filter combinations with no search demand. Do not use `noindex` to choose between duplicates; use canonicalisation.

## 3. Canonicalisation

Signals and when to use them:

| Method | Use when | Notes |
|---|---|---|
| 301 or 308 redirect | The duplicate URL no longer needs to serve users | Strongest consolidation; one hop |
| `rel="canonical"` link element | Duplicate must stay reachable (tracking parameters, sort orders, syndicated or print copies) | In `<head>` of server HTML; absolute URL |
| `Link: <url>; rel="canonical"` header | Non-HTML documents such as PDFs | Same rules as the element |
| Sitemap inclusion | Large sites, as a supporting signal | List only canonical URLs |
| Internal links | Always | Link to the canonical form everywhere |

```html
<!-- on https://www.example.com/shoes/trail-runner-2?utm_source=newsletter -->
<link rel="canonical" href="https://www.example.com/shoes/trail-runner-2">
```
```text
Link: <https://www.example.com/guides/sizing.pdf>; rel="canonical"
```

Canonical hygiene checks:
1. Canonical target returns 200, is indexable and is not itself canonicalised elsewhere (no chains).
2. Each canonical page carries a self-referencing canonical.
3. Only one canonical declaration per page (HTML and header must not disagree).
4. Canonical does not point to a URL fragment or a page in another language.
5. Paginated series: each page canonicalises to itself, not to page one, unless a view-all page genuinely contains all items.

## 4. Redirect selection

| Status | Meaning | Use |
|---|---|---|
| 301 | Moved permanently | Permanent URL changes; method may change to GET |
| 308 | Permanent redirect, method preserved | Permanent changes where POST must be preserved |
| 302 / 307 | Temporary | Short-lived moves, A/B routing, maintenance; do not use for migrations |
| 410 | Gone | Content intentionally removed with no replacement |
| 404 | Not found | Unknown or removed URLs without replacement |

Avoid: chains (A -> B -> C), loops, JavaScript or meta-refresh redirects for permanent moves, redirecting unrelated pages to the home page, redirecting to URLs blocked by robots.txt.

## 5. Sitemaps

```xml
<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <sitemap>
    <loc>https://www.example.com/sitemaps/products-1.xml.gz</loc>
    <lastmod>2026-12-01T09:00:00+00:00</lastmod>
  </sitemap>
  <sitemap>
    <loc>https://www.example.com/sitemaps/articles-1.xml.gz</loc>
    <lastmod>2026-12-15T07:30:00+00:00</lastmod>
  </sitemap>
</sitemapindex>
```
- Each sitemap file is limited to 50,000 URLs and 50 MB uncompressed; split and use an index beyond that.
- Absolute, canonical, 200-status, indexable URLs only. Excluded: redirects, `noindex`, non-canonical variants, error pages.
- `lastmod` only when it reflects a real, significant content change, as an ISO 8601 date or date-time; inaccurate values are ignored. One major engine ignores `priority` and `changefreq`.
- Split by page type (products, articles, locales) so indexing coverage can be read per segment.

Freshness: sitemap limits come from the sitemaps protocol and engine documentation; check current documentation; last reviewed 2026-12.

## 6. Internationalisation with hreflang

Choose a URL structure first: country-code domains (strong geotargeting, costly to run), subdomains, or subfolders (simplest to consolidate authority). Whatever the choice, annotate alternates explicitly; the folder or subdomain name is not read as a language signal.

HTML form (identical block on every locale version):
```html
<link rel="alternate" hreflang="en-GB" href="https://www.example.com/uk/pricing">
<link rel="alternate" hreflang="en-US" href="https://www.example.com/us/pricing">
<link rel="alternate" hreflang="en"    href="https://www.example.com/en/pricing">
<link rel="alternate" hreflang="de"    href="https://www.example.com/de/preise">
<link rel="alternate" hreflang="x-default" href="https://www.example.com/pricing">
```

Sitemap form (scales better for large sites):
```xml
<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:xhtml="http://www.w3.org/1999/xhtml">
  <url>
    <loc>https://www.example.com/de/preise</loc>
    <xhtml:link rel="alternate" hreflang="de" href="https://www.example.com/de/preise"/>
    <xhtml:link rel="alternate" hreflang="en" href="https://www.example.com/en/pricing"/>
    <xhtml:link rel="alternate" hreflang="x-default" href="https://www.example.com/pricing"/>
  </url>
  <url>
    <loc>https://www.example.com/en/pricing</loc>
    <xhtml:link rel="alternate" hreflang="de" href="https://www.example.com/de/preise"/>
    <xhtml:link rel="alternate" hreflang="en" href="https://www.example.com/en/pricing"/>
    <xhtml:link rel="alternate" hreflang="x-default" href="https://www.example.com/pricing"/>
  </url>
</urlset>
```

Rules: language code first (ISO 639-1), optional region (ISO 3166-1 alpha-2) - `en-GB` is valid, `en-UK` and `EU` are not; each page lists itself and all alternates; every target must return the annotation back; targets must be the canonical URL of that locale; do not combine one method's annotations with conflicting ones from another.

Reciprocity check (run on the crawl export; tested with synthetic data):
```python
def hreflang_errors(annotations: dict[str, dict[str, str]]) -> list[str]:
    """annotations maps page URL -> {hreflang code: target URL} as crawled."""
    errors = []
    for page, alts in annotations.items():
        if page not in alts.values():
            errors.append(f"{page}: missing self-reference")
        for code, target in alts.items():
            if code == "x-default":
                continue
            back = annotations.get(target)
            if back is None:
                errors.append(f"{page}: {code} target {target} not crawled or not annotated")
            elif page not in back.values():
                errors.append(f"{page}: no return link from {target}")
    return errors

crawl = {
    "https://www.example.com/de/preise": {"de": "https://www.example.com/de/preise",
                                          "en": "https://www.example.com/en/pricing"},
    "https://www.example.com/en/pricing": {"en": "https://www.example.com/en/pricing"},
}
print(hreflang_errors(crawl))
# ['https://www.example.com/de/preise: no return link from https://www.example.com/en/pricing']
```

Avoid forcing visitors (and crawlers) to a locale by IP or `Accept-Language` redirect on every URL; offer a selector and let "x-default" serve the chooser page.

## 7. Faceted navigation and parameters

Decide per facet type:
1. **Indexable landing facets** (for example category + brand with real demand): static, clean URLs, self-canonical, linked in navigation, in the sitemap.
2. **Refinements without demand** (sort, price slider, view mode, multi-select combinations): canonical to the parent category or `noindex`; generate links that crawlers do not need to follow (for example form controls rather than crawlable anchors) to avoid crawl traps.
3. **Session and tracking parameters**: never generate internally; canonicalise to the clean URL.

Test: a crawl limited to N levels should not discover an unbounded number of parameter URLs; count distinct URLs per template and alert on growth.

## 8. Site migration procedure

1. Inventory every old URL from crawl, sitemaps, analytics landing pages (last 12+ months), console performance data and external-link reports.
2. Build the map old -> new at template and page level; like-for-like content; record unmapped URLs with a decision (410, 404 or nearest equivalent).
3. Pre-launch on staging (authenticated): check that new URLs return 200, carry correct canonicals, hreflang, structured data and robots directives; remove any staging `noindex` from the release candidate.
4. Test the redirect map automatically: each old URL returns one 301/308 hop to a 200 page listed in the map; no chains, loops or redirects to blocked URLs.
5. Launch: deploy redirects with the new site, update internal links to final URLs, submit new sitemaps, keep the old sitemap temporarily so the engine recrawls old URLs and sees redirects, and register a domain change in the console when the host changes.
6. Monitor daily for the first weeks: 404 spikes, server errors, indexed counts per sitemap, impressions by page group, conversions. Keep redirects in place long term (at least a year; indefinitely for URLs with external links).
7. Roll back criteria agreed beforehand (for example widespread 5xx, de-indexing directives shipped, redirect failures above a threshold). Rolling back means restoring the previous site and removing or reversing the new redirects together, so that old URLs return 200 again and no redirect loops remain; the go or no-go and rollback decisions belong to the named migration owner.

Redirect-map validation outline (pure function over a recorded response table; run against staging responses captured by a crawler):
```python
def redirect_problems(mapping: dict[str, str], responses: dict[str, tuple[int, str | None]]) -> list[str]:
    """responses maps URL -> (status, Location or None) as observed."""
    problems = []
    for old, expected in mapping.items():
        status, location = responses.get(old, (None, None))
        if status not in (301, 308):
            problems.append(f"{old}: expected permanent redirect, got {status}")
            continue
        if location != expected:
            problems.append(f"{old}: redirects to {location}, expected {expected}")
        final_status, _ = responses.get(location, (None, None))
        if final_status != 200:
            problems.append(f"{old}: target {location} returns {final_status} (chain or error)")
    return problems
```

## 9. Rendering checks for JavaScript sites

- Compare the server HTML (view-source) with the rendered DOM from the engine's URL inspection tool. Title, meta robots, canonical, hreflang, primary content and navigation links should be present in both, with identical values.
- Links must be `<a href="...">` with resolvable URLs; click handlers alone are not crawled. Avoid fragment-only routes (`#/products`).
- Return real HTTP status codes from the server for missing routes; a single-page app that returns 200 for every path creates soft 404s. If that is impossible, inject `noindex` on error views.
- Lazy-loaded content must load without user interaction (for example on viewport entry), not only on scroll events or clicks.
- Do not serve crawlers different content from users (cloaking); dynamic rendering is a workaround, not a recommended architecture.

Freshness: rendering behaviour and tool names change; check current search-engine documentation; last reviewed 2026-12.

## Failure modes and troubleshooting
### Common failure modes
- **Disallow used to de-index** -> URLs stay indexed without content. Fix: allow crawl, add `noindex`, re-block only after removal if needed.
- **Staging `noindex` or disallow-all shipped to production** -> sudden de-indexing. Fix: release checks on robots meta, headers and robots.txt; protect staging with authentication.
- **Conflicting canonical signals** (canonical to A, sitemap lists B, internal links to C) -> engine chooses its own canonical. Fix: align all signals.
- **Canonical to a redirected, non-200 or `noindex` URL** -> hint ignored. Fix: canonical targets must be final, indexable 200 URLs.
- **hreflang without return links or pointing to non-canonical URLs** -> annotations ignored. Fix: generate the full reciprocal set from one locale table.
- **Redirect chains and blanket home-page redirects in migrations** -> lost signals and soft 404s. Fix: one-hop, like-for-like redirect map tested before cut-over.
- **Primary content or links rendered only after interaction** -> content invisible to the indexer. Fix: server-render; use real anchor links.
- **Structured data that does not match the page** (fabricated reviews, invisible questions) -> loss of rich-result eligibility or manual action.
- **Keyword stuffing, doorways and scaled thin pages** -> demotion. Fix: consolidate around intent.
- **Attributing every fluctuation to a search update** -> missed regressions. Fix: timeline releases and check technical signals first.

### Troubleshooting
| Symptom | Likely causes | First checks |
|---|---|---|
| Indexed though blocked by robots.txt | Disallow on pages that should carry `noindex` or be indexable | robots.txt rules vs intended state |
| Engine chose a different canonical | Conflicting signals, near-identical content | Canonical, internal links, sitemap, content diff |
| Many pages crawled but not indexed | Thin or duplicative pages, weak internal linking | Uniqueness, link depth, page value |
| Sharp impression drop on one date | Release regression, manual action, security issue, search update | Release log, manual-action and security reports, robots and status codes |
| Rich results disappeared | Feature retired, markup error, policy issue | Engine documentation changelog, rich-result test |
