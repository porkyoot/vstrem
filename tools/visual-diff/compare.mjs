#!/usr/bin/env node
import { mkdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import sharp from 'sharp';
import { IMG_EXT, pathExists } from './browser.mjs';

const ROOT = path.resolve(import.meta.dirname, '../..');
const BASE_DIR = path.join(ROOT, 'target/visual-diff');
const HALF_W = 640;
const STRIP_H = 400;

function fmtRect(r) {
  if (!r) return 'MISSING';
  return `${Math.round(r.w)}x${Math.round(r.h)} @(${Math.round(r.x)},${Math.round(r.y)})`;
}

function fmtDelta(s, v) {
  if (!s || !v) return 'n/a';
  const dw = Math.round(v.w - s.w);
  const dh = Math.round(v.h - s.h);
  const wPct = s.w > 0 ? Math.round((v.w / s.w) * 100) : 0;
  const hPct = s.h > 0 ? Math.round((v.h / s.h) * 100) : 0;
  return `dw=${dw >= 0 ? '+' : ''}${dw}px (${wPct}%), dh=${dh >= 0 ? '+' : ''}${dh}px (${hPct}%)`;
}

export function formatDiffSummary(screenId, stitch, vstrem) {
  const lines = [
    `=== VISUAL DIFF: ${screenId} (1600x1000) ===`,
    'Region            | Stitch Reference        | Vstrem Render           | Proportion Delta',
    '------------------+-------------------------+-------------------------+---------------------------',
  ];
  const coreKeys = ['nav_rail', 'inspector', 'stage_viewport', 'staging_bar', 'pip_monitor'];
  const extraKeys = new Set([
    ...Object.keys(stitch.landmarks || {}),
    ...Object.keys(vstrem.landmarks || {}),
  ]);
  for (const k of coreKeys) extraKeys.delete(k);
  const keys = [...coreKeys, ...[...extraKeys].sort()].slice(0, 12);

  for (const key of keys) {
    const s = stitch.landmarks?.[key];
    const v = vstrem.landmarks?.[key];
    if (!s && !v) continue;
    lines.push(
      `${key.padEnd(17).slice(0, 17)} | ${fmtRect(s).padEnd(23).slice(0, 23)} | ${fmtRect(v).padEnd(23).slice(0, 23)} | ${fmtDelta(s, v)}`,
    );
  }

  const vio = vstrem.violations;
  if (vio) {
    lines.push('------------------+-------------------------+-------------------------+---------------------------');
    lines.push(
      `STRICT AUDIT: total=${vio.total} | bounds=${vio.window_bounds_overflow} | trunc=${vio.text_truncation} | shell=${vio.shell_occupation} | orphan=${vio.orphan_control} | waste=${vio.inspector_width_waste} | hit56=${vio.hit_target} | coll=${vio.collisions}`,
    );
  }
  return lines.slice(0, 34).join('\n');
}

async function buildCompareStrip(stitchImg, vstremImg, outImg) {
  const left = await sharp(stitchImg).resize(HALF_W, STRIP_H, { fit: 'fill' }).png().toBuffer();
  const right = await sharp(vstremImg).resize(HALF_W, STRIP_H, { fit: 'fill' }).png().toBuffer();
  await mkdir(path.dirname(outImg), { recursive: true });
  await sharp({
    create: {
      width: HALF_W * 2,
      height: STRIP_H,
      channels: 4,
      background: { r: 0, g: 43, b: 54, alpha: 1 },
    },
  })
    .composite([
      { input: left, left: 0, top: 0 },
      { input: right, left: HALF_W, top: 0 },
    ])
    .png()
    .toFile(outImg);
}

async function main() {
  const screenId = process.argv[2];
  if (!screenId) {
    console.error('Usage: node tools/visual-diff/compare.mjs <screen_id>');
    process.exit(1);
  }
  const stitchJson = path.join(BASE_DIR, 'stitch', `${screenId}.landmarks.json`);
  const vstremJson = path.join(BASE_DIR, 'vstrem', `${screenId}.landmarks.json`);
  const stitchImg = path.join(BASE_DIR, 'stitch', screenId + IMG_EXT);
  const vstremImg = path.join(BASE_DIR, 'vstrem', screenId + IMG_EXT);
  for (const file of [stitchJson, vstremJson, stitchImg, vstremImg]) {
    if (!(await pathExists(file))) {
      console.error(`Missing visual-diff artifact: ${path.relative(ROOT, file)}`);
      process.exit(1);
    }
  }
  const stitch = JSON.parse(await readFile(stitchJson, 'utf8'));
  const vstrem = JSON.parse(await readFile(vstremJson, 'utf8'));
  const outImg = path.join(BASE_DIR, 'compare', screenId + IMG_EXT);
  await buildCompareStrip(stitchImg, vstremImg, outImg);
  console.log(formatDiffSummary(screenId, stitch, vstrem));
  console.log(`Strip (1280x400): ${path.relative(ROOT, outImg)}`);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
