param()
$ErrorActionPreference = 'Stop'
$containerId = $null
try {
    # Only this source image, no token, DB, production network, or existing container.
    $containerId = (& docker run --rm --detach --label app=davra-mafia-local-qa --publish 127.0.0.1:18096:8090 davra-mafia:local-qa).Trim()
    if ($LASTEXITCODE -ne 0 -or $containerId -notmatch '^[0-9a-f]{64}$') { throw 'Owned image did not start.' }
    $live = $null
    for ($attempt = 0; $attempt -lt 15; $attempt++) {
        try { $live = Invoke-WebRequest http://127.0.0.1:18096/health/live -UseBasicParsing -TimeoutSec 2; break } catch { Start-Sleep -Milliseconds 400 }
    }
    if (-not $live -or $live.StatusCode -ne 200) { throw 'Container liveness failed.' }
    $ready = Invoke-WebRequest http://127.0.0.1:18096/health/ready -UseBasicParsing -TimeoutSec 3 -SkipHttpErrorCheck
    if ($ready.StatusCode -ne 503) { throw 'No-DB container must not claim readiness.' }
    $roles = Invoke-RestMethod http://127.0.0.1:18096/api/v1/catalog/roles -TimeoutSec 3
    if ($roles.reference.roles.Count -ne 34) { throw 'Container role catalog is incomplete.' }
    $page = Invoke-WebRequest http://127.0.0.1:18096/ -UseBasicParsing -TimeoutSec 3
    if ($page.StatusCode -ne 200) { throw 'Mini App index is unavailable.' }
    foreach ($asset in @('app.js','admin.js','social.js','voice.js','voice-worklet.js','chat.js','style.css')) {
        $response = Invoke-WebRequest "http://127.0.0.1:18096/$asset" -UseBasicParsing -TimeoutSec 3
        if ($response.StatusCode -ne 200) { throw "Missing container asset: $asset" }
    }
    $imageUser = (& docker image inspect davra-mafia:local-qa --format '{{.Config.User}}').Trim()
    if ($LASTEXITCODE -ne 0 -or $imageUser -ne '10001:10001') { throw 'Unexpected runtime user.' }
    Write-Output 'Docker smoke passed: nonroot, liveness, honest no-DB readiness, 34 roles, Mini App and all assets.'
} finally {
    if ($containerId -match '^[0-9a-f]{64}$') { & docker stop $containerId | Out-Null }
}

