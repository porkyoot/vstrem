#!/usr/bin/env node
import { mkdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import sharp from 'sharp';
import { IMG_EXT, pathExists } from './browser.mjs';

const ROOT = path.resolve(import.meta.dirname, '../..');
const BASE_DIR = path.join(ROOT, 'target/visual-diff');
const PALETTE_TOML = path.join(ROOT, 'tokens/palette.cielab.toml');
const HALF_W = 640;
const STRIP_H = 400;

const STAGE_EXEMPT_SCREENS = new Set([
  'system_telemetry_linux_media_pipeline_osc_ports_full_screen_kitty_tui_log',
  'pages_screen-14-system-telemetry-tui',
  'pages/screen-14-system-telemetry-tui',
]);

function isComponentSheet(screenId) {
  return screenId.endsWith('_sheet');
}

function labToSrgb8(lStar, aStar, bStar) {
  const fy = (lStar + 16) / 116;
  const fx = aStar / 500 + fy;
  const fz = fy - bStar / 200;
  const invF = (t) => {
    const t3 = t * t * t;
    return t3 > 0.008856451679 ? t3 : (116 * t - 16) / 903.296296296;
  };
  const x = 0.95047 * invF(fx);
  const y = 1.0 * invF(fy);
  const z = 1.08883 * invF(fz);
  const rLin = 3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
  const gLin = -0.969266 * x + 1.8760108 * y + 0.041556 * z;
  const bLin = 0.0556434 * x - 0.2040259 * y + 1.0572252 * z;
  const toByte = (c) => {
    const clamped = Math.min(1, Math.max(0, c));
    const srgb =
      clamped <= 0.0031308 ? 12.92 * clamped : 1.055 * clamped ** (1 / 2.4) - 0.055;
    return Math.round(Math.min(1, Math.max(0, srgb)) * 255);
  };
  return { r: toByte(rLin), g: toByte(gLin), b: toByte(bLin), alpha: 1 };
}

export async function loadSurfaceBackgroundFromTokens() {
  const toml = await readFile(PALETTE_TOML, 'utf8');
  const darkSection = toml.split('[solarized_light]')[0] || toml;
  const match = darkSection.match(
    /^surface\s*=\s*\{\s*l\s*=\s*([-+0-9.]+)\s*,\s*a\s*=\s*([-+0-9.]+)\s*,\s*b\s*=\s*([-+0-9.]+)\s*\}/m,
  );
  if (!match) {
    throw new Error('Failed to parse solarized_dark.surface from tokens/palette.cielab.toml');
  }
  return labToSrgb8(Number(match[1]), Number(match[2]), Number(match[3]));
}

export function evaluateComparisonGate(screenId, vstrem) {
  const reasons = [];
  if (!isComponentSheet(screenId)) {
    const required = STAGE_EXEMPT_SCREENS.has(screenId)
      ? ['nav_rail', 'inspector']
      : ['nav_rail', 'inspector', 'stage_viewport'];
    for (const key of required) {
      if (!vstrem.landmarks?.[key]) {
        reasons.push(`missing core landmark '${key}'`);
      }
    }
  }
  const totalViolations = vstrem.violations?.total ?? 0;
  if (totalViolations > 0) {
    reasons.push(`strict layout violations total=${totalViolations}`);
  }
  return { passed: reasons.length === 0, reasons };
}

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

async function buildCompareStrip(stitchImg, vstremImg, outImg, background) {
  const resizeOpts = { fit: 'contain', background };
  const left = await sharp(stitchImg).resize(HALF_W, STRIP_H, resizeOpts).png().toBuffer();
  const right = await sharp(vstremImg).resize(HALF_W, STRIP_H, resizeOpts).png().toBuffer();
  await mkdir(path.dirname(outImg), { recursive: true });
  await sharp({
    create: {
      width: HALF_W * 2,
      height: STRIP_H,
      channels: 4,
      background,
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
  const [stitchRaw, vstremRaw] = await Promise.all([
    readFile(stitchJson, 'utf8'),
    readFile(vstremJson, 'utf8'),
  ]);
  const background = await loadSurfaceBackgroundFromTokens();
  const stitch = JSON.parse(stitchRaw);
  const vstrem = JSON.parse(vstremRaw);
  const outImg = path.join(BASE_DIR, 'compare', screenId + IMG_EXT);
  await buildCompareStrip(stitchImg, vstremImg, outImg, background);
  console.log(formatDiffSummary(screenId, stitch, vstrem));
  console.log(`Strip (1280x400): ${path.relative(ROOT, outImg)}`);
  const gate = evaluateComparisonGate(screenId, vstrem);
  if (!gate.passed) {
    console.error(`VISUAL GATE FAILED: ${gate.reasons.join('; ')}`);
    process.exitCode = 1;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
