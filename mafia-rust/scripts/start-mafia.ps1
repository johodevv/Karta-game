param([string]$Toolchain = 'stable-x86_64-pc-windows-gnu')
$ErrorActionPreference = 'Stop'
$projectDirectory = Split-Path -Parent $PSScriptRoot
$configurationPath = Join-Path $projectDirectory '.env.local'
if (-not (Test-Path -LiteralPath $configurationPath)) {
    throw '.env.local faylini .env.example dan yarating.'
}
# Read plain KEY=value data only. Never execute configuration as PowerShell code.
foreach ($configurationLine in [IO.File]::ReadAllLines($configurationPath)) {
    $configurationLine = $configurationLine.Trim()
    if (-not $configurationLine -or $configurationLine.StartsWith('#')) { continue }
    if ($configurationLine -notmatch '^([A-Z][A-Z0-9_]*)=(.*)$') {
        throw '.env.local ichida KEY=value shakliga mos kelmagan qator bor.'
    }
    $configurationKey = $Matches[1]
    $configurationValue = $Matches[2].Trim()
    if ($configurationValue.Length -ge 2 -and (
        ($configurationValue.StartsWith('"') -and $configurationValue.EndsWith('"')) -or
        ($configurationValue.StartsWith("'") -and $configurationValue.EndsWith("'")))) {
        $configurationValue = $configurationValue.Substring(1, $configurationValue.Length - 2)
    }
    if ($configurationValue -and -not [Environment]::GetEnvironmentVariable($configurationKey, 'Process')) {
        [Environment]::SetEnvironmentVariable($configurationKey, $configurationValue, 'Process')
    }
}
if ($env:MAFIA_BOT_TOKEN -and -not $env:MAFIA_EXPECTED_BOT_ID) {
    $env:MAFIA_EXPECTED_BOT_ID = $env:MAFIA_BOT_TOKEN.Split(':')[0]
}
$cargoDirectory = Join-Path $env:USERPROFILE '.cargo/bin'
$env:PATH = "$cargoDirectory;C:/msys64/ucrt64/bin;$env:PATH"
$runtimeExecutable = $null
Push-Location -LiteralPath $projectDirectory
try {
    & cargo "+$Toolchain" build -p mafia-server --locked -j 2
    if ($LASTEXITCODE -ne 0) { throw 'Mafia serverini build qilish tugamadi.' }
    # Windows locks running executables. Run an isolated copy so later builds remain possible.
    $runtimeDirectory = Join-Path $projectDirectory 'work/mafia-runtime'
    [void](New-Item -ItemType Directory -Path $runtimeDirectory -Force)
    $runtimeExecutable = Join-Path $runtimeDirectory ('mafia-' + [Guid]::NewGuid().ToString('N') + '.exe')
    Copy-Item -LiteralPath (Join-Path $projectDirectory 'target/debug/mafia-server.exe') -Destination $runtimeExecutable
    & $runtimeExecutable
    if ($LASTEXITCODE -ne 0) { throw 'Mafia serveri ishga tushmadi; yuqoridagi xatoni tekshiring.' }
} finally {
    if ($runtimeExecutable -and (Test-Path -LiteralPath $runtimeExecutable)) {
        Remove-Item -LiteralPath $runtimeExecutable
    }
    Pop-Location
}
