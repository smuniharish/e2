# Developer ecosystem programme

Load this reference when a product opens an API, SDK, plug-in model or marketplace to external developers and the organisation needs a programme around it: which developers to attract, how they progress from sign-up to production, how integration partners are tiered, and how marketplace quality is kept. Partner economics are in [partner-programme-and-economics.md](partner-programme-and-economics.md); the technical developer surface (sandbox, keys, limits, versioning) belongs to `platform-engineering` and `api-engineering`; developer-facing positioning and launch to `product-marketing`.

## 1. Decide the marketplace model

| Model | Who can publish | Quality mechanism | Fits when |
| --- | --- | --- | --- |
| Curated | Only reviewed and approved partners | Review before listing: security, data access, support commitment | Integrations touch sensitive data, or buyers expect the vendor to stand behind every listing |
| Open | Any registered developer | Discovery ranking, ratings, install counts, verified-publisher badges, moderation and takedown after publication | Long-tail needs are large and the vendor cannot review every use case |
| Hybrid | Open listing with a reviewed "verified" or "certified" tier | Both: baseline automated checks for all, manual review for the badge | Most growing ecosystems; lets volume grow while buyers can filter for trust |

Record the decision with the risks accepted. An open marketplace still needs minimum automated checks (declared permissions, privacy policy link, working install), a reporting route for users, and a takedown process with a named owner.

## 2. Developer journey stages and metrics

Define each stage by an observable event so it can be counted, and measure conversion between stages rather than sign-up totals.

| Stage | Entry event | Primary metric | Typical blockers to investigate |
| --- | --- | --- | --- |
| Discover | Visit to developer portal or docs | Qualified visitors by source | Docs not indexed by search, unclear value statement |
| Sign up | Account or API key created | Sign-up to first call rate | Long approval, credit card required for sandbox |
| First success | First successful authenticated API call or first plug-in build | Median time to first successful call | Confusing authentication, missing quick start, sample code that does not run |
| Build | Repeated calls over several days, or a test install | Share of sign-ups still active after 14 or 30 days | Missing endpoints, rate limits hit in development, poor error messages |
| Production | Traffic from a production key, or a published listing | Share of active builders reaching production; time from first call to production | Review queue, security questionnaire, pricing uncertainty |
| Grow | Production usage growing or new integrations | Monthly active developers and active production integrations | Breaking changes, deprecation without notice, lack of co-marketing |

Treat time to first successful call as the leading indicator of documentation and onboarding quality. Sign-ups, portal visits and community member counts are vanity metrics unless they move the later stages.

## 3. Documentation tiers

Organise developer documentation by what the reader is trying to do (the Diataxis model separates tutorials, how-to guides, reference and explanation):

- **Quick start (tutorial):** one path from sign-up to the first successful call in minutes, tested on a clean machine for each supported language at every release.
- **How-to guides:** task recipes for the ten most common integration jobs, taken from support tickets and search logs.
- **Reference:** generated from the API description (for example OpenAPI), complete, versioned and matching production behaviour; every error code documented with the fix.
- **Explanation:** concepts such as authentication model, data model, rate-limit policy and webhooks delivery guarantees.

Run a documentation test before each launch: a developer who has not seen the product follows the quick start, and the time and every point of confusion are recorded.

## 4. Community and support routing

| Question type | Route | Response owner |
| --- | --- | --- |
| How do I, best practice, sample code | Public forum or community channel | Community, with developer relations monitoring and answering unanswered posts within an agreed time |
| Bug, outage, unexpected error with request id | Support ticket | Support engineering, under the published support terms |
| Account, billing, data or security issue | Private support ticket, never public | Support; security reports go to the vulnerability disclosure route |
| Feature request | Public tracker or forum tag | Product, with status updated when decided |

Publish the routing rules where developers ask questions. Move any post containing credentials, personal data or a security issue out of public channels and tell the poster why. Feed recurring forum questions into the how-to guides.

## 5. Integration partner tiers

Keep two tiers until the programme has enough partners to justify more:

| Tier | Requirements | Benefits |
| --- | --- | --- |
| Registered | Accepted terms, working integration, privacy policy, support contact | Listing, sandbox, community support |
| Strategic or certified | Passed technical and security review, agreed support levels, minimum shared-customer count or usage, named partner contact | Badge, higher rate limits, early access to changes, co-marketing, named partner manager |

Review strategic partners quarterly against the partner scorecard and demote partners who no longer meet the requirements; record the reason.

## 6. Programme health review

Monthly: stage conversion rates and time to first call; active production integrations and their share of customer retention or revenue where measurable; top documentation pages with high exit or low success; forum questions unanswered past target; marketplace reports and takedowns; upcoming breaking changes and the partners affected.

Where community health matters (open-source SDKs or community-maintained plug-ins), track contributor activity and responsiveness, such as time to first response on issues and pull requests, rather than star counts.

## 7. Failure modes

- Launching a marketplace with no moderation owner, then discovering malicious or abandoned listings after customer harm.
- Measuring success by sign-ups while most developers never make a successful call.
- Quick starts that are not tested on every release and silently break.
- Routing everything to a community forum, so paying customers with outages wait for volunteers.
- Breaking API changes without a deprecation period, destroying partner trust.
- Too many partner tiers with benefits that cost more to run than they return.
