[CmdletBinding()]
param(
    [string]$Version,
    [string]$OutputDirectory = 'target/portable'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $base = (Get-Content -LiteralPath 'deploy/version' -Raw).Trim()
        $count = (& git rev-list --count HEAD).Trim()
        $Version = "$base.$count"
    }
    $env:NEXTTODO_VERSION = $Version
    New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null

    Write-Host "Building NextTodo $Version portable for Windows x64"
    Push-Location 'apps/web'
    try {
        pnpm exec vite build
    } finally {
        Pop-Location
    }

    $triple = (rustc -vV | Select-String -Pattern '^host: ').ToString().Substring(6).Trim()
    cargo build --release --locked -p nexttodo-cli
    if ($LASTEXITCODE -ne 0) { throw 'Building nexttodo-cli failed.' }
    $binDir = 'apps/desktop/src-tauri/binaries'
    New-Item -ItemType Directory -Force -Path $binDir | Out-Null
    Copy-Item -LiteralPath 'target/release/nexttodo.exe' -Destination (Join-Path $binDir "nexttodo-$triple.exe") -Force

    $configFile = Join-Path $OutputDirectory 'tauri.portable.json'
    $config = @{
        version = $Version
        build   = @{ beforeBuildCommand = '' }
        bundle  = @{ createUpdaterArtifacts = $false }
    } | ConvertTo-Json -Depth 6 -Compress
    [IO.File]::WriteAllText((Join-Path $root $configFile), $config, (New-Object Text.UTF8Encoding($false)))
    $configPath = Join-Path $root $configFile
    Push-Location 'apps/desktop'
    try {
        pnpm exec tauri build --no-bundle --config $configPath
        if ($LASTEXITCODE -ne 0) { throw 'Tauri build failed.' }
    } finally {
        Pop-Location
    }

    $releaseDir = 'apps/desktop/src-tauri/target/release'
    $exe = Join-Path $releaseDir 'nexttodo-desktop.exe'
    if (-not (Test-Path -LiteralPath $exe)) {
        $candidate = Get-ChildItem -LiteralPath $releaseDir -Filter '*.exe' | Where-Object { $_.Name -ne 'nexttodo.exe' } | Select-Object -First 1
        if (-not $candidate) { throw "Desktop executable not found in $releaseDir." }
        $exe = $candidate.FullName
    }

    $stageRoot = Join-Path $OutputDirectory "nexttodo-v$Version-windows-x64"
    if (Test-Path -LiteralPath $stageRoot) { Remove-Item -LiteralPath $stageRoot -Recurse -Force }
    $binOut = Join-Path $stageRoot 'bin'
    New-Item -ItemType Directory -Force -Path $binOut | Out-Null
    Copy-Item -LiteralPath $exe -Destination (Join-Path $stageRoot 'nexttodo-desktop.exe') -Force
    Copy-Item -LiteralPath 'target/release/nexttodo.exe' -Destination (Join-Path $binOut 'nexttodo.exe') -Force
    Copy-Item -LiteralPath 'apps/desktop/src-tauri/icons/app/windows' -Destination (Join-Path $stageRoot 'app-icons') -Recurse -Force
    Copy-Item -LiteralPath 'LICENSE' -Destination (Join-Path $stageRoot 'LICENSE') -Force

    $zip = Join-Path $OutputDirectory "nexttodo-v$Version-windows-x64.zip"
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        (Resolve-Path -LiteralPath $stageRoot).Path,
        (Join-Path (Resolve-Path -LiteralPath $OutputDirectory).Path "nexttodo-v$Version-windows-x64.zip"),
        [System.IO.Compression.CompressionLevel]::Optimal,
        $true
    )
    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    Write-Host "Portable zip: $zip"
    Write-Host "SHA-256: $hash"
} finally {
    Pop-Location
}
