# Terraform and OpenTofu reference

Concrete patterns for Terraform and OpenTofu. Both share HCL syntax and most commands (replace `terraform` with `tofu` for OpenTofu). Feature availability differs by release.

Freshness: verify against current Terraform and OpenTofu documentation for the installed versions; last reviewed 2026-12.

## 1. Repository layout
```text
modules/
  network/            main.tf variables.tf outputs.tf versions.tf README.md tests/
  service-stack/
stacks/
  network/
    dev/   backend.tf main.tf terraform.tfvars
    prod/  backend.tf main.tf terraform.tfvars
  orders-service/
    dev/ ...
    prod/ ...
policy/               *.rego
.terraform.lock.hcl   (one per root module directory, committed)
```
- Root modules (`stacks/*/<env>`) are thin: backend, provider config and module calls with environment values.
- Reusable modules contain no provider or backend blocks, only `required_providers` constraints.
- Each root module has its own state key, e.g. `orders-service/prod/terraform.tfstate`.

## 2. State operations
| Task | Preferred | Fallback | Notes |
|---|---|---|---|
| Rename or move into module | `moved` block | `terraform state mv` | `moved` is reviewed in PR and replayable in every environment |
| Stop managing without destroying | `removed` block with `lifecycle { destroy = false }` | `terraform state rm` | `removed` block needs Terraform or OpenTofu 1.7+ |
| Adopt existing resource | `import` block (+ `-generate-config-out`) | `terraform import` CLI | Iterate until plan is no-op |
| Inspect | `terraform state list`, `terraform state show <addr>` | | Read-only |
| Back up before surgery | `terraform state pull > backup-<date>.tfstate` | Backend object versioning | Store backups as securely as the state itself |
| Clear stale lock | `terraform force-unlock <LOCK_ID>` | | Only after confirming no run is active |

```hcl
removed {
  from = aws_instance.legacy_bastion
  lifecycle {
    destroy = false
  }
}
```

Splitting a state: create the new root module, add `import` blocks for the moved resources there, apply (no-op except imports), then add `removed { ... destroy = false }` in the old root and apply. Confirm both plans are no-op afterwards.

## 3. Lifecycle and safety rules
```hcl
resource "aws_db_instance" "main" {
  identifier                = "orders-prod"
  engine                    = "postgres"
  instance_class            = var.instance_class
  multi_az                  = var.multi_az
  allocated_storage         = 100
  storage_encrypted         = true
  deletion_protection       = true
  skip_final_snapshot       = false
  final_snapshot_identifier = "orders-prod-final"
  # credentials supplied by a managed secret option or a write-only argument; never a literal

  lifecycle {
    prevent_destroy = true
    precondition {
      condition     = var.environment != "prod" || var.multi_az
      error_message = "Production databases must be Multi-AZ."
    }
  }
}
```
- `prevent_destroy` makes any plan that would destroy the resource fail; it must be a literal, not a variable.
- `create_before_destroy` for replacements that must not cause downtime; unique names (prefixes) are needed to avoid collisions.
- `ignore_changes` only for attributes legitimately managed elsewhere (for example autoscaler-managed desired counts); comment why.
- `replace_triggered_by` to force replacement when a related resource changes.
- `precondition`/`postcondition` and `check` blocks encode assumptions that fail plans or warn after apply.

## 4. Secrets
- Never place secret literals in `.tf` or `.tfvars`; never commit state.
- `sensitive = true` on variables and outputs hides values in CLI output only; values are still stored in state.
- Prefer provider features that let the cloud generate and store the credential (managed master passwords, secret manager integration), or read from a secret store at apply time.
- Ephemeral resources (Terraform 1.10+, OpenTofu 1.11+) and write-only arguments (Terraform 1.11+, OpenTofu 1.11+) keep values out of plan and state, but only where the provider implements them; OpenTofu 1.7+ also offers client-side state and plan encryption.
- Restrict read access to state to the same principals that may read the secrets it contains.

## 5. Testing
Plan-level unit tests with the native test framework (`*.tftest.hcl`, run with `terraform test`):
```hcl
# modules/log-bucket/tests/bucket.tftest.hcl
mock_provider "aws" {} # plan-only checks without credentials; remove for integration runs

variables {
  bucket_name = "acme-test-log-bucket"
}

run "rejects_invalid_name" {
  command = plan
  variables {
    bucket_name = "Invalid_Name"
  }
  expect_failures = [var.bucket_name]
}

run "versioning_enabled" {
  command = plan
  assert {
    condition     = aws_s3_bucket_versioning.this.versioning_configuration[0].status == "Enabled"
    error_message = "Bucket versioning must be enabled."
  }
}
```
- `command = plan` tests need provider credentials or `mock_provider` blocks (Terraform 1.7+, OpenTofu 1.8+); `command = apply` tests create and then destroy real resources, so run them in an isolated sandbox account.
- Integration tests: apply the example root module in an ephemeral account, run functional checks (connectivity, IAM denies), then destroy; tag resources for cleanup.
- Static analysis: `terraform validate`, tflint (with provider rulesets), and a misconfiguration scanner.

## 6. Policy checks on plans
Export the plan as JSON and evaluate rules before apply:
```shell
terraform plan -out=tfplan && terraform show -json tfplan > tfplan.json
conftest test tfplan.json --policy policy/
```
```rego
package main

import rego.v1

deny contains msg if {
  rc := input.resource_changes[_]
  rc.type == "aws_db_instance"
  "delete" in rc.change.actions
  msg := sprintf("%s would be deleted; requires break-glass approval", [rc.address])
}

deny contains msg if {
  rc := input.resource_changes[_]
  rc.type == "aws_s3_bucket_public_access_block"
  rc.change.after.block_public_acls == false
  msg := sprintf("%s allows public ACLs", [rc.address])
}
```
Plan JSON fields used: `resource_changes[].address`, `.type`, `.change.actions` (`create`, `update`, `delete`, `no-op`, `read`), `.change.before`, `.change.after`. Values unknown until apply appear in `.change.after_unknown`.

## 7. Pipeline design
1. On pull request: fmt check, validate, lint, scan, then plan for every affected root module with a read-only identity; post the plan summary and policy results to the PR.
2. Highlight counts of create/update/delete/replace; fail if any delete touches resources tagged as stateful unless an override label and approver are present.
3. On merge: re-plan against the merged commit, store the plan artefact, require environment approval for production, then `apply tfplan` with a write identity obtained through workload identity federation (no static keys).
4. Serialise applies per state (pipeline concurrency group plus backend lock).
5. Nightly: `plan -refresh-only -detailed-exitcode` per root module; exit code 2 opens a drift ticket with the diff.
6. Shared module releases: tag with semantic versions; roll out to non-production stacks first.

## 8. Drift triage
| Drift source | Action |
|---|---|
| Emergency console change that should stay | Codify in code, merge, confirm no-op plan |
| Unauthorised or accidental change | Revert by applying code; investigate access |
| Attribute managed by another controller (autoscaling, tags injected by policy) | `ignore_changes` with justification, or move ownership |
| Provider default or API normalisation | Align code to normalised value |

## 9. Version management
- `required_version` and provider constraints with an upper bound on major versions (`~> 6.0`).
- Commit `.terraform.lock.hcl`; update with `terraform init -upgrade` in a dedicated PR; include hashes for all CI platforms (`terraform providers lock -platform=linux_amd64 -platform=darwin_arm64`).
- Read provider upgrade guides before major bumps; run plans in every environment and expect no unexplained changes.

## 10. Review checklist for an HCL pull request
- [ ] Plan attached for each environment; destroys/replacements explained.
- [ ] No literals for secrets, account IDs or environment-specific values in modules.
- [ ] `for_each` keys stable; no `count` over lists of named things.
- [ ] Address changes accompanied by `moved` blocks.
- [ ] Stateful resources have deletion protection and backups.
- [ ] Tags/labels meet standards; encryption and private access by default.
- [ ] Module interface documented; variables typed and validated.
