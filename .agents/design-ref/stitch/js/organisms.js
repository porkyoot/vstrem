// Atomic Design Layer 3 — ORGANISMS
// Left M3E NavRail, Sticky Inspector Header, Section Card, Clean VR Orbiters,
// Container-Query 3D Stage Viewport, and 2D Solarized Daemon Log Console.

(function () {
const { renderIcon, renderLiveAvatarSvg } = globalThis.VS;
const { vsIconButton, vsBadge, escapeHtml, escapeAttr } = globalThis.VS.atoms;
const { vsChoiceGroup } = globalThis.VS.molecules;

const NAV_ITEMS = [
  { id: 'direct', icon: 'live_tv', key: 'nav.direct' },
  { id: 'avatar', icon: 'avatar', key: 'nav.avatar' },
  { id: 'visage', icon: 'face', key: 'nav.visage' },
  { id: 'ambiance', icon: 'air', key: 'nav.ambiance' },
  { id: 'props', icon: 'sparkles', key: 'nav.props' },
  { id: 'systeme', icon: 'terminal', key: 'nav.systeme' }
];

const ASPECT_RATIOS = {
  '16:9': { w: 16, h: 9, res: '1920×1080' },
  '9:16': { w: 9, h: 16, res: '1080×1920' },
  '1:1': { w: 1, h: 1, res: '1080×1080' },
  '4:3': { w: 4, h: 3, res: '1440×1080' }
};

function vsNavRail(state, t) {
  const isVr = state.density === 'vr-comfort';
  return `<aside class="vs-nav-rail" aria-label="Studio Navigation">
    <div class="vs-rail-top">
      ${vsIconButton({
        icon: state.drawerCollapsed ? 'panel_open' : 'panel_close',
        ariaLabel: t(state.drawerCollapsed ? 'nav.expand' : 'nav.collapse'),
        active: state.drawerCollapsed,
        action: 'data-action="toggle-drawer"'
      })}
    </div>
    <nav class="vs-rail-nav" aria-label="Destinations">
      ${NAV_ITEMS.map((item) => {
        const active = state.activeNav === item.id;
        return `<button type="button" class="vs-rail-item vs-interactive"
          ${active ? 'aria-current="page"' : ''}
          data-nav="${item.id}">
          ${renderIcon(item.icon, 20)}
          <span>${escapeHtml(t(item.key))}</span>
        </button>`;
      }).join('')}
    </nav>
    <div class="vs-rail-bottom">
      <button type="button" class="vs-vr-pill vs-interactive"
        aria-pressed="${isVr ? 'true' : 'false'}"
        aria-label="${escapeAttr(t('nav.vr_aria'))}"
        data-action="toggle-vr">
        ${renderIcon('vr_headset', 19)}
        <span>${escapeHtml(t('nav.vr_mode'))}</span>
      </button>
    </div>
  </aside>`;
}

function vsInspectorHeader({ eyebrow, title, resetSection = '', subTabs = [], t }) {
  return `<header class="vs-inspector__header">
    <div class="vs-inspector__title-row">
      <div>
        <div class="vs-eyebrow">${escapeHtml(eyebrow)}</div>
        <h1 class="vs-h1">${escapeHtml(title)}</h1>
      </div>
      ${resetSection
        ? vsIconButton({
            icon: 'reset',
            ariaLabel: t('common.reset'),
            action: `data-reset-section="${escapeAttr(resetSection)}"`
          })
        : ''}
    </div>
    ${subTabs.length > 0 ? vsChoiceGroup({ items: subTabs, role: 'tablist', equal: true, ariaLabel: title }) : ''}
  </header>`;
}

function vsSectionCard({ title, meta = '', bodyHtml }) {
  return `<article class="vs-section-card">
    <div class="vs-section-card__head">
      <h2 class="vs-h2">${escapeHtml(title)}</h2>
      ${meta ? `<span class="vs-mono-sm" style="color:var(--vs-sys-color-on-surface-variant)">${escapeHtml(meta)}</span>` : ''}
    </div>
    ${bodyHtml}
  </article>`;
}

function vsStageTopBar(state, t) {
  const ratio = ASPECT_RATIOS[state.aspectRatio] || ASPECT_RATIOS['16:9'];
  const is2d = state.activeNav === 'systeme';
  const showAmbianceVector = state.activeNav === 'ambiance';

  return `<div class="vs-stage-top-bar">
    <div class="vs-stage-top-left">
      ${!is2d
        ? `<button type="button" class="vs-orbiter-pill vs-interactive"
            aria-pressed="${state.showThirds ? 'true' : 'false'}"
            aria-label="${escapeAttr(t('orbiter.thirds'))}"
            data-toggle-bool="showThirds">
            ${renderIcon('grid_thirds', 18)}
            <span class="vs-mono-sm">${escapeHtml(`${state.aspectRatio} • ${ratio.res}`)}</span>
          </button>`
        : vsBadge({ text: 'IPC Unix • MCP stdio • 60.0 FPS', live: true })}
      ${showAmbianceVector
        ? vsBadge({
            text: `L*${state.lightL} • ${state.lightOrbitDeg}° | ${state.windEnabled ? `${state.windDeg}° • ${state.windForce}%` : '0%'}`,
            swatchHex: state.lightHex
          })
        : ''}
    </div>
    <button type="button" role="switch" aria-checked="${state.vcamActive ? 'true' : 'false'}"
      class="vs-orbiter-pill vs-interactive" data-toggle-bool="vcamActive">
      <span class="vs-dot ${state.vcamActive ? 'vs-dot--live' : ''}"></span>
      ${renderIcon('videocam', 18)}
      <span class="vs-mono-sm">${escapeHtml(t(state.vcamActive ? 'orbiter.vcam_on' : 'orbiter.vcam_off'))} • 60 Hz • 1.8 ms</span>
    </button>
  </div>`;
}

function vsStageViewport(state) {
  const ratio = ASPECT_RATIOS[state.aspectRatio] || ASPECT_RATIOS['16:9'];
  const thirds = state.showThirds
    ? `<div class="vs-thirds-grid" aria-hidden="true">${'<span></span>'.repeat(9)}</div>`
    : '';
  return `<div class="vs-stage-slot">
    <div id="export-stage-frame" class="vs-export-frame"
         style="--vs-aspect-w:${ratio.w};--vs-aspect-h:${ratio.h}"
         data-stage-orbit="true">
      ${thirds}
      ${renderLiveAvatarSvg(state)}
    </div>
  </div>`;
}

function vsCameraOrbiter(state, t) {
  const presets = [
    { id: 'wide', icon: 'avatar', key: 'orbiter.preset.wide' },
    { id: 'bust', icon: 'portrait', key: 'orbiter.preset.bust' },
    { id: 'closeup', icon: 'face', key: 'orbiter.preset.closeup' },
    { id: 'hands', icon: 'hand', key: 'orbiter.preset.hands' },
    { id: 'free', icon: 'orbit', key: 'orbiter.preset.free' }
  ];
  const ratios = ['16:9', '9:16', '1:1', '4:3'];

  return `<div class="vs-camera-orbiter" role="toolbar" aria-label="Camera & Framing Controls">
    <div class="vs-orbiter-group" role="radiogroup" aria-label="Camera Presets">
      ${presets.map((p) => {
        const active = state.cameraPreset === p.id;
        const lbl = t(p.key);
        return `<button type="button" role="radio"
          aria-checked="${active ? 'true' : 'false'}"
          aria-label="${escapeAttr(lbl)}"
          title="${escapeAttr(lbl)}"
          class="${active ? 'vs-choice-btn' : 'vs-icon-btn'} vs-interactive"
          data-cam-preset="${p.id}">
          ${renderIcon(p.icon, 18)}
          ${active ? `<span>${escapeHtml(lbl)}</span>` : ''}
        </button>`;
      }).join('')}
    </div>
    <div class="vs-orbiter-group" role="radiogroup" aria-label="Aspect Ratio">
      ${ratios.map((r) => `<button type="button" role="radio"
        aria-checked="${state.aspectRatio === r ? 'true' : 'false'}"
        class="vs-choice-btn vs-interactive vs-mono-sm"
        data-aspect-ratio="${r}">
        <span>${r}</span>
      </button>`).join('')}
    </div>
    <div class="vs-orbiter-group">
      <button type="button" class="vs-choice-btn vs-interactive vs-mono-sm"
        aria-pressed="${state.projection === 'ortho' ? 'true' : 'false'}"
        data-set-key="projection" data-set-val="${state.projection === 'persp' ? 'ortho' : 'persp'}">
        ${renderIcon('cube', 16)}
        <span>${escapeHtml(t(state.projection === 'persp' ? 'orbiter.persp' : 'orbiter.ortho'))}</span>
      </button>
      ${vsIconButton({ icon: 'minus', ariaLabel: t('orbiter.zoom_out'), action: 'data-step-key="fov" data-min="25" data-max="85" data-delta="5"' })}
      <span class="vs-badge vs-mono-sm" style="align-self:center">${state.fov}°</span>
      ${vsIconButton({ icon: 'plus', ariaLabel: t('orbiter.zoom_in'), action: 'data-step-key="fov" data-min="25" data-max="85" data-delta="-5"' })}
      ${vsIconButton({ icon: 'recenter', ariaLabel: t('orbiter.recenter'), action: 'data-action="recenter-camera"' })}
    </div>
  </div>`;
}

function vsLogConsole(state, t) {
  const visible = state.logs.filter((l) => state.logLevels.includes(l.lvl));
  return `<section class="vs-log-console" aria-label="Daemon Logs">
    <div class="vs-log-console__bar">
      <span class="vs-mono-sm">${renderIcon('terminal', 16)} ${escapeHtml(t('sys.console_title'))}</span>
      <button type="button" class="vs-choice-btn vs-interactive" data-action="clear-logs">
        ${renderIcon('trash', 15)}
        <span>${escapeHtml(t('sys.clear_logs'))}</span>
      </button>
    </div>
    <ul class="vs-log-console__lines" aria-live="polite">
      ${visible.map((l) => `<li>
        <span style="color:var(--vs-sys-color-on-surface-variant)">${escapeHtml(l.ts)}</span>
        <strong class="vs-log-lvl--${escapeAttr(l.lvl)}">[${escapeHtml(l.lvl)}]</strong>
        <span>${escapeHtml(l.msg)}</span>
      </li>`).join('')}
    </ul>
  </section>`;
}

globalThis.VS.organisms = { vsNavRail, vsInspectorHeader, vsSectionCard, vsStageTopBar, vsStageViewport, vsCameraOrbiter, vsLogConsole };
})();
