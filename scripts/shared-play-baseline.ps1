# Read-only Windows baseline for Shared Play development. Does not read .env,
# account/config files, database state, certificates or pairing credentials.
# It never starts/stops a service, joins a network or changes the firewall.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

function Test-LocalListener {
    param([string]$Name, [int]$Port)
    $probe = [System.Net.Sockets.TcpClient]::new()
    try {
        $pending = $probe.ConnectAsync('127.0.0.1', $Port)
        $ready = $pending.Wait(500)
        [pscustomobject]@{ Name = $Name; Port = $Port; Reachable = ($ready -and $probe.Connected) }
    }
    catch {
        [pscustomobject]@{ Name = $Name; Port = $Port; Reachable = $false }
    }
    finally {
        $probe.Dispose()
    }
}

function Get-BinaryIdentity {
    param([string]$Scope, [string]$Path)
    if (Test-Path -LiteralPath $Path -PathType Leaf) {
        $item = Get-Item -LiteralPath $Path
        [pscustomobject]@{
            Scope = $Scope
            Path = $item.FullName
            FileVersion = $item.VersionInfo.FileVersion
            Bytes = $item.Length
            Sha256 = (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash
        }
    }
}

$devRoot = Join-Path $env:APPDATA 'drop-debug'
$liveRoot = Join-Path $env:APPDATA 'drop'
$identities = @(
    foreach ($scope in @('Dev', 'Release')) {
        $root = if ($scope -eq 'Dev') { $devRoot } else { $liveRoot }
        Get-BinaryIdentity $scope (Join-Path $root 'tools\sunshine\sunshine.exe')
        Get-BinaryIdentity $scope (Join-Path $root 'tools\sunshine\Sunshine\sunshine.exe')
        Get-BinaryIdentity $scope (Join-Path $root 'tools\moonlight\Moonlight.exe')
        Get-BinaryIdentity $scope (Join-Path $root 'tools\moonlight\Moonlight\Moonlight.exe')
    }
)

[pscustomobject]@{
    RecordedUtc = [DateTime]::UtcNow.ToString('o')
    DevRootPresent = Test-Path -LiteralPath $devRoot -PathType Container
    ReadOnlyLibraryMappingPresent = Test-Path -LiteralPath 'R:\' -PathType Container
    LibraryPermissionsVerified = $false
    DatabaseTargetVerified = $false
    Listeners = @(
        Test-LocalListener 'Dev server' 4000
        Test-LocalListener 'Dev frontend' 1432
        Test-LocalListener 'Release Sunshine' 47989
        Test-LocalListener 'Dev Sunshine' 48989
        Test-LocalListener 'System ZeroTier API' 9993
    )
    Binaries = $identities
} | ConvertTo-Json -Depth 5
