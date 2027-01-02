# Email deliverability and lifecycle flows

Extends the authentication and bulk-sender requirements in [measurement-and-experimentation.md](measurement-and-experimentation.md) §5. Consent, unsubscribe and lawful-contact rules there apply to everything below.

## 1. Layered deliverability diagnosis

Work through the layers in order; a lower layer cannot be fixed by changing a higher one.

1. **Authentication.** SPF, DKIM and DMARC pass and align for the visible From domain. Common SPF faults:
   - more than one SPF record on a domain (the check must select exactly one; two records produce a permanent error);
   - more than 10 DNS-querying mechanisms or modifiers (`include`, `a`, `mx`, `ptr`, `exists`, `redirect`) in total, counting nested includes, which also yields a permanent error. Remove unused senders or move streams to subdomains rather than flattening by hand without an owner for upkeep.
2. **Reputation.** Domain and IP reputation and complaint rate in mailbox-provider tools (for example, Gmail asks bulk senders to keep the reported spam rate below 0.1% and never reach 0.3%). Check for blocklist listings.
3. **List quality.** Source of addresses, bounce rate, spam-trap signals, share of long-inactive recipients.
4. **Content and sending pattern.** Only after the layers above: broken links, link-domain reputation, image-only messages, misleading subject lines, sudden volume spikes.

**Measure placement, not "delivered".** A sending platform's "delivered" means accepted by the receiving server, not placed in the inbox. Use seed or panel placement tests and provider postmaster data. Treat open rates as unreliable, because privacy features pre-load images and some providers do not report opens; decide on clicks, conversions and complaints.

**Stream separation.** Send marketing, transactional and product notifications from separate subdomains (and, at volume, separate IPs) so a marketing problem does not block password resets.

**New domain or IP ramp.** Start with the most engaged recipients at low volume and increase gradually (for example, roughly doubling daily or weekly), holding or rolling back when complaints, bounces or deferrals rise above the thresholds set in advance.

**Bounces.** Suppress hard bounces (address does not exist) after the first occurrence; retry soft bounces (mailbox full, temporary failure) and suppress after a set number of consecutive soft bounces.

**Blocklist remediation.** Find and fix the cause first (compromised form, bought or old list, spike), then request delisting, then re-ramp volume from engaged recipients. Delisting without fixing the cause repeats.

**Sunset policy.** Run a re-engagement sequence for long-inactive recipients, then suppress (keep the address on a suppression list so it is not re-imported) rather than delete.

## 2. Lifecycle flow design

Specify each automated flow before building it:

| Field | Content |
|---|---|
| Goal | One goal per flow (for example, first project created), with the metric that shows it |
| Trigger | Event or state that enters a person into the flow |
| Suppression | Who must never receive it (already did the action, opted out, open support case, in another higher-priority flow, recent purchase) |
| Steps | Message sequence with delays; each message has one primary call to action |
| Escalation | What changes if there is no response (channel, offer, human contact), with limits |
| Exit | Events that end the flow immediately (goal reached, unsubscribe, complaint, conversion) |
| Holdout | A randomly held-out group that receives nothing, so the flow's incremental effect can be measured |
| Owner and review date | |

- **Collision rules:** a global frequency cap per person per day and week; priority order between flows (transactional over lifecycle over promotional); a person is in only one promotional flow at a time.
- **Incentives:** escalate offers only when the holdout shows the flow without an incentive underperforms; cap discount frequency so customers do not learn to wait for them.
- **Segmentation:** recency, frequency and monetary value, plus lifecycle stage, drive which flows apply.
- **Message anatomy:** recognisable sender name and address; subject and preview text that state the content honestly; one primary action; visible unsubscribe in the body plus one-click unsubscribe headers for marketing mail; a plain-text version.
- **Evaluate on clicks, conversions and incremental lift against the holdout,** not opens.
- **Default maps** to adapt: welcome (3 to 5 messages over two weeks), onboarding by activation milestone, abandoned cart or checkout (1 to 3 messages within days), post-purchase (confirmation, usage tips, review request), win-back (2 to 3 messages, then sunset).
