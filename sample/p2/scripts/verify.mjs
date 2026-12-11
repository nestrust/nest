import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';

const workspace = fileURLToPath(new URL('../../../', import.meta.url));
const id = randomBytes(6).toString('hex');
const output = join(workspace, 'target', 'p2-verification', id);
const env = {
  ...process.env,
  CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR ?? join(tmpdir(), 'nestrs-p2-build'),
  CARGO_PROFILE_DEV_DEBUG: '0',
  CARGO_PROFILE_TEST_DEBUG: '0',
  CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? '5',
};
const running = [];
const report = { id, services: {}, cases: [] };
const cargo = ['+1.90.0', 'test', '--offline', '--locked', '-p', 'nest-p2-demo'];
mkdirSync(output, { recursive: true });

function docker(...args) {
  const result = spawnSync('docker', args, { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 });
  if (result.status !== 0) {
    throw new Error('docker ' + args[0] + ': ' + (result.stderr || result.error));
  }
  return result.stdout.trim();
}

function launch(label, image, ports, flags = [], args = []) {
  const name = 'nest-p2-' + label + '-' + id;
  const container = docker('run', '--rm', '-d', '--name', name,
    ...ports.flatMap((port) => ['-p', '127.0.0.1::' + port]), ...flags, image, ...args);
  running.push({ id: container, label });
  report.services[label] = image;
  const mapped = ports.map((port) => Number(docker('port', container, port + '/tcp').split(':').at(-1)));
  if (mapped.some((port) => !port)) throw new Error('Missing Docker port for ' + label);
  return { id: container, port: mapped[0], ports: mapped };
}

async function until(name, probe) {
  const deadline = Date.now() + 210_000;
  let lastError;
  while (Date.now() < deadline) {
    try {
      if (await probe()) return;
    } catch (error) {
      lastError = error;
    }
    await sleep(500);
  }
  throw new Error(name + ' did not become ready', { cause: lastError });
}

async function cargoTest(args, log) {
  let output = '';
  try {
    await new Promise((resolve, reject) => {
      const child = spawn('cargo', args, { cwd: workspace, env, stdio: ['ignore', 'pipe', 'pipe'] });
      child.stdout.on('data', (data) => { process.stdout.write(data); output += data; });
      child.stderr.on('data', (data) => { process.stderr.write(data); output += data; });
      child.once('error', reject);
      child.once('close', (code, signal) => {
        if (code === 0) resolve();
        else reject(new Error('cargo ' + args.join(' ') + ' failed (' + (code ?? signal) + ')'));
      });
    });
  } finally {
    writeFileSync(log, output);
    for (const match of output.matchAll(/^test (.+) \.\.\. (ok|FAILED)$/gm)) {
      report.cases.push({ test: match[1], status: match[2] });
    }
  }
}

const isReady = async (url) => (await fetch(url, { signal: AbortSignal.timeout(2000) })).ok;

try {
  await cargoTest([...cargo, '--no-run'], join(output, 'build.log'));

  const pg = launch('postgres', 'postgres:17-alpine', [5432], [
    '-e', 'POSTGRES_USER=p2', '-e', 'POSTGRES_PASSWORD=p2demo', '-e', 'POSTGRES_DB=p2',
  ]);
  const mysql = launch('mysql', 'mysql:8.4', [3306], [
    '-e', 'MYSQL_ROOT_PASSWORD=p2root', '-e', 'MYSQL_DATABASE=p2', '-e', 'MYSQL_USER=p2', '-e', 'MYSQL_PASSWORD=p2demo',
  ]);
  const mongo = launch('mongo', 'mongo:8.0', [27017]);
  const elastic = launch('elasticsearch', 'docker.elastic.co/elasticsearch/elasticsearch:9.1.0', [9200], [
    '-e', 'discovery.type=single-node', '-e', 'xpack.security.enabled=false',
    '-e', 'node.store.allow_mmap=false', '-e', 'ES_JAVA_OPTS=-Xms512m -Xmx512m',
  ]);
  const mail = launch('mailpit', 'axllent/mailpit:v1.27.9', [1025, 8025]);
  const minio = launch('minio', 'quay.io/minio/minio:RELEASE.2025-04-22T22-12-26Z', [9000], [
    '-e', 'MINIO_ROOT_USER=p2minio', '-e', 'MINIO_ROOT_PASSWORD=p2-minio-password',
  ], ['server', '/data']);

  Object.assign(env, {
    P2_POSTGRES_URL: 'postgres://p2:p2demo@127.0.0.1:' + pg.port + '/p2',
    P2_MYSQL_URL: 'mysql://p2:p2demo@127.0.0.1:' + mysql.port + '/p2',
    P2_MONGO_URL: 'mongodb://127.0.0.1:' + mongo.port,
    P2_ELASTIC_URL: 'http://127.0.0.1:' + elastic.port,
    P2_SMTP_PORT: String(mail.port),
    P2_MAILPIT_URL: 'http://127.0.0.1:' + mail.ports[1],
    P2_S3_URL: 'http://127.0.0.1:' + minio.port,
  });

  await Promise.all([
    until('PostgreSQL', () => docker('exec', pg.id, 'pg_isready', '-h', '127.0.0.1', '-U', 'p2', '-d', 'p2')),
    until('MySQL', () => docker('exec', '-e', 'MYSQL_PWD=p2demo', mysql.id, 'mysql', '-h127.0.0.1', '-up2', 'p2', '-e', 'SELECT 1')),
    until('MongoDB', () => docker('exec', mongo.id, 'mongosh', '--quiet', '--eval', 'db.adminCommand({ping:1}).ok') === '1'),
    until('Elasticsearch', () => isReady(env.P2_ELASTIC_URL)),
    until('Mailpit', () => isReady(env.P2_MAILPIT_URL + '/api/v1/messages')),
    until('MinIO', () => isReady(env.P2_S3_URL + '/minio/health/ready')),
  ]);
  await cargoTest([...cargo, '--no-fail-fast', '--', '--include-ignored', '--nocapture'], join(output, 'tests.log'));
  report.status = 'passed';
} catch (error) {
  report.status = 'failed';
  report.error = String(error.stack ?? error);
  console.error(error);
  process.exitCode = 1;
} finally {
  for (const service of running.reverse()) {
    try {
      writeFileSync(join(output, service.label + '.log'), (spawnSync('docker', ['logs', service.id], {
        encoding: 'utf8', maxBuffer: 8 * 1024 * 1024,
      }).stderr ?? '') + docker('logs', service.id));
    } catch (error) {
      console.error(error.message);
    }
    try { docker('stop', '--time', '3', service.id); }
    catch (error) { console.error(error.message); }
  }
  const file = join(output, 'report.json');
  writeFileSync(file, JSON.stringify(report, null, 2) + '\n');
  console.log(file);
}
