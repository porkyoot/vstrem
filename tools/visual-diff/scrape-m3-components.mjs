#!/usr/bin/env node
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';
import sharp from 'sharp';
import { IMG_EXT, findBrowserExecutable } from './browser.mjs';

const ROOT = path.resolve(import.meta.dirname, '../..');
const OUT_DIR = path.join(ROOT, '.agents/design-ref/m3-components');
const INDEX_URL = 'https://m3.material.io/components';

async function saveImageBuffer(buf, outFile) {
  await sharp(buf)
    .resize({ width: 512, withoutEnlargement: true })
    .png({ compressionLevel: 9, palette: true })
    .toFile(outFile);
}

function collectVisibleCards() {
  const parseCard = (a) => {
    const rect = a.getBoundingClientRect();
    const match = (a.getAttribute('href') || '').match(/\/components\/([a-z0-9-]+)(?:\/overview)?$/i);
    if (rect.width < 120 || rect.height < 80 || !match) return null;
    const slug = match[1].toLowerCase();
    if (slug === 'all-components') return null;
    const img = a.querySelector('img');
    const title = (a.querySelector('h2, h3, span')?.textContent || slug).split('\n')[0].trim();
    return { slug, title, url: new URL(a.href, location.origin).href, src: img?.currentSrc || img?.src || '' };
  };
  const seen = new Map();
  for (const card of [...document.querySelectorAll('main a[href*="/components/"]')].map(parseCard).filter(Boolean)) {
    if (!seen.has(card.slug) || (!seen.get(card.slug).src && card.src)) seen.set(card.slug, card);
  }
  return [...seen.values()].sort((a, b) => a.slug.localeCompare(b.slug));
}

async function captureComponent(page, item) {
  const outFile = path.join(OUT_DIR, item.slug + IMG_EXT);
  if (item.src.startsWith('http')) {
    const res = await fetch(item.src);
    if (res.ok) {
      await saveImageBuffer(Buffer.from(await res.arrayBuffer()), outFile);
      return true;
    }
  }
  const link = page.locator(`main a[href*="/components/${item.slug}"]`).first();
  if ((await link.count()) > 0 && (await link.isVisible())) {
    await saveImageBuffer(await link.screenshot({ timeout: 5000 }), outFile);
    return true;
  }
  return false;
}

export async function runM3Scrape() {
  await mkdir(OUT_DIR, { recursive: true });
  const browser = await chromium.launch({
    headless: true,
    executablePath: await findBrowserExecutable(),
  });
  const manifest = [];
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(INDEX_URL, { waitUntil: 'networkidle', timeout: 30000 });
    await page.evaluate(() => document.fonts.ready);
    const items = await page.evaluate(collectVisibleCards);
    for (const item of items) {
      if (await captureComponent(page, item)) {
        manifest.push({ slug: item.slug, title: item.title, url: item.url, image: item.slug + IMG_EXT });
        console.log(`scraped m3: ${item.slug}`);
      }
    }
  } finally {
    await browser.close();
  }
  await writeFile(path.join(OUT_DIR, 'index.json'), JSON.stringify(manifest, null, 2));
  console.log(`m3 scrape OK: ${manifest.length} component images saved`);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  runM3Scrape().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
