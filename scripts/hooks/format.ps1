param($Payload, [string]$Repository)

$root = [IO.DirectoryInfo]::new($Repository)
$prefix = $root.FullName.TrimEnd('\') + '\'
$comparison = [StringComparison]::OrdinalIgnoreCase
$invalidChars = [IO.Path]::GetInvalidFileNameChars()

function Get-RustFile([string]$path) {
    if ($path -notmatch '\.rs\z') { return }
    $path = $path.Replace('/', '\')
    if (-not [IO.Path]::IsPathRooted($path)) {
        if (-not $Payload.cwd) { return }
        $path = ([string]$Payload.cwd).Replace('/', '\').TrimEnd('\') + '\' + $path
    }
    if (-not $path.StartsWith($prefix, $comparison)) { return }

    $item = $root
    try {
        foreach ($part in $path.Substring($prefix.Length).Split('\')) {
            if ($item -isnot [IO.DirectoryInfo]) { return }
            if ($part -eq '' -or $part -eq '.') { continue }
            if ($part -eq '..') {
                if ($item.FullName -eq $root.FullName) { return }
                $item = $item.Parent
                continue
            }
            if ($part -in @('target', '.git') -or $part.IndexOfAny($invalidChars) -ge 0 -or
                $part.EndsWith('.') -or $part.EndsWith(' ')) { return }

            $item = $item.EnumerateFileSystemInfos($part) | Where-Object {
                [string]::Equals($_.Name, $part, $comparison)
            } | Select-Object -First 1
            if (-not $item -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { return }
        }
        if ($item -is [IO.FileInfo]) { $item.FullName }
    } catch {
        return
    }
}

switch ($Payload.tool_name) {
    'apply_patch' {
        $pattern = '(?m)^\*\*\* (?:Add|Update) File: (?<path>[^\r\n]+)(?:\r?\n\*\*\* Move to: (?<path>[^\r\n]+))?\r?$'
        $paths = foreach ($match in [regex]::Matches([string]$Payload.tool_input.command, $pattern)) {
            $match.Groups['path'].Value
        }
    }
    { $_ -in @('Edit', 'Write', 'MultiEdit') } { $paths = $Payload.tool_input.file_path }
    default { exit 0 }
}
if (-not $paths) { exit 0 }

for ($directory = $root; $directory; $directory = $directory.Parent) {
    if ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint) { exit 0 }
}

$ErrorActionPreference = 'Continue'
$rustfmt = Get-Command rustfmt.exe -CommandType Application -ErrorAction SilentlyContinue
$seen = [Collections.Generic.HashSet[string]]::new()
Push-Location -LiteralPath $root.FullName
try {
    foreach ($path in $paths) {
        $file = Get-RustFile $path
        if (-not $file -or -not $seen.Add($file)) { continue }
        if (-not $rustfmt) {
            [Console]::Error.WriteLine('warning: rustfmt.exe was not found.')
            break
        }
        & $rustfmt.Source --edition 2024 --config skip_children=true -- $file 2>$null | Out-Null
        if ($LASTEXITCODE -ne 0) {
            [Console]::Error.WriteLine("warning: rustfmt failed for $file")
        }
    }
} finally {
    Pop-Location
}
exit 0
