# Rebuild the supplied Streets transport self-test with a loopback-only listener.
# Only transport sources and their notices are staged. No game files are needed.
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string]$StreetsOnlineSource,
    [string]$CxxCompiler,
    [string]$ResourceCompiler
)

$ErrorActionPreference = 'Stop'
$benchId = [guid]::NewGuid().ToString('N')
$bench = Join-Path $PSScriptRoot "../src-tauri/target/shared-play-streets-loopback/$benchId"
$source = Join-Path $bench 'source'
$build = Join-Path $bench 'build'
New-Item -ItemType Directory -Path "$source/src/netplay", "$source/tests", $build -Force | Out-Null

$files = @(
    'LICENSE', 'THIRD_PARTY_NOTICES.txt', 'tests/netplay_selftest.cpp',
    'src/netplay/netplay.cpp', 'src/netplay/netplay.h', 'src/netplay/wire.h',
    'src/netplay/video_codec.cpp', 'src/netplay/video_codec.h'
)
foreach ($file in $files) {
    Copy-Item -LiteralPath (Join-Path $StreetsOnlineSource $file) -Destination (Join-Path $source $file)
}

$wirePath = Join-Path $source 'src/netplay/wire.h'
$wire = [IO.File]::ReadAllText($wirePath)
$listener = @'
// Dual-stack (IPv4 + IPv6) listening socket.
inline SOCKET Listen(uint16_t port, std::string* error) {
  SOCKET s = socket(AF_INET6, SOCK_STREAM, IPPROTO_TCP);
  if (s == INVALID_SOCKET) return *error = "socket() failed", INVALID_SOCKET;
  DWORD v6only = 0;
  setsockopt(s, IPPROTO_IPV6, IPV6_V6ONLY, reinterpret_cast<const char*>(&v6only), sizeof(v6only));
  sockaddr_in6 addr{};
  addr.sin6_family = AF_INET6;
  addr.sin6_port = htons(port);
  addr.sin6_addr = in6addr_any;
'@
$loopbackListener = @'
// Local-only listener for the Drop feasibility bench.
inline SOCKET Listen(uint16_t port, std::string* error) {
  SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
  if (s == INVALID_SOCKET) return *error = "socket() failed", INVALID_SOCKET;
  sockaddr_in addr{};
  addr.sin_family = AF_INET;
  addr.sin_port = htons(port);
  addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
'@
$wire = $wire.Replace("`r`n", "`n")
$listener = $listener.Replace("`r`n", "`n")
if ([regex]::Matches($wire, [regex]::Escape($listener)).Count -ne 1) {
    throw 'The Streets listener changed. Review its bind before running this bench.'
}
[IO.File]::WriteAllText($wirePath, $wire.Replace($listener, $loopbackListener.Replace("`r`n", "`n")))

@'
cmake_minimum_required(VERSION 3.25)
project(streets_loopback LANGUAGES CXX)
add_executable(netplay_selftest tests/netplay_selftest.cpp src/netplay/netplay.cpp src/netplay/video_codec.cpp)
target_compile_features(netplay_selftest PRIVATE cxx_std_23)
target_include_directories(netplay_selftest PRIVATE src)
target_compile_definitions(netplay_selftest PRIVATE WIN32_LEAN_AND_MEAN NOMINMAX)
target_link_libraries(netplay_selftest PRIVATE ws2_32 iphlpapi mfplat mfuuid wmcodecdspuuid ole32 oleaut32 strmiids)
enable_testing()
add_test(NAME streets_netplay_loopback COMMAND netplay_selftest)
set_tests_properties(streets_netplay_loopback PROPERTIES TIMEOUT 40)
'@ | Set-Content -LiteralPath (Join-Path $source 'CMakeLists.txt') -Encoding ascii

$configure = @('-S', $source, '-B', $build, '-G', 'Ninja', '-DCMAKE_BUILD_TYPE=Release')
if ($CxxCompiler) { $configure += "-DCMAKE_CXX_COMPILER:FILEPATH=$($CxxCompiler.Replace('\', '/'))" }
if ($ResourceCompiler) { $configure += "-DCMAKE_RC_COMPILER:FILEPATH=$($ResourceCompiler.Replace('\', '/'))" }
cmake @configure
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cmake --build $build
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$hash = (Get-FileHash -LiteralPath (Join-Path $build 'netplay_selftest.exe') -Algorithm SHA256).Hash
Write-Output "Self-test SHA-256 $hash"
ctest --test-dir $build --verbose --output-on-failure
exit $LASTEXITCODE
