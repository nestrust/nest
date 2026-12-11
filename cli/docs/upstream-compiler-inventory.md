# Upstream compiler inventory

Reference: `nest-cli/lib/compiler`.

## Build selection flow

- `BuildAction` resolves configuration, app names, tsconfig path, TypeScript options, output directory, builder, assets, and type-check setting before dispatching to a concrete compiler.
- `getTscConfigPath` priority:
  1. CLI `--path`.
  2. `compilerOptions.tsConfigPath` from project/global config.
  3. `compilerOptions.builder.options.configPath` only when builder is an object with `type: "tsc"`.
  4. Default tsconfig path from `getDefaultTsconfigPath()`.
- `getBuilder` priority is CLI `--builder`, then project/global `compilerOptions.builder`, then `tsc`.
- Deprecated `compilerOptions.webpack` or CLI `--webpack` force webpack before normal builder dispatch.
- `getWebpackConfigPath` priority:
  1. CLI `--webpackPath`.
  2. deprecated `compilerOptions.webpackConfigPath`.
  3. `compilerOptions.builder.options.configPath` when builder object type is `webpack`.
  4. `undefined` when webpack builder has no config path, allowing webpack defaults.

## TypeScript compiler

Non-watch `Compiler`:

- Loads the local TypeScript binary through `TypeScriptBinaryLoader`.
- Parses tsconfig through `TsConfigProvider`.
- Creates an incremental program when supported, otherwise a standard program.
- Loads Nest compiler plugins and the tsconfig-paths transformer.
- Emits with `before`, `after`, and `afterDeclarations` custom transformers.
- Prints formatted diagnostics plus `Found <n> error(s).`.
- Exits status 1 when diagnostics exist.
- Calls `onSuccess` when emit succeeds.

Watch `WatchCompiler`:

- Uses `typescript.findConfigFile` and throws the upstream missing TypeScript config error when absent.
- Creates a watch compiler host with `preserveWatchOutput` from CLI when supplied, otherwise from tsconfig.
- Overrides `createProgram` to inject tsconfig-paths and configured plugin transformers into each emit.
- Detects successful watch builds by looking for `0 errors` in TypeScript watch status diagnostics.
- Calls `onSuccess` after successful watch builds.
- If `compilerOptions.manualRestart` is enabled, prints the restart tip and listens for `rs` on stdin; entering `rs` closes and restarts the watch program.

## Webpack compiler

- Requires that the tsconfig file exists at `cwd + tsConfigPath`.
- Computes default webpack config with:
  - entry `<pathToSource>/<entryFile>.ts`;
  - `devtool: inline-source-map` when debug is enabled, otherwise `false`;
  - `target: node`;
  - output filename `<project root>/<entryFile>.js`;
  - `ts-loader`;
  - `tsconfig-paths-webpack-plugin`;
  - `webpack-node-externals`;
  - lazy import ignore rules for optional Nest packages and `class-validator` / `class-transformer`.
- If no Nest compiler plugins are registered, adds `fork-ts-checker-webpack-plugin`; otherwise `ts-loader` runs in non-transpile-only mode with custom transformers.
- User webpack config may be an object, a factory `(defaultOptions, webpack) => config`, or an array of either.
- Watch mode sets webpack mode to `development`, logs `Webpack is building your sources...` on rebuild, and uses `compiler.watch`.
- Non-watch mode uses `compiler.run`.
- Successful builds close asset watchers unless an `onSuccess` hook exists; with `start`, `onSuccess` launches the app.
- Non-watch errors print stats and exit status 1.

## SWC compiler

- Builds defaults from TypeScript options and CLI config:
  - CommonJS modules.
  - TypeScript parser with decorators and dynamic import.
  - legacy decorators and decorator metadata.
  - `target: es2021`.
  - `keepClassNames: true`.
  - tsconfig `baseUrl` and `paths`.
  - `swcrc: true`.
  - output dir from tsconfig `outDir` or `dist`.
  - filenames default to configured `sourceRoot` or `src`.
  - extensions default to `.js` and `.ts`.
  - builder options override CLI defaults.
- Loads `@swc/cli/lib/swc/dir`; on failure prints an error telling the user to install `@swc/cli` and `@swc/core`, then exits 1.
- Reads `.swcrc` or configured `swcrcPath`, deep-merges it with generated defaults, and resolves relative `jsc.baseUrl` against cwd.
- Non-watch:
  - Runs type checker first when `typeCheck` is enabled.
  - Runs SWC.
  - Calls `onSuccess` if provided.
  - Closes asset watchers.
- Watch:
  - Forks a type-checker process when `typeCheck` is enabled.
  - Watches source directories for newly added files because SWC does not compile new files automatically in watch mode.
  - Runs SWC in watch mode.
  - Calls `onSuccess` immediately and then watches output JS/MJS files with 150 ms debounce to restart apps on changes.

Type checker:

- Uses TypeScript with `noEmit: true` in watch mode.
- In non-watch mode, exits status 1 on TypeScript diagnostics.
- Invokes readonly plugin visitors to generate metadata after successful type checking.
- Watch type checking runs in `forked-type-checker.js`; parent kills the child on exit.

## Assets

- Asset entries come from `compilerOptions.assets` at project/global scope.
- A string asset is treated as an include glob under `sourceRoot` and outputs to `outDir`.
- Object entries support `include`, `exclude`, `outDir`, deprecated `flat`, and `watchAssets`.
- `compilerOptions.watchAssets`, CLI `--watchAssets`, or entry-level `watchAssets` enable chokidar watching.
- Non-watch copy expands globs, recurses directories, filters files, creates destination directories, and copies files.
- Watch copy reacts to `add`, `change`, and `unlink`; deletion removes the destination file.
- Destination path is resolved by stripping the source root depth; paths outside the project folder throw.
- `closeWatchers()` waits until recent copy actions settle before closing chokidar watchers.
- Copy errors are wrapped as `An error occurred during the assets copying process. <message>`.

## Output cleanup

- `deleteOutDirIfEnabled` only runs when `compilerOptions.deleteOutDir` resolves truthy.
- It removes the compiler output directory recursively with force.
- It also removes `tsBuildInfoFile` when TypeScript options specify one.

## Plugin loading and metadata

- Plugins can be strings or `{ name, options }` entries.
- Resolution first tries `<plugin>/plugin`, then `<plugin>`, searching `cwd/node_modules` plus Node module paths.
- A plugin must expose at least one transformer hook (`before`, `after`, `afterDeclarations`) or the loader throws the upstream wrong-plugin error.
- `ReadonlyVisitor` classes are instantiated with plugin options, loader extras, and `readonly: true`; their `key` is set to the plugin name.
- Metadata generation traverses non-declaration source files, collects visitor metadata, and writes `metadata.ts` unless a custom filename is supplied.
