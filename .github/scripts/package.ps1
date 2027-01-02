$ErrorActionPreference = 'Stop'

$metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Failed to read Cargo.toml.' }
$version = ($metadata.packages | Where-Object name -eq 'stella').version
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
    throw 'Use a stable X.Y.Z version for stella in Cargo.toml.'
}

$tag = "v$version"
$dist = Join-Path $metadata.target_directory 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
$name = "stella-$tag-windows-x64.zip"
$zip = Join-Path $dist $name
$exe = Join-Path $metadata.target_directory 'release\stella.exe'
Compress-Archive -LiteralPath $exe -DestinationPath $zip -Force
$hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $name" | Set-Content -LiteralPath "$zip.sha256" -Encoding ascii

$smoke = Join-Path $metadata.target_directory "smoke-$([guid]::NewGuid())"
Expand-Archive -LiteralPath $zip -DestinationPath $smoke
$process = Start-Process -FilePath (Join-Path $smoke 'stella.exe') -ArgumentList '--smoke-test' -WorkingDirectory $smoke -PassThru -WindowStyle Hidden
try {
    if (-not $process.WaitForExit(30000)) {
        throw 'Stella smoke test timed out.'
    }
    if ($process.ExitCode -ne 0) {
        throw "Stella smoke test failed with code $($process.ExitCode)."
    }
    "tag=$tag" | Add-Content -LiteralPath $env:GITHUB_OUTPUT -Encoding utf8
} finally {
    if (-not $process.HasExited) { $process.Kill() }
    $process.Dispose()
}
