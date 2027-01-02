$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ci-changes.ps1')

function Assert-CiChanges([string[]]$Paths, [bool]$DocsOnly, [string[]]$GuardPaths) {
    $result = Get-CiChanges $Paths
    if ($result.DocsOnly -ne $DocsOnly -or
        ($result.GuardPaths -join "`n") -cne ($GuardPaths -join "`n")) {
        throw "Unexpected classification for [$($Paths -join ', ')]."
    }
}

$guardPaths = @(
    '.github/workflows/ci.yml'
    '.github/scripts/package.ps1'
    'scripts/removed.ps1'
    '.codex/hooks.json'
    '.claude/settings.json'
    '.githooks/pre-commit'
    '.gitattributes'
    'Cargo.toml'
    'crates/child/Cargo.toml'
    '.cargo/config.toml'
    'clippy.toml'
    '.rustfmt.toml'
    'rust-toolchain.toml'
    'tests/architecture.rs'
    'tests/guardrails.rs'
    'AGENTS.md'
    'docs/nested/AGENTS.md'
    '.github/CODEOWNERS'
    'verify.ps1'
    '"scripts/line\nbreak.ps1"'
)

Assert-CiChanges -Paths @() -DocsOnly $false -GuardPaths @()
Assert-CiChanges -Paths @('README.md', 'docs/ci.md', 'docs/nested/guide.md', '"docs/\303\251.md"') -DocsOnly $true -GuardPaths @()
Assert-CiChanges -Paths @('AGENTS.md') -DocsOnly $false -GuardPaths @('AGENTS.md')
Assert-CiChanges -Paths @('README.md', 'crates/child/README.md') -DocsOnly $false -GuardPaths @()
Assert-CiChanges -Paths @('docs/guide.txt') -DocsOnly $false -GuardPaths @()
Assert-CiChanges -Paths @('scripts-extra/helper.ps1', 'Cargo.toml.bak') -DocsOnly $false -GuardPaths @()
Assert-CiChanges -Paths ($guardPaths + 'README.md') -DocsOnly $false -GuardPaths $guardPaths

Write-Output 'CI change classification tests passed.'
