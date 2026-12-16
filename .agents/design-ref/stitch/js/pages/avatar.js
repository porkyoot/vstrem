// Page 2 — Avatar & Tracking (Consolidates 4 screens: Modèles, OSC & Rig, SpringBones, Os 3D & Shader)
(function () {
const { renderModelThumbSvg } = globalThis.VS;
const { vsButton, vsBadge } = globalThis.VS.atoms;
const { vsSwitchRow, vsStepperSlider, vsMetricGrid, vsCheckCard } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

const MODELS = [
  { id: 'aura', name: 'Aura v2.4', spec: 'VRM 1.0' },
  { id: 'kitsune', name: 'Kitsune', spec: 'VRM 1.0' },
  { id: 'neko', name: 'Cyber Neko', spec: 'VRM 0.x' },
  { id: 'visor', name: 'Visor Tech', spec: 'VRM 1.0' }
];

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderAvatarInspector = function renderAvatarInspector(state, t) {
  const tab = state.subTabs.avatar || 'models';
  const header = vsInspectorHeader({
    eyebrow: t('avatar.eyebrow'),
    title: t('avatar.title'),
    resetSection: 'avatar',
    t,
    subTabs: [
      { label: t('avatar.tab.models'), active: tab === 'models', action: 'data-subtab="models" data-subtab-nav="avatar"' },
      { label: t('avatar.tab.osc'), active: tab === 'osc', action: 'data-subtab="osc" data-subtab-nav="avatar"' },
      { label: t('avatar.tab.physics'), active: tab === 'physics', action: 'data-subtab="physics" data-subtab-nav="avatar"' },
      { label: t('avatar.tab.studio'), active: tab === 'studio', action: 'data-subtab="studio" data-subtab-nav="avatar"' }
    ]
  });

  let body = '';
  if (tab === 'models') {
    body = vsSectionCard({
      title: t('avatar.library'),
      meta: '4 VRM',
      bodyHtml: [
        `<div class="vs-card-grid-2">
          ${MODELS.map((m) => vsCheckCard({
            title: m.name,
            badgeText: m.spec,
            thumbHtml: renderModelThumbSvg(m.id),
            active: state.activeModel === m.id,
            action: `data-set-key="activeModel" data-set-val="${m.id}"`
          })).join('')}
        </div>`,
        vsStepperSlider({
          id: 'turntable',
          label: t('avatar.turntable'),
          value: state.turntableDeg,
          min: -180,
          max: 180,
          step: 15,
          unit: '°',
          stateKey: 'turntableDeg'
        }),
        vsButton({ label: t('avatar.import'), icon: 'upload', variant: 'primary', full: true, action: 'data-set-key="activeModel" data-set-val="aura"' })
      ].join('')
    });
  } else if (tab === 'osc') {
    body = [
      vsSectionCard({
        title: t('avatar.osc_card'),
        meta: 'UDP :39539',
        bodyHtml: [
          vsMetricGrid([
            { label: 'OSC / VMC', value: '240 msg/s' },
            { label: t('direct.latency'), value: '1.4 ms' }
          ]),
          vsSwitchRow({
            label: t('avatar.osc_toggle'),
            checked: state.oscEnabled,
            action: 'data-toggle-bool="oscEnabled"'
          }),
          vsStepperSlider({
            id: 'kalman',
            label: t('avatar.kalman'),
            value: state.kalmanPct,
            stateKey: 'kalmanPct'
          })
        ].join('')
      }),
      vsSectionCard({
        title: t('avatar.rig_card'),
        bodyHtml: vsMetricGrid([
          { label: t('avatar.gamepad'), value: t('common.connected') },
          { label: t('avatar.kbmouse'), value: t('common.active') }
        ])
      })
    ].join('');
  } else if (tab === 'physics') {
    const chains = [
      { id: 'hair', key: 'avatar.chain.hair' },
      { id: 'locks', key: 'avatar.chain.locks' },
      { id: 'coat', key: 'avatar.chain.coat' },
      { id: 'acc', key: 'avatar.chain.acc' }
    ];
    body = vsSectionCard({
      title: t('avatar.chains'),
      meta: '48 os',
      bodyHtml: [
        `<div class="vs-list-stack">
          ${chains.map((c) => vsSwitchRow({
            label: t(c.key),
            checked: state.springChains.includes(c.id),
            action: `data-toggle-list="springChains" data-list-item="${c.id}"`
          })).join('')}
        </div>`,
        vsStepperSlider({ id: 'stiff', label: t('avatar.stiffness'), value: state.stiffnessPct, stateKey: 'stiffnessPct' }),
        vsStepperSlider({ id: 'drag', label: t('avatar.drag'), value: state.dragPct, tone: 'secondary', stateKey: 'dragPct' }),
        vsStepperSlider({ id: 'grav', label: t('avatar.gravity'), value: state.gravityPct, tone: 'warning', stateKey: 'gravityPct' }),
        vsBadge({ text: `${t('avatar.wind_link')} (${state.windDeg}° • ${state.windForce}%)`, live: state.windEnabled })
      ].join('')
    });
  } else {
    body = [
      vsSectionCard({
        title: t('avatar.bones_card'),
        meta: 'E3',
        bodyHtml: [
          vsSwitchRow({ label: t('avatar.symmetry'), checked: state.boneSymmetry, action: 'data-toggle-bool="boneSymmetry"' }),
          vsStepperSlider({ id: 'bpitch', label: t('avatar.bone_pitch'), value: state.bonePitchDeg, min: -45, max: 45, step: 2, unit: '°', stateKey: 'bonePitchDeg' }),
          vsStepperSlider({ id: 'byaw', label: t('avatar.bone_yaw'), value: state.boneYawDeg, min: -45, max: 45, step: 2, unit: '°', tone: 'secondary', stateKey: 'boneYawDeg' })
        ].join('')
      }),
      vsSectionCard({
        title: t('avatar.shader_card'),
        meta: 'MToon',
        bodyHtml: [
          vsStepperSlider({ id: 'semit', label: t('avatar.emission'), value: state.shaderEmission, stateKey: 'shaderEmission' }),
          vsStepperSlider({ id: 'srim', label: t('avatar.rim_fresnel'), value: state.shaderRim, tone: 'secondary', stateKey: 'shaderRim' }),
          vsStepperSlider({ id: 'stoon', label: t('avatar.toon_step'), value: state.shaderToonStep, tone: 'warning', stateKey: 'shaderToonStep' })
        ].join('')
      })
    ].join('');
  }

  return `${header}<div class="vs-inspector__body">${body}</div>`;
};
})();
