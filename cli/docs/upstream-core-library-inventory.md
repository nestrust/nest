# Upstream core library inventory

References: `nest-cli/lib/configuration`, `lib/runners`, `lib/package-managers`, `lib/schematics`.

## Configuration

Configuration files:

- Explicit `--config [path]` is read when provided.
- Without explicit config, the loader tries `nest-cli.json` then `.nest-cli.json`.
- Missing config falls back to `defaultConfiguration`.
- Loaded configs are cached by reader class name plus config name.
- Lack of file permissions prints the reader error and exits status 1.

Default configuration:

```text
language: ts
sourceRoot: src
collection: @nestjs/schematics
entryFile: main
exec: node
projects: {}
monorepo: false
compilerOptions.builder: { type: tsc, options: { configPath: <default tsconfig> } }
compilerOptions.webpack: false
compilerOptions.plugins: []
compilerOptions.assets: []
compilerOptions.manualRestart: false
generateOptions: {}
```

Important schema fields:

- Top-level: `language`, `collection`, `sourceRoot`, `entryFile`, `exec`, `monorepo`, `compilerOptions`, `generateOptions`, `projects`.
- Project-level: `type`, `root`, `entryFile`, `exec`, `sourceRoot`, `compilerOptions`.
- Compiler options: `tsConfigPath`, deprecated `webpack`, deprecated `webpackConfigPath`, `plugins`, `assets`, `deleteOutDir`, `manualRestart`, `builder`.
- Builder variants: string `tsc`/`swc`/`webpack`, or typed object with `type` and builder-specific `options`.
- Assets: either a glob string or `{ glob, include?, flat?, exclude?, outDir?, watchAssets? }`.
- Generate options: `spec`, `flat`, `specFileSuffix`, `baseDir`.

Resolution behavior:

- File config shallow-merges into defaults.
- `compilerOptions` receives a second-level merge with default compiler options when present.
- Per-project values override global values in `getValueOrDefault`.
- CLI options override both project and global config when their value is not `undefined` or `null`.
- Project names containing dots are handled by quoting the app name in dotted property paths.

## Runners

Runner types:

- `GitRunner`: binary `git`.
- `NpmRunner`: binary `npm`.
- `YarnRunner`: binary `yarn`.
- `PnpmRunner`: binary `pnpm`.
- `SchematicRunner`: binary `node`, first arg is the resolved Angular schematics CLI path.

Execution behavior:

- `AbstractRunner.run(command, collect = false, cwd = process.cwd())` spawns `[binary, args..., command].join(' ')`.
- Spawn options use `shell: true`.
- `collect: false` inherits stdio.
- `collect: true` pipes stdio and resolves with the first stdout chunk with one newline removed.
- Exit code 0 resolves `null` when no collected stdout resolved first.
- Nonzero close prints `RUNNER_EXECUTION_ERROR` and rejects.
- `rawFullCommand(command)` returns the display command used in package manager failure messages.

Factory behavior:

- `RunnerFactory.create` supports schematic, npm, yarn, and pnpm enum values.
- Unsupported enum values print `[WARN] Unsupported runner: <runner>` and return `undefined`.
- `SchematicRunner.findClosestSchematicsBinary()` resolves `@angular-devkit/schematics-cli/bin/schematics.js` using module paths and throws if unavailable.

## Package managers

Supported managers:

- `npm`
- `yarn`
- `pnpm`

Factory behavior:

- `PackageManagerFactory.create(name)` returns a concrete manager or throws `Package manager <name> is not managed.`
- `PackageManagerFactory.find()` inspects `process.cwd()` for lockfiles.
- Detection order is `yarn.lock`, then `pnpm-lock.yaml`, then default `npm`.
- Directory read errors also fall back to `npm`.

Command table:

| Manager | install | add | update | remove | production flag | development flag | silent flag |
| --- | --- | --- | --- | --- | --- | --- | --- |
| npm | `install` | `install` | `update` | `uninstall` | `--save` | `--save-dev` | `--silent` |
| yarn | `install` | `add` | `upgrade` | `remove` | empty | `-D` | `--silent` |
| pnpm | `install --strict-peer-dependencies=false` | `install --strict-peer-dependencies=false` | `update` | `uninstall` | `--save` | `--save-dev` | `--reporter=silent` |

Operations:

- `install(directory, packageManager)` runs `<install> <silentFlag>` inside the normalized generated directory with spinner output.
- `version()` runs `--version` with collected output.
- `addProduction(dependencies, tag)` runs `<add> <saveFlag> dep@tag...`, starts a spinner, and returns boolean success.
- `addDevelopment(dependencies, tag)` runs `<add> <saveDevFlag> dep@tag...`.
- `getProduction()` and `getDevelopment()` read `package.json` from cwd and map dependency objects to `{ name, version }`.
- `updateProduction` and `updateDevelopment` both run `<update> deps...`.
- `upgradeProduction` and `upgradeDevelopment` delete then add.
- `deleteProduction` runs `<remove> <saveFlag> deps...`; `deleteDevelopment` runs `<remove> <saveDevFlag> deps...`.

## Schematics

Collections:

- Built-in enum value: `@nestjs/schematics`.
- `CollectionFactory.create(collection)` uses `NestCollection` only for the built-in value; all other strings use `CustomCollection`.
- All collections execute through the `SchematicRunner`.

Command construction:

- `AbstractCollection.execute(name, options, extraFlags?)` builds `<collection>:<name> <options...>` and appends raw extra flags when provided.
- `SchematicOption.toCommandString()` normalizes option names to kebab/snake case.
- String options are quoted as `--name="value"` except:
  - `name` is normalized and not quoted: `--name=<normalized>`.
  - `version` and `path` are not quoted.
- Boolean options become `--flag` or `--no-flag`.
- `name` values escape `(`, `)`, `[`, and `]`.

Built-in schematics:

| Name | Alias | Description |
| --- | --- | --- |
| application | application | Generate a new application workspace |
| class | cl | Generate a new class |
| configuration | config | Generate a CLI configuration file |
| controller | co | Generate a controller declaration |
| decorator | d | Generate a custom decorator |
| filter | f | Generate a filter declaration |
| gateway | ga | Generate a gateway declaration |
| guard | gu | Generate a guard declaration |
| interceptor | itc | Generate an interceptor declaration |
| interface | itf | Generate an interface |
| library | lib | Generate a new library within a monorepo |
| middleware | mi | Generate a middleware declaration |
| module | mo | Generate a module declaration |
| pipe | pi | Generate a pipe declaration |
| provider | pr | Generate a provider declaration |
| resolver | r | Generate a GraphQL resolver declaration |
| resource | res | Generate a new CRUD resource |
| service | s | Generate a service declaration |
| sub-app | app | Generate a new application within a monorepo |

Notes:

- Internal `angular-app` / `ng-app` exists for validation but is filtered from `getSchematics()`.
- Built-in collection validates aliases and returns the canonical schematic name.
- Invalid built-in schematic throws `Invalid schematic "<name>". Please, ensure that "<name>" exists in this collection.`
- Custom collections use Angular `NodeWorkflow` and combine the collection description plus base descriptions.
- Custom schematics are deduplicated by name and aliases, then sorted by name.
