// Page 4 — Ambiance (Deduplicates ambiance_environnement + clairage_dynamique_cielab into 2 clean sub-tabs)
(function () {
const { vsSwitchRow, vsStepperSlider, vsChoiceGroup, vsPolarPad } = globalThis.VS.molecules;
const { vsInspectorHeader, vsSectionCard } = globalThis.VS.organisms;

globalThis.VS.pages = globalThis.VS.pages || {};
globalThis.VS.pages.renderAmbianceInspector = function renderAmbianceInspector(state, t) {
  const tab = state.subTabs.ambiance || 'light';
  const header = vsInspectorHeader({
    eyebrow: t('ambiance.eyebrow'),
    title: t('ambiance.title'),
    resetSection: 'ambiance',
    t,
    subTabs: [
      { label: t('ambiance.tab.light'), active: tab === 'light', action: 'data-subtab="light" data-subtab-nav="ambiance"' },
      { label: t('ambiance.tab.wind'), active: tab === 'wind', action: 'data-subtab="wind" data-subtab-nav="ambiance"' }
    ]
  });

  let body = '';
  if (tab === 'light') {
    const orbitRad = ((state.lightOrbitDeg - 90) * Math.PI) / 180;
    const ox = Math.round(50 + Math.cos(orbitRad) * 34);
    const oy = Math.round(50 + Math.sin(orbitRad) * 34);

    body = vsSectionCard({
      title: t('ambiance.tab.light'),
      meta: 'D65 L*a*b*',
      bodyHtml: [
        vsSwitchRow({
          label: t('ambiance.screen_sync'),
          subtitle: `${state.lightHex.toUpperCase()} • ${t('ambiance.screen_sub')}`,
          swatchHex: state.lightHex,
          checked: state.screenColorSync,
          action: 'data-toggle-bool="screenColorSync"'
        }),
        `<div class="vs-dual-pads">
          ${vsPolarPad({
            id: 'pad-cielab',
            label: t('ambiance.chroma_pad'),
            readout: `L*${state.lightL} ${state.lightHex}`,
            xPct: state.chromaX,
            yPct: state.chromaY,
            variant: 'cielab'
          })}
          ${vsPolarPad({
            id: 'pad-light-orbit',
            label: t('ambiance.orbit_pad'),
            readout: `${state.lightOrbitDeg}° / ${(state.lightOrbitDeg + 180) % 360}°`,
            xPct: ox,
            yPct: oy
          })}
        </div>`,
        vsStepperSlider({ id: 'lum-l', label: t('ambiance.light_l'), value: state.lightL, stateKey: 'lightL' }),
        vsStepperSlider({ id: 'l-key', label: t('ambiance.light_key'), value: state.lightKey, stateKey: 'lightKey' }),
        vsStepperSlider({ id: 'l-rim', label: t('ambiance.light_rim'), value: state.lightRim, tone: 'secondary', stateKey: 'lightRim' }),
        vsStepperSlider({ id: 'l-fill', label: t('ambiance.light_fill'), value: state.lightFill, tone: 'warning', stateKey: 'lightFill' }),
        vsChoiceGroup({
          equal: true,
          role: 'radiogroup',
          ariaLabel: 'Lighting Presets',
          items: [
            { label: t('ambiance.preset.studio'), active: state.lightPreset === 'studio', action: 'data-light-preset="studio"' },
            { label: t('ambiance.preset.cyber'), active: state.lightPreset === 'cyber', action: 'data-light-preset="cyber"' },
            { label: t('ambiance.preset.alert'), active: state.lightPreset === 'alert', action: 'data-light-preset="alert"' }
          ]
        })
      ].join('')
    });
  } else {
    const rad = ((state.windDeg - 90) * Math.PI) / 180;
    const r = (state.windForce / 100) * 38;
    const wx = Math.round(50 + Math.cos(rad) * r);
    const wy = Math.round(50 + Math.sin(rad) * r);

    body = vsSectionCard({
      title: t('ambiance.wind_card'),
      meta: '60 Hz',
      bodyHtml: [
        vsSwitchRow({
          label: t('ambiance.wind_toggle'),
          checked: state.windEnabled,
          action: 'data-toggle-bool="windEnabled"'
        }),
        vsPolarPad({
          id: 'pad-wind',
          label: t('ambiance.wind_dir'),
          readout: `${state.windDeg}° • ${state.windForce}%`,
          xPct: wx,
          yPct: wy,
          large: true
        }),
        vsStepperSlider({
          id: 'wind-turb',
          label: t('ambiance.turbulence'),
          value: state.windTurbulence,
          stateKey: 'windTurbulence'
        })
      ].join('')
    });
  }

  return `${header}<div class="vs-inspector__body">${body}</div>`;
};
})();
