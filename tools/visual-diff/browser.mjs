import { access, readdir } from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';

export const IMG_EXT = '.png';

export async function pathExists(target) {
  try {
    await access(target);
    return true;
  } catch {
    return false;
  }
}

export function sortChromiumRevisionsDesc(entries) {
  return entries
    .filter((name) => name.startsWith('chromium-'))
    .sort((a, b) => {
      const revA = Number.parseInt(a.slice('chromium-'.length), 10) || 0;
      const revB = Number.parseInt(b.slice('chromium-'.length), 10) || 0;
      return revB - revA;
    });
}

export async function findBrowserExecutable() {
  const direct = [
    process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE,
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ].filter(Boolean);
  for (const bin of direct) {
    if (await pathExists(bin)) return bin;
  }
  const cacheDir = path.join(os.homedir(), '.cache/ms-playwright');
  if (!(await pathExists(cacheDir))) return undefined;
  const entries = sortChromiumRevisionsDesc(await readdir(cacheDir));
  for (const entry of entries) {
    const chrome = path.join(cacheDir, entry, 'chrome-linux/chrome');
    if (await pathExists(chrome)) return chrome;
  }
  return undefined;
}
