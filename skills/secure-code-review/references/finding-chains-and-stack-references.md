# Finding chains and stack-specific references

Load this reference when several findings might combine into a larger attack, or when choosing which language- and framework-specific guidance to apply during a review. It extends the finding contract in [finding-contract-and-coverage.md](finding-contract-and-coverage.md).

## 1. Chaining findings

Individual findings are rated alone; attackers combine them. A chain is reported only when every link is shown to connect.

### Method
1. **Pair through handoffs.** For each confirmed or needs-validation finding, ask what its result gives an attacker (an identifier, a session, a file write, a request from a trusted host, code execution as a low-privilege user) and which other finding needs exactly that as a precondition. Feature handoffs are the usual joins: upload then render, invite then accept, export then import, webhook then job, support tooling then customer data.
2. **Find what limited each part.** Record why each finding was rated lower on its own (needs authentication, needs a known identifier, reflected only to self, limited to one tenant, requires user interaction). A chain matters only if another link removes that limit.
3. **Check every link shares context.** The output of one step must be usable by the next: the same object or resource, the same tenant or account, the same session or origin, and a feasible time window (token lifetimes, cache expiry, job schedules, race windows). A link that needs a different tenant's object or an expired token does not connect.
4. **Drop non-essential links.** Reduce the chain to the shortest sequence that still produces the result; extra steps inflate apparent complexity and hide which fix breaks it.
5. **Rate the chain separately.** List each part with its own rating and the chain with its own rating; do not replace the parts' ratings. With CVSS-style scoring, the chain typically takes the least-restrictive exploitability of its entry link and the most severe impact reached, and the analyst lists which findings form it.
6. **Label unproven links.** A link not demonstrated or proven by code reading is a hypothesis; the chain then has status `needs-validation`, names the missing fact, and carries no combined severity until confirmed.
7. **Fix at the cheapest break point,** and still fix each part; note which single fix breaks the chain so remediation can be sequenced.

### Chain record
```
Chain id: <id>   Status: confirmed | needs-validation
Links (in order): <finding id> -> <finding id> -> ...
Per link: output given | precondition satisfied in next link | shared object/tenant/session | time window | proven or hypothesis
Removed as non-essential: <finding ids and why>
Combined result: <concrete impact>   Combined rating: <scale, vector>   Part ratings unchanged: <ids and ratings>
Cheapest break point: <fix>
```

When publishing, describe related vulnerability classes in general terms rather than providing a step-by-step exploit path, unless the audience is the remediation team.

## 2. Selecting references by stack

- **Declare scope first.** State the languages, frameworks, runtimes and infrastructure-as-code in the reviewed scope, and which of them you have specific guidance for. For a stack with no specific guidance, say so and fall back to the class-based checklist in [review-checklist.md](review-checklist.md) rather than implying stack-level depth.
- **Pick references from the stack inventory:** detect stack from manifests and lock files, framework imports and configuration files, then load the matching framework-specific guidance (for example the OWASP Cheat Sheet Series has sheets for Django and Django REST Framework, Ruby on Rails, Laravel, Symfony, Node.js, JavaScript/TypeScript, React, Java and Jakarta injection prevention, .NET, PHP configuration, GraphQL, REST, Docker, Kubernetes, serverless, CI/CD and infrastructure as code) plus the general class references.
- **Prefer framework-native controls:** check the framework's own escaping, ORM parameterisation, CSRF, session and authorisation mechanisms first; most framework-level findings are places where code bypasses or disables them.
- **Version matters:** check the framework version in use, since defaults change between major versions.

## 3. Critical issues during unrelated changes

When working on code for another purpose (a feature, refactor or dependency bump) and a likely critical or high-impact security issue is noticed:
- **Should:** stop and surface it to the owner immediately as a separate finding using the finding contract, rather than continuing silently or folding a fix into an unrelated change.
- Do not exploit or widen it to confirm; mark it `needs-validation` if unproven.
- Lower-severity observations go to a follow-up list at the end of the task so they do not derail the requested work.
