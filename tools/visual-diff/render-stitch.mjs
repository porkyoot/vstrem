#!/usr/bin/env node
import { mkdir, readdir, stat, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';
import { IMG_EXT, findBrowserExecutable, pathExists } from './browser.mjs';

const ROOT = path.resolve(import.meta.dirname, '../..');
const STITCH_DIR = path.join(ROOT, '.agents/design-ref/stitch_vr_vtuber_ui_kit');
const OUT_DIR = path.join(ROOT, 'target/visual-diff/stitch');
const VIEWPORT = { width: 1600, height: 1000 };

async function listStitchScreens() {
  const entries = await readdir(STITCH_DIR, { withFileTypes: true });
  const screens = [];
  for (const dir of entries.filter((d) => d.isDirectory())) {
    const html = path.join(STITCH_DIR, dir.name, 'code.html');
    if (await pathExists(html)) screens.push({ id: dir.name, html });
  }
  return screens.sort((a, b) => a.id.localeCompare(b.id));
}

function extractDomLandmarks() {
  const toRect = (el) => {
    const r = el?.getBoundingClientRect();
    return r && r.width > 0 && r.height > 0
      ? { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }
      : null;
  };
  const slots = [
    ['nav_rail', 'nav, [aria-label*="Navigation"], [id*="nav-rail"]'],
    ['inspector', 'aside, [id*="inspector"], [aria-label*="Inspector"]'],
    ['stage_viewport', 'main, [id*="stage"], [id*="viewport"], [id*="terminal"]'],
    ['staging_bar', '[id*="staging"], [aria-label*="Staging"]'],
    ['pip_monitor', '[id*="pip"], [aria-label*="PiP"], [aria-label*="Live Stream"]'],
  ];
  const entries = slots
    .map(([key, sel]) => [key, toRect(document.querySelector(sel))])
    .filter(([, rect]) => rect !== null);
  const hudEls = [...document.querySelectorAll('main [class*="absolute"]')]
    .map((el) => ({ id: el.id, rect: toRect(el) }))
    .filter(({ rect }) => rect && rect.w >= 80 && rect.h >= 40 && !(rect.w > 1000 && rect.h > 800));
  hudEls.forEach(({ id, rect }, idx) => {
    entries.push([id ? `hud_${id.replace(/[^a-zA-Z0-9_]/g, '_')}` : `hud_${idx}`, rect]);
  });
  return Object.fromEntries(entries);
}

export function isStitchCacheStale(htmlMtimeMs, pngMtimeMs, jsonMtimeMs) {
  return htmlMtimeMs > pngMtimeMs || htmlMtimeMs > jsonMtimeMs;
}

async function needsRender(screen, force) {
  if (force) return true;
  const imgPath = path.join(OUT_DIR, screen.id + IMG_EXT);
  const jsonPath = path.join(OUT_DIR, `${screen.id}.landmarks.json`);
  if (!(await pathExists(imgPath)) || !(await pathExists(jsonPath))) {
    return true;
  }
  const htmlStat = await stat(screen.html);
  const [imgStat, jsonStat] = await Promise.all([stat(imgPath), stat(jsonPath)]);
  return isStitchCacheStale(htmlStat.mtimeMs, imgStat.mtimeMs, jsonStat.mtimeMs);
}

async function filterPending(screens, force) {
  const pending = [];
  for (const screen of screens) {
    if (await needsRender(screen, force)) {
      pending.push(screen);
    }
  }
  return pending;
}

async function renderAll(pending) {
  const browser = await chromium.launch({
    headless: true,
    executablePath: await findBrowserExecutable(),
  });
  try {
    const page = await browser.newPage({ viewport: VIEWPORT, deviceScaleFactor: 1 });
    for (const screen of pending) {
      await page.goto(pathToFileURL(screen.html).href, {
        waitUntil: 'domcontentloaded',
        timeout: 15000,
      });
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: path.join(OUT_DIR, screen.id + IMG_EXT), fullPage: false });
      const landmarks = await page.evaluate(extractDomLandmarks);
      const payload = { id: screen.id, source: 'stitch', viewport: VIEWPORT, landmarks };
      await writeFile(
        path.join(OUT_DIR, `${screen.id}.landmarks.json`),
        JSON.stringify(payload, null, 2),
      );
      console.log(`rendered stitch: ${screen.id}`);
    }
  } finally {
    await browser.close();
  }
}

export async function runStitchRender(argv = process.argv.slice(2)) {
  const force = argv.includes('--force');
  const filterArg = argv.find((a) => !a.startsWith('--'));
  await mkdir(OUT_DIR, { recursive: true });
  const screens = (await listStitchScreens()).filter((s) => !filterArg || s.id.includes(filterArg));
  const pending = await filterPending(screens, force);
  if (pending.length === 0) {
    console.log(`stitch cache OK: ${screens.length} screens already rendered`);
    return;
  }
  await renderAll(pending);
  console.log(`stitch render OK: ${pending.length} rendered (${screens.length} total)`);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  runStitchRender().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
