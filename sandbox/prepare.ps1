$ErrorActionPreference = 'Stop'

$releaseExe = Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\stella.exe'
if (-not (Test-Path -LiteralPath $releaseExe -PathType Leaf)) {
    throw 'Run cargo build --release --locked before preparing Windows Sandbox.'
}

$sharedFolder = Join-Path $PSScriptRoot 'Stella'
New-Item -ItemType Directory -Path $sharedFolder -Force | Out-Null
Copy-Item -LiteralPath $releaseExe -Destination (Join-Path $sharedFolder 'stella.exe')

$hostFolder = [System.Security.SecurityElement]::Escape($sharedFolder)
$configPath = Join-Path $PSScriptRoot 'stella-test.wsb'
@"
<Configuration>
  <Networking>Disable</Networking>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>$hostFolder</HostFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
  </MappedFolders>
</Configuration>
"@ | Set-Content -LiteralPath $configPath -Encoding UTF8

Write-Output $configPath
