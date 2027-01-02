$ErrorActionPreference = 'Stop'
$OutputEncoding = [Text.UTF8Encoding]::new($false)
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$temp = [IO.Path]::GetTempPath()
$fixture = New-Item -ItemType Directory -Path (Join-Path $temp "stella-hooks-$([guid]::NewGuid())")

function Invoke-TestGit {
    git -c user.name=Test -c user.email=test@example.invalid -c commit.gpgSign=false @args
    if ($LASTEXITCODE) { throw "git $args failed" }
}

function Invoke-Event([string]$Event, [hashtable]$Fields = @{}) {
    $data = @{session_id = 'fixture'; hook_event_name = $Event} + $Fields
    if (!$data.cwd) { $data.cwd = $fixture.FullName }
    $json = $data | ConvertTo-Json -Compress
    $ErrorActionPreference = 'Continue'
    $reply = $json | powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File scripts/hooks/entry.ps1 2>&1
    $ErrorActionPreference = 'Stop'
    if ($LASTEXITCODE) { throw "$Event failed" }
    if ($Fields.tool_input.file_path -like '*/broken.rs') {
        if ("$reply" -notmatch 'rustfmt failed') { throw 'Expected a formatter warning.' }
        return
    }
    if ($reply) {
        $result = $reply | ConvertFrom-Json
        if ($result.decision -eq 'block' -and !(Test-Path target/fail)) { throw $result.reason }
        $result
    }
}

function Assert-Runs([string]$Expected) {
    $runs = if (Test-Path target/runs) { (Get-Content target/runs) -join ',' }
    if ("$runs" -ne $Expected) { throw "Expected '$Expected', got '$runs'." }
}

Push-Location -LiteralPath $fixture.FullName
try {
    New-Item -ItemType Directory scripts,src,target | Out-Null
    Copy-Item -LiteralPath $PSScriptRoot -Destination scripts -Recurse
    Copy-Item -LiteralPath "$root/scripts/ci-changes.ps1" -Destination scripts
    Copy-Item -LiteralPath "$root/.githooks" -Destination . -Recurse
    Set-Content -Encoding ascii scripts/verify.ps1 @'
param([switch]$Full)
Add-Content target/runs $(if ($Full) { 'full' } else { 'standard' })
if (Test-Path target/fail) { [Console]::Error.WriteLine('fixture failure'); exit 1 }
'@
    Set-Content -Encoding ascii .gitignore '/target/'
    Set-Content -Encoding ascii Cargo.toml @'
[package]
name = "probe"
version = "0.1.0"
edition = "2024"
'@
    Set-Content -Encoding ascii src/main.rs 'fn main() {}'
    Invoke-TestGit init --quiet
    Invoke-TestGit config core.autocrlf true
    Invoke-TestGit config core.safecrlf false
    Invoke-TestGit config core.hooksPath .githooks
    Invoke-TestGit add .
    Invoke-TestGit commit -qm initial
    $linked = Join-Path $fixture.FullName "target/tree $([char]0x5cf6)"
    Invoke-TestGit worktree add --quiet --detach $linked HEAD
    Set-Content -Encoding ascii "$linked/src/main.rs" 'fn  main(){}'
    Invoke-Event PostToolUse @{cwd=$linked;tool_name='Edit';tool_input=@{file_path="$linked/src/main.rs"}}
    if ((Get-Content "$linked/src/main.rs") -ne 'fn main() {}') { throw 'Wrong worktree formatted.' }
    Set-Content -Encoding ascii "$linked/src/extra.rs" 'fn helper() {}'
    $null = Invoke-Event Stop @{cwd=$linked}
    if ((Get-Content "$linked/target/runs") -ne 'standard') { throw 'Wrong worktree verified.' }
    $null = Invoke-Event Stop
    Set-Content -Encoding ascii README.md 'docs'
    $null = Invoke-Event Stop
    Assert-Runs ''
    Set-Content -Encoding ascii target/ignored.rs 'fn  skipped(){}'
    Invoke-Event PostToolUse @{tool_name='Write'; tool_input=@{file_path="$fixture/target/ignored.rs"}}
    if ((Get-Content target/ignored.rs) -ne 'fn  skipped(){}') { throw 'Formatted a target file.' }
    Set-Content -Encoding ascii src/broken.rs 'fn unfinished('
    Invoke-Event PostToolUse @{tool_name='Write'; tool_input=@{file_path="$fixture/src/broken.rs"}}
    if ((Get-Content src/broken.rs) -ne 'fn unfinished(') { throw 'Rewrote incomplete syntax.' }
    Remove-Item -LiteralPath src/broken.rs
    Set-Content -Encoding ascii src/other.rs 'fn  other(){}'
    Set-Content -Encoding ascii src/main.rs "mod other;`nfn  main(){}"
    Invoke-Event PostToolUse @{tool_name='apply_patch'; tool_input=@{command="*** Begin Patch`n*** Update File: src/main.rs`n*** End Patch"}}
    if ((Get-Content src/main.rs)[1] -ne 'fn main() {}' -or (Get-Content src/other.rs) -ne 'fn  other(){}') {
        throw 'The formatter must edit only the requested module.'
    }
    Invoke-Event PostToolUse @{tool_name='Edit'; tool_input=@{file_path="$fixture/src/other.rs"}}
    if ((Get-Content src/other.rs) -ne 'fn other() {}') { throw 'Claude edit was not formatted.' }
    $null = Invoke-Event Stop
    $null = Invoke-Event Stop
    Assert-Runs 'standard'
    Invoke-TestGit add src
    $null = Invoke-Event Stop
    Assert-Runs 'standard,standard'
    Set-Content -Encoding ascii src/main.rs 'fn  main(){}'
    Invoke-TestGit hook run pre-commit
    Invoke-TestGit add src/main.rs
    Set-Content -Encoding ascii src/main.rs 'fn main() {}'
    $ErrorActionPreference = 'Continue'
    $output = git hook run pre-commit 2>&1
    $ErrorActionPreference = 'Stop'
    if (!$LASTEXITCODE -or "$output" -notmatch 'Format and stage') { throw "Expected staged format failure: $output" }
    Invoke-TestGit add src/main.rs
    Set-Content -Encoding ascii README.md 'extra space '
    Invoke-TestGit add README.md
    $ErrorActionPreference = 'Continue'
    $output = git hook run pre-commit 2>&1
    $ErrorActionPreference = 'Stop'
    if (!$LASTEXITCODE -or "$output" -notmatch 'README.md') { throw "Expected whitespace failure: $output" }
    Set-Content -Encoding ascii README.md 'docs'
    Invoke-TestGit add README.md
    Set-Content -Encoding ascii scripts/new.ps1 '# hook'
    Invoke-TestGit add scripts/new.ps1
    Invoke-TestGit commit -qm changes
    Set-Content -Encoding ascii target/fail 'yes'
    $blocked = Invoke-Event Stop
    if ($blocked.decision -ne 'block' -or $blocked.reason -notmatch 'fixture failure') { throw 'Missing failure feedback.' }
    $retry = Invoke-Event Stop @{stop_hook_active=$true}
    if ($retry.decision -or !$retry.systemMessage) { throw 'Repeated failure must not restart the agent.' }
    Assert-Runs 'standard,standard,full,full'
    Write-Output 'Stella hook tests passed.'
} finally {
    Pop-Location
    if ($fixture.Parent.FullName -eq [IO.Path]::GetFullPath($temp).TrimEnd('\')) {
        Remove-Item -LiteralPath $fixture.FullName -Recurse -Force
    }
}
