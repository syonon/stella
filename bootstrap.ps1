[CmdletBinding()]
param(
    [string]$AgentStackPath
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

if (-not $AgentStackPath) {
    $AgentStackPath = Join-Path $PSScriptRoot '..\agent-stack'
}

function Invoke-StackGit {
    & git -C $stackRoot @args
    if ($LASTEXITCODE -ne 0) {
        throw "agent-stack git $($args -join ' ') failed (exit $LASTEXITCODE)."
    }
}

if (-not (Test-Path -LiteralPath $AgentStackPath -PathType Container)) {
    throw "agent-stack was not found at '$AgentStackPath'. Pass its checkout path with -AgentStackPath."
}

$stackRoot = (Get-Item -LiteralPath $AgentStackPath).FullName
$gitRoot = Invoke-StackGit rev-parse --show-toplevel
if ([IO.Path]::GetFullPath($gitRoot) -ne $stackRoot) {
    throw "'$stackRoot' must be the root of the agent-stack checkout."
}

if (Invoke-StackGit status --porcelain) {
    throw 'agent-stack has uncommitted changes. Commit or stash them before syncing.'
}

$upstream = Invoke-StackGit rev-parse --abbrev-ref --symbolic-full-name '@{upstream}'
& git -C $stackRoot fetch
if ($LASTEXITCODE -eq 0) {
    $counts = (Invoke-StackGit rev-list --left-right --count "HEAD...$upstream") -split '\s+'
    $ahead = [int]$counts[0]
    $behind = [int]$counts[1]
    if ($ahead -gt 0 -and $behind -gt 0) {
        throw "agent-stack has diverged from $upstream. Reconcile its history before syncing."
    }
    if ($behind -gt 0) {
        Invoke-StackGit merge --ff-only $upstream
    } elseif ($ahead -gt 0) {
        Write-Host "agent-stack is $ahead commit(s) ahead of $upstream. Syncing the local revision."
    } else {
        Write-Host "agent-stack is up to date with $upstream."
    }
} else {
    Write-Warning 'Could not check agent-stack for updates. Syncing the local revision.'
}

$skillName = 'technical-writing'
$source = Join-Path $stackRoot "skills\$skillName"
if (-not (Test-Path -LiteralPath (Join-Path $source 'SKILL.md') -PathType Leaf)) {
    throw "SKILL.md was not found in '$source'."
}

$revision = Invoke-StackGit rev-parse --short HEAD
foreach ($agentDirectory in @('.agents', '.claude')) {
    # Keep staging and replacement inside Stella, even if a parent is a junction.
    $skillsRoot = $PSScriptRoot
    foreach ($part in @($agentDirectory, 'skills')) {
        $skillsRoot = Join-Path $skillsRoot $part
        $directory = Get-Item -LiteralPath $skillsRoot -Force -ErrorAction SilentlyContinue
        if ($null -eq $directory) {
            $directory = New-Item -Path $skillsRoot -ItemType Directory
        }
        if (-not $directory.PSIsContainer -or ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "'$skillsRoot' must be a regular directory."
        }
    }

    $destination = Join-Path $skillsRoot $skillName
    $existing = Get-Item -LiteralPath $destination -Force -ErrorAction SilentlyContinue
    if ($existing -and (-not $existing.PSIsContainer -or ($existing.Attributes -band [IO.FileAttributes]::ReparsePoint))) {
        throw "'$destination' must be a regular directory."
    }

    $staging = Join-Path $skillsRoot ('.technical-writing-' + [guid]::NewGuid())
    $replacement = Join-Path $staging 'new'
    $previous = Join-Path $staging 'previous'
    New-Item -Path $staging -ItemType Directory | Out-Null
    try {
        Copy-Item -LiteralPath $source -Destination $replacement -Recurse -Force
        if ($existing) {
            [IO.Directory]::Move($destination, $previous)
        }
        try {
            [IO.Directory]::Move($replacement, $destination)
        } catch {
            if (Test-Path -LiteralPath $previous) {
                [IO.Directory]::Move($previous, $destination)
            }
            throw
        }
        if (Test-Path -LiteralPath $previous) {
            [IO.Directory]::Delete($previous, $true)
        }
    } finally {
        if (-not (Test-Path -LiteralPath $previous)) {
            [IO.Directory]::Delete($staging, $true)
        }
    }

    Write-Host "Synced $skillName from agent-stack $revision to '$destination'."
}
