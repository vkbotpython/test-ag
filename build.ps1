[CmdletBinding()]
param(
    [ValidateSet("release", "debug")]
    [string]$Profile = "release",
    [string]$Target = "",
    [switch]$Universal,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

function Show-Usage {
    Write-Host "Usage: .\build.ps1 [-Profile release|debug] [-Target TRIPLE] [-Universal] [cargo args...]"
    Write-Host ""
    Write-Host "Examples:"
    Write-Host "  .\build.ps1"
    Write-Host "  .\build.ps1 -Profile debug"
    Write-Host "  .\build.ps1 -Target aarch64-pc-windows-msvc"
    Write-Host "  .\build.ps1 -Universal        # macOS universal2 (arm64 + x86_64)"
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo was not found in PATH. Install Rust from https://rustup.rs"
    exit 1
}

$onWindows = $false
$onMacOS = $false
$onLinux = $false
try {
    $onWindows = [System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform(
        [System.Runtime.InteropServices.OSPlatform]::Windows
    )
    $onMacOS = [System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform(
        [System.Runtime.InteropServices.OSPlatform]::OSX
    )
    $onLinux = [System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform(
        [System.Runtime.InteropServices.OSPlatform]::Linux
    )
} catch {
    $onWindows = $env:OS -eq "Windows_NT"
    $onMacOS = $false
    $onLinux = -not $onWindows
}

$osName = if ($onWindows) { "windows" } elseif ($onMacOS) { "macos" } else { "linux" }
$profileDir = if ($Profile -eq "debug") { "debug" } else { "release" }
$cargoArgsList = @()
if ($null -ne $CargoArgs) {
    $cargoArgsList = @($CargoArgs)
}

function Get-ArchFromTarget([string]$targetTriple, [string]$hostArch) {
    if ($targetTriple -match "aarch64|arm64") { return "arm64" }
    if ($targetTriple -match "x86_64|amd64") { return "x64" }
    return $hostArch
}

$hostArch = switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()) {
    "X64" { "x64" }
    "Arm64" { "arm64" }
    "X86" { "x86" }
    default { "unknown" }
}

if ($Universal -and -not $onMacOS) {
    Write-Error "-Universal is only supported on macOS"
    exit 2
}
if ($Universal -and $Target) {
    Write-Error "-Universal cannot be combined with -Target"
    exit 2
}

function Invoke-CargoBuild([string]$targetTriple) {
    $argsList = @("build")
    if ($Profile -ne "debug") {
        $argsList += "--release"
    }
    if ($targetTriple) {
        $argsList += @("--target", $targetTriple)
    }
    if ($cargoArgsList.Count -gt 0) {
        $argsList += $cargoArgsList
    }
    & cargo @argsList
    if ($LASTEXITCODE -ne 0) {
        Write-Error "Build failed."
        exit 1
    }
}

New-Item -ItemType Directory -Force -Path "dist" | Out-Null

if ($Universal) {
    Write-Host "[build] profile: $profileDir"
    Write-Host "[build] macOS universal2 (arm64 + x86_64)"
    Invoke-CargoBuild "aarch64-apple-darwin"
    Invoke-CargoBuild "x86_64-apple-darwin"
    $output = "dist/Open_AG_Patcher_macOS"
    & lipo -create `
        "target/aarch64-apple-darwin/$profileDir/open-ag-patcher" `
        "target/x86_64-apple-darwin/$profileDir/open-ag-patcher" `
        -output $output
    if ($LASTEXITCODE -ne 0) { exit 1 }
    & lipo $output -verify_arch x86_64 arm64
    if ($LASTEXITCODE -ne 0) { exit 1 }
    & chmod +x $output
} else {
    Write-Host "[build] profile: $profileDir"
    if ($Target) {
        Write-Host "[build] target:  $Target"
        Invoke-CargoBuild $Target
        $artifact = "target/$Target/$profileDir/open-ag-patcher"
    } else {
        Invoke-CargoBuild ""
        $artifact = "target/$profileDir/open-ag-patcher"
    }
    if ($onWindows) {
        $artifact += ".exe"
    }
    if (-not (Test-Path -LiteralPath $artifact)) {
        Write-Error "Build artifact not found: $artifact"
        exit 1
    }
    $archName = Get-ArchFromTarget $Target $hostArch
    $output = switch ($osName) {
        "windows" { "dist/Open_AG_Patcher_Windows_$archName.exe" }
        "macos" { "dist/Open_AG_Patcher_macOS_$archName" }
        default { "dist/Open_AG_Patcher_Linux_$archName" }
    }
    Copy-Item -Force -LiteralPath $artifact -Destination $output
    if (-not $onWindows) {
        & chmod +x $output
    }
}

$size = (Get-Item -LiteralPath $output).Length
Write-Host "[OK] Built: $output"
Write-Host "[OK] Size:  $size bytes"
