// Plane 4 (Code / Comportement) — Pure Deterministic UI State Reducer & VR Pointer Stabilizer.
// Mirrors vstrem-core functional purity + m3e.dimensions.toml pointer_hysteresis_dp = 8.0.

const INITIAL_LOGS = [
  { ts: '21:58:01.012', lvl: 'INFO', msg: 'pipewire: transparent DMA-BUF stream 1920x1080 @ 60Hz ready (zero-copy)' },
  { ts: '21:58:01.104', lvl: 'INFO', msg: 'vrm-loader: Aura v2.4 loaded (48 SpringBones, 52 blendshapes, MToon 1.0)' },
  { ts: '21:58:01.240', lvl: 'INFO', msg: 'ipc-mcp: listening on /run/user/1000/vstrem.sock + rmcp stdio bridge' },
  { ts: '21:58:01.518', lvl: 'DEBUG', msg: 'osc-vmc: receiving 240 msg/s on 127.0.0.1:39539 (Kalman 45%)' },
  { ts: '21:58:02.004', lvl: 'WARN', msg: 'osc-udp: +1.6 ms jitter spike absorbed by deterministic step buffer' },
  { ts: '21:58:02.310', lvl: 'TRACE', msg: 'wgpu-pass: frame #4812 submitted in 1.8 ms (CIELAB L*64 a*-32 b*-8)' }
];

function createInitialState() {
  return {
    activeNav: 'direct',
    subTabs: {
      avatar: 'models',
      visage: 'expr',
      ambiance: 'light',
      props: 'catalog'
    },
    drawerCollapsed: false,
    density: 'desktop',
    theme: 'solarized-dark',
    locale: 'fr-FR',
    reducedMotion: false,

    vcamActive: true,
    showThirds: true,
    aspectRatio: '16:9',
    cameraPreset: 'bust',
    projection: 'persp',
    fov: 45,
    orbitYaw: 12,
    orbitPitch: -6,

    activeModel: 'aura',
    turntableDeg: 24,
    oscEnabled: true,
    kalmanPct: 45,
    springChains: ['hair', 'locks'],
    stiffnessPct: 68,
    dragPct: 42,
    gravityPct: 25,
    boneSymmetry: true,
    bonePitchDeg: 12,
    boneYawDeg: -8,
    shaderEmission: 42,
    shaderRim: 68,
    shaderToonStep: 25,

    activeEmotion: 'joy',
    autoBlink: true,
    blinkRate: 14,
    lookAt: true,
    blendMode: 'add',
    transitionMs: 180,
    meshZones: { eyes: true, brows: true, mouth: true },

    screenColorSync: true,
    lightPreset: 'studio',
    lightHex: '#2aa198',
    lightL: 64,
    lightKey: 80,
    lightFill: 35,
    lightRim: 65,
    chromaX: 36,
    chromaY: 40,
    lightOrbitDeg: 45,

    windEnabled: true,
    windDeg: 135,
    windForce: 62,
    windTurbulence: 35,

    activeProps: ['headphones'],
    activeFx: 'confetti',
    gizmoMode: 'move',
    gizmoAxis: 'Y',
    gizmoPosCm: { X: 2, Y: 14, Z: -4 },
    gizmoRotDeg: { X: -6, Y: 0, Z: 12 },
    particleRate: 120,

    logLevels: ['INFO', 'DEBUG', 'WARN', 'ERROR'],
    logs: INITIAL_LOGS
  };
}

function stabilizeVrPointer(prevPt, rawPt, hysteresisPx = 8, alpha = 0.42) {
  if (!prevPt || hysteresisPx <= 0) return { x: rawPt.x, y: rawPt.y };
  const dist = Math.hypot(rawPt.x - prevPt.x, rawPt.y - prevPt.y);
  if (dist < hysteresisPx) return prevPt;
  return {
    x: prevPt.x + (rawPt.x - prevPt.x) * alpha,
    y: prevPt.y + (rawPt.y - prevPt.y) * alpha
  };
}

const PRESET_FOV = { wide: 62, bust: 45, closeup: 30, hands: 50, free: 45 };
const LIGHT_PRESETS = {
  studio: { lightHex: '#2aa198', lightL: 64, lightKey: 80, lightFill: 35, lightRim: 65 },
  cyber: { lightHex: '#268bd2', lightL: 58, lightKey: 72, lightFill: 25, lightRim: 90 },
  alert: { lightHex: '#b58900', lightL: 70, lightKey: 92, lightFill: 40, lightRim: 75 }
};

function reduce(state, action) {
  switch (action.type) {
    case 'SET_NAV':
      return { ...state, activeNav: action.nav };
    case 'SET_SUBTAB':
      return { ...state, subTabs: { ...state.subTabs, [action.nav]: action.tab } };
    case 'TOGGLE_DRAWER':
      return { ...state, drawerCollapsed: !state.drawerCollapsed };
    case 'SET_DENSITY':
      return { ...state, density: action.density };
    case 'TOGGLE_VR':
      return { ...state, density: state.density === 'vr-comfort' ? 'desktop' : 'vr-comfort' };
    case 'SET_THEME':
      return { ...state, theme: action.theme };
    case 'SET_LOCALE':
      return { ...state, locale: action.locale };
    case 'TOGGLE_BOOL':
      return { ...state, [action.key]: !state[action.key] };
    case 'SET_VALUE':
      return { ...state, [action.key]: action.value };
    case 'STEP_VALUE': {
      const next = Math.max(action.min, Math.min(action.max, state[action.key] + action.delta));
      return { ...state, [action.key]: next };
    }
    case 'SET_CAMERA_PRESET':
      return { ...state, cameraPreset: action.preset, fov: PRESET_FOV[action.preset] ?? state.fov };
    case 'RECENTER_CAMERA':
      return { ...state, cameraPreset: 'bust', fov: 45, orbitYaw: 0, orbitPitch: 0, turntableDeg: 0 };
    case 'TOGGLE_LIST_ITEM': {
      const list = state[action.key];
      const next = list.includes(action.item) ? list.filter((x) => x !== action.item) : [...list, action.item];
      return { ...state, [action.key]: next };
    }
    case 'TOGGLE_MESH_ZONE':
      return { ...state, meshZones: { ...state.meshZones, [action.zone]: !state.meshZones[action.zone] } };
    case 'SET_LIGHT_PRESET':
      return { ...state, lightPreset: action.preset, ...(LIGHT_PRESETS[action.preset] || {}) };
    case 'SET_GIZMO_AXIS_VAL':
      return {
        ...state,
        [action.mapKey]: { ...state[action.mapKey], [state.gizmoAxis]: action.value }
      };
    case 'STOP_ALL_FX':
      return { ...state, activeFx: 'none' };
    case 'CLEAR_LOGS':
      return { ...state, logs: [] };
    case 'RESET_SECTION':
      return resetSection(state, action.section);
    default:
      return state;
  }
}

function resetSection(state, section) {
  const fresh = createInitialState();
  if (section === 'ambiance') {
    return { ...state, lightPreset: 'studio', ...LIGHT_PRESETS.studio, windEnabled: true, windDeg: 135, windForce: 62, windTurbulence: 35 };
  }
  if (section === 'avatar') {
    return { ...state, turntableDeg: 0, kalmanPct: 45, stiffnessPct: 68, dragPct: 42, gravityPct: 25, bonePitchDeg: 0, boneYawDeg: 0 };
  }
  if (section === 'visage') {
    return { ...state, activeEmotion: 'neutral', autoBlink: true, blinkRate: 14, lookAt: true, transitionMs: 180 };
  }
  if (section === 'props') {
    return { ...state, activeFx: 'none', gizmoPosCm: fresh.gizmoPosCm, gizmoRotDeg: fresh.gizmoRotDeg, particleRate: 120 };
  }
  return state;
}

globalThis.VS = globalThis.VS || {};
globalThis.VS.state = { INITIAL_LOGS, createInitialState, stabilizeVrPointer, reduce };
