# Upstream action inventory

Reference: `nest-cli/actions`.

## Shared model

- Every action implements `handle(inputs?, options?, extraFlags?)`.
- Command parsing stays thin; most defaults and compatibility behavior live in action helpers plus `lib/configuration`, `lib/schematics`, and `lib/compiler`.
- Error style is mixed: some actions print and `process.exit(1)`, some return/reject after printing. Rust should model user-facing failures as explicit errors while preserving messages.

## NewAction

Primary flow:

- Prints the project information banner.
- Prompts for missing project name, defaulting to `nest-app`.
- Prompts for package manager when absent, choosing from `npm`, `yarn`, `pnpm`.
- Runs the selected collection's `application` schematic with options derived from command inputs, excluding `skip-install`.
- Computes project directory from `--directory` or normalized app name.
- Unless `--skip-install`, installs packages in the generated directory through the selected package manager.
- Unless `--dry-run`, initializes git unless `--skip-git`, writes `.gitignore` if missing, and prints the Open Collective message.
- Exits status 0 on completion; helper `exit` exits status 1.

Compatibility notes:

- Dry run prints the dry-run message and skips package installation.
- Git initialization uses `git init` in the generated directory and prints a warning message on failure but continues.
- `.gitignore` content comes from `defaultGitIgnore`.
- Terminal centering uses `tput cols`, falling back to 80.

## GenerateAction

Primary flow:

- Loads configuration from `nest-cli.json`, `.nest-cli.json`, or defaults.
- Selects collection from `--collection`, config `collection`, or `@nestjs/schematics`.
- Maps all inputs/options to schematic options except `collection`.
- Adds `language` from configuration.
- Determines `sourceRoot` from selected project or global config.
- Computes `spec`, `flat`, and `specFileSuffix` through project utility helpers, honoring explicit CLI flags before config defaults.
- In multi-project contexts where no project is specified, prompts for project selection except for schematics that should not ask.
- Appends `generateOptions.baseDir` to source root when configured.
- Executes the requested schematic through the collection.

Compatibility notes:

- Throws `Unable to find a schematic for this configuration` when the schematic input is missing.
- Catches schematic errors and prints the error message in red.
- Schematic options include `sourceRoot`, `spec`, `flat`, and `specFileSuffix` after config/project resolution.

## AddAction

Primary flow:

- Parses `<library>` into package name, collection name, and optional tag.
- Unless `--skip-install`, detects the package manager from lockfiles and installs the collection package as a production dependency with tag defaulting to `latest`.
- Resolves `sourceRoot` from `--project`, the default project, or an interactive project prompt.
- Executes the `nest-add` schematic from the installed collection.
- Appends unknown command flags to the schematic invocation verbatim.

Compatibility notes:

- Scoped package parsing preserves names like `@scope/pkg` and extracts tags from `@scope/pkg@tag`.
- If package installation fails, prints `LIBRARY_INSTALLATION_FAILED_BAD_PACKAGE` and throws.
- Library schematic receives only `sourceRoot` plus extra flags, not the full command option set.

## BuildAction

Primary flow:

- Loads configuration, then chooses app names from `--all`, positional app inputs, or default project (`undefined` marker).
- For each app:
  - Resolves tsconfig path.
  - Reads TypeScript compiler options and computes `outDir` defaulting to `dist`.
  - Chooses builder from deprecated `compilerOptions.webpack`, CLI `--webpack`, or `compilerOptions.builder` / `--builder`.
  - Deletes output directory only when `compilerOptions.deleteOutDir` is enabled.
  - Copies configured assets, optionally in watch mode.
  - Warns when `typeCheck` is enabled for a non-SWC builder.
  - Dispatches to TSC, webpack, or SWC.

Builder dispatch:

- `tsc` non-watch uses `Compiler`, then closes asset watchers.
- `tsc` watch uses `WatchCompiler`, preserving watch output only when CLI conditions allowed it.
- `webpack` loads the configured webpack file, or uses an empty factory when the default `webpack.config.js` is absent, then runs `WebpackCompiler`.
- `swc` dynamically imports `SwcCompiler` and passes watch/typeCheck/tsOptions/assets manager.

Error behavior:

- `handle` catches errors, prints with `ERROR_PREFIX` or red string output, and exits status 1.
- TypeScript diagnostics in non-watch TSC also exit status 1.

## StartAction

Primary flow:

- Extends `BuildAction`.
- Loads configuration and resolves app, tsconfig, `entryFile`, `sourceRoot`, `exec`, `outDir`, shell mode, env files, watch, watchAssets, and debug.
- Creates an `onSuccess` hook that starts or restarts the compiled app after successful builds.
- Calls `runBuild` with debug flag and `onSuccess`.

Child process behavior:

- Output path is `<outDir>/<sourceRoot>/<entryFile>.js`; if missing, falls back to `<outDir>/<entryFile>.js`.
- Always prepends `--enable-source-maps`.
- `--debug` prepends `--inspect` or `--inspect=<value>`.
- Each `--env-file` prepends a Node `--env-file=<path>` argument.
- Arguments after process argv `--` are JSON-stringified before forwarding.
- With shell mode, spawns a single joined command string; without shell, spawns binary plus args.
- On rebuild, kills the previous child, waits for exit, then spawns the new one.
- For `SIGINT` and `SIGTERM`, forwards the signal to the child so Nest shutdown hooks can run; exits with the child code when shutting down.

## InfoAction

Primary flow:

- Detects the package manager from lockfiles.
- Prints banner, OS, CPU, Node version, package manager name/version, Nest platform dependencies, CLI version, and package versions.
- Reads `package.json` dependencies/devDependencies through the package manager abstraction.
- Resolves installed `@nestjs/*/package.json` files to report actual installed versions.

Compatibility notes:

- Platform information focuses on dependencies whose names include `@nestjs`.
- Version mismatch warnings are grouped by major version for a whitelist of Nest platform packages.
- If dependency information cannot be collected, prints the upstream warning message instead of failing the entire command.
