// Atomic Design Layer 1 — ATOMS (Pure HTML string builders)
(function () {
const { renderIcon } = globalThis.VS;

function vsButton({ label, icon, variant = 'default', full = false, active = false, action = '', ariaLabel = '' }) {
  const cls = [
    'vs-btn',
    'vs-interactive',
    variant === 'primary' ? 'vs-btn--primary' : '',
    variant === 'warning' ? 'vs-btn--warning' : '',
    variant === 'success' ? 'vs-btn--success' : '',
    full ? 'vs-btn--full' : ''
  ].filter(Boolean).join(' ');
  const aria = ariaLabel ? ` aria-label="${escapeAttr(ariaLabel)}"` : '';
  const pressed = active ? ' aria-pressed="true"' : '';
  return `<button type="button" class="${cls}" ${action}${aria}${pressed}>
    ${icon ? renderIcon(icon, 18) : ''}
    <span>${escapeHtml(label)}</span>
  </button>`;
}

function vsIconButton({ icon, ariaLabel, active = false, action = '', title = '' }) {
  const pressed = active ? ' aria-pressed="true"' : '';
  const ttl = title || ariaLabel;
  return `<button type="button" class="vs-icon-btn vs-interactive" aria-label="${escapeAttr(ariaLabel)}" title="${escapeAttr(ttl)}"${pressed} ${action}>
    ${renderIcon(icon, 20)}
  </button>`;
}

function vsSwitchVisual(checked) {
  return `<span class="vs-switch" aria-checked="${checked ? 'true' : 'false'}" aria-hidden="true">
    <span class="vs-switch__thumb">${renderIcon(checked ? 'check' : 'minus', 14)}</span>
  </span>`;
}

function vsBadge({ text, live = false, swatchHex = '' }) {
  return `<span class="vs-badge vs-mono-sm">
    ${live ? '<span class="vs-dot vs-dot--live" aria-hidden="true"></span>' : ''}
    ${swatchHex ? `<span class="vs-swatch" style="background:${escapeAttr(swatchHex)}" aria-hidden="true"></span>` : ''}
    <span>${escapeHtml(text)}</span>
  </span>`;
}

function escapeHtml(str) {
  return String(str)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;');
}

function escapeAttr(str) {
  return escapeHtml(str).replaceAll("'", '&#39;');
}

globalThis.VS.atoms = { vsButton, vsIconButton, vsSwitchVisual, vsBadge, escapeHtml, escapeAttr };
})();
