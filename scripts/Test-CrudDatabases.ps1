$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$workspace = Split-Path -Parent $PSScriptRoot
$runId = [Guid]::NewGuid().ToString('N').Substring(0, 10)
$containers = [System.Collections.Generic.List[string]]::new()

function Invoke-Docker([string[]] $DockerArguments) {
    $output = & docker @DockerArguments
    if ($LASTEXITCODE -ne 0) { throw ('Docker failed: ' + $DockerArguments[0]) }
    return $output
}

function Start-TestDatabase([string] $Label, [int] $Port, [string[]] $DatabaseArguments) {
    $name = "nestrs-crud-$Label-$runId"
    Invoke-Docker (@('run', '--rm', '-d', '--name', $name, '-p', "127.0.0.1::$Port") + $DatabaseArguments) | Out-Null
    $containers.Add($name)
    $mapping = Invoke-Docker @('port', $name, "$Port/tcp") | Select-Object -First 1
    return @{ Name = $name; Port = ($mapping -replace '^.*:', '') }
}

function Wait-TestDatabase([string] $Label, [string[]] $DockerArguments) {
    $deadline = [DateTime]::UtcNow.AddMinutes(3)
    do {
        & docker @DockerArguments 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { return }
        Start-Sleep -Seconds 2
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "$Label did not become ready"
}

Push-Location -LiteralPath $workspace
try {
    $packages = @('-p', 'nestrs-crud', '-p', 'nestrs-crud-request', '-p', 'nestrs-crud-seaorm', '-p', 'nestrs-crud-mongodb')
    & cargo +1.90.0 test --locked @packages --no-run
    if ($LASTEXITCODE -ne 0) { throw 'CRUD test build failed' }

    $pg = Start-TestDatabase 'postgres' 5432 @('-e', 'POSTGRES_USER=crud', '-e', 'POSTGRES_PASSWORD=crud_demo', '-e', 'POSTGRES_DB=crud', 'postgres:17-alpine')
    $mysql = Start-TestDatabase 'mysql' 3306 @('-e', 'MYSQL_ROOT_PASSWORD=crud_root', '-e', 'MYSQL_DATABASE=crud', '-e', 'MYSQL_USER=crud', '-e', 'MYSQL_PASSWORD=crud_demo', 'mysql:8.4')
    $mongo = Start-TestDatabase 'mongodb' 27017 @('mongo:8.0', '--replSet', 'crud-rs', '--bind_ip_all')

    Wait-TestDatabase 'PostgreSQL' @('exec', $pg.Name, 'pg_isready', '-h', '127.0.0.1', '-U', 'crud', '-d', 'crud')
    Wait-TestDatabase 'MySQL' @('exec', '-e', 'MYSQL_PWD=crud_demo', $mysql.Name, 'mysql', '-h127.0.0.1', '-ucrud', 'crud', '-e', 'SELECT 1')
    Wait-TestDatabase 'MongoDB' @('exec', $mongo.Name, 'mongosh', '--quiet', '--eval', 'quit(db.runCommand({ping:1}).ok ? 0 : 1)')
    Invoke-Docker @('exec', $mongo.Name, 'mongosh', '--quiet', '--eval', 'rs.initiate({_id:"crud-rs",members:[{_id:0,host:"localhost:27017"}]})') | Out-Null
    Wait-TestDatabase 'MongoDB primary' @('exec', $mongo.Name, 'mongosh', '--quiet', '--eval', 'quit(db.hello().isWritablePrimary ? 0 : 1)')

    $env:CRUD_TEST_POSTGRES = 'postgres://crud:crud_demo@127.0.0.1:' + $pg.Port + '/crud'
    $env:CRUD_TEST_MYSQL = 'mysql://crud:crud_demo@127.0.0.1:' + $mysql.Port + '/crud'
    $env:CRUD_TEST_MONGO = 'mongodb://127.0.0.1:' + $mongo.Port + '/?replicaSet=crud-rs&directConnection=true'
    & cargo +1.90.0 test --locked @packages --no-fail-fast -- --include-ignored
    if ($LASTEXITCODE -ne 0) { throw 'CRUD database tests failed' }
} catch {
    foreach ($container in $containers) { & docker logs --tail 20 $container }
    throw
} finally {
    foreach ($container in $containers) { & docker stop --time 3 $container | Out-Null }
    Pop-Location
}
