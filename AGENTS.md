# Room Modes Analyzer development guide

## Product constraints

- Keep the Room Modes Analyzer title beside the waveform logo as the window resizes. The header places Microphone and Output together, then Sweeps to average and the Start/Stop button at the far right. The status line sits below the controls and above the graph.

- Keep the measurement flow simple. Default to three 12-second logarithmic 20–400 Hz sweeps with a short timing chirp. Preserve microphone and output selection, cancellation, and live power averaging.
- Keep the outgoing chirp and sine sweep independent of user EQ. Filter microphone samples only. Use direct sine/cosine tracking without FFT analysis. Keep the 1 kHz fourth-order input low-pass and the clipping and silent-input checks. Allow measurements in background noise.
- Keep three cut-only peaking bands. The live switch selects original or filtered measurements from the same recording. Use a linear frequency axis and automatic dB scale. All response traces share the original measurement's mean dB as their reference. Apply predicted gain directly to the displayed original.
- Preserve the 0.5 Hz minimum spacing and frequency order for pointer and keyboard edits. Keep the purple prediction tied to the original recording. Hide it during capture and when there is no completed measurement. Show the processed recording only when the current settings match the settings used during capture.
- The UI starts at 60, 120 and 240 Hz, 0 dB and Q 4. The supported Q range is 0.5–20 and the per-band gain range is −18 to 0 dB. The README's narrower listening suggestions are guidance only.
- Use the actual microphone sample rate for measurement EQ and graph coefficients. The output device can use a different rate. Preserve the versioned JSON interchange format in README.md for the Bitstream plugin. Document and version incompatible changes.

## Code map

- `src-tauri/src/main.rs` handles Tauri commands, CPAL streams, pass lifecycle, cancellation, and updates. The channel payload is [pass, starting point index, [original delta, filtered delta], input sample rate]. The final command result contains both complete traces.
- `src-tauri/src/dsp.rs` generates the waveform, estimates arrival time, filters microphone noise and tracks amplitudes. Keep both trackers aligned to the same original timing chirp.
- `src-tauri/src/eq.rs` owns validation, normalized RBJ coefficients, filter state, plotted gain and JSON export. Preserve state between microphone callbacks and reset for each new pass.
- `ui/index.html`, `ui/app.js` and `ui/style.css` are embedded by Tauri. Use the existing canvas, pointer controls and Tauri IPC. Rebuild after UI edits. There is no npm build step.
- `src-tauri/tauri.conf.json` sets the product name, window title, sizes and frontend directory. The Windows binary is `src-tauri/target/release/room-modes.exe`.

## Verification

Run the locked test and build commands in README.md, plus `node --check ui/app.js` and `cargo fmt --check --manifest-path src-tauri/Cargo.toml`. In the Windows workspace with a local Rust installation, use this PowerShell setup when Cargo is absent from PATH.

```powershell
$env:CARGO_HOME = "$PWD\.tools\cargo"
$env:RUSTUP_HOME = "$PWD\.tools\rustup"
$env:Path = "$env:CARGO_HOME\bin;$env:Path"
```

Check the header and graph at 740 × 530 (minimum), 1050 × 720 (default) and a wider window. Verify that long device names leave room for the sweep count and Start/Stop button. At narrow widths the app title wraps beside the logo.

Check filter gain at 44.1, 48 and 96 kHz and compare the drawn response with processed sine samples. Exercise the two selectors, closely spaced handles, wheel adjustment, cancellation, EQ switching, and preset saving. Verify the exported JSON against the example in README.md. Distinguish simulated tests from live playback and microphone tests in the handoff.

For a graph regression check, use original readings of −60, −54 and −60 dBFS and gains of 0, −6 and 0 dB. The displayed original should be −2, +4 and −2 dB. The prediction should be −2 dB at all three points. The EQ curve uses a 0.25 Hz grid, so measurement index i corresponds to gain index 2i.

Windows is the current delivery target. Preserve portable Rust and WebView code for later Linux and macOS builds. Avoid editing generated files in target, gen or .tools.
