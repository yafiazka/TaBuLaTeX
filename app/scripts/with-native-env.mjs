import { execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

function brewPkgConfig(formula) {
  try {
    const prefix = execFileSync('brew', ['--prefix', formula], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim();
    const pcDir = join(prefix, 'lib', 'pkgconfig');
    return existsSync(pcDir) ? pcDir : null;
  } catch {
    return null;
  }
}

const env = { ...process.env };

if (process.platform === 'darwin') {
  const extraPaths = [
    brewPkgConfig('icu4c@78'),
    brewPkgConfig('icu4c'),
    brewPkgConfig('openssl@3'),
  ].filter(Boolean);

  if (extraPaths.length > 0) {
    env.PKG_CONFIG_PATH = [
      ...extraPaths,
      ...(env.PKG_CONFIG_PATH ? [env.PKG_CONFIG_PATH] : []),
    ].join(':');
  }
}

const args = process.argv.slice(2);
const cmd = process.platform === 'win32' ? 'npx.cmd' : 'npx';
const child = spawn(cmd, ['tauri', ...args], {
  stdio: 'inherit',
  env,
});

child.on('exit', (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
  } else {
    process.exit(code ?? 0);
  }
});
