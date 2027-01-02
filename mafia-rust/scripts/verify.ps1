param([string]$Toolchain = 'stable-x86_64-pc-windows-gnu')
$ErrorActionPreference = 'Stop'
# Never silently count skipped SQL tests as a successful release check.
$fixtureUrl = 'postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231'
if ($env:MAFIA_TEST_DATABASE_URL -ne $fixtureUrl) {
    throw 'Set MAFIA_TEST_DATABASE_URL to the documented owned localhost fixture before verification. Production URLs are forbidden.'
}
$projectDirectory = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectDirectory
try {
    & python scripts/build-i18n.py --check
    if ($LASTEXITCODE -ne 0) { throw 'Locale source/generated validation failed.' }
    & node scripts/test-i18n.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Locale rendering validation failed.' }
    & node scripts/test-voice-codec.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Voice codec validation failed.' }
    foreach ($file in Get-ChildItem -LiteralPath web -Filter '*.js') {
        & node --check $file.FullName
        if ($LASTEXITCODE -ne 0) { throw 'JavaScript syntax validation failed.' }
    }
    & cargo "+$Toolchain" fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Rust formatting validation failed.' }
    & cargo "+$Toolchain" test --workspace --locked -j 2
    if ($LASTEXITCODE -ne 0) { throw 'Rust/SQL validation failed.' }
    & cargo "+$Toolchain" clippy --workspace --all-targets --locked -j 2 -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw 'Strict Clippy validation failed.' }
    & cargo "+$Toolchain" build -p mafia-server --locked -j 2
    if ($LASTEXITCODE -ne 0) { throw 'Executable build failed.' }
    Write-Output 'Local checks passed. Real Telegram, HTTPS, devices, Linux image and reference parity remain separate acceptance checks.'
} finally {
    Pop-Location
}
