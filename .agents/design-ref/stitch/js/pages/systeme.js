// Page 6 — Système & Logs (Canonical Ergonomics/Theme/Locale SSOT + 2x2 Telemetry + Log Filters)
(function () {
const { vsSwitchRow, vsChoiceGroup, vsMetricGrid } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderSystemeInspector = function renderSystemeInspector(state, t) {
  const header = vsInspectorHeader({
    eyebrow: t('sys.eyebrow'),
    title: t('sys.title'),
    t
  });

  const metricsCard = vsSectionCard({
    title: t('sys.metrics_card'),
    meta: '127.0.0.1',
    bodyHtml: vsMetricGrid([
      { label: 'Frame Pacing', value: '1.8 ms • 60 FPS' },
      { label: 'PipeWire Sink', value: 'DMA-BUF Zero-Copy' },
      { label: 'OSC / VMC UDP', value: ':9000 / :39539' },
      { label: 'vstremctl IPC', value: 'Unix + MCP stdio' }
    ])
  });

  const prefsCard = vsSectionCard({
    title: t('sys.prefs_card'),
    bodyHtml: [
      vsChoiceGroup({
        equal: true,
        role: 'radiogroup',
        ariaLabel: 'Density Mode',
        items: [
          {
            label: t('sys.density_desktop'),
            active: state.density === 'desktop',
            action: 'data-set-density="desktop"'
          },
          {
            label: t('sys.density_vr'),
            icon: 'vr_headset',
            active: state.density === 'vr-comfort',
            action: 'data-set-density="vr-comfort"'
          }
        ]
      }),
      vsChoiceGroup({
        equal: true,
        role: 'radiogroup',
        ariaLabel: 'Solarized CIELAB Theme',
        items: [
          {
            label: t('sys.theme_dark'),
            icon: 'moon',
            active: state.theme === 'solarized-dark',
            action: 'data-set-theme="solarized-dark"'
          },
          {
            label: t('sys.theme_light'),
            icon: 'sun',
            active: state.theme === 'solarized-light',
            action: 'data-set-theme="solarized-light"'
          }
        ]
      }),
      vsChoiceGroup({
        equal: true,
        role: 'radiogroup',
        ariaLabel: 'Interface Language',
        items: [
          {
            label: t('sys.lang_fr'),
            active: state.locale === 'fr-FR',
            action: 'data-set-locale="fr-FR"'
          },
          {
            label: t('sys.lang_en'),
            active: state.locale === 'en-US',
            action: 'data-set-locale="en-US"'
          }
        ]
      }),
      vsSwitchRow({
        label: t('sys.reduced_motion'),
        checked: state.reducedMotion,
        action: 'data-toggle-bool="reducedMotion"'
      })
    ].join('')
  });

  const levels = ['TRACE', 'DEBUG', 'INFO', 'WARN', 'ERROR'];
  const filtersCard = vsSectionCard({
    title: t('sys.filters_card'),
    bodyHtml: vsChoiceGroup({
      role: 'group',
      ariaLabel: t('sys.filters_card'),
      items: levels.map((lvl) => ({
        label: lvl,
        warn: lvl === 'WARN',
        active: state.logLevels.includes(lvl),
        action: `data-toggle-list="logLevels" data-list-item="${lvl}"`
      }))
    })
  });

  return `${header}<div class="vs-inspector__body">${metricsCard}${prefsCard}${filtersCard}</div>`;
};
})();
