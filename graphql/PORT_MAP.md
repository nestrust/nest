# @nestjs/graphql -> nestrs-graphql

Upstream source: `graphql-upstream/packages/graphql/lib` (`@nestjs/graphql` 13.4.2).

Mapping rule: preserve folders, convert `-` and `.` separators to snake_case, and map
`index.ts` files to `mod.rs`. The generated Rust layout under `graphql/src` mirrors
all upstream TypeScript source files; extra `mod.rs` files exist only where Rust needs
module declarations for directories that do not have an upstream `index.ts`.

GraphQL runtime replacement:

- npm `graphql` / `graphql-js` -> Rust `async-graphql`
- `@graphql-tools/*` merge/schema utilities -> Rust adapter/util layer around
  `async-graphql`; deeper SDL merge/codegen work should use `apollo-compiler` if needed
- `graphql-tag` -> raw SDL strings parsed by Rust GraphQL tooling
- `chokidar` -> `notify` when watch mode is implemented
- `fast-glob` -> `globwalk`
- `lodash` helpers -> std iterator/collection utilities
- `reflect-metadata` and Nest decorators -> explicit Rust descriptors now, proc macros later

Core implemented Rust surface:

- `GraphQLModule`, `GraphQLFactory`, `GraphQLSchemaHost`, `GraphQLTypesLoader`
- `AbstractGraphQLDriver` trait and default `AsyncGraphQLDriver`
- `GqlModuleOptions`, `GqlModuleAsyncOptions`, `Provider`, `DynamicModule`
- `GraphQLISODateTime`, `GraphQLTimestamp`
- `normalizeRoutePath`, `normalizeResolverArgs`, `generateString`

Parity backlog from upstream tests:

- metadata collections, field directives, enum defaults, duplicate root field policy
- decorator/register-in filtering and mapped type helpers
- federation subgraph/gateway behavior
- generated TypeScript definitions output
