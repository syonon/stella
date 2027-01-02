[CmdletBinding(DefaultParameterSetName = 'Standard')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Fast')]
    [switch]$Fast,

    [Parameter(Mandatory, ParameterSetName = 'Full')]
    [switch]$Full
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

function Invoke-Cargo([string[]]$CargoArguments) {
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo $($CargoArguments -join ' ') failed (exit $LASTEXITCODE)."
    }
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $repoRoot
try {
    Invoke-Cargo @('fmt', '--all', '--', '--check')
    if ($Fast) {
        Invoke-Cargo @('check', '--workspace', '--locked')
        return
    }

    Invoke-Cargo @('clippy', '--workspace', '--locked', '--all-targets', '--', '-D', 'warnings')
    Invoke-Cargo @('test', '--workspace', '--locked')

    if ($Full) {
        & (Join-Path $PSScriptRoot 'test-ci-changes.ps1')
        & (Join-Path $PSScriptRoot 'hooks/test-hooks.ps1')
        $exe = Invoke-Cargo @('build', '--locked', '--workspace', '--message-format=json-render-diagnostics') |
            ForEach-Object { $_ | ConvertFrom-Json } |
            Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'stella' -and $_.executable } |
            Select-Object -ExpandProperty executable
        if (@($exe).Count -ne 1) {
            throw 'Expected one stella executable from cargo build.'
        }
        $process = Start-Process -FilePath $exe -ArgumentList '--smoke-test' -WorkingDirectory $repoRoot -PassThru -WindowStyle Hidden
        try {
            if (-not $process.WaitForExit(30000)) {
                throw 'Stella smoke test timed out after 30 seconds.'
            }
            if ($process.ExitCode -ne 0) {
                throw "Stella smoke test failed with code $($process.ExitCode)."
            }
        } finally {
            if (-not $process.HasExited) { $process.Kill() }
            $process.Dispose()
        }
    }
} catch {
    Write-Error -ErrorRecord $_ -ErrorAction Continue
    exit 1
} finally {
    Pop-Location
}
