# Microservices Parity Manifest

Baseline upstream: `nestjs-upstream/packages/microservices`.

Scope: runtime source files only. Upstream tests, `package.json`, `Readme.md`, and `tsconfig*.json` are not runtime implementation files and are excluded from this manifest.

Status legend:

- `ported`: behavior for this upstream file is intentionally represented in Rust.
- `partial`: Rust has a traceable type/trait/skeleton, but material runtime behavior is still missing.
- `missing`: no meaningful Rust equivalent exists yet.
- `barrel`: upstream re-export file; covered when its targets are covered.

| Upstream runtime file | Rust path | Status | Notes |
| --- | --- | --- | --- |
| `client/client-grpc.ts` | `nest/src/microservices/grpc.rs` | partial | Client shape only; no tonic/prost transport behavior yet. |
| `client/client-kafka.ts` | `nest/src/microservices/kafka.rs` | partial | Client shape only; no Kafka producer/consumer behavior yet. |
| `client/client-mqtt.ts` | `nest/src/microservices/mqtt.rs` | partial | Client shape only; no MQTT runtime behavior yet. |
| `client/client-nats.ts` | `nest/src/microservices/nats.rs` | partial | Client shape only; no NATS runtime behavior yet. |
| `client/client-proxy-factory.ts` | `nest/src/microservices/client.rs` | ported | `ClientProxyFactory::create` selects TCP/Redis/NATS/MQTT/gRPC/RMQ/Kafka/custom clients and defaults to TCP. |
| `client/client-proxy.ts` | `nest/src/microservices/client.rs` | partial | Trait and in-memory proxy exist; observer packet flow, invalid-message validation, packet id assignment, and distinct status replay are ported. Full RxJS lazy/connectable stream runtime remains a Rust analogue. |
| `client/client-redis.ts` | `nest/src/microservices/redis.rs` | partial | Client shape only; no Redis pub/sub behavior yet. |
| `client/client-rmq.ts` | `nest/src/microservices/rmq.rs` | partial | Client shape only; no AMQP behavior yet. |
| `client/client-tcp.ts` | `nest/src/microservices/tcp.rs` | partial | Client shape only; no TCP socket framing behavior yet. |
| `client/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `constants.ts` | `nest/src/microservices/options.rs` | partial | Options defaults are only minimally represented. |
| `container.ts` | `nest/src/microservices/client.rs` | ported | `ClientsContainer` stores, lists, and clears client proxy instances. |
| `context/exception-filters-context.ts` | `nest/src/microservices/rpc.rs` | missing | Exception filter context creator not ported. |
| `context/request-context-host.ts` | `nest/src/microservices/rpc.rs` | ported | `RequestContextHost::create` preserves pattern, data, and context with upstream-style accessors. |
| `context/rpc-context-creator.ts` | `nest/src/microservices/rpc.rs` | missing | Full handler context pipeline not ported. |
| `context/rpc-metadata-constants.ts` | `nest/src/microservices/context/rpc_metadata_constants.rs` | ported | Default payload/context/gRPC call callback metadata keys and records are represented. |
| `context/rpc-proxy.ts` | `nest/src/microservices/rpc.rs` | ported | `RpcProxy::create` wraps callback and stream errors through `RpcExceptionsHandler`; Rust uses `Result`/vector streams instead of RxJS Observables. |
| `ctx-host/base-rpc.context.ts` | `nest/src/microservices/rpc.rs` | partial | Basic `RpcContext` argument access exists. |
| `ctx-host/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `ctx-host/kafka.context.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaContext` preserves tuple order and exposes message, partition, topic, consumer, heartbeat, and producer accessors. |
| `ctx-host/mqtt.context.ts` | `nest/src/microservices/mqtt.rs` | ported | `MqttContext` preserves tuple order and exposes topic and packet accessors. |
| `ctx-host/nats.context.ts` | `nest/src/microservices/nats.rs` | ported | `NatsContext` preserves tuple order and exposes subject and headers accessors. |
| `ctx-host/redis.context.ts` | `nest/src/microservices/redis.rs` | ported | `RedisContext` preserves tuple order and exposes channel accessor. |
| `ctx-host/rmq.context.ts` | `nest/src/microservices/rmq.rs` | ported | `RmqContext` preserves tuple order and exposes message, channel reference, and pattern accessors. |
| `ctx-host/tcp.context.ts` | `nest/src/microservices/tcp.rs` | ported | `TcpContext` preserves tuple order and exposes socket reference and pattern accessors. |
| `decorators/client.decorator.ts` | `nest/src/microservices/client.rs` | missing | Decorator/proc-macro equivalent not ported. |
| `decorators/ctx.decorator.ts` | `nest/src/microservices/rpc.rs` | partial | RPC parameter metadata assignment behavior is ported; decorator/proc-macro wrapper remains missing. |
| `decorators/event-pattern.decorator.ts` | `nest/src/microservices/patterns.rs` | partial | Event metadata and listener exploration are ported; decorator/proc-macro wrapper remains missing. |
| `decorators/grpc-service.decorator.ts` | `nest/src/microservices/grpc.rs` | missing | Decorator/proc-macro equivalent not ported. |
| `decorators/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `decorators/message-pattern.decorator.ts` | `nest/src/microservices/patterns.rs` | partial | Message metadata and listener exploration are ported; decorator/proc-macro wrapper remains missing. |
| `decorators/payload.decorator.ts` | `nest/src/microservices/rpc.rs` | partial | RPC parameter data-vs-pipe metadata behavior is ported; decorator/proc-macro wrapper remains missing. |
| `deserializers/identity.deserializer.ts` | `nest/src/microservices/serialization.rs` | ported | Identity deserializer behavior covered. |
| `deserializers/incoming-request.deserializer.ts` | `nest/src/microservices/serialization.rs` | implemented | Packet normalization behavior, external value mapping, channel fallback, and packet id extraction ported with tests. |
| `deserializers/incoming-response.deserializer.ts` | `nest/src/microservices/serialization.rs` | implemented | Response/error/disposed normalization and id extraction ported with tests. |
| `deserializers/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `deserializers/kafka-request.deserializer.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaRequestDeserializer` maps external Kafka messages to the configured channel and uses `value ?? data` parity. |
| `deserializers/kafka-response.deserializer.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaResponseDeserializer` maps correlation id, Nest error, disposed marker, and response payload headers. |
| `deserializers/nats-request-json.deserializer.ts` | `nest/src/microservices/nats.rs` | implemented | Decodes JSON bytes to wire values and delegates to incoming request deserializer like upstream. |
| `deserializers/nats-response-json.deserializer.ts` | `nest/src/microservices/nats.rs` | implemented | Decodes JSON bytes to wire values and delegates to incoming response deserializer like upstream. |
| `enums/index.ts` | `nest/src/microservices/enums.rs` | barrel | Re-export manifest entry. |
| `enums/kafka-headers.enum.ts` | `nest/src/microservices/enums.rs` | ported | `KafkaHeaders` covers upstream header string constants. |
| `enums/pattern-handler.enum.ts` | `nest/src/microservices/enums.rs` | ported | Numeric enum values covered. |
| `enums/rpc-paramtype.enum.ts` | `nest/src/microservices/enums.rs` | ported | Numeric discriminants match upstream `RouteParamtypes` values. |
| `enums/transport.enum.ts` | `nest/src/microservices/enums.rs` | ported | Numeric discriminants match upstream transport enum values. |
| `errors/corrupted-packet-length.exception.ts` | `nest/src/microservices/tcp.rs` | ported | Error type and message text ported. |
| `errors/empty-response.exception.ts` | `nest/src/microservices/rpc.rs` | ported | Error type and upstream message text ported. |
| `errors/invalid-grpc-message-decorator.exception.ts` | `nest/src/microservices/grpc.rs` | ported | `InvalidGrpcDecoratorException` preserves upstream metadata fields and message text. |
| `errors/invalid-grpc-package-definition-missing-package-definition.exception.ts` | `nest/src/microservices/grpc.rs` | ported | Error type and message text ported. |
| `errors/invalid-grpc-package-definition-mutex.exception.ts` | `nest/src/microservices/grpc.rs` | ported | Error type and message text ported. |
| `errors/invalid-grpc-package.exception.ts` | `nest/src/microservices/grpc.rs` | ported | Error type and message text ported. |
| `errors/invalid-grpc-service.exception.ts` | `nest/src/microservices/grpc.rs` | ported | Error type and message text ported. |
| `errors/invalid-json-format.exception.ts` | `nest/src/microservices/tcp.rs` | ported | Error type and message text used by TCP socket parsing ported. |
| `errors/invalid-kafka-client-topic.exception.ts` | `nest/src/microservices/kafka.rs` | ported | Error type and optional-topic message text ported. |
| `errors/invalid-message.exception.ts` | `nest/src/microservices/packets.rs` | ported | Error type and upstream message text ported. |
| `errors/invalid-proto-definition.exception.ts` | `nest/src/microservices/grpc.rs` | missing | Error type not ported. |
| `errors/invalid-tcp-data-reception.exception.ts` | `nest/src/microservices/tcp.rs` | ported | Error type preserves corrupted-length normalization and fallback message. |
| `errors/max-packet-length-exceeded.exception.ts` | `nest/src/microservices/tcp.rs` | ported | Error type and message text ported. |
| `errors/net-socket-closed.exception.ts` | `nest/src/microservices/tcp.rs` | ported | Error type and message text ported. |
| `events/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `events/kafka.events.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaStatus` string constants ported. |
| `events/mqtt.events.ts` | `nest/src/microservices/mqtt.rs` | ported | `MqttStatus` and `MqttEventsMap` string constants ported. |
| `events/nats.events.ts` | `nest/src/microservices/nats.rs` | ported | `ServersChangedEvent`, `NatsStatus`, and `NatsEventsMap` ported. |
| `events/redis.events.ts` | `nest/src/microservices/redis.rs` | ported | Redis client roles plus `RedisStatus` and `RedisEventsMap` string constants ported. |
| `events/rmq.events.ts` | `nest/src/microservices/rmq.rs` | ported | `RmqStatus`, `RmqEventsMap`, and blocked event reason shape ported. |
| `events/tcp.events.ts` | `nest/src/microservices/tcp.rs` | ported | `TcpStatus` and `TcpEventsMap` string constants ported. |
| `exceptions/base-rpc-exception-filter.ts` | `nest/src/microservices/rpc.rs` | partial | Basic string output exists; Observable/error object parity missing. |
| `exceptions/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `exceptions/kafka-retriable-exception.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaRetriableException` wraps `RpcException` and returns itself from `get_error`, matching upstream bubble-up behavior. |
| `exceptions/rpc-exception.ts` | `nest/src/microservices/rpc.rs` | partial | String/object payloads and `get_error` are ported; JavaScript constructor-name fallback for object payloads without `message` is not represented. |
| `exceptions/rpc-exceptions-handler.ts` | `nest/src/microservices/rpc.rs` | ported | Base fallback and first matching custom filter dispatch are ported with Rust `TypeId` metadata. |
| `external/grpc-options.interface.ts` | `nest/src/microservices/options.rs` | partial | Rust options are minimal. |
| `external/kafka.interface.ts` | `nest/src/microservices/options.rs` | partial | Rust options are minimal. |
| `external/mqtt-options.interface.ts` | `nest/src/microservices/options.rs` | partial | Rust options are minimal. |
| `external/nats-codec.interface.ts` | `nest/src/microservices/options.rs` | missing | Codec hooks not ported. |
| `external/redis.interface.ts` | `nest/src/microservices/options.rs` | partial | Rust options are minimal. |
| `external/rmq-url.interface.ts` | `nest/src/microservices/options.rs` | partial | Rust options are minimal. |
| `factories/rpc-params-factory.ts` | `nest/src/microservices/rpc.rs` | ported | PAYLOAD/CONTEXT/GRPC_CALL extraction is ported, including `@Payload("field")` object lookup and empty data returning the full payload. |
| `helpers/grpc-helpers.ts` | `nest/src/microservices/grpc.rs` | ported | `get_grpc_package_definition` enforces protoPath/packageDefinition mutex and missing-definition validation, returning provided definitions or load requests. |
| `helpers/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `helpers/json-socket.ts` | `nest/src/microservices/tcp.rs` | implemented | Length-prefixed JSON framing, buffering, UTF-8 chunking, pipelined frames, falsy primitives, and error mapping ported with tests. |
| `helpers/kafka-logger.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaLogger` maps KafkaJS log levels to Nest logger methods and formats namespace/label/message/extra JSON. |
| `helpers/kafka-parser.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaParser` clones messages, decodes value/key/headers, preserves schema-registry binary preambles, supports `keep_binary`, and parses JSON objects/arrays. |
| `helpers/kafka-reply-partition-assigner.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaReplyPartitionAssigner` preserves sorted member assignment, previous first partitions, initial per-topic assignment, round-robin remainder, protocol metadata, and name/version constants. |
| `helpers/tcp-socket.ts` | `nest/src/microservices/tcp.rs` | implemented | Rust state analogue covers closed-socket send semantics and JSON socket integration points. |
| `index.ts` | `nest/src/microservices/mod.rs` | barrel | Public re-export manifest entry. |
| `interfaces/client-grpc.interface.ts` | `nest/src/microservices/grpc.rs` | partial | Trait surface not complete. |
| `interfaces/client-kafka-proxy.interface.ts` | `nest/src/microservices/kafka.rs` | partial | Trait surface not complete. |
| `interfaces/client-metadata.interface.ts` | `nest/src/microservices/options.rs` | partial | Options are minimal. |
| `interfaces/custom-transport-strategy.interface.ts` | `nest/src/microservices/server.rs` | partial | Server trait exists; custom strategy lifecycle parity missing. |
| `interfaces/deserializer.interface.ts` | `nest/src/microservices/serialization.rs` | ported | Generic trait exists. |
| `interfaces/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `interfaces/message-handler.interface.ts` | `nest/src/microservices/server.rs` | partial | Handler trait exists; event handler metadata, extras, and next-handler chaining are represented for routing server dispatch. |
| `interfaces/microservice-configuration.interface.ts` | `nest/src/microservices/options.rs` | partial | `MicroserviceOptions` now models built-in transport variants for server factory selection; async/custom strategy lifecycle remains outside this slice. |
| `interfaces/microservice-entrypoint-metadata.interface.ts` | `nest/src/microservices/options.rs` | missing | Entrypoint metadata not ported. |
| `interfaces/packet.interface.ts` | `nest/src/microservices/packets.rs` | partial | Packet structs exist; field optionality/status parity needs audit. |
| `interfaces/pattern-metadata.interface.ts` | `nest/src/microservices/patterns.rs` | partial | Metadata struct exists. |
| `interfaces/pattern.interface.ts` | `nest/src/microservices/patterns.rs` | partial | String/number/object variants exist; arbitrary JS values cannot map directly. |
| `interfaces/request-context.interface.ts` | `nest/src/microservices/rpc.rs` | missing | Request context interface not ported. |
| `interfaces/serializer.interface.ts` | `nest/src/microservices/serialization.rs` | ported | Generic trait exists. |
| `listener-metadata-explorer.ts` | `nest/src/microservices/patterns/listener_metadata_explorer.rs` | ported | `ListenerMetadataExplorer` explores message/event listener records, skips undecorated methods, preserves multiple patterns, transport/extras, and scans client hooks. |
| `listeners-controller.ts` | `nest/src/microservices/server.rs` | missing | Controller binding pipeline not ported. |
| `microservices-module.ts` | `nest/src/microservices/mod.rs` | missing | Module integration not ported. |
| `module/clients.module.ts` | `nest/src/microservices/client.rs` | ported | Sync and async dynamic module provider/export/import metadata is ported, including shutdown hook assignment markers. |
| `module/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `module/interfaces/clients-module.interface.ts` | `nest/src/microservices/options.rs` | ported | Array/config forms plus factory/class/existing async provider option shapes are represented. |
| `module/interfaces/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `nest-microservice.ts` | `nest/src/microservices/server.rs` | missing | Nest microservice lifecycle wrapper not ported. |
| `record-builders/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `record-builders/mqtt.record-builder.ts` | `nest/src/microservices/mqtt.rs` | ported | `MqttRecord`, options, and builder setters for data/QoS/retain/dup/properties are represented. |
| `record-builders/nats.record-builder.ts` | `nest/src/microservices/nats.rs` | ported | `NatsRecord` and builder setters for data and headers are represented. |
| `record-builders/rmq.record-builder.ts` | `nest/src/microservices/rmq.rs` | ported | `RmqRecord`, options, and builder setters for data/options are represented. |
| `serializers/identity.serializer.ts` | `nest/src/microservices/serialization.rs` | ported | Identity serializer behavior covered. |
| `serializers/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `serializers/kafka-request.serializer.ts` | `nest/src/microservices/kafka.rs` | ported | `KafkaRequestSerializer` wraps non-message values, encodes undefined as null, JSON-encodes objects/arrays, stringifies primitive non-strings, preserves binary/string values, and initializes headers. |
| `serializers/mqtt-record.serializer.ts` | `nest/src/microservices/mqtt.rs` | ported | `MqttRecordSerializer` JSON-encodes packets and replaces `MqttRecord` data with its payload. |
| `serializers/nats-record.serializer.ts` | `nest/src/microservices/nats.rs` | ported | `NatsRecordSerializer` JSON-encodes packet data and returns record headers separately, matching upstream codec shape. |
| `serializers/rmq-record.serializer.ts` | `nest/src/microservices/rmq.rs` | ported | `RmqRecordSerializer` replaces `RmqRecord` data and exposes record options while leaving plain packets option-free. |
| `server/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `server/server-factory.ts` | `nest/src/microservices/server.rs` | ported | `ServerFactory::create` selects TCP/Redis/NATS/MQTT/gRPC/Kafka/RMQ servers and defaults to TCP; custom strategies are handled outside the factory as in upstream `NestMicroservice`. |
| `server/server-grpc.ts` | `nest/src/microservices/grpc.rs` | partial | Server shape only; no gRPC runtime behavior yet. |
| `server/server-kafka.ts` | `nest/src/microservices/kafka.rs` | partial | Server shape only; no Kafka runtime behavior yet. |
| `server/server-mqtt.ts` | `nest/src/microservices/mqtt.rs` | partial | Server shape only; no MQTT runtime behavior yet. |
| `server/server-nats.ts` | `nest/src/microservices/nats.rs` | partial | Server shape only; no NATS runtime behavior yet. |
| `server/server-redis.ts` | `nest/src/microservices/redis.rs` | partial | Server shape only; no Redis runtime behavior yet. |
| `server/server-rmq.ts` | `nest/src/microservices/rmq.rs` | partial | Server shape only; no RMQ runtime behavior yet. |
| `server/server-tcp.ts` | `nest/src/microservices/tcp.rs` | partial | Server shape only; no TCP runtime behavior yet. |
| `server/server.ts` | `nest/src/microservices/server.rs` | partial | In-memory routing server exists; event-handler chaining, JSON string route lookup, handler metadata, and stream response/error disposal batching are ported. Transport runtime and Nest hooks remain partial. |
| `tokens.ts` | `nest/src/microservices/options.rs` | ported | `CONTEXT_TOKEN` aliases the core `REQUEST` token via `context_token()`. |
| `utils/index.ts` | `nest/src/microservices/mod.rs` | barrel | Re-export manifest entry. |
| `utils/param.utils.ts` | `nest/src/microservices/utils/param_utils.rs` | partial | Parameter metadata assignment and data-vs-pipe splitting are ported; proc-macro decorator entrypoints remain missing. |
| `utils/transform-pattern.utils.ts` | `nest/src/microservices/patterns.rs` | ported | `transform_pattern_to_route*` covers strings, numbers, sorted object keys, escaping, max depth, and max keys. |

## Newly Ported Slice

`utils/transform-pattern.utils.ts` is now represented by `transform_pattern_to_route` and `transform_pattern_to_route_with_limits` in `nest/src/microservices/patterns.rs`. The Rust implementation follows upstream behavior for supported Rust pattern values:

- string and number route keys
- stable sorted object keys
- quoted/escaped object keys and string values
- nested object formatting
- `[MAX_DEPTH_REACHED]` and `[TOO_MANY_KEYS]` guards

Rust does not represent JavaScript-only non-pattern values such as `undefined` or `Symbol`; those remain outside `MicroservicePattern`.

## Current RPC/Factory Slice

This batch tightens bounded runtime parity for the RPC parameter and server factory path:

- `RpcParamsFactory::exchange_key_for_value_with_data` mirrors upstream `@Payload("field")` semantics for Rust object payloads: a non-empty data key selects a payload property, empty or absent data returns the full payload, and context/gRPC call parameters keep their positional extraction.
- `MicroserviceOptions`, `ServerInstance`, and `ServerFactory::create` mirror upstream built-in transport selection for TCP, Redis, NATS, MQTT, gRPC, Kafka, and RMQ, defaulting to TCP.

Rust differences: RxJS Observable behavior remains represented by explicit `Result` and vector stream shapes in this crate, and Nest's async/custom strategy lifecycle is still documented outside this factory slice.

## Current Client/Server Transport Slice

This batch ports focused upstream behavior around client/server packet flow and record serializers:

- `ClientProxy` observer dispatch is represented by `create_observer_events`, covering error, next, next+complete, and complete-only `WritePacket` branches from upstream `createObserver`.
- `InvalidMessageException`, nil pattern/data validation, packet id assignment, and distinct replay-style status recording are represented for client proxy helpers.
- `RoutingServer` now tracks event handler metadata/extras, appends same-pattern event handlers into a `next` chain, parses JSON string patterns before route lookup, and batches stream responses so the final response or error carries `is_disposed`.
- MQTT/NATS/RMQ record builders and serializers now expose transport-specific record data/options/header behavior at their transport modules and public `microservices` barrel.

## Current Metadata Explorer Slice

This batch ports bounded upstream behavior around metadata records:

- `context/rpc-metadata-constants.ts` is represented by default callback metadata constructors and upstream key strings such as `3:0`, `6:1`, and `9:2`.
- `utils/param.utils.ts` is represented by RPC parameter metadata assignment helpers, including upstream's split where string/nil arguments become parameter data and non-string first arguments become the first pipe.
- `listener-metadata-explorer.ts` is represented by `ListenerMetadataExplorer`, `ListenerMethodMetadata`, `EventOrMessageListenerDefinition`, and `ClientProperties`, covering undecorated method filtering, multiple message/event patterns, transport/extras retention, and client hook scans.

Rust difference: TypeScript decorators and `reflect-metadata` are represented as explicit metadata records in Rust; proc-macro decorator entrypoints remain a separate gap.

