# ColorFlows for ProCraft

All of ColorFlows inside the painting app [ProCraft](https://github.com/bearcraft-studios/procraft):
- the RGB and RYB harmony wheels;
- colours from a picture or from the current layer;
- the painter's sphere and shading wheel;
- the pattern editor and saved palettes.

A tap on a colour paints with it, and a long press shows its values.

## Install

1. Download `colorflows-procraft-vX.Y.Z.procraft-plugin` from the [ColorFlows releases](https://github.com/Iurika-N-T-R/ColorFlows/releases/latest).
2. In ProCraft, go to **Actions › Prefs › Plugins**. Turn **Restricted mode** off, **Import** the file and turn it on.
3. Open it from the **Canvas** tab of Actions, from its card, or from a pen button.

## How it is made

- `assets/index.html` is the whole interface, a JavaScript port of the Android app, shown in ProCraft's web panel.
- `src/lib.rs` is the plugin, built to WebAssembly against ProCraft's `procraft@1` SDK. It:
  - opens the panel;
  - hands it the paint colour and what it keeps;
  - asks the system for a picture, or reads the current layer;
  - paints with what the page picks.

## Build

The SDK is a path dependency. Clone ProCraft next to this repository:

```sh
git clone --depth 1 https://github.com/bearcraft-studios/procraft.git   # beside ColorFlows/
rustup target add wasm32-unknown-unknown
cd procraft
python3 tools/pack_plugin_v2.py ../ColorFlows/procraft-plugin --out ../ColorFlows/procraft-plugin/dist
```

This writes `dist/iurika.colorflows.procraft-plugin`.
