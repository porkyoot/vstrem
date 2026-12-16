// Imperative Shell / Entry Controller for the vstrem Atomic Design Stitch App.
(function () {
const { assertKeySymmetry, createTranslator } = globalThis.VS.i18n;
const { createInitialState, reduce, stabilizeVrPointer } = globalThis.VS.state;
const { vsNavRail, vsStageTopBar, vsStageViewport, vsCameraOrbiter, vsLogConsole } = globalThis.VS.organisms;
const {
  renderDirectInspector,
  renderAvatarInspector,
  renderVisageInspector,
  renderAmbianceInspector,
  renderPropsInspector,
  renderSystemeInspector
} = globalThis.VS.pages;

assertKeySymmetry();

let state = applyQueryOverrides(createInitialState());
let dragCtx = null;

function applyQueryOverrides(initial) {
  const params = new URLSearchParams(window.location.search);
  let next = { ...initial };
  if (params.get('nav')) next.activeNav = params.get('nav');
  if (params.get('tab') && next.subTabs[next.activeNav] !== undefined) {
    next.subTabs = { ...next.subTabs, [next.activeNav]: params.get('tab') };
  }
  if (params.get('density')) next.density = params.get('density');
  if (params.get('theme')) next.theme = params.get('theme');
  if (params.get('locale')) next.locale = params.get('locale');
  if (params.get('drawer') === 'collapsed') next.drawerCollapsed = true;
  return next;
}

function dispatch(action) {
  state = reduce(state, action);
  renderApp();
}

function renderInspector(t) {
  switch (state.activeNav) {
    case 'avatar': return renderAvatarInspector(state, t);
    case 'visage': return renderVisageInspector(state, t);
    case 'ambiance': return renderAmbianceInspector(state, t);
    case 'props': return renderPropsInspector(state, t);
    case 'systeme': return renderSystemeInspector(state, t);
    case 'direct':
    default:
      return renderDirectInspector(state, t);
  }
}

function syncRootAttributes() {
  const docEl = document.documentElement;
  docEl.lang = state.locale === 'en-US' ? 'en' : 'fr';
  docEl.dataset.theme = state.theme;
  docEl.dataset.density = state.density;
  docEl.dataset.motion = state.reducedMotion ? 'reduced' : 'expressive';
}

function renderApp() {
  syncRootAttributes();
  const root = document.getElementById('vstrem-app');
  if (!root) return;

  const t = createTranslator(state.locale);
  const is2d = state.activeNav === 'systeme';
  root.dataset.drawer = state.drawerCollapsed ? 'collapsed' : 'expanded';

  const inspectorScroll = root.querySelector('.vs-inspector__body')?.scrollTop ?? 0;

  root.innerHTML = [
    vsNavRail(state, t),
    `<section class="vs-inspector" aria-label="Contextual Inspector" ${state.drawerCollapsed ? 'hidden' : ''}>
      ${renderInspector(t)}
    </section>`,
    `<main class="vs-stage-pane ${is2d ? 'vs-stage-pane--2d' : ''}" aria-label="Primary Stage">
      ${vsStageTopBar(state, t)}
      ${is2d ? vsLogConsole(state, t) : vsStageViewport(state)}
      ${is2d ? '' : vsCameraOrbiter(state, t)}
    </main>`
  ].join('');

  const nextBody = root.querySelector('.vs-inspector__body');
  if (nextBody && inspectorScroll > 0) nextBody.scrollTop = inspectorScroll;
}

function bindEvents() {
  const root = document.getElementById('vstrem-app');
  if (!root) return;

  root.addEventListener('click', (ev) => {
    const btn = ev.target.closest('button, [role="slider"]');
    if (!btn) return;

    if (btn.dataset.nav) return dispatch({ type: 'SET_NAV', nav: btn.dataset.nav });
    if (btn.dataset.subtab) return dispatch({ type: 'SET_SUBTAB', nav: btn.dataset.subtabNav, tab: btn.dataset.subtab });
    if (btn.dataset.action === 'toggle-drawer') return dispatch({ type: 'TOGGLE_DRAWER' });
    if (btn.dataset.action === 'toggle-vr') return dispatch({ type: 'TOGGLE_VR' });
    if (btn.dataset.action === 'recenter-camera') return dispatch({ type: 'RECENTER_CAMERA' });
    if (btn.dataset.action === 'stop-fx') return dispatch({ type: 'STOP_ALL_FX' });
    if (btn.dataset.action === 'clear-logs') return dispatch({ type: 'CLEAR_LOGS' });
    if (btn.dataset.resetSection) return dispatch({ type: 'RESET_SECTION', section: btn.dataset.resetSection });

    if (btn.dataset.setDensity) return dispatch({ type: 'SET_DENSITY', density: btn.dataset.setDensity });
    if (btn.dataset.setTheme) return dispatch({ type: 'SET_THEME', theme: btn.dataset.setTheme });
    if (btn.dataset.setLocale) return dispatch({ type: 'SET_LOCALE', locale: btn.dataset.setLocale });
    if (btn.dataset.toggleBool) return dispatch({ type: 'TOGGLE_BOOL', key: btn.dataset.toggleBool });
    if (btn.dataset.camPreset) return dispatch({ type: 'SET_CAMERA_PRESET', preset: btn.dataset.camPreset });
    if (btn.dataset.aspectRatio) return dispatch({ type: 'SET_VALUE', key: 'aspectRatio', value: btn.dataset.aspectRatio });
    if (btn.dataset.lightPreset) return dispatch({ type: 'SET_LIGHT_PRESET', preset: btn.dataset.lightPreset });
    if (btn.dataset.toggleMesh) return dispatch({ type: 'TOGGLE_MESH_ZONE', zone: btn.dataset.toggleMesh });

    if (btn.dataset.toggleList) {
      return dispatch({ type: 'TOGGLE_LIST_ITEM', key: btn.dataset.toggleList, item: btn.dataset.listItem });
    }
    if (btn.dataset.setKey) {
      return dispatch({ type: 'SET_VALUE', key: btn.dataset.setKey, value: btn.dataset.setVal });
    }
    if (btn.dataset.stepKey) {
      return dispatch({
        type: 'STEP_VALUE',
        key: btn.dataset.stepKey,
        min: Number(btn.dataset.min),
        max: Number(btn.dataset.max),
        delta: Number(btn.dataset.delta)
      });
    }
    if (btn.dataset.stepMap) {
      const mapKey = btn.dataset.stepMap;
      const cur = state[mapKey][state.gizmoAxis];
      const next = Math.max(Number(btn.dataset.min), Math.min(Number(btn.dataset.max), cur + Number(btn.dataset.delta)));
      return dispatch({ type: 'SET_GIZMO_AXIS_VAL', mapKey, value: next });
    }
    if (btn.dataset.sliderKey || btn.dataset.sliderMap) {
      updateSliderFromEvent(btn, ev.clientX);
    }
  });

  root.addEventListener('pointerdown', (ev) => {
    const pad = ev.target.closest('[data-polar-pad]');
    if (pad) {
      dragCtx = { kind: 'pad', id: pad.dataset.polarPad, rect: pad.getBoundingClientRect(), prev: null };
      updatePolarFromPointer(ev.clientX, ev.clientY);
      return;
    }
    const stage = ev.target.closest('[data-stage-orbit]');
    if (stage) {
      dragCtx = { kind: 'orbit', startX: ev.clientX, baseYaw: state.orbitYaw, prev: null };
    }
  });

  window.addEventListener('pointermove', (ev) => {
    if (!dragCtx) return;
    if (dragCtx.kind === 'pad') updatePolarFromPointer(ev.clientX, ev.clientY);
    if (dragCtx.kind === 'orbit') {
      const hyst = state.density === 'vr-comfort' ? 8 : 0;
      const pt = stabilizeVrPointer(dragCtx.prev, { x: ev.clientX, y: ev.clientY }, hyst);
      dragCtx.prev = pt;
      const yaw = Math.max(-60, Math.min(60, Math.round(dragCtx.baseYaw + (pt.x - dragCtx.startX) * 0.25)));
      dispatch({ type: 'SET_VALUE', key: 'orbitYaw', value: yaw });
    }
  });

  window.addEventListener('pointerup', () => {
    dragCtx = null;
  });
}

function updateSliderFromEvent(trackEl, clientX) {
  const rect = trackEl.getBoundingClientRect();
  const min = Number(trackEl.dataset.min);
  const max = Number(trackEl.dataset.max);
  const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
  const val = Math.round(min + ratio * (max - min));
  if (trackEl.dataset.sliderMap) {
    dispatch({ type: 'SET_GIZMO_AXIS_VAL', mapKey: trackEl.dataset.sliderMap, value: val });
  } else {
    dispatch({ type: 'SET_VALUE', key: trackEl.dataset.sliderKey, value: val });
  }
}

function updatePolarFromPointer(clientX, clientY) {
  if (!dragCtx || dragCtx.kind !== 'pad') return;
  const hyst = state.density === 'vr-comfort' ? 8 : 0;
  const pt = stabilizeVrPointer(dragCtx.prev, { x: clientX, y: clientY }, hyst);
  dragCtx.prev = pt;

  const { rect, id } = dragCtx;
  const cx = rect.left + rect.width / 2;
  const cy = rect.top + rect.height / 2;
  const dx = pt.x - cx;
  const dy = pt.y - cy;
  const maxR = rect.width * 0.42;
  const dist = Math.min(maxR, Math.hypot(dx, dy));
  let deg = Math.round((Math.atan2(dx, -dy) * 180) / Math.PI);
  if (deg < 0) deg += 360;

  if (id === 'pad-wind') {
    const force = Math.round((dist / maxR) * 100);
    state = reduce(state, { type: 'SET_VALUE', key: 'windDeg', value: deg });
    dispatch({ type: 'SET_VALUE', key: 'windForce', value: force });
  } else if (id === 'pad-light-orbit') {
    dispatch({ type: 'SET_VALUE', key: 'lightOrbitDeg', value: deg });
  } else if (id === 'pad-cielab') {
    const xPct = Math.max(15, Math.min(85, Math.round(((pt.x - rect.left) / rect.width) * 100)));
    const yPct = Math.max(15, Math.min(85, Math.round(((pt.y - rect.top) / rect.height) * 100)));
    const wheel = ['#2aa198', '#268bd2', '#6c71c4', '#d33682', '#cb4b16', '#b58900', '#859900'];
    const hex = wheel[Math.floor((deg / 360) * wheel.length) % wheel.length];
    state = reduce(state, { type: 'SET_VALUE', key: 'chromaX', value: xPct });
    state = reduce(state, { type: 'SET_VALUE', key: 'chromaY', value: yPct });
    dispatch({ type: 'SET_VALUE', key: 'lightHex', value: hex });
  }
}

window.__VSTREM_APP__ = {
  getState: () => state,
  dispatch
};

renderApp();
bindEvents();
})();
