param(
    [string]$NsisCompiler = "makensis.exe",
    [string]$Version = "0.1.0"
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$scriptPath = Join-Path $PSScriptRoot "eminqa.nsi"
$releaseExe = Join-Path $repoRoot "target\release\eminqa.exe"
$distDir = Join-Path $repoRoot "dist"
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must use three numeric components, for example 0.1.0" }

Push-Location $repoRoot
try {
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw "Rust release build failed with exit code $LASTEXITCODE" }
    if (-not (Test-Path -LiteralPath $releaseExe -PathType Leaf)) { throw "Release executable missing: $releaseExe" }

    $compiler = Get-Command $NsisCompiler -ErrorAction SilentlyContinue
    $compilerPath = if ($compiler) { $compiler.Source } else { $null }
    if (-not $compilerPath) {
        $compilerCandidates = @()
        if (${env:ProgramFiles(x86)}) { $compilerCandidates += (Join-Path ${env:ProgramFiles(x86)} "NSIS\makensis.exe") }
        if ($env:ProgramFiles) { $compilerCandidates += (Join-Path $env:ProgramFiles "NSIS\makensis.exe") }
        if ($env:ChocolateyInstall) { $compilerCandidates += (Join-Path $env:ChocolateyInstall "bin\makensis.exe") }
        $compilerPath = $compilerCandidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    }
    if (-not $compilerPath) {
        throw "NSIS compiler not found. Install the free NSIS compiler and rerun; no installer was produced."
    }
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null
    & $compilerPath "/DEMINQA_VERSION=$Version" "/DSOURCE_DIR=$repoRoot\target\release" "/DOUTPUT_DIR=$distDir" "/DREPO_DIR=$repoRoot" $scriptPath
    if ($LASTEXITCODE -ne 0) { throw "NSIS failed with exit code $LASTEXITCODE" }

    $installer = Join-Path $distDir "EminQA-Setup-$Version-x64.exe"
    if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) { throw "NSIS reported success but output is missing: $installer" }
    Get-Item -LiteralPath $installer | Select-Object FullName, Length, LastWriteTime
}
finally {
    Pop-Location
}
