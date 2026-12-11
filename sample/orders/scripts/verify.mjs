import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { createHmac, randomBytes, randomUUID } from "node:crypto";
import { mkdir, mkdtemp, readFile, unlink, writeFile } from "node:fs/promises";
import { createServer as createHttpServer, request as httpRequest } from "node:http";
import { request as httpsRequest } from "node:https";
import { createConnection, createServer } from "node:net";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { io } from "socket.io-client";
import WebSocket from "ws";

const workspace = fileURLToPath(new URL("../../../", import.meta.url));
const binary = resolve(process.env.ORDERS_BINARY ?? join(
  workspace, "target", "debug", process.platform === "win32" ? "nest-orders-demo.exe" : "nest-orders-demo"
));
const outboxBinary = process.env.OUTBOX_BINARY && resolve(process.env.OUTBOX_BINARY);
const runRoot = join(workspace, "target", "orders-verification");
const scenarios = {
  "tcp-raw": { transport: "tcp", websocket: "raw", restart: true },
  "tcp-socketio": { transport: "tcp", websocket: "socketio", tls: true },
  redis: { transport: "redis", image: "redis:8-alpine", port: 6379 },
  nats: { transport: "nats", image: "nats:2.11-alpine", port: 4222 },
  mqtt: {
    transport: "mqtt", image: "eclipse-mosquitto:2", port: 1883,
    command: ["mosquitto", "-c", "/mosquitto-no-auth.conf"],
  },
  rmq: { transport: "rmq", image: "rabbitmq:4-alpine", port: 5672 },
  kafka: { transport: "kafka", image: "apache/kafka:4.0.1" },
  grpc: { transport: "grpc" },
  postgres: { transport: "tcp", database: "postgres", restart: true },
  mysql: { transport: "tcp", database: "mysql", restart: true },
};
const run = promisify(execFile);
const selected = process.argv.slice(2);
const names = selected.length === 0 ? Object.keys(scenarios) : selected;
for (const name of names) assert.ok(Object.hasOwn(scenarios, name), "Unknown scenario: " + name);

async function docker(args, timeout = 25_000) {
  const result = await run("docker", args, { timeout, windowsHide: true, maxBuffer: 2 * 1024 * 1024 });
  return result.stdout.trim();
}

async function eventually(probe, description, ms = 25_000, interval = 100) {
  const deadline = Date.now() + ms;
  let lastError;
  do {
    try {
      const result = await probe();
      if (result) return result;
    } catch (error) {
      if (error.code === "ORDERS_PROCESS_EXITED") throw error;
      lastError = error;
    }
    await delay(interval);
  } while (Date.now() < deadline);
  throw new Error("Timeout waiting for " + description, { cause: lastError });
}

async function freePort() {
  const server = createServer();
  const port = await new Promise((resolve, reject) => {
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => resolve(server.address().port));
  });
  await new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
  return port;
}

function waitForTcp(port) {
  return eventually(() => new Promise((resolve, reject) => {
    const socket = createConnection({ host: "127.0.0.1", port, timeout: 500 });
    socket.on("connect", () => {
      socket.destroy();
      resolve(true);
    });
    socket.on("timeout", () => {
      socket.destroy();
      reject(new Error("Broker TCP connection timed out"));
    });
    socket.on("error", reject);
  }), "TCP port " + port, 35_000, 250);
}

function waitForAmqp(port) {
  return eventually(() => new Promise((resolve, reject) => {
    const socket = createConnection({ host: "127.0.0.1", port, timeout: 1000 });
    let frame = Buffer.alloc(0);
    socket.on("connect", () => socket.write(Buffer.from([65, 77, 81, 80, 0, 0, 9, 1])));
    socket.on("data", data => {
      frame = Buffer.concat([frame, data]);
      if (frame.length < 11) return;
      // A channel-zero connection.start frame proves the AMQP listener is ready.
      resolve(frame[0] === 1 && frame.readUInt16BE(1) === 0 &&
        frame.readUInt16BE(7) === 10 && frame.readUInt16BE(9) === 10);
      socket.destroy();
    });
    socket.on("timeout", () => socket.destroy());
    socket.on("close", () => resolve(false));
    socket.on("error", reject);
  }), "RabbitMQ AMQP greeting", 50_000, 500);
}

function brokerAddress(kind, port) {
  const host = "127.0.0.1:" + port;
  if (kind === "redis") return "redis://" + host + "/";
  if (kind === "nats") return "nats://" + host;
  return host;
}

async function startBroker(scenario, resources) {
  if (!scenario.image) return brokerAddress(scenario.transport, await freePort());
  const uniqueName = "nest-orders-" + scenario.transport + "-" + randomUUID().slice(0, 8);
  if (scenario.transport === "kafka") {
    const port = await freePort();
    const controllerPort = port === 9093 ? 9094 : 9093;
    const env = {
      KAFKA_NODE_ID: "1",
      KAFKA_PROCESS_ROLES: "broker,controller",
      KAFKA_LISTENERS: "PLAINTEXT://0.0.0.0:" + port + ",CONTROLLER://127.0.0.1:" + controllerPort,
      KAFKA_ADVERTISED_LISTENERS: "PLAINTEXT://127.0.0.1:" + port,
      KAFKA_CONTROLLER_LISTENER_NAMES: "CONTROLLER",
      KAFKA_LISTENER_SECURITY_PROTOCOL_MAP: "PLAINTEXT:PLAINTEXT,CONTROLLER:PLAINTEXT",
      KAFKA_CONTROLLER_QUORUM_VOTERS: "1@127.0.0.1:" + controllerPort,
      KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: "1",
      KAFKA_GROUP_INITIAL_REBALANCE_DELAY_MS: "0",
    };
    resources.broker = await docker([
      "run", "-d", "--name", uniqueName, "-p", "127.0.0.1:" + port + ":" + port,
      ...Object.entries(env).flatMap(([key, value]) => ["-e", key + "=" + value]), scenario.image,
    ]);
    await waitForTcp(port);
    await eventually(async () => {
      await run(binary, ["prepare-kafka", "127.0.0.1:" + port], { timeout: 14_000, windowsHide: true });
      return true;
    }, "Kafka admin readiness and inventory topics", 65_000, 500);
    return brokerAddress("kafka", port);
  }

  resources.broker = await docker([
    "run", "-d", "--name", uniqueName, "-p", "127.0.0.1::" + scenario.port,
    scenario.image, ...(scenario.command ?? []),
  ]);
  const mapping = await docker(["port", resources.broker, scenario.port + "/tcp"]);
  const port = Number(mapping.split(":").at(-1));
  assert.ok(Number.isInteger(port) && port > 0, "Missing host port: " + mapping);
  if (scenario.transport === "rmq") {
    await waitForAmqp(port);
  } else {
    await waitForTcp(port);
  }
  return brokerAddress(scenario.transport, port);
}

function start(role, settings, directory, suffix = "") {
  const child = spawn(binary, [role], {
    env: { ...process.env, ...settings, ORDERS_STOP_ON_STDIN: "1" },
    stdio: ["pipe", "pipe", "pipe"],
    windowsHide: true,
  });
  let stdout = "";
  let stderr = "";
  let startError;
  let finished;
  child.stdout.setEncoding("utf8").on("data", chunk => { stdout += chunk; });
  child.stderr.setEncoding("utf8").on("data", chunk => { stderr += chunk; });
  child.stdin.on("error", () => {});
  child.on("error", error => { startError = error; });
  const completion = new Promise(resolve => {
    child.once("close", (code, signal) => {
      finished = { code, signal };
      resolve(finished);
    });
  });
  const logPath = join(directory, role + suffix + ".log");
  const persist = () => writeFile(logPath, stdout + "\n" + stderr);
  return {
    async ready(pattern) {
      return eventually(() => {
        if (startError || finished) {
          const error = new Error(role + " exited before readiness: " + (startError ?? stderr));
          error.code = "ORDERS_PROCESS_EXITED";
          throw error;
        }
        return stdout.match(pattern);
      }, role + " readiness", 25_000);
    },
    async stop() {
      let timer;
      try {
        if (!finished) child.stdin.end("stop\n");
        const killed = new Promise(resolve => {
          timer = setTimeout(() => {
            child.kill();
            resolve(true);
          }, 15_000);
        });
        const wasKilled = await Promise.race([completion.then(() => false), killed]);
        assert.equal(wasKilled, false, role + " did not shut down gracefully");
        assert.equal((await completion).code, 0, role + " failed on exit. See " + logPath);
        assert.match(stdout, new RegExp(role.toUpperCase() + "_STOPPED"));
      } finally {
        clearTimeout(timer);
        await persist();
      }
    },
  };
}

function request(origin, path, { method = "GET", data, ca, headers = {} } = {}) {
  const url = new URL(path.startsWith("/") ? path : "/api/inventory/" + path, origin);
  const send = url.protocol === "https:" ? httpsRequest : httpRequest;
  const payload = data === undefined ? undefined : JSON.stringify(data);
  return new Promise((resolve, reject) => {
    const req = send(url, {
      method, ca, timeout: 18_000,
      headers: payload === undefined ? headers : {
        ...headers, "content-type": "application/json", "content-length": Buffer.byteLength(payload),
      },
    }, response => {
      response.setEncoding("utf8");
      let body = "";
      response.on("data", chunk => { body += chunk; });
      response.on("end", () => {
        try {
          resolve({ status: response.statusCode, body: JSON.parse(body) });
        } catch (error) {
          reject(new Error("Non-JSON response at " + url + ": " + body, { cause: error }));
        }
      });
      response.on("error", reject);
    });
    req.on("timeout", () => req.destroy(new Error("HTTP response timed out: " + url)));
    req.on("error", reject);
    req.end(payload);
  });
}

async function rawFeed(origin) {
  const socket = new WebSocket(origin.replace(/^http/, "ws") + "/ws");
  const messages = [];
  let error;
  socket.on("message", data => messages.push(JSON.parse(data.toString())));
  socket.on("error", problem => { error = problem; });
  function take(predicate) {
    if (error) throw error;
    const index = messages.findIndex(predicate);
    return index < 0 ? undefined : messages.splice(index, 1)[0];
  }
  const feed = {
    nextOrder: async () => (await eventually(
      () => take(message => message.event === "order.created"), "raw WebSocket order.created", 4_000
    )).data,
    close: async () => {
      socket.close();
      await eventually(() => socket.readyState === WebSocket.CLOSED, "WebSocket close", 4_000);
    },
  };
  try {
    await eventually(() => {
      if (error) throw error;
      return socket.readyState === WebSocket.OPEN;
    }, "raw WebSocket handshake", 5_000);
    socket.send(JSON.stringify({ event: "watch", data: "DESK" }));
    assert.deepEqual(await eventually(() => take(message => message.sku === "DESK"), "raw watch result", 5_000),
      { sku: "DESK", available: 5 });
    return feed;
  } catch (error) {
    await feed.close();
    throw error;
  }
}

async function socketIoFeed(origin, ca, upgrade) {
  const messages = [];
  const socket = io(origin, {
    autoConnect: false,
    transports: upgrade ? ["polling", "websocket"] : ["polling"],
    upgrade,
    ca,
    rejectUnauthorized: true,
    reconnection: false,
    timeout: 6_000,
  });
  let startingTransport;
  socket.io.on("open", () => { startingTransport = socket.io.engine.transport.name; });
  socket.on("order.created", data => messages.push(data));
  try {
    await new Promise((resolve, reject) => {
      socket.once("connect", resolve);
      socket.once("connect_error", reject);
      socket.connect();
    });
    assert.equal(startingTransport, "polling");
    if (upgrade) {
      await eventually(() => socket.io.engine.transport.name === "websocket", "Socket.IO upgrade", 5_000);
    } else {
      assert.equal(socket.io.engine.transport.name, "polling");
    }
    const stock = await socket.timeout(5_000).emitWithAck("watch", "DESK");
    assert.deepEqual(stock, { sku: "DESK", available: 5 });
    return {
      nextOrder: () => eventually(() => messages.shift(), "Socket.IO order.created", 4_000),
      close: () => socket.disconnect(),
    };
  } catch (error) {
    socket.disconnect();
    throw error;
  }
}

async function startDatabase(dialect, resources) {
  const password = randomBytes(24).toString("hex");
  const name = "nest-orders-" + dialect + "-" + randomUUID().slice(0, 8);
  const postgres = dialect === "postgres";
  const portOnContainer = postgres ? 5432 : 3306;
  const image = postgres ? "postgres:17-alpine" : "mysql:8.4";
  const credentials = postgres ? {
    POSTGRES_USER: "orders", POSTGRES_PASSWORD: password, POSTGRES_DB: "orders",
  } : {
    MYSQL_USER: "orders", MYSQL_PASSWORD: password, MYSQL_DATABASE: "orders",
    MYSQL_ROOT_PASSWORD: randomBytes(24).toString("hex"),
  };
  resources.broker = await docker([
    "run", "-d", "--name", name, "-p", "127.0.0.1::" + portOnContainer,
    ...Object.entries(credentials).flatMap(([key, value]) => ["-e", key + "=" + value]),
    image,
  ]);
  const mapping = await docker(["port", resources.broker, portOnContainer + "/tcp"]);
  const port = Number(mapping.split(":").at(-1));
  assert.ok(Number.isInteger(port) && port > 0, "Missing " + dialect + " host port: " + mapping);
  const db = {
    dialect,
    url: dialect + "://orders:" + password + "@127.0.0.1:" + port + "/orders",
    query(statement) {
      return postgres
        ? docker(["exec", resources.broker, "sh", "-c",
          'export PGPASSWORD="$POSTGRES_PASSWORD"; exec psql -h 127.0.0.1 -U orders -d orders -X -v ON_ERROR_STOP=1 -At -c "$1"',
          "orders-sql", statement])
        : docker(["exec", resources.broker, "sh", "-c",
          'export MYSQL_PWD="$MYSQL_PASSWORD"; exec mysql --protocol=TCP -h 127.0.0.1 -uorders -Dorders --batch --skip-column-names --raw -e "$1"',
          "orders-sql", statement]);
    },
    outbox: postgres ? "orders.outbox" : "orders_outbox",
    reservation: postgres ? "orders.reservation" : "orders_reservation",
    ledger: postgres ? "orders.migrations" : "orders_migrations",
    versions: postgres ? "1\n2\n3" : "1\n2",
  };
  await eventually(async () => {
    assert.equal(await db.query("SELECT 1"), "1");
    return true;
  }, dialect + " readiness", postgres ? 75_000 : 180_000, 500);
  return db;
}

async function verifyMigrations(db, checks) {
  const cli = async (args, expected = 0) => {
    try {
      const { stdout } = await run(binary, ["migrations", ...args], {
        env: { ...process.env, DATABASE_URL: db.url }, timeout: 35_000, windowsHide: true,
      });
      assert.equal(expected, 0, "expected CLI command to exit with " + expected);
      return stdout.trim();
    } catch (error) {
      if (expected === 0 || error.code !== expected) throw error;
      return (error.stdout + error.stderr).trim();
    }
  };
  assert.match(await cli(["status"], 1), /at version 0/);
  assert.match(await cli(["sql", "--dialect", db.dialect, "--from", "2", "--to", "1"], 1), /downgrade/);
  const postgres = db.dialect === "postgres";
  if (postgres) {
    const first = await cli(["sql", "--to", "1", "--statement-breakpoints"]);
    assert.match(first, /--> statement-breakpoint/);
    assert.match(first, /CREATE SCHEMA IF NOT EXISTS "orders"/);
    await db.query(first);
    await db.query(
      "INSERT INTO orders.reservation VALUES ('legacy-event', 'DESK', 1, 5); " +
      "INSERT INTO orders.outbox (order_id, topic, payload, published_at) VALUES " +
      "('legacy-event', 'order.created', '{\"order_id\":\"legacy-event\"}', now())"
    );
    assert.match(await cli(["status"], 1), /at version 1; required version 3/);
  } else {
    const offline = await cli(["sql", "--dialect=mysql", "--schema", "exported_orders"]);
    await db.query(offline);
    assert.match(await cli(["status", "--schema", "exported_orders"]), /at version 2; required version 2/);
    const exported = await cli(["sql", "--dialect=mysql", "--schema", "resume_orders", "--to", "1", "--statement-breakpoints"]);
    const statements = exported.split("--> statement-breakpoint");
    assert.equal(statements.length, 6);
    await db.query(statements.slice(0, 4).join("\n"));
    await db.query("INSERT INTO resume_orders_migrations(version,name,started,applied) VALUES (1,'orders_initial',1,1)");
    assert.match(await cli(["migrate", "--schema", "resume_orders"], 1), /stopped at statement 2/);
    assert.equal(await db.query("SELECT CONCAT(started, '/', applied) FROM resume_orders_migrations"), "1/1");
    await db.query("UPDATE resume_orders_migrations SET started=2 WHERE version=1");
    assert.match(await cli(["migrate", "--schema", "resume_orders"]), /applied 1/);
    assert.equal(await db.query("SELECT CONCAT(started, '/', applied) FROM resume_orders_migrations WHERE version=1"), "3/3");
    checks.push("MySQL resumes the journal after a DDL error and an ambiguous completed statement");
  }
  const outcomes = await Promise.all([cli(["migrate"]), cli(["migrate"])]);
  assert.ok(outcomes.some(result => result.includes("Migrated schema")));
  assert.ok(outcomes.some(result => result.includes("is up to date")));
  const latest = postgres ? 3 : 2;
  assert.match(await cli(["status"]), new RegExp("at version " + latest + "; required version " + latest));
  assert.equal((await db.query("SELECT version FROM " + db.ledger + " ORDER BY version")).replaceAll("\r", ""), db.versions);
  checks.push("migration CLI exports SQL, reports status and serializes concurrent migrators");
  if (postgres) {
    assert.equal(await db.query("SELECT payload->>'order_id' FROM orders.outbox WHERE message_key='legacy-event'"), "legacy-event");
    checks.push("PostgreSQL upgrades the existing outbox table and preserves published events");
  }
  if (outboxBinary) {
    const cliOptions = {
      env: { ...process.env, DATABASE_URL: db.url },
      timeout: 25_000, windowsHide: true,
    };
    const standalone = ["--schema", "standalone_outbox"];
    const { stdout: migrated } = await run(outboxBinary, ["migrate", ...standalone], cliOptions);
    assert.match(migrated, /applied 1/);
    const { stdout: status } = await run(outboxBinary, ["status", ...standalone], cliOptions);
    assert.match(status, /at version 2; required version 2/);
    const table = postgres ? "standalone_outbox.outbox" : "standalone_outbox_outbox";
    assert.equal(await db.query("SELECT count(*) FROM " + table), "0");
    checks.push("standalone Outbox CLI provisions and reports an independent store");
  }
}

function jwt(secret, claims) {
  const encode = value => Buffer.from(JSON.stringify(value)).toString("base64url");
  const unsigned = encode({ alg: "HS256", typ: "JWT" }) + "." + encode(claims);
  return unsigned + "." + createHmac("sha256", secret).update(unsigned).digest("base64url");
}

async function verifyAuthAndDocs(origin, secret, checks) {
  const url = "/api/auth/profile";
  const now = Math.floor(Date.now() / 1000);
  const claims = { sub: "orders-test", exp: now + 60, internal: "never expose" };
  const profile = token => request(origin, url, { headers: { authorization: "Bearer " + token } });
  assert.equal((await request(origin, url)).status, 401);
  assert.equal((await profile(jwt("wrong-demo-signing-key", claims))).status, 401);
  assert.equal((await profile(jwt(secret, { ...claims, exp: now - 60 }))).status, 401);
  assert.deepEqual(await profile(jwt(secret, claims)), { status: 200, body: { sub: claims.sub } });
  checks.push("ConfigService .env, JWT signature and expiry, Passport identity, transformed profile");
  const { status, body } = await request(origin, "/api/openapi.json");
  assert.equal(status, 200);
  assert.equal(body.info.title, "Nest Orders Demo");
  assert.equal(body.components.securitySchemes.bearer.scheme, "bearer");
  assert.deepEqual(body.paths[url].get.security, [{ bearer: [] }]);
  const order = body.paths["/api/inventory/orders"].post;
  assert.equal(order.responses["201"].description, "Order reservation");
  assert.equal(order.requestBody.content["application/json"].schema.$ref, "#/components/schemas/CreateOrder");
  assert.deepEqual(body.components.schemas.CreateOrder.required, ["order_id", "sku", "quantity"]);
  assert.deepEqual(body.paths["/api/inventory/stock/{sku}"].get.parameters, [
    { name: "sku", in: "path", required: true, schema: { type: "string" } },
  ]);
  checks.push("served OpenAPI reflects Core routes, path parameters and bearer security");
}

async function verifyOutbox(origin, settings, resources, directory, checks, db) {
  const post = data => request(origin, "orders", { method: "POST", data });
  const stock = async () => (await request(origin, "stock/LAMP")).body.available;
  const order = { order_id: "concurrent-replay", sku: "LAMP", quantity: 1 };
  const duplicates = await Promise.all([post(order), post(order)]);
  assert.deepEqual(duplicates.map(result => result.status), [201, 201]);
  assert.deepEqual(duplicates.map(result => result.body.created).sort(), [false, true]);
  assert.ok(duplicates.every(result => result.body.remaining === 2));
  assert.equal(await db.query("SELECT count(*) FROM " + db.outbox + " WHERE message_key = 'concurrent-replay'"), "1");
  checks.push("same order raced on pool connections and created one receipt and outbox record");

  await db.query("ALTER TABLE " + db.outbox + " ADD CONSTRAINT demo_failure CHECK (message_key <> 'rollback')");
  const rolledBack = { ...order, order_id: "rollback" };
  assert.equal((await post(rolledBack)).status, 500);
  assert.equal(await stock(), 2);
  assert.equal(await db.query("SELECT count(*) FROM " + db.reservation + " WHERE order_id = 'rollback'"), "0");
  assert.equal(await db.query("SELECT count(*) FROM " + db.outbox + " WHERE message_key = 'rollback'"), "0");
  await db.query("ALTER TABLE " + db.outbox + " DROP " + (db.dialect === "postgres" ? "CONSTRAINT" : "CHECK") + " demo_failure");
  assert.equal((await post(rolledBack)).status, 201);
  const pending = () => db.query("SELECT count(*) FROM " + db.outbox + " WHERE published_at IS NULL");
  assert.equal(await pending(), "4");
  checks.push("failed outbox insert rolled back stock and receipt, and same request retried");

  const attempts = [];
  const delivered = new Map();
  let acknowledged = 0;
  const concurrentKeys = new Set();
  let readyToAcknowledge;
  const concurrentClaims = new Promise(resolve => { readyToAcknowledge = resolve; });
  let accept = false;
  const receiver = createHttpServer(async (req, response) => {
    try {
      const payload = [];
      for await (const chunk of req) payload.push(chunk);
      const event = JSON.parse(Buffer.concat(payload).toString());
      const key = req.headers["idempotency-key"];
      assert.equal(req.method, "POST");
      assert.equal(key, String(event.id));
      assert.equal(event.topic, "order.created");
      attempts.push(key);
      if (accept) {
        concurrentKeys.add(key);
        if (concurrentKeys.size >= 2) readyToAcknowledge();
        await concurrentClaims;
        delivered.set(key, event);
        acknowledged++;
      }
      response.writeHead(accept ? 204 : 503).end();
    } catch (error) {
      response.writeHead(400).end(error.message);
    }
  });
  await new Promise((resolve, reject) => {
    receiver.once("error", reject).listen(0, "127.0.0.1", resolve);
  });
  resources.feeds.push({ close: () => {
    readyToAcknowledge();
    return new Promise((resolve, reject) =>
      receiver.close(error => error ? reject(error) : resolve())
    );
  } });
  const relaySettings = {
    ...settings,
    ORDERS_OUTBOX_RECEIVER: "http://127.0.0.1:" + receiver.address().port,
  };
  const relay = start("outbox", relaySettings, directory);
  resources.processes.push(relay);
  await relay.ready(/^OUTBOX_READY\r?$/m);
  await eventually(() => attempts.length >= 2, "outbox delivery retries on HTTP 503");
  const rejectedKey = attempts[0];
  assert.ok(attempts.every(key => key === rejectedKey));
  await relay.stop();
  resources.processes.pop();
  assert.equal(await pending(), "4");
  const relays = ["-restarted", "-concurrent"].map(suffix => {
    const restarted = start("outbox", relaySettings, directory, suffix);
    resources.processes.push(restarted);
    return restarted.ready(/^OUTBOX_READY\r?$/m);
  });
  await Promise.all(relays);
  accept = true;
  await eventually(async () => delivered.size === 4 &&
    (await pending()) === "0",
  "committed outbox delivery by the restarted relays");
  assert.equal(acknowledged, 4);
  assert.equal(delivered.get(rejectedKey).payload.order_id, "checkout-initial");
  assert.deepEqual([...delivered.values()].filter(event => event.payload.order_id === order.order_id)
    .map(event => event.payload), [{ ...order, remaining: 2, created: true }]);
  checks.push("outbox survives HTTP 503 and relays claim different messages concurrently after restart");
}

async function checkScenario(name, directory) {
  const scenario = scenarios[name];
  const resources = { broker: undefined, processes: [], feeds: [] };
  const checks = [];
  let failure;
  let origin;
  let envFile;
  try {
    const endpoint = await startBroker(scenario, resources);
    const settings = {
      ORDERS_TRANSPORT: scenario.transport,
      ORDERS_ENDPOINT: endpoint,
      ORDERS_DB: join(directory, "inventory.sqlite"),
      ORDERS_HTTP_PORT: "0",
      ORDERS_WEBSOCKET: scenario.websocket ?? "off",
      ORDERS_TLS_DIRECTORY: undefined,
      ORDERS_DATABASE_URL: undefined,
      ORDERS_ENV_FILE: undefined,
      ORDERS_JWT_SECRET: undefined,
    };
    let jwtSecret;
    let db;
    if (scenario.database) {
      db = await startDatabase(scenario.database, resources);
      settings.ORDERS_DATABASE_URL = db.url;
      await verifyMigrations(db, checks);
      envFile = join(directory, "test.env");
      settings.ORDERS_ENV_FILE = envFile;
      jwtSecret = randomBytes(32).toString("hex");
      await writeFile(envFile, "ORDERS_JWT_SECRET=" + jwtSecret + "\n");
    }
    let ca;
    if (scenario.tls) {
      settings.ORDERS_TLS_DIRECTORY = directory;
      await run(binary, ["cert", directory], { windowsHide: true, timeout: 10_000 });
      ca = await readFile(join(directory, "server.pem"));
    }
    const inventory = start("inventory", settings, directory);
    resources.processes.push(inventory);
    await inventory.ready(/^INVENTORY_READY\r?$/m);
    const api = start("api", settings, directory);
    resources.processes.push(api);
    const [, url] = await api.ready(/^API_READY (https?:\/\/[^\r\n ]+)/m);
    origin = url;
    const get = path => request(origin, path, { ca });
    const post = data => request(origin, "orders", { method: "POST", data, ca });

    assert.deepEqual(await get("health"), { status: 200, body: { status: "ready" } });
    checks.push("health route");
    const ready = await eventually(async () => {
      const result = await get("stock/DESK");
      return result.status === 200 && result.body;
    }, "inventory through " + scenario.transport, 30_000);
    assert.deepEqual(ready, { sku: "DESK", available: 5 });
    assert.equal((await get("stock/UNKNOWN")).status, 404);
    assert.equal((await post({ order_id: "invalid", sku: "DESK", quantity: 0 })).status, 400);
    checks.push("inventory lookup, 404 and request validation");

    if (scenario.websocket === "raw") {
      resources.feeds.push(await rawFeed(origin));
      checks.push("raw WebSocket subscription");
    }
    if (scenario.websocket === "socketio") {
      resources.feeds.push(await socketIoFeed(origin, ca, false));
      resources.feeds.push(await socketIoFeed(origin, ca, true));
      checks.push("trusted HTTPS, Socket.IO polling, WSS upgrade and acknowledgement");
    }
    const order = { order_id: "checkout-initial", sku: "DESK", quantity: 2 };
    const first = await post(order);
    assert.deepEqual(first, { status: 201, body: { ...order, remaining: 3, created: true } });
    for (const feed of resources.feeds) assert.deepEqual(await feed.nextOrder(), first.body);
    checks.push(resources.feeds.length ? "reservation over RPC and live order events" : "reservation over RPC");

    assert.deepEqual(await post(order), { status: 201, body: { ...order, remaining: 3, created: false } });
    assert.equal((await post({ ...order, quantity: 1 })).status, 409);
    const contenders = await Promise.all(["checkout-a", "checkout-b"].map(orderId =>
      post({ order_id: orderId, sku: "DESK", quantity: 2 })
    ));
    assert.deepEqual(contenders.map(result => result.status).sort(), [201, 409]);
    assert.deepEqual(await get("stock/DESK"), { status: 200, body: { sku: "DESK", available: 1 } });
    assert.deepEqual(await get("stock/LAMP"), { status: 200, body: { sku: "LAMP", available: 3 } });
    checks.push("idempotent retry, conflicting order and concurrent checkout");

    if (scenario.restart) {
      await inventory.stop();
      resources.processes.shift();
      assert.equal((await get("stock/DESK")).status, 503);
      const restarted = start("inventory", settings, directory, "-restarted");
      resources.processes.unshift(restarted);
      await restarted.ready(/^INVENTORY_READY\r?$/m);
      const restored = await eventually(async () => {
        const result = await get("stock/DESK");
        return result.status === 200 && result.body;
      }, "HTTP client reconnection after inventory restart", 15_000);
      assert.deepEqual(restored, { sku: "DESK", available: 1 });
      assert.deepEqual(await post(order), { status: 201, body: { ...order, remaining: 3, created: false } });
      checks.push("unavailable worker, reconnection and " + (scenario.database ?? "SQLite") + " persistence");
    }
    if (db) {
      const dto = await post({ order_id: "invalid-dto", sku: "", quantity: 1 });
      assert.equal(dto.status, 400);
      assert.match(JSON.stringify(dto.body), /IsNotEmpty/);
      checks.push("class-validator errors through the Core validation pipe");
      await verifyAuthAndDocs(origin, jwtSecret, checks);
      await verifyOutbox(origin, settings, resources, directory, checks, db);
    }
  } catch (error) {
    failure = error;
  } finally {
    // Keep connected clients active until shutdown so pending polls exercise the real drain.
    for (const process of resources.processes.reverse()) {
      try { await process.stop(); } catch (error) { failure ??= error; }
    }
    for (const feed of resources.feeds) {
      try { await feed.close(); } catch (error) { failure ??= error; }
    }
    if (envFile) {
      try { await unlink(envFile); } catch (error) {
        if (error.code !== "ENOENT") failure ??= error;
      }
    }
    if (resources.broker) {
      try {
        const state = JSON.parse(await docker(["inspect", "--format", "{{json .State}}", resources.broker]));
        if (failure || !state.Running) {
          const { stdout, stderr } = await run("docker", ["logs", "--tail", "100", resources.broker],
            { windowsHide: true, timeout: 10_000 });
          await writeFile(join(directory, "broker.log"), JSON.stringify(state) + "\n" + stdout + stderr);
        }
        if (state.Running) await docker(["stop", resources.broker]);
      } catch (error) {
        failure ??= error;
        console.error("Broker cleanup:", error.message);
      }
      try { await docker(["rm", "-v", resources.broker]); } catch (error) { failure ??= error; }
    }
  }
  if (!failure) checks.push("graceful process shutdown");
  const errors = [];
  for (let error = failure; error; error = error.cause) {
    errors.push(error.stack ?? String(error));
  }
  return { name, origin, checks, status: failure ? "failed" : "passed", error: errors.join("\nCaused by: ") || undefined };
}

await mkdir(runRoot, { recursive: true });
const output = await mkdtemp(join(runRoot, "run-"));
console.log("Run output:", output);
const report = [];
for (const name of names) {
  const directory = join(output, name);
  await mkdir(directory);
  const started = Date.now();
  const result = await checkScenario(name, directory);
  report.push({ ...result, duration_ms: Date.now() - started });
  console.log(result.status.toUpperCase(), name, result.checks.length + " checks");
  if (result.error) console.error(result.error);
}
await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
if (report.some(result => result.status !== "passed")) process.exitCode = 1;
