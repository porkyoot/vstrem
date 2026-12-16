// Page 3 — Visage & Expressions (Consolidates 4 screens: Expressions + Global Blink, Éditeur, Maillage)
(function () {
const { vsButton, vsBadge } = globalThis.VS.atoms;
const { vsSwitchRow, vsStepperSlider, vsThresholdBar, vsChoiceGroup, vsMetricGrid } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderVisageInspector = function renderVisageInspector(state, t) {
  const tab = state.subTabs.visage || 'expr';
  const header = vsInspectorHeader({
    eyebrow: t('visage.eyebrow'),
    title: t('visage.title'),
    resetSection: 'visage',
    t,
    subTabs: [
      { label: t('visage.tab.expr'), active: tab === 'expr', action: 'data-subtab="expr" data-subtab-nav="visage"' },
      { label: t('visage.tab.editor'), active: tab === 'editor', action: 'data-subtab="editor" data-subtab-nav="visage"' },
      { label: t('visage.tab.mesh'), active: tab === 'mesh', action: 'data-subtab="mesh" data-subtab-nav="visage"' }
    ]
  });

  let body = '';
  if (tab === 'expr') {
    const presets = [
      { id: 'neutral', icon: 'face', label: t('visage.em.neutral') },
      { id: 'joy', icon: 'face', label: t('visage.em.joy') },
      { id: 'surprise', icon: 'surprise', label: t('visage.em.surprise') },
      { id: 'wink_l', icon: 'wink', label: t('visage.em.wink_l') },
      { id: 'wink_r', icon: 'wink', label: t('visage.em.wink_r') }
    ];
    body = [
      vsSectionCard({
        title: t('visage.presets'),
        meta: 'VRM 1.0',
        bodyHtml: vsChoiceGroup({
          role: 'radiogroup',
          ariaLabel: t('visage.presets'),
          items: presets.map((p) => ({
            label: p.label,
            icon: p.icon,
            active: state.activeEmotion === p.id,
            action: `data-set-key="activeEmotion" data-set-val="${p.id}"`
          }))
        })
      }),
      vsSectionCard({
        title: t('visage.thresholds'),
        bodyHtml: [
          vsThresholdBar({ label: t('visage.smile'), liveVal: state.activeEmotion === 'joy' ? 0.84 : 0.22, targetVal: 0.72 }),
          vsThresholdBar({ label: t('visage.jaw'), liveVal: state.activeEmotion === 'surprise' ? 0.78 : 0.18, targetVal: 0.6 }),
          vsThresholdBar({ label: t('visage.brows'), liveVal: 0.46, targetVal: 0.7 })
        ].join('')
      }),
      vsSectionCard({
        title: t('visage.blink_card'),
        bodyHtml: [
          vsSwitchRow({ label: t('visage.autoblink'), checked: state.autoBlink, action: 'data-toggle-bool="autoBlink"' }),
          vsStepperSlider({ id: 'blink', label: t('visage.blink_rate'), value: state.blinkRate, min: 4, max: 30, step: 2, unit: '/min', stateKey: 'blinkRate' }),
          vsSwitchRow({ label: t('visage.lookat'), checked: state.lookAt, action: 'data-toggle-bool="lookAt"' })
        ].join('')
      })
    ].join('');
  } else if (tab === 'editor') {
    body = vsSectionCard({
      title: t('visage.editor_card'),
      meta: t('visage.targets_3'),
      bodyHtml: [
        vsChoiceGroup({
          equal: true,
          role: 'radiogroup',
          ariaLabel: 'Blend Operation',
          items: [
            { label: t('visage.blend_add'), active: state.blendMode === 'add', action: 'data-set-key="blendMode" data-set-val="add"' },
            { label: t('visage.blend_mul'), active: state.blendMode === 'mul', action: 'data-set-key="blendMode" data-set-val="mul"' }
          ]
        }),
        `<div class="vs-choice-group">
          ${vsBadge({ text: 'MouthSmile 1.00' })}
          ${vsBadge({ text: 'CheekSquint 0.65' })}
          ${vsBadge({ text: 'Jaw +4°' })}
        </div>`,
        vsStepperSlider({ id: 'trans', label: t('visage.transition'), value: state.transitionMs, min: 40, max: 400, step: 20, unit: ' ms', stateKey: 'transitionMs' }),
        `<svg viewBox="0 0 280 76" width="100%" height="76" style="border-radius:12px;background:var(--vs-sys-color-surface-low);border:1px solid var(--vs-sys-color-outline)" aria-hidden="true">
          <path d="M16,62 C88,60 112,14 264,14" fill="none" stroke="var(--vs-sys-color-primary)" stroke-width="2.5"/>
          <path d="M16,44 Q112,8 156,42 T264,44" fill="none" stroke="var(--vs-sys-color-secondary)" stroke-width="1.8" stroke-dasharray="4 3"/>
        </svg>`
      ].join('')
    });
  } else {
    body = vsSectionCard({
      title: t('visage.mesh_card'),
      meta: '468/468',
      bodyHtml: [
        vsMetricGrid([
          { label: 'Confiance', value: '98.4%' },
          { label: t('direct.latency'), value: '4.2 ms' }
        ]),
        vsSwitchRow({ label: t('visage.zone_eyes'), checked: state.meshZones.eyes, action: 'data-toggle-mesh="eyes"' }),
        vsSwitchRow({ label: t('visage.zone_brows'), checked: state.meshZones.brows, action: 'data-toggle-mesh="brows"' }),
        vsSwitchRow({ label: t('visage.zone_mouth'), checked: state.meshZones.mouth, action: 'data-toggle-mesh="mouth"' }),
        vsButton({ label: t('visage.calibrate'), icon: 'recenter', variant: 'primary', full: true, action: 'data-reset-section="visage"' })
      ].join('')
    });
  }

  return `${header}<div class="vs-inspector__body">${body}</div>`;
};
})();
