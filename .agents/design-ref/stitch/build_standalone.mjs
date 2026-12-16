// Bundles the modular Atomic Design CSS/JS source files into self-contained HTML files
// so index.html, workbench.html, and components/*.html render cleanly even through
// Flatpak XDG Document Portal (/run/user/1000/doc/<hash>/) where sibling files are hidden.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8').trim();

const CSS_ALL = [
  'tokens/tokens.css',
  'styles/atoms.css',
  'styles/molecules.css',
  'styles/organisms.css',
  'styles/templates.css'
].map((p) => `/* === ${p} === */\n${read(p)}`).join('\n\n');

const JS_APP = [
  'assets/icons.js',
  'assets/stage-art.js',
  'js/i18n.js',
  'js/state.js',
  'js/atoms.js',
  'js/molecules.js',
  'js/organisms.js',
  'js/pages/direct.js',
  'js/pages/avatar.js',
  'js/pages/visage.js',
  'js/pages/ambiance.js',
  'js/pages/props.js',
  'js/pages/systeme.js',
  'js/app.js'
].map((p) => `/* === ${p} === */\n${read(p)}`).join('\n\n');

const JS_WB_DEPS = [
  'assets/icons.js',
  'assets/stage-art.js',
  'js/atoms.js',
  'js/molecules.js',
  'js/organisms.js'
].map((p) => `/* === ${p} === */\n${read(p)}`).join('\n\n');

// 1. Standalone index.html
const indexHtml = `<!DOCTYPE html>
<html lang="fr" data-theme="solarized-dark" data-density="desktop" data-motion="expressive">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>vstrem — Studio VRM 3D (M3E &amp; Solarized CIELAB)</title>
  <style>
${CSS_ALL}
  </style>
</head>
<body>
  <div id="vstrem-app" class="vs-split-stage" data-drawer="expanded"></div>
  <script>
${JS_APP}
  </script>
</body>
</html>
`;
fs.writeFileSync(path.join(ROOT, 'index.html'), indexHtml);

// 2. Standalone workbench.html (idempotent — strips any previous bundled deps)
const wbSrc = read('workbench.html');
const wbMarker = '/* === workbench === */';
const wbBody = wbSrc.includes(wbMarker)
  ? wbSrc.split(wbMarker)[1].replace(/<\/script>[\s\S]*$/, '').trim()
  : (wbSrc.match(/<script>\s*([\s\S]*?)\s*<\/script>\s*<\/body>/)?.[1] || '').trim();
if (!wbBody) throw new Error('Could not find inline workbench script');
const wbHtml = `<!DOCTYPE html>
<html lang="fr" data-theme="solarized-dark" data-density="desktop" data-motion="expressive">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>vstrem — Atomic Design Workbench &amp; Sticker Sheets</title>
  <style>
${CSS_ALL}
  </style>
</head>
<body>
  <div id="vstrem-workbench" class="vs-workbench"></div>
  <script>
${JS_WB_DEPS}

${wbMarker}
${wbBody}
  </script>
</body>
</html>
`;
fs.writeFileSync(path.join(ROOT, 'workbench.html'), wbHtml);

// 3. Standalone sticker sheets (components/{atoms,molecules,organisms}.html)
for (const name of ['atoms', 'molecules', 'organisms']) {
  const filePath = path.join(ROOT, 'components', `${name}.html`);
  const src = fs.readFileSync(filePath, 'utf8');
  const bodyMatch = src.match(/<body[\s\S]*?<\/body>/);
  const titleMatch = src.match(/<title>[\s\S]*?<\/title>/);
  if (!bodyMatch) continue;
  const standalone = `<!-- Canonical Atomic Design Sticker Sheet: ${name.toUpperCase()} (Standalone Flatpak-safe) -->
<!DOCTYPE html>
<html lang="fr" data-theme="solarized-dark" data-density="vr-comfort">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  ${titleMatch ? titleMatch[0] : `<title>vstrem — ${name}</title>`}
  <style>
${CSS_ALL}
  </style>
</head>
${bodyMatch[0]}
</html>
`;
  fs.writeFileSync(filePath, standalone);
}

console.log('Bundled standalone HTML files: index.html, workbench.html, components/{atoms,molecules,organisms}.html');
