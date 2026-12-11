import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { join, relative, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const workspace = fileURLToPath(new URL('../../../', import.meta.url));
const runId = randomBytes(6).toString('hex');
const output = join(workspace, 'target', 'p1-verification', runId);
const containers = [];
const env = {
  ...process.env,
  CARGO_PROFILE_DEV_DEBUG: '0',
  CARGO_PROFILE_TEST_DEBUG: '0',
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? '4',
};
const cargo = ['+1.90.0'];
const test = [...cargo, 'test', '--offline', '--locked', '-p', 'nest-p1-demo'];
const report = { runId, checks: {} };
mkdirSync(output, { recursive: true });

function invoke(command, args, options = {}) {
  const result = spawnSync(command, args, {
    cwd: workspace, env, encoding: 'utf8', stdio: 'pipe', ...options,
  });
  if (result.error || result.status !== 0) {
    throw new Error([command, ...args, result.error ?? result.stderr ?? result.status].join(' '));
  }
  return result.stdout?.trim();
}

function docker(...args) {
  return invoke('docker', args);
}

function launch(service, image, port, flags, args = []) {
  const name = 'nest-p1-' + service + '-' + runId;
  const id = docker('run', '--rm', '-d', '--name', name, '-p', '127.0.0.1::' + port, ...flags, image, ...args);
  containers.push({ id, name, service });
  const mapping = docker('port', id, port + '/tcp');
  return { id, port: Number(mapping.split(':').at(-1)) };
}

async function until(predicate, name, seconds = 90) {
  const deadline = Date.now() + seconds * 1000;
  let failure;
  while (Date.now() < deadline) {
    try {
      if (await predicate()) return;
    } catch (error) {
      failure = error;
    }
    await sleep(300);
  }
  throw new Error(name + ' did not become ready', { cause: failure });
}

function collectorLogs(id) {
  const result = spawnSync('docker', ['logs', id], { encoding: 'utf8' });
  return (result.stdout ?? '') + (result.stderr ?? '');
}

async function verifyCli() {
  const extension = process.platform === 'win32' ? '.exe' : '';
  const targetDir = resolve(workspace, env.CARGO_TARGET_DIR ?? 'target');
  const cli = join(targetDir, 'debug', 'nest-rust' + extension);
  await runCargo([...cargo, 'build', '--offline', '--locked', '-p', 'nestrs-cli-rs']);
  const name = 'p1-cli-' + runId;
  const project = join(output, name);
  invoke(cli, ['new', name, '--core', workspace], { cwd: output });
  const projectEnv = { ...env, CARGO_TARGET_DIR: targetDir, RUSTUP_TOOLCHAIN: '1.90.0' };
  const planned = invoke(cli, ['generate', 'controller', 'catalog', '--dry-run'], { cwd: project });
  if (!planned || existsSync(planned)) throw new Error('schematics dry-run created a file');
  invoke(cli, ['generate', 'controller', 'catalog'], { cwd: project });
  if (!existsSync(planned)) throw new Error('schematics did not generate the planned file');
  const mainPath = join(project, 'src', 'main.rs');
  const moduleFile = relative(join(project, 'src'), planned).split('\\').join('/');
  const main = readFileSync(mainPath, 'utf8').replace(
    '    metadata.controllers.push(HealthController::provider());',
    '    metadata.controllers.push(HealthController::provider());\n' +
      '    metadata.controllers.push(catalog::CatalogController::provider());',
  );
  writeFileSync(mainPath, '#[path = ' + JSON.stringify(moduleFile) + ']\nmod catalog;\n' + main);
  invoke(cli, ['build', '--offline'], { cwd: project, env: projectEnv, stdio: 'inherit' });
  const port = await new Promise((resolve, reject) => {
    const listener = createServer();
    listener.once('error', reject);
    listener.listen(0, '127.0.0.1', () => {
      const port = listener.address().port;
      listener.close((error) => error ? reject(error) : resolve(port));
    });
  });
  const app = spawn(join(targetDir, 'debug', name + extension), {
    cwd: project, env: { ...projectEnv, PORT: String(port) }, stdio: 'inherit',
  });
  try {
    await until(async () => {
      const response = await fetch('http://127.0.0.1:' + port + '/health', { signal: AbortSignal.timeout(1000) });
      return response.ok && await response.text() === 'ready';
    }, 'generated Nest Rust application', 25);
    const catalog = await fetch('http://127.0.0.1:' + port + '/catalog');
    if (!catalog.ok || await catalog.text() !== 'catalog') throw new Error('generated controller route failed');
  } finally {
    app.kill();
  }
}

async function runCargo(args) {
  await new Promise((resolve, reject) => {
    const process = spawn('cargo', args, { cwd: workspace, env, stdio: 'inherit' });
    process.once('error', reject);
    process.once('exit', (code, signal) => {
      if (code === 0) resolve();
      else reject(new Error('cargo ' + args.join(' ') + ' failed (' + (code ?? signal) + ')'));
    });
  });
}

try {
  await runCargo([...test, '--no-run']);
  const pg = launch('pg', 'postgres:17-alpine', 5432, [
    '-e', 'POSTGRES_USER=p1', '-e', 'POSTGRES_PASSWORD=p1demo', '-e', 'POSTGRES_DB=p1',
  ]);
  const mysql = launch('mysql', 'mysql:8.4', 3306, [
    '-e', 'MYSQL_ROOT_PASSWORD=p1root', '-e', 'MYSQL_DATABASE=p1', '-e', 'MYSQL_USER=p1', '-e', 'MYSQL_PASSWORD=p1demo',
  ]);
  const redis = launch('redis', 'redis:8-alpine', 6379, []);
  const realm = join(output, 'p1-realm.json');
  writeFileSync(realm, JSON.stringify({
    realm: 'p1', enabled: true,
    clients: [{
      clientId: 'nest-p1', protocol: 'openid-connect', enabled: true, publicClient: false,
      secret: 'local-p1-test-client', standardFlowEnabled: true,
      redirectUris: ['http://127.0.0.1:18181/callback'],
      attributes: { 'pkce.code.challenge.method': 'S256' },
    }],
    users: [{
      username: 'demo', enabled: true, email: 'demo@example.test', emailVerified: true,
      firstName: 'P1', lastName: 'Demo',
      credentials: [{ type: 'password', value: 'p1-demo-password', temporary: false }],
    }],
  }));
  const oidc = launch('oidc', 'quay.io/keycloak/keycloak:26.4.7', 8080, [
    '--mount', 'type=bind,source=' + realm + ',target=/opt/keycloak/data/import/p1-realm.json,readonly',
  ], ['start-dev', '--import-realm']);
  env.P1_OIDC_ISSUER = 'http://127.0.0.1:' + oidc.port + '/realms/p1';
  const collector = launch('otel', 'otel/opentelemetry-collector-contrib:0.136.0', 4318, [], [
    '--config=yaml:' + 'receivers: {otlp: {protocols: {http: {endpoint: "0.0.0.0:4318"}}}}\n' +
      'exporters: {debug: {verbosity: detailed}}\n' +
      'service: {pipelines: {traces: {receivers: [otlp], exporters: [debug]}}}',
  ]);

  await Promise.all([
    until(() => docker('exec', pg.id, 'pg_isready', '-h', '127.0.0.1', '-U', 'p1', '-d', 'p1'), 'PostgreSQL'),
    until(() => docker('exec', '-e', 'MYSQL_PWD=p1demo', mysql.id, 'mysql', '-h127.0.0.1', '-up1', 'p1', '-e', 'SELECT 1'), 'MySQL', 180),
    until(() => docker('exec', redis.id, 'redis-cli', 'ping') === 'PONG', 'Redis'),
    until(async () => {
      const config = await fetch(env.P1_OIDC_ISSUER + '/.well-known/openid-configuration', {
        signal: AbortSignal.timeout(1200),
      });
      return config.ok && (await config.json()).issuer === env.P1_OIDC_ISSUER;
    }, 'Keycloak', 300),
    until(() => collectorLogs(collector.id).includes('Everything is ready'), 'OpenTelemetry Collector'),
  ]);
  env.P1_POSTGRES_URL = 'postgres://p1:p1demo@127.0.0.1:' + pg.port + '/p1';
  env.P1_MYSQL_URL = 'mysql://p1:p1demo@127.0.0.1:' + mysql.port + '/p1';
  env.P1_REDIS_URL = 'redis://127.0.0.1:' + redis.port;
  env.P1_OTLP_URL = 'http://127.0.0.1:' + collector.port + '/v1/traces';
  await runCargo([...test, '--no-fail-fast', '--', '--include-ignored', '--nocapture']);
  report.checks.rustIntegration = 'passed';
  await until(() => {
    const logs = collectorLogs(collector.id);
    return logs.includes('nest-p1-demo') && logs.includes('11000000000000000000000000000042') &&
      logs.includes('HTTP GET') && logs.includes('p1.order.rpc') && logs.includes('p1.order.job');
  }, 'an incoming and an outgoing span in the collector', 20);
  report.checks.otlpCollector = 'passed';
  await verifyCli();
  report.checks.cli = 'passed';
} catch (error) {
  report.error = String(error.stack ?? error);
  console.error(error);
  process.exitCode = 1;
} finally {
  for (const { id, service } of containers.reverse()) {
    writeFileSync(join(output, service + '.log'), collectorLogs(id));
    try {
      docker('stop', '--time', '3', id);
    } catch (error) {
      console.error(error.message);
    }
  }
  const path = join(output, 'report.json');
  writeFileSync(path, JSON.stringify(report, null, 2) + '\n');
  console.log(path);
}
