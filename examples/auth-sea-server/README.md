# Nestrs Auth/User SEA Server Example

This example ports the NestJS template auth and user slices into Rust.

The application code keeps the NestJS shape: `AppModule`, feature modules,
controllers, services, guards, DTOs, and bootstrap-time database migration.
The HTTP transport is Axum, and database access runs through `nestrs-sea`
backed by SeaORM.

## Run

```powershell
$env:NESTRS_EXAMPLE_DATABASE_URL = "postgres://postgres:AnyPassword@localhost:5432/postgres"
cargo run -p nestrs-example-auth-sea-server
```

Open Swagger UI at `http://127.0.0.1:3008/docs`.

The migration creates the auth/user tables and seeds:

- email: `sysadmin@iscssoft.com`
- password: `Password@123`

## Try

```powershell
$login = Invoke-RestMethod http://127.0.0.1:3008/auth/login/json `
  -Method Post `
  -ContentType application/json `
  -Body '{"email":"sysadmin@iscssoft.com","password":"Password@123"}'

$headers = @{ Authorization = "Bearer $($login.access_token)" }
Invoke-RestMethod http://127.0.0.1:3008/auth/tokens/check -Headers $headers
Invoke-RestMethod http://127.0.0.1:3008/users/profile -Headers $headers
Invoke-RestMethod http://127.0.0.1:3008/users -Headers $headers
Invoke-RestMethod http://127.0.0.1:3008/smoke
```

If Postgres is not running, the server still boots and database-backed routes
return `503`.
