# Structured data and page experience

Patterns for JSON-LD structured data with the schema.org vocabulary, rich-result caveats, and Core Web Vitals triage. All JSON blocks in this file were parsed as JSON during review; eligibility for a specific search feature still has to be confirmed in the engine's own testing tool.

## 1. Principles
- Mark up only what the page visibly shows; values must match the visible text (prices, ratings, dates, authors).
- Choose the most specific type that is true: `NewsArticle` or `BlogPosting` rather than `CreativeWork`; `Product` only on a page about one product.
- Put the markup on the page it describes. Duplicate pages may carry the same markup as their canonical.
- Prefer JSON-LD in a `<script type="application/ld+json">` element; it keeps markup separate from presentation and is easy to generate from the CMS data model.
- Use `@id` (a URL plus fragment, for example `https://www.example.com/#organization`) to give entities stable identifiers and link them across pages instead of repeating full objects.
- Structured data enables features; it does not guarantee them and is not a ranking shortcut. Misleading markup can lose rich-result eligibility through a manual action.

## 2. Site-level entities with `@graph`
Place once on the home page (and optionally site-wide):
```json
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "Organization",
      "@id": "https://www.example.com/#organization",
      "name": "Example Outdoor Ltd",
      "url": "https://www.example.com/",
      "logo": "https://www.example.com/assets/logo-512.png",
      "sameAs": [
        "https://www.linkedin.com/company/example-outdoor",
        "https://en.wikipedia.org/wiki/Example_Outdoor"
      ],
      "contactPoint": {
        "@type": "ContactPoint",
        "contactType": "customer support",
        "email": "support@example.com",
        "availableLanguage": ["en", "de"]
      }
    },
    {
      "@type": "WebSite",
      "@id": "https://www.example.com/#website",
      "url": "https://www.example.com/",
      "name": "Example Outdoor",
      "publisher": { "@id": "https://www.example.com/#organization" },
      "inLanguage": "en"
    }
  ]
}
```
Only list `sameAs` profiles the organisation actually controls or that are about it.

## 3. Article with author and breadcrumbs
```json
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "BlogPosting",
      "@id": "https://www.example.com/guides/layering-for-winter-hiking#article",
      "headline": "How to layer clothing for winter hiking",
      "description": "A practical layering system for sub-zero day hikes, with fabric choices and common mistakes.",
      "image": [
        "https://www.example.com/img/layering-1x1.jpg",
        "https://www.example.com/img/layering-4x3.jpg",
        "https://www.example.com/img/layering-16x9.jpg"
      ],
      "datePublished": "2026-11-02T08:00:00+00:00",
      "dateModified": "2026-12-10T14:30:00+00:00",
      "author": {
        "@type": "Person",
        "name": "Dana Reyes",
        "url": "https://www.example.com/authors/dana-reyes",
        "jobTitle": "Mountain guide"
      },
      "publisher": { "@id": "https://www.example.com/#organization" },
      "mainEntityOfPage": "https://www.example.com/guides/layering-for-winter-hiking",
      "inLanguage": "en"
    },
    {
      "@type": "BreadcrumbList",
      "itemListElement": [
        { "@type": "ListItem", "position": 1, "name": "Guides", "item": "https://www.example.com/guides" },
        { "@type": "ListItem", "position": 2, "name": "Layering for winter hiking" }
      ]
    }
  ]
}
```
Notes: the last breadcrumb item may omit `item` when it is the current page. `dateModified` changes only with substantive edits; bumping it for trivial changes undermines trust in dates. The author page should exist and describe the person's relevant experience.

## 4. Product with offer and genuine reviews
```json
{
  "@context": "https://schema.org",
  "@type": "Product",
  "@id": "https://www.example.com/shoes/trail-runner-2#product",
  "name": "Trail Runner 2",
  "description": "Lightweight trail-running shoe with a 6 mm drop and lugged outsole.",
  "sku": "TR2-BLK",
  "gtin13": "0123456789012",
  "brand": { "@type": "Brand", "name": "Example Outdoor" },
  "image": "https://www.example.com/img/tr2-black.jpg",
  "offers": {
    "@type": "Offer",
    "url": "https://www.example.com/shoes/trail-runner-2",
    "price": "129.00",
    "priceCurrency": "EUR",
    "availability": "https://schema.org/InStock",
    "itemCondition": "https://schema.org/NewCondition"
  },
  "aggregateRating": {
    "@type": "AggregateRating",
    "ratingValue": "4.4",
    "reviewCount": "87"
  }
}
```
Rules: price and availability must equal what the page shows at crawl time (generate from the same source as the page); `aggregateRating` only from genuine customer reviews collected on the site or a disclosed review platform, never self-authored or incentivised without disclosure; the GTIN must be the real identifier. Use enumeration URLs from schema.org for `availability` and `itemCondition`.

## 5. Embedding and validation
```html
<script type="application/ld+json">
{ "@context": "https://schema.org", "@type": "WebPage", "name": "Pricing" }
</script>
```
Validation pipeline:
1. Generate JSON from typed data, never by string concatenation; escape `</script>` sequences inside string values.
2. Parse every block as JSON in CI (any JSON parser) - this catches trailing commas, smart quotes and unescaped characters.
3. Validate against the vocabulary with a schema validator and against feature requirements with the engine's rich-result test on staging URLs.
4. Spot-check that each marked-up value appears on the rendered page.
5. Monitor the engine's enhancement reports for errors after release.

## 6. Rich-result status notes
Search features are added, changed and retired. Examples of change: FAQ rich results were first restricted to authoritative government and health sites and later stopped being shown at all by a major engine; how-to rich results were withdrawn earlier. Markup for retired features is harmless when truthful but should not be justified by expected visibility.

Freshness: rich-result feature availability changes frequently; check the engine's search-gallery and documentation-updates pages; last reviewed 2026-12.

## 7. Core Web Vitals thresholds
Assessed on field data at the 75th percentile of page loads, separately for mobile and desktop. A page or template passes only if all three metrics are "good".

| Metric | Measures | Good | Needs improvement | Poor |
|---|---|---|---|---|
| Largest Contentful Paint (LCP) | Loading of the main content | <= 2.5 s | > 2.5 s and <= 4.0 s | > 4.0 s |
| Interaction to Next Paint (INP) | Responsiveness across all interactions | <= 200 ms | > 200 ms and <= 500 ms | > 500 ms |
| Cumulative Layout Shift (CLS) | Visual stability | <= 0.1 | > 0.1 and <= 0.25 | > 0.25 |

INP replaced First Input Delay as the responsiveness metric in 2024. Field data comes from real-user monitoring or browser-collected public datasets; lab tools are for diagnosis and cannot by themselves show whether real users pass.

Freshness: metric set and thresholds are maintained by the browser vendor's web-performance programme and may evolve; check current Core Web Vitals documentation; last reviewed 2026-12.

## 8. Diagnosis table
| Failing metric | Break it down into | Typical causes | Typical fixes (owned by front-end engineering) |
|---|---|---|---|
| LCP | Time to first byte; resource load delay; resource load duration; element render delay | Slow server or uncached HTML; hero image discovered late (CSS background, lazy-loaded, injected by script); oversized images; render-blocking CSS/JS; client-side rendering of the hero | CDN and caching; hero as `<img>` in HTML with `fetchpriority="high"`, never lazy-loaded; responsive modern image formats; inline critical CSS; server rendering |
| INP | Input delay; processing time; presentation delay | Long main-thread tasks, heavy third-party scripts, large DOM, expensive re-renders, synchronous work in event handlers | Break up long tasks and yield to the main thread; defer non-critical work; reduce or delay third-party tags; virtualise long lists; give immediate visual feedback |
| CLS | Individual shift sources | Images and embeds without dimensions; late-injected banners, consent prompts or ads; web fonts swapping metrics; animations of layout properties | Set `width`/`height` or `aspect-ratio`; reserve space for dynamic slots; overlay rather than push content; font metric overrides; animate `transform` only |

Prioritise by template traffic multiplied by distance from the threshold. Re-measure after release; field data typically needs weeks to reflect a change because it aggregates a rolling window.

## 9. Acceptance checklist
- [ ] Every JSON-LD block parses and uses https schema.org context.
- [ ] Types are the most specific true types; required properties for each targeted feature present.
- [ ] Values match visible content; ratings and reviews are genuine and disclosed where incentivised.
- [ ] Entities linked with stable `@id` values; no contradictory duplicates on one page.
- [ ] Core Web Vitals reported per template and device at p75 with pass or fail per metric.
- [ ] Failing templates have a diagnosed sub-part, an owner and a measurable target.
