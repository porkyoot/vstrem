// Reactive, sanitized inline SVG VRM 3D Stage & Thumbnail Art Renderer.
// Replaces expired external lh3.googleusercontent.com/aida/* URLs and missing ../../images/*.

const MODEL_THEMES = {
  aura: { hair: '#2aa198', accent: '#268bd2', outfit: '#0d4452', ears: false, visor: false },
  kitsune: { hair: '#cb4b16', accent: '#b58900', outfit: '#073642', ears: true, visor: false },
  neko: { hair: '#6c71c4', accent: '#d33682', outfit: '#002b36', ears: true, visor: false },
  visor: { hair: '#268bd2', accent: '#859900', outfit: '#0e4d52', ears: false, visor: true }
};

const PRESET_TRANSFORMS = {
  wide: 'translate(0, 26) scale(0.82)',
  bust: 'translate(0, 8) scale(1.0)',
  closeup: 'translate(0, 62) scale(1.38)',
  hands: 'translate(0, -18) scale(1.08)',
  free: 'translate(0, 8) scale(1.0)'
};

globalThis.VS = globalThis.VS || {};
globalThis.VS.renderModelThumbSvg = function renderModelThumbSvg(modelId) {
  const m = MODEL_THEMES[modelId] || MODEL_THEMES.aura;
  const ears = m.ears
    ? `<polygon points="34,26 42,8 52,24" fill="${m.hair}"/><polygon points="86,26 78,8 68,24" fill="${m.hair}"/>`
    : '';
  const visor = m.visor
    ? `<rect x="41" y="40" width="38" height="11" rx="5.5" fill="${m.accent}" opacity="0.88"/>`
    : `<circle cx="50" cy="45" r="3" fill="#002b36"/><circle cx="70" cy="45" r="3" fill="#002b36"/>`;
  return `<svg viewBox="0 0 120 84" class="vs-thumb-svg" aria-hidden="true">
    <rect width="120" height="84" rx="12" fill="var(--vs-sys-color-surface-low)"/>
    ${ears}
    <path d="M32 52c0-20 12-34 28-34s28 14 28 34v22H32V52z" fill="${m.hair}" opacity="0.35"/>
    <path d="M36 84c4-14 13-21 24-21s20 7 24 21H36z" fill="${m.outfit}" stroke="${m.accent}" stroke-width="1.5"/>
    <ellipse cx="60" cy="45" rx="19" ry="20" fill="#eee8d5"/>
    <path d="M39 40c2-14 11-22 21-22s19 8 21 22c-7-5-14-7-21-7s-14 2-21 7z" fill="${m.hair}"/>
    ${visor}
    <path d="M55 54q5 4 10 0" fill="none" stroke="#002b36" stroke-width="2" stroke-linecap="round"/>
  </svg>`;
}

globalThis.VS.renderLiveAvatarSvg = function renderLiveAvatarSvg(state) {
  const m = MODEL_THEMES[state.activeModel] || MODEL_THEMES.aura;
  const baseTf = PRESET_TRANSFORMS[state.cameraPreset] || PRESET_TRANSFORMS.bust;
  const zoomScale = (45 / Math.max(25, Math.min(85, state.fov))).toFixed(2);
  const yawShift = Math.round((state.orbitYaw || 0) * 0.55);
  const windSway = state.windEnabled ? Math.round(Math.sin((state.windDeg * Math.PI) / 180) * (state.windForce * 0.22)) : 0;
  const keyOpacity = ((state.lightKey || 80) / 100 * 0.55).toFixed(2);
  const rimOpacity = ((state.lightRim || 65) / 100 * 0.85).toFixed(2);

  const eyesSvg = buildEyesSvg(state.activeEmotion, m);
  const mouthSvg = buildMouthSvg(state.activeEmotion);
  const propsSvg = buildPropsSvg(state.activeProps);
  const fxSvg = buildStageFxSvg(state.activeFx);
  const debugSvg = buildContextualDebugOverlay(state, windSway);

  return `<svg viewBox="0 0 640 360" class="vs-stage-svg" role="img" aria-label="VRM 3D Stage">
    <defs>
      <radialGradient id="vsKeyGlow" cx="68%" cy="24%" r="65%">
        <stop offset="0%" stop-color="${state.lightHex || '#2aa198'}" stop-opacity="${keyOpacity}"/>
        <stop offset="100%" stop-color="#00212b" stop-opacity="0"/>
      </radialGradient>
    </defs>
    <rect width="640" height="360" fill="url(#vsKeyGlow)"/>
    <g transform="translate(${320 + yawShift}, 188) scale(${zoomScale})">
      <g transform="${baseTf}">
        ${m.ears ? `<polygon points="-56,-112 -38,-154 -16,-116" fill="${m.hair}"/><polygon points="56,-112 38,-154 16,-116" fill="${m.hair}"/>` : ''}
        <!-- Back Hair with SpringBone Wind Sway -->
        <path d="M-64,-78 C-74,10 ${-78 + windSway},72 ${-54 + windSway},118 L${54 + windSway},118 C${78 + windSway},72 74,10 64,-78 Z" fill="${m.hair}" opacity="0.45"/>
        <!-- Torso & Shoulders -->
        <path d="M-92,165 C-78,86 -46,56 0,56 C46,56 78,86 92,165 Z" fill="${m.outfit}" stroke="${state.lightHex || m.accent}" stroke-width="2.5" stroke-opacity="${rimOpacity}"/>
        <path d="M-24,58 L0,94 L24,58" fill="none" stroke="${m.accent}" stroke-width="3"/>
        <!-- Neck & Head -->
        <rect x="-13" y="34" width="26" height="28" rx="10" fill="#e6dec8"/>
        <ellipse cx="0" cy="-24" rx="52" ry="58" fill="#eee8d5" stroke="${state.lightHex || '#2aa198'}" stroke-width="2" stroke-opacity="${rimOpacity}"/>
        <!-- Bangs & Side Locks -->
        <path d="M-54,-38 C-48,-82 -24,-96 0,-96 C24,-96 48,-82 54,-38 C36,-54 18,-60 0,-60 C-18,-60 -36,-54 -54,-38 Z" fill="${m.hair}"/>
        <path d="M-53,-36 C-58,4 ${-54 + windSway * 0.6},42 ${-40 + windSway * 0.8},68 L${-28 + windSway * 0.6},62 C-38,34 -40,-2 -38,-34 Z" fill="${m.hair}"/>
        <path d="M53,-36 C58,4 ${54 + windSway * 0.6},42 ${40 + windSway * 0.8},68 L${28 + windSway * 0.6},62 C38,34 40,-2 38,-34 Z" fill="${m.hair}"/>
        ${eyesSvg}
        ${mouthSvg}
        ${propsSvg}
      </g>
    </g>
    ${fxSvg}
    ${debugSvg}
  </svg>`;
}

function buildEyesSvg(emotion, m) {
  if (m.visor) {
    return `<rect x="-38" y="-34" width="76" height="20" rx="10" fill="${m.accent}" opacity="0.9"/>`;
  }
  const winkR = emotion === 'wink_r' || emotion === 'wink';
  const winkL = emotion === 'wink_l';
  const left = winkL
    ? `<path d="M-29,-24 Q-20,-18 -11,-24" fill="none" stroke="#002b36" stroke-width="3.2" stroke-linecap="round"/>`
    : `<ellipse cx="-20" cy="-24" rx="7.5" ry="${emotion === 'surprise' ? 9.5 : 7.5}" fill="#002b36"/><circle cx="-17.5" cy="-26.5" r="2.4" fill="#eee8d5"/>`;
  const right = winkR
    ? `<path d="M11,-24 Q20,-18 29,-24" fill="none" stroke="#002b36" stroke-width="3.2" stroke-linecap="round"/>`
    : `<ellipse cx="20" cy="-24" rx="7.5" ry="${emotion === 'surprise' ? 9.5 : 7.5}" fill="#002b36"/><circle cx="22.5" cy="-26.5" r="2.4" fill="#eee8d5"/>`;
  return left + right;
}

function buildMouthSvg(emotion) {
  if (emotion === 'surprise') {
    return `<ellipse cx="0" cy="8" rx="6.5" ry="8" fill="#073642"/>`;
  }
  if (emotion === 'neutral') {
    return `<line x1="-8" y1="8" x2="8" y2="8" stroke="#002b36" stroke-width="2.8" stroke-linecap="round"/>`;
  }
  return `<path d="M-13,5 Q0,18 13,5" fill="none" stroke="#002b36" stroke-width="3.2" stroke-linecap="round"/>`;
}

function buildPropsSvg(props) {
  let out = '';
  if (props.includes('headphones')) {
    out += `<path d="M-56,-26 A56,56 0 0 1 56,-26" fill="none" stroke="#2aa198" stroke-width="7"/><rect x="-64" y="-36" width="13" height="28" rx="6" fill="#073642" stroke="#2aa198" stroke-width="2.5"/><rect x="51" y="-36" width="13" height="28" rx="6" fill="#073642" stroke="#2aa198" stroke-width="2.5"/>`;
  }
  if (props.includes('glasses')) {
    out += `<rect x="-36" y="-33" width="28" height="17" rx="4" fill="#00212b" fill-opacity="0.55" stroke="#eee8d5" stroke-width="2.5"/><rect x="8" y="-33" width="28" height="17" rx="4" fill="#00212b" fill-opacity="0.55" stroke="#eee8d5" stroke-width="2.5"/><line x1="-8" y1="-25" x2="8" y2="-25" stroke="#eee8d5" stroke-width="2.5"/>`;
  }
  if (props.includes('coffee')) {
    out += `<g transform="translate(-74, 92)"><rect x="0" y="0" width="26" height="30" rx="5" fill="#eee8d5" stroke="#2aa198" stroke-width="2"/><path d="M26,7 h6 a5,5 0 0 1 0,14 h-6" fill="none" stroke="#eee8d5" stroke-width="2.5"/></g>`;
  }
  if (props.includes('mic')) {
    out += `<g transform="translate(56, 76)"><rect x="-7" y="0" width="14" height="24" rx="7" fill="#073642" stroke="#268bd2" stroke-width="2.5"/><line x1="0" y1="24" x2="0" y2="66" stroke="#93a1a1" stroke-width="4"/></g>`;
  }
  return out;
}

function buildStageFxSvg(activeFx) {
  if (!activeFx || activeFx === 'none') return '';
  if (activeFx === 'confetti') {
    return `<g opacity="0.92">
      <rect x="92" y="48" width="12" height="6" rx="2" fill="#2aa198" transform="rotate(24 92 48)"/>
      <rect x="188" y="84" width="12" height="6" rx="2" fill="#b58900" transform="rotate(-18 188 84)"/>
      <circle cx="470" cy="64" r="5" fill="#268bd2"/><rect x="524" y="124" width="13" height="6" rx="2" fill="#859900" transform="rotate(35 524 124)"/>
      <circle cx="144" cy="210" r="4.5" fill="#eee8d5"/><rect x="488" y="236" width="12" height="6" rx="2" fill="#2aa198" transform="rotate(-28 488 236)"/>
    </g>`;
  }
  return `<g fill="#b58900" opacity="0.92">
    <circle cx="136" cy="96" r="4"/><circle cx="502" cy="88" r="5"/><circle cx="468" cy="196" r="3.5"/><circle cx="168" cy="228" r="4.5"/>
  </g>`;
}

function buildContextualDebugOverlay(state, windSway) {
  const nav = state.activeNav;
  const tab = state.subTabs[nav];
  if (nav === 'avatar' && tab === 'osc') {
    return `<g stroke="#2aa198" stroke-width="2.5" fill="#073642">
      <line x1="320" y1="150" x2="320" y2="320"/><line x1="252" y1="238" x2="388" y2="238"/>
      <line x1="252" y1="238" x2="224" y2="324" stroke="#268bd2"/><line x1="388" y1="238" x2="416" y2="324" stroke="#268bd2"/>
      <circle cx="320" cy="150" r="6"/><circle cx="320" cy="238" r="6"/><circle cx="252" cy="238" r="6"/><circle cx="388" cy="238" r="6"/>
    </g>`;
  }
  if (nav === 'avatar' && tab === 'physics') {
    return `<g stroke="#2aa198" stroke-width="2" stroke-dasharray="4 4" fill="#002b36">
      <path d="M272,162 Q${264 + windSway},214 ${274 + windSway},264" fill="none"/>
      <path d="M368,162 Q${376 + windSway},214 ${366 + windSway},264" fill="none" stroke="#268bd2"/>
      <circle cx="272" cy="162" r="4.5"/><circle cx="${274 + windSway}" cy="264" r="4.5"/>
      <circle cx="368" cy="162" r="4.5" stroke="#268bd2"/><circle cx="${366 + windSway}" cy="264" r="4.5" stroke="#268bd2"/>
    </g>`;
  }
  if (nav === 'avatar' && tab === 'studio') {
    return `<g fill="none" stroke-width="2">
      <line x1="320" y1="40" x2="320" y2="330" stroke="#586e75" stroke-dasharray="5 5"/>
      <circle cx="256" cy="244" r="26" stroke="#2aa198"/><ellipse cx="256" cy="244" rx="26" ry="10" stroke="#268bd2"/>
      <circle cx="384" cy="244" r="26" stroke="#2aa198" stroke-dasharray="4 3"/>
    </g>`;
  }
  if (nav === 'visage' && tab === 'mesh') {
    return `<g fill="none" stroke="#2aa198" stroke-width="1.3" opacity="0.82" transform="translate(320, 168)">
      <polygon points="0,-64 -46,-30 -38,34 0,62 38,34 46,-30"/>
      <line x1="0" y1="-64" x2="0" y2="62" stroke-dasharray="3 3"/>
      <line x1="-46" y1="-30" x2="46" y2="-30"/><line x1="-38" y1="34" x2="38" y2="34"/>
    </g>`;
  }
  if (nav === 'props' && tab === 'gizmo') {
    return `<g transform="translate(376, 134)" stroke-width="2.8" stroke-linecap="round">
      <circle cx="0" cy="0" r="36" fill="none" stroke="#586e75" stroke-width="1.5" stroke-dasharray="4 4"/>
      <line x1="0" y1="0" x2="0" y2="-48" stroke="#2aa198"/><line x1="0" y1="0" x2="48" y2="0" stroke="#b58900"/><line x1="0" y1="0" x2="-34" y2="28" stroke="#268bd2"/>
      <circle cx="0" cy="0" r="4.5" fill="#eee8d5"/>
    </g>`;
  }
  return '';
}
