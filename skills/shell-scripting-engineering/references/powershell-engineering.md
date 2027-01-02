# PowerShell engineering

Load this reference when writing, reviewing or porting PowerShell scripts and modules. Versions checked on 2027-01-02: PowerShell 7.6 is the current LTS release, 7.5 is the current Stable (non-LTS) release, support for 7.4 LTS ended on 10 November 2026, and Windows PowerShell 5.1 follows the lifecycle of the Windows release it ships with. PSScriptAnalyzer 1.25.0 and Pester 6.3.0 were the latest gallery releases.

## Editions
| Aspect | Windows PowerShell 5.1 (`powershell.exe`) | PowerShell 7.x (`pwsh`) |
|---|---|---|
| Runtime | .NET Framework, Windows only | Modern .NET, Windows, Linux and macOS |
| `$PSVersionTable.PSEdition` | `Desktop` | `Core` |
| Default file encoding | `Out-File`, `>` and `>>` write UTF-16LE; Unicode encodings other than UTF-7 write a BOM | `utf8NoBOM` everywhere |
| Pipeline chain operators `&&` and `\|\|` | Not available | Available |
| Ternary `? :`, null-coalescing `??`, `??=`, `?.` | Not available | Available |
| `ForEach-Object -Parallel` | Not available | Available, with `-ThrottleLimit` |
| Native command error integration | `$LASTEXITCODE` only | `$PSNativeCommandUseErrorActionPreference` (mainstream since 7.4) |
| Side-by-side install | Built in | Installs alongside 5.1; does not replace it |

Scripts meant for both editions must avoid the 7-only syntax above, pass `-Encoding` explicitly (`utf8` in 5.1 writes a BOM; use `[System.IO.File]::WriteAllText($p, $s, [System.Text.UTF8Encoding]::new($false))` for BOM-less output in 5.1), and be tested under both executables. Declare requirements with `#Requires -Version 5.1` or `#Requires -PSEdition Core` at the top of the script, and in modules with `PowerShellVersion` and `CompatiblePSEditions` in the manifest.

## Error model
- **Terminating errors** (`throw`, cmdlet errors under `-ErrorAction Stop`, .NET exceptions) unwind to the nearest `try`/`catch`; `finally` always runs.
- **Non-terminating errors** (`Write-Error`, most cmdlet failures on one item) are recorded in `$Error` and execution continues. `$ErrorActionPreference = 'Stop'` at script scope or `-ErrorAction Stop` per call converts them.
- **Native commands** do not raise PowerShell errors by default; check `$LASTEXITCODE` after each call. With `$PSNativeCommandUseErrorActionPreference = $true`, a non-zero exit becomes an error handled by `$ErrorActionPreference`. Tools with non-zero success codes, such as `robocopy` (0-7 are success), need the preference turned off locally and an explicit range check:

```powershell
$PSNativeCommandUseErrorActionPreference = $true
& {
    $PSNativeCommandUseErrorActionPreference = $false
    robocopy.exe $source $dest /MIR /R:2 /W:5
    if ($LASTEXITCODE -ge 8) { throw "robocopy failed with exit code $LASTEXITCODE" }
}
```

- `$?` reflects only the last statement. Inside `catch`, use `$_` (an `ErrorRecord`) and `$_.Exception`; catch specific types such as `[System.IO.IOException]` before a general `catch`.
- In advanced functions, `$PSCmdlet.ThrowTerminatingError($record)` reports the error at the caller's position, which gives better messages than `throw` for module consumers.

## Strict mode and scripting hygiene
`Set-StrictMode -Version Latest` makes references to unset variables, nonexistent properties and out-of-bounds array indexes errors, and forbids calling functions with method syntax (`f(1, 2)`). It is scoped: set it at the top of each script or module. Pin a specific version (`-Version 3.0`) when you need stable behaviour across future PowerShell releases.

Other habits:
- Use `-LiteralPath` for paths from input so `[` and `*` are not treated as wildcards.
- Return objects, not formatted text; keep `Format-*` and `Write-Host` for interactive display only. Use `Write-Verbose`, `Write-Warning` and `Write-Information` for diagnostics so callers can redirect them.
- Everything not captured is output: assign unwanted results to `$null` (`$null = $list.Add($x)`) rather than piping to `Out-Null` in hot paths.
- Use `[CmdletBinding()]` and typed, validated parameters (`[ValidateSet()]`, `[ValidatePattern()]`, `[ValidateRange()]`, `[ValidateScript()]`, `[Parameter(Mandatory)]`).
- For state-changing functions add `SupportsShouldProcess` and guard each change with `$PSCmdlet.ShouldProcess()`, which provides `-WhatIf` and `-Confirm`.

## Naming, modules and approved verbs
- Name functions `Verb-Noun` with a singular noun and a verb from `Get-Verb`; unapproved verbs produce an import warning and fail the PSScriptAnalyzer rule `PSUseApprovedVerbs`. Prefer `Remove-` over `Delete-`, `New-` over `Create-`, `Invoke-` for actions without a better verb.
- Package reusable code as a module: `MyModule.psm1` plus `MyModule.psd1` created with `New-ModuleManifest`, listing `FunctionsToExport` explicitly (no wildcards) so discovery is fast and the public surface is deliberate.
- Pin dependencies with `RequiredModules` including versions. Install from a trusted repository with `Install-PSResource` (PSResourceGet) or `Install-Module`, and record versions in CI.

## Execution policy
Execution policy (`Restricted`, `AllSigned`, `RemoteSigned`, `Unrestricted`, `Bypass`) controls whether scripts load and whether they must be signed. Microsoft documents it as a safety feature and defence in depth, not a security boundary: a user can run `pwsh -ExecutionPolicy Bypass`, paste code, or use `Invoke-Expression`. On non-Windows platforms policy is not enforced. Use it to prevent accidents; enforce real restrictions with application control (for example App Control for Business or AppLocker, which put PowerShell into Constrained Language mode), code signing verification in the pipeline, and least-privilege accounts. Never tell users to set `Unrestricted` machine-wide to make a script run; use `-ExecutionPolicy Bypass` on a specific reviewed invocation or sign the script.

## Secure scripting
- Never build commands with string concatenation for `Invoke-Expression`, `Start-Process -ArgumentList` strings or `cmd /c`; call commands directly with arguments (`& $exe $arg1 $arg2`) or splatting (`& $exe @argList`).
- Pass credentials as `[PSCredential]` or `SecureString` parameters, read secrets from a vault module (`Microsoft.PowerShell.SecretManagement`) or the CI secret store, and keep them out of `-Verbose` output, transcripts (`Start-Transcript`) and script block logging. `SecureString` protects memory only on Windows; on other platforms treat it as obfuscation.
- `ConvertTo-SecureString -AsPlainText` with a literal in source is a secret in source.
- Script block logging and transcription record what runs; do not rely on obscuring commands, and do not disable logging to hide secrets.

## PSScriptAnalyzer
```powershell
Install-PSResource PSScriptAnalyzer -Version 1.25.0
Invoke-ScriptAnalyzer -Path ./src -Recurse -Settings ./PSScriptAnalyzerSettings.psd1 -EnableExit
Invoke-Formatter -ScriptDefinition (Get-Content ./src/Tool.ps1 -Raw)
```

```powershell
# PSScriptAnalyzerSettings.psd1
@{
    Severity     = @('Error', 'Warning')
    ExcludeRules = @()
    Rules        = @{
        PSUseCompatibleSyntax = @{ Enable = $true; TargetVersions = @('5.1', '7.6') }
    }
}
```
Suppress a specific finding with `[Diagnostics.CodeAnalysis.SuppressMessageAttribute('PSAvoidUsingWriteHost', '', Justification = 'Interactive UI')]` on the function, with a justification. `PSUseCompatibleSyntax` and `PSUseCompatibleCommands` catch edition-specific syntax and commands when both editions are targets.

## Pester
```powershell
BeforeAll { . $PSScriptRoot/../src/Remove-StaleArtifact.ps1 }

Describe 'Remove-StaleArtifact' {
    BeforeEach {
        $dir = Join-Path $TestDrive 'a [b]'
        New-Item -ItemType Directory -Path $dir | Out-Null
        $old = New-Item -Path (Join-Path $dir 'old.log') -ItemType File
        $old.LastWriteTime = (Get-Date).AddDays(-60)
    }
    It 'removes files older than the cutoff' {
        Remove-StaleArtifact -Path $dir -OlderThanDays 30 -Confirm:$false
        Test-Path -LiteralPath $old.FullName | Should -BeFalse
    }
    It 'changes nothing under -WhatIf' {
        Remove-StaleArtifact -Path $dir -WhatIf
        Test-Path -LiteralPath $old.FullName | Should -BeTrue
    }
    It 'rejects a missing directory' {
        { Remove-StaleArtifact -Path (Join-Path $TestDrive 'missing') } | Should -Throw
    }
}
```
- `$TestDrive` is a per-container temporary folder removed after the run; `Mock` replaces commands, including native executables wrapped in functions, and `Should -Invoke` asserts calls.
- Run with `Invoke-Pester -Path ./tests -CI` (exit code and NUnit/JUnit result output) or build a `New-PesterConfiguration` object for coverage and output settings.
- Windows PowerShell 5.1 ships an old inbox Pester that is not compatible with current syntax; install the current version explicitly in CI and check which version each runner loads with `Get-Module Pester -ListAvailable`. Confirm that the Pester major version you pick still supports 5.1 before relying on it there.

## Performance notes
- Pipelines are convenient but slow per item; for large collections prefer `foreach ($x in $items)` and .NET collections (`[System.Collections.Generic.List[string]]::new()`) over `+=` on arrays, which copies the array each time.
- `ForEach-Object -Parallel` (7.x) runs script blocks in separate runspaces: variables from the caller need `$using:`, and the start-up cost outweighs benefit for small work items. Use `-ThrottleLimit` to bound concurrency.
- Measure with `Measure-Command` and keep `Write-Progress` out of tight loops.
