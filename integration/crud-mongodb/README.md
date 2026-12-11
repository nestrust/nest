# nestrs-crud-mongodb

`MongoCrudService` accepts a MongoDB `Collection<Document>` and
`MongoCrudMetadata`. It uses the same prepared request as the SeaORM backend.
Declare the available fields and optional soft-delete field in metadata.
Identifiers default to BSON ObjectId, and additional ObjectId fields can be
configured explicitly.

Single-record mutations use the driver's atomic operations. Paginated reads
return total and page data from the same aggregation. Bulk inserts require a
replica set or sharded cluster because they run in a transaction. Run the
replica-set integration test with `./scripts/Test-CrudDatabases.ps1`.
