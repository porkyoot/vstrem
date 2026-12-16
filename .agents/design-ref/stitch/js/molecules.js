// Atomic Design Layer 2 — MOLECULES (Composed solely from Atoms & Tokens)
(function () {
const { renderIcon } = globalThis.VS;
const { vsIconButton, vsSwitchVisual, vsBadge, escapeHtml, escapeAttr } = globalThis.VS.atoms;

function vsSwitchRow({ label, subtitle = '', swatchHex = '', checked, action }) {
  return `<button type="button" role="switch" aria-checked="${checked ? 'true' : 'false'}" class="vs-switch-row vs-interactive" ${action}>
    <span class="vs-switch-row__copy">
      <span class="vs-label">${escapeHtml(label)}</span>
      ${subtitle ? `<span class="vs-subtext">${swatchHex ? `<span class="vs-swatch" style="background:${escapeAttr(swatchHex)};vertical-align:middle;margin-right:6px;"></span>` : ''}${escapeHtml(subtitle)}</span>` : ''}
    </span>
    ${vsSwitchVisual(checked)}
  </button>`;
}

function vsStepperSlider({ id, label, value, min = 0, max = 100, step = 5, unit = '%', tone = 'primary', stateKey, mapKey = '' }) {
  const pct = Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100));
  const fillTone = tone === 'secondary' ? 'vs-slider-track__fill--secondary' : tone === 'warning' ? 'vs-slider-track__fill--warning' : '';
  const dataAttrs = mapKey
    ? `data-slider-map="${escapeAttr(mapKey)}"`
    : `data-slider-key="${escapeAttr(stateKey)}"`;
  const stepAttr = mapKey ? `data-step-map="${escapeAttr(mapKey)}"` : `data-step-key="${escapeAttr(stateKey)}"`;

  return `<div class="vs-slider-field">
    <div class="vs-slider-field__head">
      <span class="vs-label" id="lbl-${escapeAttr(id)}">${escapeHtml(label)}</span>
      <span class="vs-mono">${escapeHtml(`${value}${unit}`)}</span>
    </div>
    <div class="vs-stepper-slider">
      ${vsIconButton({
        icon: 'minus',
        ariaLabel: `${label} -${step}${unit}`,
        action: `${stepAttr} data-min="${min}" data-max="${max}" data-delta="${-step}"`
      })}
      <div role="slider" tabindex="0" aria-labelledby="lbl-${escapeAttr(id)}"
           aria-valuemin="${min}" aria-valuemax="${max}" aria-valuenow="${value}"
           class="vs-slider-track vs-interactive"
           ${dataAttrs} data-min="${min}" data-max="${max}" data-step="${step}">
        <div class="vs-slider-track__fill ${fillTone}" style="width:${pct.toFixed(1)}%"></div>
        <div class="vs-slider-track__Indicator"></div>
      </div>
      ${vsIconButton({
        icon: 'plus',
        ariaLabel: `${label} +${step}${unit}`,
        action: `${stepAttr} data-min="${min}" data-max="${max}" data-delta="${step}"`
      })}
    </div>
  </div>`;
}

function vsThresholdBar({ label, liveVal, targetVal }) {
  const livePct = Math.round(liveVal * 100);
  const targetPct = Math.round(targetVal * 100);
  return `<div class="vs-slider-field">
    <div class="vs-slider-field__head">
      <span class="vs-label">${escapeHtml(label)}</span>
      <span class="vs-mono-sm">${liveVal.toFixed(2)} / ${targetVal.toFixed(2)}</span>
    </div>
    <div class="vs-threshold-bar" role="meter" aria-label="${escapeAttr(label)}" aria-valuemin="0" aria-valuemax="1" aria-valuenow="${liveVal}">
      <div class="vs-threshold-bar__live" style="width:${livePct}%"></div>
      <div class="vs-threshold-bar__marker" style="left:${targetPct}%"></div>
    </div>
  </div>`;
}

function vsChoiceGroup({ items, role = 'tablist', equal = false, ariaLabel = '' }) {
  const cls = equal ? 'vs-choice-group--equal' : 'vs-choice-group';
  const itemRole = role === 'tablist' ? 'tab' : role === 'radiogroup' ? 'radio' : 'button';
  const stateAttr = role === 'tablist' ? 'aria-selected' : role === 'radiogroup' ? 'aria-checked' : 'aria-pressed';

  return `<div class="${cls}" role="${role}" ${ariaLabel ? `aria-label="${escapeAttr(ariaLabel)}"` : ''}>
    ${items.map((it) => `<button type="button" role="${itemRole}" ${stateAttr}="${it.active ? 'true' : 'false'}"
      class="vs-choice-btn vs-interactive ${it.warn ? 'vs-choice-btn--warn' : ''}" ${it.action}>
      ${it.active ? renderIcon('check', 15) : it.icon ? renderIcon(it.icon, 16) : ''}
      <span>${escapeHtml(it.label)}</span>
    </button>`).join('')}
  </div>`;
}

function vsMetricGrid(tiles) {
  return `<div class="vs-metric-grid">
    ${tiles.map((t) => `<div class="vs-metric-tile">
      <span class="vs-subtext">${escapeHtml(t.label)}</span>
      <span class="vs-mono">${escapeHtml(t.value)}</span>
    </div>`).join('')}
  </div>`;
}

function vsCheckCard({ title, badgeText = '', icon = '', thumbHtml = '', active = false, action = '' }) {
  return `<button type="button" class="vs-check-card vs-interactive" aria-pressed="${active ? 'true' : 'false'}" ${action}>
    ${thumbHtml}
    <div class="vs-check-card__top">
      ${icon ? renderIcon(icon, 20) : ''}
      ${badgeText ? vsBadge({ text: badgeText }) : '<span></span>'}
      ${active ? renderIcon('check', 18) : ''}
    </div>
    <span class="vs-label">${escapeHtml(title)}</span>
  </button>`;
}

function vsPolarPad({ id, label, readout, xPct, yPct, variant = 'radar', large = false }) {
  const cls = [
    'vs-polar-disc',
    'vs-interactive',
    large ? 'vs-polar-disc--lg' : '',
    variant === 'cielab' ? 'vs-polar-disc--cielab' : ''
  ].filter(Boolean).join(' ');

  const gridSvg = variant === 'cielab'
    ? ''
    : `<svg viewBox="0 0 100 100" width="100%" height="100%" aria-hidden="true">
        <circle cx="50" cy="50" r="34" fill="none" stroke="var(--vs-sys-color-outline)" stroke-width="1" stroke-dasharray="3 3"/>
        <line x1="50" y1="8" x2="50" y2="92" stroke="var(--vs-sys-color-outline-variant)" stroke-width="1"/>
        <line x1="8" y1="50" x2="92" y2="50" stroke="var(--vs-sys-color-outline-variant)" stroke-width="1"/>
        <line x1="50" y1="50" x2="${xPct}" y2="${yPct}" stroke="var(--vs-sys-color-primary)" stroke-width="2.5" stroke-linecap="round"/>
        <circle cx="50" cy="50" r="4" fill="var(--vs-sys-color-on-surface)"/>
      </svg>`;

  return `<div class="vs-pad-box">
    <span class="vs-label">${escapeHtml(label)}</span>
    <div id="${escapeAttr(id)}" role="slider" tabindex="0" aria-label="${escapeAttr(label)}" aria-valuemin="0" aria-valuemax="360" aria-valuenow="135" class="${cls}" data-polar-pad="${escapeAttr(id)}">
      ${gridSvg}
      <div class="vs-polar-handle" style="left:${xPct}%;top:${yPct}%"></div>
    </div>
    <span class="vs-mono-sm">${escapeHtml(readout)}</span>
  </div>`;
}

globalThis.VS.molecules = { vsSwitchRow, vsStepperSlider, vsThresholdBar, vsChoiceGroup, vsMetricGrid, vsCheckCard, vsPolarPad };
})();
