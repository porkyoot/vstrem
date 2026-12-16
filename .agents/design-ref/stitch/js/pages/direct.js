// Page 1 — Direct (Live Broadcast Cockpit, MVP View 1)
(function () {
const { vsButton } = globalThis.VS.atoms;
const { vsSwitchRow, vsMetricGrid, vsChoiceGroup } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

const MODEL_NAMES = {
  aura: 'Aura v2.4',
  kitsune: 'Kitsune 1.0',
  neko: 'Cyber Neko',
  visor: 'Visor Tech'
};

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderDirectInspector = function renderDirectInspector(state, t) {
  const header = vsInspectorHeader({
    eyebrow: t('direct.eyebrow'),
    title: t('direct.title'),
    t
  });

  const streamCard = vsSectionCard({
    title: t('direct.stream_card'),
    meta: 'DMA-BUF',
    bodyHtml: [
      vsSwitchRow({
        label: t('direct.vcam_switch'),
        subtitle: t('direct.vcam_sub'),
        checked: state.vcamActive,
        action: 'data-toggle-bool="vcamActive"'
      }),
      vsMetricGrid([
        { label: t('direct.res'), value: state.aspectRatio === '9:16' ? '1080×1920' : state.aspectRatio === '1:1' ? '1080×1080' : '1920×1080' },
        { label: t('direct.fps'), value: '60.0 Hz' },
        { label: t('direct.latency'), value: '1.8 ms' },
        { label: t('direct.model'), value: MODEL_NAMES[state.activeModel] || 'Aura v2.4' }
      ])
    ].join('')
  });

  const emotions = [
    { id: 'neutral', icon: 'face', label: t('visage.em.neutral') },
    { id: 'joy', icon: 'face', label: t('visage.em.joy') },
    { id: 'surprise', icon: 'surprise', label: t('visage.em.surprise') },
    { id: 'wink_r', icon: 'wink', label: t('visage.em.wink_r') }
  ];

  const deckCard = vsSectionCard({
    title: t('direct.deck_card'),
    bodyHtml: vsChoiceGroup({
      equal: true,
      role: 'radiogroup',
      ariaLabel: t('direct.deck_card'),
      items: emotions.map((e) => ({
        label: e.label,
        icon: e.icon,
        active: state.activeEmotion === e.id,
        action: `data-set-key="activeEmotion" data-set-val="${e.id}"`
      }))
    })
  });

  const fxCard = vsSectionCard({
    title: t('direct.fx_card'),
    bodyHtml: [
      vsChoiceGroup({
        equal: true,
        role: 'group',
        ariaLabel: t('direct.fx_card'),
        items: [
          {
            label: t('props.fx.confetti'),
            icon: 'sparkles',
            active: state.activeFx === 'confetti',
            action: `data-set-key="activeFx" data-set-val="${state.activeFx === 'confetti' ? 'none' : 'confetti'}"`
          },
          {
            label: t('props.fx.sparkles'),
            icon: 'sparkles',
            active: state.activeFx === 'sparkles',
            action: `data-set-key="activeFx" data-set-val="${state.activeFx === 'sparkles' ? 'none' : 'sparkles'}"`
          }
        ]
      }),
      vsButton({
        label: t('direct.recenter_cta'),
        icon: 'recenter',
        full: true,
        action: 'data-action="recenter-camera"'
      }),
      vsButton({
        label: t('direct.stop_fx'),
        icon: 'stop',
        variant: 'warning',
        full: true,
        action: 'data-action="stop-fx"'
      })
    ].join('')
  });

  return `${header}<div class="vs-inspector__body">${streamCard}${deckCard}${fxCard}</div>`;
};
})();
