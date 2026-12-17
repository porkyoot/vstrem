import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { readFile } from 'node:fs/promises';
import pkg from '../tools/visual-diff/package.json' with { type: 'json' };
import { IMG_EXT, pathExists } from '../tools/visual-diff/browser.mjs';
import { formatDiffSummary } from '../tools/visual-diff/compare.mjs';
import { runStitchRender } from '../tools/visual-diff/render-stitch.mjs';
import { runM3Scrape } from '../tools/visual-diff/scrape-m3-components.mjs';

test('visual-diff scripts export valid helpers and compact diff stays under 35 lines', async () => {
  assert.equal(IMG_EXT, '.png');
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
