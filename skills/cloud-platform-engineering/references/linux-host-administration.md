# Linux host administration

Distribution-neutral practices for hosts that are still managed as individual machines (bastions, appliances, self-managed VMs, build agents). Prefer immutable images and configuration management where possible; the same rules then apply to the image build.

## 1. Change discipline for every host change
Each change records: intent, exact commands or files changed, a verification command with the expected result, and a rollback step tested or at least rehearsed on a non-production host.

| Change | Verify | Roll back |
|---|---|---|
| Unit drop-in | `systemctl daemon-reload`, then `systemctl cat <unit>` shows the drop-in, service status healthy, behaviour observed | delete the drop-in file, `daemon-reload`, restart |
| Package pin or hold | package manager policy output shows the intended candidate version | remove the pin file, refresh metadata |
| Upgrade batch | services healthy, logs clean for the observation window, reboot-required flag handled | snapshot restore or downgrade to recorded versions |
| MAC policy change | the denied action now succeeds and no new denials appear | revert the module or profile, reload |

**Should:** Capture the pre-change state (package list with versions, enabled units, MAC mode) before any batch so rollback has a known target.

## 2. Service units: override, do not edit
- **Should:** Change vendor-supplied units with drop-in files in `/etc/systemd/system/<unit>.d/*.conf` (for example via `systemctl edit <unit>`), never by editing files under `/usr/lib` (or `/lib`) that package upgrades overwrite. Drop-ins are applied after the main unit in lexical order, and `/etc` takes precedence over runtime and vendor directories.
- To clear a list-type setting before replacing it (for example `ExecStart=`), set it empty first in the drop-in.
- Resource limits, sandboxing and restart policy belong in drop-ins too.

## 3. Packages: pinning and upgrade cadence
- **Should:** Apply security updates on a defined cadence tied to severity (for example critical within days, routine monthly), staged from a canary host to the fleet.
- Pin or hold a package only with a recorded reason and review date. APT uses preference files under `/etc/apt/preferences.d/` with pin priorities; RPM-based systems use version-lock plugins or exclude lists. Over-broad pins can make packages uninstallable or block security fixes, so scope pins to named packages and versions.
- Keep third-party repositories to a minimum, signed, and pinned below the distribution's priority unless there is a reason.

## 4. End-of-life distributions
- **Should:** Track the vendor end-of-life date for every distribution release in the inventory and flag hosts within twelve months of it. An end-of-life release receives no security updates, and its repositories may move to archive locations, breaking installs.
- **Should:** Plan migration as a rebuild onto a supported release (or a supported rebuild of the same family) from configuration management, not as an in-place conversion, unless the vendor provides and supports a conversion tool. Example: CentOS Linux 8 reached end of life on 31 December 2021 with no automatic migration path; hosts needed rebuilding or conversion to another distribution.

## 5. Baseline hardening
- Remove or disable services, packages and accounts the host does not need; listening ports should match an expected list.
- Administrative access by individual named accounts with key-based or stronger authentication, privilege elevation logged, no shared root passwords.
- Host firewall default-deny for inbound traffic; time synchronisation enabled; logs forwarded off-host.
- Keep mandatory access control (SELinux or AppArmor) in enforcing mode.
- Verify the baseline with an automated benchmark scan and record deviations with owners; re-scan after upgrades.

## 6. Mandatory access control troubleshooting
Never fix a denial by disabling MAC globally.

**SELinux**
1. Find denials: `ausearch -m AVC,USER_AVC,SELINUX_ERR -ts recent`, the setroubleshoot entries in the journal, or kernel messages if the audit daemon is not running. `sealert` explains denials with suggested fixes.
2. If nothing is logged, a `dontaudit` rule may be hiding it; temporarily rebuild policy without those rules (`semodule -DB`), reproduce, then restore (`semodule -B`).
3. To confirm SELinux is the cause, switch the single domain to permissive where possible (`semanage permissive -a <domain>`) rather than the whole host; revert afterwards.
4. Prefer fixes in this order: correct file labels (`restorecon`, `semanage fcontext`), enable the relevant boolean (`setsebool -P`), adjust port labels; a custom module generated with `audit2allow` is the last resort and is reviewed for over-broad rules.

**AppArmor**
1. Check profile state with `aa-status`; denials appear in the kernel log and audit log with `apparmor="DENIED"`.
2. Put only the affected profile into complain mode (`aa-complain <profile>`), reproduce, and update the profile from logged events; then `aa-enforce` it again.
3. Reload an edited profile with `apparmor_parser -r`; keep local additions in the profile's local include so package updates do not overwrite them.

## 7. Log-based troubleshooting
- Start from the unit status and journal for the window of the symptom (`systemctl status`, `journalctl -u <unit> --since ...`), then kernel messages, then application logs.
- State a hypothesis, change one thing, verify with the same command that showed the problem, and record the result; revert changes that did not help.
