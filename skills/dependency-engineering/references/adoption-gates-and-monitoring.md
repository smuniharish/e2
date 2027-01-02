# Pre-adoption gates, post-adoption verification and monitoring

Freshness: verify registry and provenance features against current registry documentation; last reviewed 2027-01.

This reference puts the E2 adoption gates ([intelligence/adoption-gates.json](../../../intelligence/adoption-gates.json)) into practice for package dependencies. It covers the whole lifecycle: before adoption, after installation, and for as long as the dependency stays.

## 1. Before adoption: the gates

Work through the gates in order. The early gates are cheap, and they stop most unsuitable candidates before any expensive checks are needed.

| Order | Gate | Severity | Stop or continue |
|---|---|---|---|
| 1 | necessity | major | If the platform, standard library or an existing dependency already provides the capability, stop. Reuse beats adoption. |
| 2 | package-identity, repository-linkage | critical | Confirm the exact name in the official registry, the publisher, and that the repository names the package back. A failure rejects the candidate. |
| 3 | malicious-indicators | critical | Check for near-miss names, private-name confusion, obfuscation and malicious-package reports (OSV `MAL-` entries). |
| 4 | known-vulnerabilities, transitive-vulnerabilities | critical | Check OSV or an equivalent for the version and its resolved graph. A clean result covers known issues only. |
| 5 | licence | critical | Check the declared licence and every licence in the graph against project policy. |
| 6 | build-time-execution | major | List install scripts, build scripts, compiler plugins and macros. Unreviewed means `unknown`. |
| 7 | permissions-and-network, provenance, release-history, maintenance, runtime-support, compatibility | major | Check each with dated evidence; `unknown` caps the decision at conditional. |

Record each result as `pass`, `fail`, `unknown` or `not-applicable` (with a reason), with the source, retrieval date and finding. **Never record `pass` for a check that was not run.** Missing evidence is `unknown`. The decision state is derived from the results, as described in [intelligence/README.md](../../../intelligence/README.md).

### Where identity and provenance evidence comes from

| Ecosystem | Identity | Provenance and integrity signals |
|---|---|---|
| crates.io | Crate page and API (`/api/v1/crates/<name>`): repository, publisher, versions, yanked flag | Trusted publishing records link a version to a CI run; `Cargo.lock` checksums are verified on download |
| PyPI | Project page and JSON API; verified project URLs | Trusted publishers and attestations where published; `--require-hashes` installs |
| npm | Package metadata and scope ownership | Provenance statements, checked with `npm audit signatures`; lockfile `integrity` hashes |
| Maven Central | Group ID ownership (verified namespace) | Required signatures on published artefacts |
| NuGet | Package ID prefix reservation and owner | Repository and author signatures |
| Go modules | Module path equals the repository path | Checksum database (`sum.golang.org`) and `go.sum` |
| Container images | Official or verified publisher namespace | Pin by digest; Sigstore or registry signatures where published |

A registry listing proves only that a package is listed, and a README claim proves nothing. Verify the back-link from the repository's own manifest.

## 2. Conditions are controls, not caveats

A conditional decision names what makes the residual risk acceptable. For example:

- Build only from the committed lockfile (`--locked`, `npm ci`, `--require-hashes`).
- Keep vulnerability, licence and source checks blocking in CI.
- Run jobs that execute build scripts without secrets and with read-only repository permissions.
- Keep network access opt-in and bounded, with timeouts and allow-lists.

If no available control makes the risk acceptable, the honest state is rejected or insufficient-evidence, not conditional.

## 3. After installation: verify what actually arrived

The installed artefact may differ from the one assessed, whether from resolution changes, mirrors or a compromised release.

1. Inspect the resolved graph (`cargo metadata`, `npm ls --all`, `pip freeze` with `pipdeptree`, `go mod graph`) and compare it with the assessment.
2. Confirm that the lockfile checksums match the registry checksums.
3. Scan the resolved graph, not just the manifest.
4. Check the licences of what was actually resolved.
5. Regenerate the SBOM if the project publishes one.
6. Run the test suite and review unexpected lockfile changes.

Record these checks in the decision record's `post_adoption` section.

## 4. Continuous monitoring

An assessment is true on its date only. Reassess when any trigger fires or `reassess_by` passes:

- A new advisory for the package or its graph.
- A publisher, owner or repository change.
- A yanked or removed version.
- A new major version.
- A licence change.
- An end-of-life announcement for a required runtime.

A newer release is an observation, not an instruction. Review the changelog and advisories, run the tests and inspect the lockfile diff before upgrading. **Never upgrade silently.**

## 5. Worked example

E2's own dependencies are assessed in [intelligence/decisions/](../../../intelligence/decisions/). All five are conditional:

- Four have no trusted-publishing provenance.
- Four of the five graphs contain unreviewed build scripts or procedural macros.

Each record lists its alternatives and why they were rejected, the conditions that apply, and the monitoring observations (two locked versions are behind the registry).
