param()
$ErrorActionPreference = 'Stop'
$pgDirectory = 'C:/msys64/ucrt64/bin'
$projectDirectory = Split-Path -Parent $PSScriptRoot
$qaSource = 'mafia_rust_20261231'
$qaTarget = 'mafia_restore_' + [DateTime]::UtcNow.ToString('yyyyMMddHHmmss')
if ($qaTarget -notmatch '^mafia_restore_[0-9]{14}$') { throw 'Invalid owned recovery target.' }
$backupDirectory = Join-Path $projectDirectory 'work/recovery'
[void](New-Item -ItemType Directory -Path $backupDirectory -Force)
$backupPath = Join-Path $backupDirectory ($qaTarget + '.dump')
# Fixed local fixture only. Never accepts a production URL or credentials.
& "$pgDirectory/pg_dump.exe" -h 127.0.0.1 -p 55439 -U kx_test -d $qaSource --schema=mafia --format=custom --no-owner --no-acl --file $backupPath
if ($LASTEXITCODE -ne 0) { throw 'Owned fixture backup failed.' }
& "$pgDirectory/createdb.exe" -h 127.0.0.1 -p 55439 -U kx_test $qaTarget
if ($LASTEXITCODE -ne 0) { throw 'Owned recovery database creation failed.' }
& "$pgDirectory/pg_restore.exe" -h 127.0.0.1 -p 55439 -U kx_test -d $qaTarget --exit-on-error --no-owner --no-acl $backupPath
if ($LASTEXITCODE -ne 0) { throw 'Owned recovery restore failed.' }
$verificationSql = @'
SELECT json_build_object(
 'schema_version',(SELECT max(version) FROM mafia.schema_versions),
 'rooms',(SELECT count(*) FROM mafia.rooms),
 'profiles',(SELECT count(*) FROM mafia.profiles),
 'unbalanced_operations',(SELECT count(*) FROM (SELECT operation_id,currency FROM mafia.ledger GROUP BY operation_id,currency HAVING sum(delta)<>0) x),
 'invalid_snapshots',(SELECT count(*) FROM mafia.rooms WHERE snapshot IS NULL OR jsonb_typeof(snapshot)<>'object')
)::text;
'@
$restored = & "$pgDirectory/psql.exe" -h 127.0.0.1 -p 55439 -U kx_test -d $qaTarget -X -A -t -v ON_ERROR_STOP=1 -c $verificationSql
if ($LASTEXITCODE -ne 0) { throw 'Recovery verification failed.' }
$report = $restored | ConvertFrom-Json
if ($report.schema_version -lt 17 -or $report.rooms -lt 1 -or $report.profiles -lt 1 -or $report.unbalanced_operations -ne 0 -or $report.invalid_snapshots -ne 0) { throw 'Restored fixture invariants failed.' }
$report | Add-Member -NotePropertyName target -NotePropertyValue $qaTarget
$report | Add-Member -NotePropertyName archive_sha256 -NotePropertyValue (Get-FileHash -LiteralPath $backupPath -Algorithm SHA256).Hash
$report | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $backupDirectory ($qaTarget + '.json')) -Encoding utf8
$report | ConvertTo-Json
