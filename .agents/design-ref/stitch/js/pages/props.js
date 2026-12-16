// Page 5 — Props & FX (Stage 3 Visual Props & Autonomous Stage FX; Zero Audio SRP Violation)
(function () {
const { renderIcon } = globalThis.VS;
const { vsButton, vsBadge, escapeHtml } = globalThis.VS.atoms;
const { vsStepperSlider, vsChoiceGroup, vsCheckCard } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderPropsInspector = function renderPropsInspector(state, t) {
  const tab = state.subTabs.props || 'catalog';
  const header = vsInspectorHeader({
    eyebrow: t('props.eyebrow'),
    title: t('props.title'),
    resetSection: 'props',
    t,
    subTabs: [
      { label: t('props.tab.catalog'), active: tab === 'catalog', action: 'data-subtab="catalog" data-subtab-nav="props"' },
      { label: t('props.tab.gizmo'), active: tab === 'gizmo', action: 'data-subtab="gizmo" data-subtab-nav="props"' }
    ]
  });

  let body = '';
  if (tab === 'catalog') {
    const propsList = [
      { id: 'headphones', icon: 'headphones', name: t('props.item.headphones'), slot: t('props.slot.head') },
      { id: 'glasses', icon: 'glasses', name: t('props.item.glasses'), slot: t('props.slot.head') },
      { id: 'coffee', icon: 'coffee', name: t('props.item.coffee'), slot: t('props.slot.hand') },
      { id: 'mic', icon: 'mic', name: t('props.item.mic'), slot: t('props.slot.desk') }
    ];
    const alerts = [
      { id: 'confetti', name: t('props.fx.confetti'), ttl: '5s' },
      { id: 'sparkles', name: t('props.fx.sparkles'), ttl: '3s' }
    ];

    body = [
      vsSectionCard({
        title: t('props.attached_card'),
        meta: `${state.activeProps.length} ${t('common.active').toLowerCase()}`,
        bodyHtml: `<div class="vs-card-grid-2">
          ${propsList.map((p) => vsCheckCard({
            title: p.name,
            badgeText: `[${p.slot}]`,
            icon: p.icon,
            active: state.activeProps.includes(p.id),
            action: `data-toggle-list="activeProps" data-list-item="${p.id}"`
          })).join('')}
        </div>`
      }),
      vsSectionCard({
        title: t('props.alerts_card'),
        bodyHtml: [
          `<div class="vs-list-stack">
            ${alerts.map((a) => {
              const active = state.activeFx === a.id;
              return `<button type="button" class="vs-list-action vs-interactive"
                aria-pressed="${active ? 'true' : 'false'}"
                data-set-key="activeFx" data-set-val="${active ? 'none' : a.id}">
                <span style="display:inline-flex;align-items:center;gap:8px" class="vs-label">
                  ${renderIcon('play', 16)}
                  <span>${escapeHtml(a.name)}</span>
                </span>
                ${vsBadge({ text: a.ttl })}
              </button>`;
            }).join('')}
          </div>`,
          vsButton({ label: t('direct.stop_fx'), icon: 'stop', variant: 'warning', full: true, action: 'data-action="stop-fx"' })
        ].join('')
      })
    ].join('');
  } else {
    const ax = state.gizmoAxis;
    body = [
      vsSectionCard({
        title: t('props.gizmo_card'),
        meta: `Axe ${ax}`,
        bodyHtml: [
          vsChoiceGroup({
            equal: true,
            role: 'radiogroup',
            ariaLabel: 'Gizmo Transform Mode',
            items: [
              { label: t('props.mode.move'), icon: 'gizmo', active: state.gizmoMode === 'move', action: 'data-set-key="gizmoMode" data-set-val="move"' },
              { label: t('props.mode.rotate'), icon: 'orbit', active: state.gizmoMode === 'rotate', action: 'data-set-key="gizmoMode" data-set-val="rotate"' },
              { label: t('props.mode.scale'), icon: 'cube', active: state.gizmoMode === 'scale', action: 'data-set-key="gizmoMode" data-set-val="scale"' }
            ]
          }),
          vsChoiceGroup({
            equal: true,
            role: 'radiogroup',
            ariaLabel: 'Gizmo Axis X Y Z',
            items: ['X', 'Y', 'Z'].map((axis) => ({
              label: `Axe ${axis}`,
              active: ax === axis,
              action: `data-set-key="gizmoAxis" data-set-val="${axis}"`
            }))
          }),
          vsStepperSlider({
            id: 'gpos',
            label: `${t('props.pos_offset')} ${ax}`,
            value: state.gizmoPosCm[ax],
            min: -50,
            max: 50,
            step: 2,
            unit: ' cm',
            mapKey: 'gizmoPosCm'
          }),
          vsStepperSlider({
            id: 'grot',
            label: `${t('props.rot_offset')} ${ax}`,
            value: state.gizmoRotDeg[ax],
            min: -180,
            max: 180,
            step: 5,
            unit: '°',
            tone: 'secondary',
            mapKey: 'gizmoRotDeg'
          })
        ].join('')
      }),
      vsSectionCard({
        title: t('props.particles_card'),
        bodyHtml: vsStepperSlider({
          id: 'prate',
          label: t('props.emission_rate'),
          value: state.particleRate,
          min: 10,
          max: 300,
          step: 10,
          unit: ' /s',
          stateKey: 'particleRate'
        })
      })
    ].join('');
  }

  return `${header}<div class="vs-inspector__body">${body}</div>`;
};
})();
