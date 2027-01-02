$ErrorActionPreference = 'Stop'
$temp = [IO.Path]::GetTempPath()
$snapshot = New-Item -ItemType Directory -Path (Join-Path $temp "stella-index-$([guid]::NewGuid())")
try {
    $prefix = $snapshot.FullName.Replace('\', '/') + '/'
    git checkout-index --all "--prefix=$prefix"
    if ($LASTEXITCODE) { throw 'Cannot read the staged files.' }

    Push-Location -LiteralPath $snapshot.FullName
    try {
        cargo fmt --all -- --check
        if ($LASTEXITCODE) { throw 'Format and stage the affected Rust files before committing.' }
    } finally {
        Pop-Location
    }
} finally {
    if ($snapshot.Parent.FullName -eq [IO.Path]::GetFullPath($temp).TrimEnd('\')) {
        Remove-Item -LiteralPath $snapshot.FullName -Recurse -Force
    }
}
