import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const require = createRequire(import.meta.url);
const cwd = fileURLToPath(new URL('.', import.meta.url));
for (const [packageName, entry, args] of [['typescript', 'bin/tsc', ['--noEmit']], ['vite', 'bin/vite.js', ['build']]]) {
  const script = resolve(dirname(require.resolve(`${packageName}/package.json`)), entry);
  const result = spawnSync(process.execPath, [script, ...args], { cwd, shell: false, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
