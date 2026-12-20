import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { readFile } from 'node:fs/promises';
import pkg from '../tools/visual-diff/package.json' with { type: 'json' };
import {
  IMG_EXT,
  pathExists,
  sortChromiumRevisionsDesc,
} from '../tools/visual-diff/browser.mjs';
import {
  evaluateComparisonGate,
  formatDiffSummary,
  loadSurfaceBackgroundFromTokens,
} from '../tools/visual-diff/compare.mjs';
import { isStitchCacheStale, runStitchRender } from '../tools/visual-diff/render-stitch.mjs';
import { runM3Scrape } from '../tools/visual-diff/scrape-m3-components.mjs';

test('visual-diff scripts export valid helpers and compact diff stays under 35 lines', async () => {
  assert.equal(IMG_EXT, '.png');
  const browserSrc = await readFile(
    path.resolve(import.meta.dirname, '../tools/visual-diff/browser.mjs'),
    'utf8',
  );
  assert.match(browserSrc, /export const IMG_EXT = '\.png';/);
  assert.doesNotMatch(browserSrc, /\.join\(['"]{2}\)/);
  assert.equal(typeof runStitchRender, 'function');
  assert.equal(typeof runM3Scrape, 'function');
  assert.equal(pkg.name, 'vstrem-visual-diff');
  const pkgPath = path.resolve(import.meta.dirname, '../tools/visual-diff/package.json');
  assert.equal(await pathExists(pkgPath), true);
  assert.ok((await readFile(pkgPath, 'utf8')).includes('playwright-core'));

  const stitch = {
    landmarks: {
      nav_rail: { x: 0, y: 0, w: 88, h: 1000 },
      stage_viewport: { x: 420, y: 0, w: 1180, h: 1000 },
    },
  };
  const vstrem = {
    landmarks: {
      nav_rail: { x: 8, y: 8, w: 88, h: 336 },
      stage_viewport: { x: 444, y: 12, w: 364, h: 224 },
    },
    violations: {
      total: 12,
      window_bounds_overflow: 1,
      text_truncation: 4,
      shell_occupation: 3,
      orphan_control: 2,
      inspector_width_waste: 2,
      hit_target: 0,
      collisions: 0,
    },
  };
  const out = formatDiffSummary('vrm_live_studio_desktop_vr', stitch, vstrem);
  assert.ok(out.split('\n').length < 35);
  assert.match(out, /STRICT AUDIT: total=12/);
});

test('browser, cache mtime invalidation, token background, and comparison gate enforce strict rules', async () => {
  assert.deepEqual(
    sortChromiumRevisionsDesc(['chromium-1091', 'firefox-1400', 'chromium-1169', 'chromium-999']),
    ['chromium-1169', 'chromium-1091', 'chromium-999'],
  );

  assert.equal(isStitchCacheStale(2000, 1500, 2100), true);
  assert.equal(isStitchCacheStale(2000, 2100, 1900), true);
  assert.equal(isStitchCacheStale(1500, 2000, 2000), false);

  const bg = await loadSurfaceBackgroundFromTokens();
  assert.ok(Math.abs(bg.r - 0) <= 1);
  assert.ok(Math.abs(bg.g - 43) <= 1);
  assert.ok(Math.abs(bg.b - 54) <= 1);
  assert.equal(bg.alpha, 1);

  const missingInspector = evaluateComparisonGate('vrm_live_studio_desktop_vr', {
    landmarks: { nav_rail: { w: 88, h: 1000 }, stage_viewport: { w: 1100, h: 1000 } },
    violations: { total: 0 },
  });
  assert.equal(missingInspector.passed, false);

  const screen14Clean = evaluateComparisonGate(
    'system_telemetry_linux_media_pipeline_osc_ports_full_screen_kitty_tui_log',
    {
      landmarks: { nav_rail: { w: 88, h: 1000 }, inspector: { w: 430, h: 1000 } },
      violations: { total: 0 },
    },
  );
  assert.equal(screen14Clean.passed, true);

  const screen14Violations = evaluateComparisonGate(
    'system_telemetry_linux_media_pipeline_osc_ports_full_screen_kitty_tui_log',
    {
      landmarks: { nav_rail: { w: 88, h: 1000 }, inspector: { w: 430, h: 1000 } },
      violations: { total: 1 },
    },
  );
  assert.equal(screen14Violations.passed, false);

  const renderSrc = await readFile(
    path.resolve(import.meta.dirname, '../tools/visual-diff/render-stitch.mjs'),
    'utf8',
  );
  const scrapeSrc = await readFile(
    path.resolve(import.meta.dirname, '../tools/visual-diff/scrape-m3-components.mjs'),
    'utf8',
  );
  const compareSrc = await readFile(
    path.resolve(import.meta.dirname, '../tools/visual-diff/compare.mjs'),
    'utf8',
  );
  assert.match(renderSrc, /finally\s*\{\s*await browser\.close\(\);/s);
  assert.match(renderSrc, /document\.fonts\.ready/);
  assert.doesNotMatch(renderSrc, /waitForTimeout/);
  assert.match(scrapeSrc, /finally\s*\{\s*await browser\.close\(\);/s);
  assert.match(compareSrc, /fit:\s*'contain'/);
  assert.match(compareSrc, /process\.exitCode\s*=\s*1/);
});
