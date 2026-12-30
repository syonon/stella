[CmdletBinding()]
param(
    [string]$AgentStackPath,
    [switch]$UseLocalAgentStack
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

function Resolve-DefaultAgentStackPath([string]$ScriptRoot) {
    $siblingPath = Join-Path $ScriptRoot '..\agent-stack'
    if (Test-Path -LiteralPath $siblingPath -PathType Container) {
        return $siblingPath
    }

    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $commonDirLines = @(& git -C $ScriptRoot rev-parse --git-common-dir 2>$null)
        $gitExitCode = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previousPreference
    }

    $commonDir = if ($commonDirLines.Count -gt 0) { [string]$commonDirLines[0] } else { $null }
    if ($gitExitCode -eq 0 -and $commonDir) {
        $commonDir = $commonDir.Trim()
        if (-not [IO.Path]::IsPathRooted($commonDir)) {
            $commonDir = Join-Path $ScriptRoot $commonDir
        }
        $commonDir = [IO.Path]::GetFullPath($commonDir).TrimEnd('\', '/')
        $repoRoot = if ((Split-Path -Leaf $commonDir) -ieq '.git') {
            Split-Path -Parent $commonDir
        } else {
            $commonDir
        }
        $parentDir = Split-Path -Parent $repoRoot
        if ($parentDir) {
            $fallbackPath = Join-Path $parentDir 'agent-stack'
            if (Test-Path -LiteralPath $fallbackPath -PathType Container) {
                return $fallbackPath
            }
        }
    }

    return $siblingPath
}

if (-not $AgentStackPath) {
    $AgentStackPath = Resolve-DefaultAgentStackPath $PSScriptRoot
}

function Invoke-Git {
    & git @args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($args -join ' ') failed (exit $LASTEXITCODE)."
    }
}

if (-not (Test-Path -LiteralPath $AgentStackPath -PathType Container)) {
    throw "agent-stack was not found at '$AgentStackPath'. Pass its checkout path with -AgentStackPath."
}

$stackRoot = (Get-Item -LiteralPath $AgentStackPath).FullName
$gitRoot = Invoke-Git -C $stackRoot rev-parse --show-toplevel
if ([IO.Path]::GetFullPath($gitRoot) -ne $stackRoot) {
    throw "'$stackRoot' must be the root of the agent-stack checkout."
}

if ($UseLocalAgentStack) {
    Write-Host 'Using the agent-stack working tree without fetching updates.'
} else {
    if (Invoke-Git -C $stackRoot status --porcelain) {
        throw 'agent-stack has uncommitted changes. Commit or stash them, or pass -UseLocalAgentStack to sync the working tree.'
    }

    $upstream = Invoke-Git -C $stackRoot rev-parse --abbrev-ref --symbolic-full-name '@{upstream}'
    & git -C $stackRoot fetch
    if ($LASTEXITCODE -eq 0) {
        $counts = (Invoke-Git -C $stackRoot rev-list --left-right --count "HEAD...$upstream") -split '\s+'
        $ahead = [int]$counts[0]
        $behind = [int]$counts[1]
        if ($ahead -gt 0 -and $behind -gt 0) {
            throw "agent-stack has diverged from $upstream. Reconcile its history before syncing."
        }
        if ($behind -gt 0) {
            Invoke-Git -C $stackRoot merge --ff-only $upstream
        } elseif ($ahead -gt 0) {
            Write-Host "agent-stack is $ahead commit(s) ahead of $upstream. Syncing the local revision."
        } else {
            Write-Host "agent-stack is up to date with $upstream."
        }
    } else {
        Write-Warning 'Could not check agent-stack for updates. Syncing the local revision.'
    }
}

function Get-SkillsDirectory([string]$AgentDirectory) {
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
    return $skillsRoot
}

function Copy-ManagedDirectory([string]$Source, [string]$Destination) {
    $existing = Get-Item -LiteralPath $destination -Force -ErrorAction SilentlyContinue
    if ($existing -and (-not $existing.PSIsContainer -or ($existing.Attributes -band [IO.FileAttributes]::ReparsePoint))) {
        throw "'$destination' must be a regular directory."
    }

    $staging = Join-Path (Split-Path -Parent $destination) ('.bootstrap-' + [guid]::NewGuid())
    $replacement = Join-Path $staging 'new'
    $previous = Join-Path $staging 'previous'
    New-Item -Path $staging -ItemType Directory | Out-Null
    try {
        Copy-Item -LiteralPath $source -Destination $replacement -Recurse -Force
        if ($existing) {
            [IO.Directory]::Move($destination, $previous)
        }
        try {
            # A Windows file scanner can briefly hold the newly copied files open.
            for ($attempt = 1; ; $attempt++) {
                try {
                    [IO.Directory]::Move($replacement, $destination)
                    break
                } catch [IO.IOException], [UnauthorizedAccessException] {
                    if ($attempt -ge 5) { throw }
                    Start-Sleep -Milliseconds 250
                }
            }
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
}

$skillName = 'technical-writing'
$source = Join-Path $stackRoot "skills\$skillName"
if (-not (Test-Path -LiteralPath (Join-Path $source 'SKILL.md') -PathType Leaf)) {
    throw "SKILL.md was not found in '$source'."
}

$codexSkills = Get-SkillsDirectory '.agents'
$revision = Invoke-Git -C $stackRoot rev-parse --short HEAD
foreach ($skillsRoot in @($codexSkills, (Get-SkillsDirectory '.claude'))) {
    $destination = Join-Path $skillsRoot $skillName
    Copy-ManagedDirectory $source $destination
    Write-Host "Synced $skillName from agent-stack $revision to '$destination'."
}

$pstackConfigPath = Join-Path $stackRoot 'pstack\codex.json'
if (Test-Path -LiteralPath $pstackConfigPath -PathType Leaf) {
    $pstack = Get-Content -LiteralPath $pstackConfigPath -Raw | ConvertFrom-Json
    $modelSheet = Join-Path $stackRoot 'pstack\codex-models.md'
    if ($pstack.commit -notmatch '^[a-f0-9]{40}$' -or -not $pstack.repository) {
        throw "'$pstackConfigPath' must specify a repository and a full commit SHA."
    }
    if ($skillName -notin $pstack.excludeSkills) {
        throw "Exclude '$skillName' from pstack in '$pstackConfigPath' to avoid registering two skills with the same name."
    }
    if (-not (Test-Path -LiteralPath $modelSheet -PathType Leaf)) {
        throw "Missing pstack model settings at '$modelSheet'."
    }

    $download = Join-Path $PSScriptRoot ('.bootstrap-pstack-' + [guid]::NewGuid())
    New-Item -Path $download -ItemType Directory | Out-Null
    try {
        Invoke-Git -C $download init --quiet
        Invoke-Git -C $download fetch --quiet --depth=1 --no-tags -- $pstack.repository $pstack.commit
        $archive = Join-Path $download 'skills.zip'
        $skillTree = 'plugins/pstack/skills'
        Invoke-Git -C $download archive --format=zip "--output=$archive" "$($pstack.commit):$skillTree"
        $expanded = Join-Path $download 'skills'
        Expand-Archive -LiteralPath $archive -DestinationPath $expanded

        $selected = Join-Path $download 'selected'
        New-Item -Path $selected -ItemType Directory | Out-Null
        Get-ChildItem -LiteralPath $expanded -Directory | Where-Object {
            $_.Name -notin $pstack.excludeSkills -and (Test-Path -LiteralPath (Join-Path $_.FullName 'SKILL.md') -PathType Leaf)
        } | ForEach-Object {
            Copy-Item -LiteralPath $_.FullName -Destination $selected -Recurse -Force
        }
        Copy-ManagedDirectory $selected (Join-Path $codexSkills 'pstack')
        Copy-Item -LiteralPath $modelSheet -Destination (Join-Path (Split-Path -Parent $codexSkills) 'pstack-models.md') -Force
        Write-Host "Synced pstack $($pstack.version) ($($pstack.commit)) and Codex model settings."
    } finally {
        Remove-Item -LiteralPath $download -Recurse -Force
    }
}
