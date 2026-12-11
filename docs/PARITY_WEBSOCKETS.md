# WebSockets Package Parity

Scope: upstream `nestjs-upstream/packages/websockets/**`, plus runtime source files from `nestjs-upstream/packages/platform-ws/**` and `nestjs-upstream/packages/platform-socket.io/**`, to Rust crate paths under `nest/src/websockets/**`, `nest/src/platform_ws/**`, and `nest/src/platform_socket_io/**`.

Status legend:

- `implemented`: core behavior is represented with Rust tests.
- `partial`: public shape or a Rust analogue exists, but upstream behavior is not complete.
- `missing`: no Rust counterpart yet.
- `not applicable`: upstream package metadata, TypeScript config, or documentation file that does not map to Rust runtime code.

## Runtime Source Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `packages/websockets/adapters/index.ts` | `nest/src/websockets/adapters/mod.rs` | partial |
| `packages/websockets/adapters/ws-adapter.ts` | `nest/src/websockets/adapters/mod.rs` | partial |
| `packages/websockets/constants.ts` | `nest/src/websockets/metadata/mod.rs` | partial |
| `packages/websockets/context/exception-filters-context.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/websockets/context/ws-context-creator.ts` | `nest/src/websockets/context/mod.rs` | partial |
| `packages/websockets/context/ws-metadata-constants.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/websockets/context/ws-proxy.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/websockets/decorators/ack.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/decorators/connected-socket.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/decorators/gateway-server.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/decorators/index.ts` | `nest/src/websockets/decorators/mod.rs` | partial |
| `packages/websockets/decorators/message-body.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/decorators/socket-gateway.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/decorators/subscribe-message.decorator.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/enums/ws-paramtype.enum.ts` | `nest/src/websockets/enums/mod.rs` | implemented |
| `packages/websockets/errors/index.ts` | `nest/src/websockets/exceptions/mod.rs` | partial |
| `packages/websockets/errors/invalid-socket-port.exception.ts` | `nest/src/websockets/errors/mod.rs` | implemented |
| `packages/websockets/errors/ws-exception.ts` | `nest/src/websockets/errors/mod.rs` | implemented |
| `packages/websockets/exceptions/base-ws-exception-filter.ts` | `nest/src/websockets/exceptions/mod.rs` | partial |
| `packages/websockets/exceptions/index.ts` | `nest/src/websockets/exceptions/mod.rs` | partial |
| `packages/websockets/exceptions/ws-exceptions-handler.ts` | `nest/src/websockets/exceptions/mod.rs` | implemented |
| `packages/websockets/factories/server-and-event-streams-factory.ts` | `nest/src/websockets/factories/mod.rs` | implemented |
| `packages/websockets/factories/ws-params-factory.ts` | `nest/src/websockets/factories/mod.rs` | implemented |
| `packages/websockets/gateway-metadata-explorer.ts` | `nest/src/websockets/metadata/mod.rs` | implemented |
| `packages/websockets/index.ts` | `nest/src/websockets/mod.rs` | partial |
| `packages/websockets/interfaces/gateway-metadata.interface.ts` | `nest/src/websockets/interfaces/mod.rs` | partial |
| `packages/websockets/interfaces/hooks/index.ts` | `nest/src/websockets/interfaces/hooks/mod.rs` | implemented |
| `packages/websockets/interfaces/hooks/on-gateway-connection.interface.ts` | `nest/src/websockets/interfaces/hooks/mod.rs` | implemented |
| `packages/websockets/interfaces/hooks/on-gateway-disconnect.interface.ts` | `nest/src/websockets/interfaces/hooks/mod.rs` | implemented |
| `packages/websockets/interfaces/hooks/on-gateway-init.interface.ts` | `nest/src/websockets/interfaces/hooks/mod.rs` | implemented |
| `packages/websockets/interfaces/index.ts` | `nest/src/websockets/interfaces/mod.rs` | partial |
| `packages/websockets/interfaces/nest-gateway.interface.ts` | `nest/src/websockets/interfaces/mod.rs` | implemented |
| `packages/websockets/interfaces/server-and-event-streams-host.interface.ts` | `nest/src/websockets/interfaces/mod.rs` | implemented |
| `packages/websockets/interfaces/web-socket-server.interface.ts` | `nest/src/websockets/interfaces/web_socket_server_interface.rs` | implemented |
| `packages/websockets/interfaces/websockets-entrypoint-metadata.interface.ts` | `nest/src/websockets/interfaces/websockets_entrypoint_metadata_interface.rs` | implemented |
| `packages/websockets/interfaces/ws-response.interface.ts` | `nest/src/websockets/interfaces/mod.rs` | implemented |
| `packages/websockets/socket-module.ts` | `nest/src/websockets/context/mod.rs` | partial |
| `packages/websockets/socket-server-provider.ts` | `nest/src/websockets/adapters/mod.rs` | implemented |
| `packages/websockets/sockets-container.ts` | `nest/src/websockets/metadata/mod.rs` | implemented |
| `packages/websockets/utils/compare-element.util.ts` | `nest/src/websockets/utils/mod.rs` | implemented |
| `packages/websockets/utils/index.ts` | `nest/src/websockets/utils/mod.rs` | partial |
| `packages/websockets/utils/param.utils.ts` | `nest/src/websockets/params/mod.rs` | partial |
| `packages/websockets/web-sockets-controller.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/platform-ws/adapters/index.ts` | `nest/src/platform_ws/adapters/mod.rs` | implemented |
| `packages/platform-ws/adapters/ws-adapter.ts` | `nest/src/platform_ws/adapters/ws_adapter.rs` | implemented |
| `packages/platform-ws/index.ts` | `nest/src/platform_ws/mod.rs` | implemented |
| `packages/platform-socket.io/adapters/index.ts` | `nest/src/platform_socket_io/adapters/mod.rs` | implemented |
| `packages/platform-socket.io/adapters/io-adapter.ts` | `nest/src/platform_socket_io/adapters/io_adapter.rs` | implemented |
| `packages/platform-socket.io/index.ts` | `nest/src/platform_socket_io/mod.rs` | implemented |

## Upstream Test Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `packages/websockets/test/container.spec.ts` | `nest/src/websockets/metadata/mod.rs` | implemented |
| `packages/websockets/test/context/exception-filters.context.spec.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/websockets/test/context/ws-context-creator.spec.ts` | `nest/src/websockets/context/mod.rs` | partial |
| `packages/websockets/test/context/ws-proxy.spec.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/websockets/test/decorators/ack.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/decorators/connected-socket.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/decorators/message-body.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/exceptions/ws-exception.spec.ts` | `nest/src/websockets/exceptions/mod.rs` | implemented |
| `packages/websockets/test/exceptions/ws-exceptions-handler.spec.ts` | `nest/src/websockets/exceptions/mod.rs` | implemented |
| `packages/websockets/test/factories/server-and-event-streams-factory.spec.ts` | `nest/src/websockets/factories/mod.rs` | implemented |
| `packages/websockets/test/factories/ws-params-factory.spec.ts` | `nest/src/websockets/factories/mod.rs` | implemented |
| `packages/websockets/test/gateway-metadata-explorer.spec.ts` | `nest/src/websockets/metadata/mod.rs` | implemented |
| `packages/websockets/test/socket-server-provider.spec.ts` | `nest/src/websockets/adapters/mod.rs` | implemented |
| `packages/websockets/test/utils/compare-element.util.spec.ts` | `nest/src/websockets/utils/mod.rs` | implemented |
| `packages/websockets/test/utils/gateway-server.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/utils/socket-gateway.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/utils/subscribe-message.decorator.spec.ts` | `nest/src/websockets/decorators/mod.rs` | implemented |
| `packages/websockets/test/web-sockets-controller.spec.ts` | `nest/src/websockets/context/mod.rs` | implemented |
| `packages/platform-socket.io/test/io-adapter.spec.ts` | `nest/src/platform_socket_io/adapters/io_adapter.rs` | implemented |

## Package And Config Manifest

| Upstream file | Rust path | Status |
| --- | --- | --- |
| `packages/websockets/Readme.md` | `docs/PARITY_WEBSOCKETS.md` | not applicable |
| `packages/websockets/package.json` | `nest/Cargo.toml` | not applicable |
| `packages/websockets/test/tsconfig.json` | `nest/Cargo.toml` | not applicable |
| `packages/websockets/tsconfig.build.json` | `nest/Cargo.toml` | not applicable |
| `packages/websockets/tsconfig.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-ws/Readme.md` | `docs/PARITY_WEBSOCKETS.md` | not applicable |
| `packages/platform-ws/package.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-ws/tsconfig.build.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-ws/tsconfig.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-socket.io/Readme.md` | `docs/PARITY_WEBSOCKETS.md` | not applicable |
| `packages/platform-socket.io/package.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-socket.io/test/tsconfig.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-socket.io/tsconfig.build.json` | `nest/Cargo.toml` | not applicable |
| `packages/platform-socket.io/tsconfig.json` | `nest/Cargo.toml` | not applicable |

## Current Port Notes

- `WsParamtype` preserves upstream numeric traceability by reusing `RouteParamtypes::Request`, `RouteParamtypes::Body`, and `RouteParamtypes::Ack`.
- `WsParamsFactory` ports upstream extraction semantics for socket, payload, payload property, acknowledgement callback, unknown type, and missing args.
- `WsExceptionsHandler` ports upstream custom-filter selection and short-circuit behavior, plus the guard that skips default exception emission when the WebSocket client has no `emit` capability.
- `ExceptionFiltersContext` now mirrors upstream creation semantics: no filter metadata returns a plain `WsExceptionsHandler`, while supplied filter metadata is attached and short-circuits the base handler.
- WebSocket decorator parity covers ACK, connected socket, message body, gateway server, socket gateway, and subscribe message metadata shapes from the upstream specs.
- `WsException` and `WsExceptionsHandler` parity covers string/object errors, message extraction, cause toggling, and custom-filter short-circuiting.
- `compare_element_at` mirrors `compareElementAt` for present slices and treats missing inputs as `false`, matching upstream nullish input behavior.
- `SocketModule` is represented as an explicit Rust registration orchestrator. It filters non-metatype/non-gateway providers, initializes the adapter lazily on the first gateway, creates socket servers through `SocketServerProvider`, and closes all registered servers before adapter disposal. Difference from upstream: TypeScript `Reflect.getMetadataKeys()` and dynamic `loadAdapter('@nestjs/platform-socket.io')` are replaced by explicit `GatewayProvider` metadata and an injected adapter.
- Platform `ws` adapter parity covers namespace rejection, JSON message parser override hook, message dispatch lookup, `close` disconnect binding, path HTTP-server registry with upgrade path selection, client termination on close, and registry disposal. It remains an in-memory Rust analogue rather than a concrete `ws` crate runtime.
- Socket.IO adapter parity covers namespace/server creation branches, payload/ack mapping, response dispatch semantics (`emit` when `response.event` exists, automatic ack for plain responses, skip ack for manual handlers), one disconnect listener per socket, and `forceCloseConnections` close skipping for a shared HTTP server. A real Socket.IO protocol runtime is still not wired; `allowEIO3` stays metadata-only until a transport crate supports it.
- The upstream-shaped platform packages are now split out as `nest::platform_ws` and `nest::platform_socket_io`; those modules expose upstream class-name aliases `WsAdapter` and `IoAdapter` while reusing the shared in-memory adapter implementation for now.
- WebSocket interface parity now includes `WebSocketServerOptions` and `WebsocketEntrypointMetadata`, preserving the upstream `port` plus namespace/message payload shapes in Rust.

