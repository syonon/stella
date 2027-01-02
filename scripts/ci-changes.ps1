[CmdletBinding()]
param([string]$Base)

function Get-CiChanges([string[]]$Paths) {
    $docsOnly = $Paths.Count -gt 0
    $guardPaths = @(foreach ($path in $Paths) {
        # Git quotes paths with special bytes. Match the path inside the quotes.
        $name = $path.Trim('"')
        if ($name -cmatch '\A(?:\.github/(?:workflows|scripts)|\.githooks|scripts)(?:/|\z)' -or
            $name -cmatch '\A(?:\.codex/hooks\.json|\.claude/settings\.json|\.gitattributes)\z' -or
            $name -cmatch '(?:\A|/)\.cargo(?:/|\z)' -or
            $name -cmatch '(?:\A|/)(?:Cargo\.toml|\.?clippy\.toml|\.?rustfmt\.toml|rust-toolchain(?:\.toml)?|AGENTS\.md|CODEOWNERS)\z' -or
            $name -cmatch '\A(?:tests/(?:architecture|guardrails)\.rs|verify\.ps1)\z') {
            $docsOnly = $false
            $path
        } elseif ($name -cnotmatch '\A(?:docs/(?:[^/]+/)*)?[^/]*\.md\z') {
            $docsOnly = $false
        }
    })

    [pscustomobject]@{ DocsOnly = $docsOnly; GuardPaths = $guardPaths }
}

if ($MyInvocation.InvocationName -eq '.') {
    return
}

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if ($Base -notmatch '\A[0-9a-fA-F]{4,64}\z') {
    throw 'Specify -Base with a Git commit SHA.'
}
if (-not $env:GITHUB_OUTPUT) {
    throw 'GITHUB_OUTPUT is required.'
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$paths = @(& git -C $repoRoot -c core.quotePath=true diff --no-renames --no-relative --no-ext-diff --no-color --ignore-submodules=none --name-only $Base HEAD --)
if ($LASTEXITCODE -ne 0) {
    throw "git diff failed (exit $LASTEXITCODE)."
}

$changes = Get-CiChanges $paths
$guardsChanged = $changes.GuardPaths.Count -gt 0
if ($guardsChanged) {
    if (-not $env:GITHUB_STEP_SUMMARY) {
        throw 'GITHUB_STEP_SUMMARY is required when CI guard files change.'
    }
    $summary = @('', '### CI guard files changed', '', 'Review these changes for their impact on CI and required checks.', '')
    $summary += $changes.GuardPaths | ForEach-Object { "    $_" }
    [IO.File]::AppendAllLines($env:GITHUB_STEP_SUMMARY, [string[]]($summary + ''))
}

[IO.File]::AppendAllLines($env:GITHUB_OUTPUT, [string[]]@(
    "docs_only=$($changes.DocsOnly.ToString().ToLowerInvariant())"
    "guards_changed=$($guardsChanged.ToString().ToLowerInvariant())"
))
