# Room Modes Analyzer

Room Modes Analyzer is a Windows/Linux/macOSX app that measures bass response at your listening position with a logarithmic 20–400 Hz sine sweep. Use the graph to find peaks, preview up to three parametric EQ cuts and [load the saved preset into Bitstream](#load-a-preset-in-bitstream).

[Room Modes Analyzer project page on Wordpress](https://hotto.de/software-hardware/room-modes-analyzer/)

![Room Modes Analyzer comparing the original and EQ-filtered responses after three sweeps through both speakers](docs/room_analyzer.jpg)

**Apply EQ** switches between two traces calculated from the same microphone recording. The app always computes both traces using the band settings in effect when you press **Start**. The outgoing chirp and sweep stay unchanged.

## Run a measurement

1. Place the microphone at ear height at your listening position. Start with a low playback volume.
2. Check **Microphone** and **Output** in the header. The app initially selects the Windows default devices. Beside **Output**, choose **Both** (default) to measure the speakers together, or **Left** or **Right** to measure one speaker at a time. Use **Both** for mono output.
3. Use **−** and **+** under **Sweeps to average** to choose 1–10 passes. The status line below the controls shows the estimated duration. The default three passes take about 39 seconds.
4. Press **Start** at the top right. Each pass begins with a short audible timing chirp followed by a 12-second sweep. The status line shows the current pass. The vertical marker and frequency readout follow the latest measured point.
5. Watch the green trace build from left to right. Each subsequent pass updates the running average as it reaches each frequency. Points ahead of the marker retain their previous average. Hover over the completed graph to read frequency and relative level.

During capture, the app locks the device selectors, sweep count and band controls. You can still toggle **Apply EQ**. **Stop** cancels the entire set. Cancellation or an audio error restores the last completed result when available.

### Device and signal checks

- **Start is disabled.** Select both a microphone and an output. If you connect a device while the app is idle, switch away from the window and back to refresh the lists. Devices with the same name are numbered. Changing devices leaves the previous graph visible until you start a new measurement.
- **Audio format error.** Both devices need floating-point audio in their default shared-mode configurations. Their sample rates can differ.
- **Microphone clipped.** Lower the input gain or playback volume and retry.
- **No microphone signal or timeout.** Check the selected input, its first channel and Windows microphone permissions. If the stream was interrupted, check both devices before restarting.

The app accepts measurements with background noise. If a peak changes between runs, repeat the measurement in quieter conditions before choosing a cut.

## Adjust and compare EQ

The three orange handles start at 60, 120 and 240 Hz, each at 0 dB and Q 4. Each band allows a cut from 0 to −18 dB and Q from 0.5 to 20. Higher Q narrows the cut. The centers stay in order within 20–400 Hz, at least 0.5 Hz apart. If handles overlap, click a band's numbered readout below the graph to bring its handle to the front and give it keyboard focus.

| Adjustment | Mouse | Keyboard with a band selected |
| --- | --- | --- |
| Frequency | Drag horizontally | Left or Right in 0.5 Hz steps |
| Gain | Drag down to cut, up to reduce the cut | Up or Down in 0.1 dB steps |
| Q | Scroll over the handle or readout in 0.1 steps. Hold Shift for steps of 1. | Page Up or Page Down in 0.1 steps |
| Disable one band | Drag up to 0 dB | Delete |

### Preview and verify a cut

1. After a measurement, leave **Apply EQ** off and drag a handle down at a peak. Hover over the graph to compare the original reading with the purple prediction.
2. To check the processed recording, press **Start** with the cuts in place. Turn on **Apply EQ** during or after the run. The green trace shows **With EQ (dB)** and the gray trace shows **Original**.
3. If you edit a band, the green trace returns to **Measured (dB)** even if **Apply EQ** stays checked. Restore all three bands to their capture settings to see the processed trace again, or run another measurement with the new settings.

## Save a preset

Click **Save** below the graph, choose a location in **Save EQ preset** and confirm the filename (default `room-modes.json`). The saved path appears below the controls. You can export the current settings before measuring or with **Apply EQ** off.

The [version 1 preset](#preset-version-1) includes all three bands, including any at 0 dB. It omits microphone audio, response traces, device selections, the measurement channel and the **Apply EQ** switch. The analyzer starts with the default bands each time and has no preset import control.

## Load a preset in Bitstream

The **Room Correction EQ** plugin in [Bitstream, the Bitperfect Audio Player](https://github.com/shotto42/bitperfect-audio-player), reads the JSON file saved by Room Modes Analyzer. It calculates the filter coefficients from each band's frequency, gain and Q at the current playback sample rate.

1. In Bitstream, open **Plugins**. Under **Available plugins**, click **+** beside **Room Correction EQ** to add it to the active chain.
2. Double-click **Room Correction EQ** in the active chain to open its controls.
3. Click **Load** beside the three band readouts and open the preset you saved, such as `room-modes.json`.
4. Compare the three readouts with the settings you saved in Room Modes Analyzer. The orange curve shows the combined gain of the filters.
5. Play music with **Bypass** unchecked to hear the correction. Check **Bypass** to hear the original signal, then clear it to restore the correction.

![Bitstream Room Correction EQ with three band readouts, Load and Save buttons, and the Bypass checkbox](docs/room_correction_eq.jpg)

The screenshots show different example presets. Your plugin readouts should match your own saved settings.

## Reading the graph

The horizontal axis is linear in Hz. The vertical axis scales automatically. **All response traces share 0 dB at the original measurement's average level.** For example, an original peak at +8 dB with a combined cut of 6 dB gives a predicted level of +2 dB.

| Trace | Meaning |
| --- | --- |
| Green | Original measurement by default. With **Apply EQ** selected and matching settings, this shows the recording processed by the three filters. |
| Gray | Original measurement for direct comparison while green shows the filtered recording. |
| Orange | Combined gain of the three filters. Overlapping cuts add in dB and can exceed the 18 dB single-band limit. |
| Purple | **Predicted with EQ** adds the orange gain to the original response at each frequency. It appears after a completed measurement while dragging a handle or when a cut is active and the original is green. It stays hidden during capture and while the processed trace is visible. |

The prediction uses steady-state filter gain. The processed trace can differ because the sweep changes frequency while the filters and room are responding.

## Choosing the number of cuts and Q

Start with one repeatable bass peak. Add a second or third band only for another distinct peak that remains audible. Leave unused bands at 0 dB. Repeating sweeps at a single point improves repeatability. To check whether a correction helps across the listening area, run separate measurements with the microphone slightly to either side of the usual head position.

Start with a modest cut, for example −3 dB at Q 4. Adjust Q until the width of the orange dip matches the excess above nearby frequencies. For a −6 dB cut centered at 60 Hz with Q 6, the two −3 dB points are approximately 10 Hz apart. At Q 20 they are about 3 Hz apart. As a practical approximation in this frequency range, Q equals center frequency divided by width at half the cut in dB. [RBJ bandwidth convention](https://www.w3.org/TR/audio-eq-cookbook/)

For routine adjustments, try Q 2–10. Reserve Q 10–20 for narrow peaks whose frequency and width repeat reliably. Above about 200 Hz, check nearby positions especially carefully before applying a narrow correction. These are starting suggestions. The app allows Q 0.5–20. Listen to the result at matched volume and check the total cut where bands overlap. [Room EQ Wizard filter guidance](https://www.roomeqwizard.com/help/help_en-GB/html/eqwindow.html)

## What the graph measures

Each pass sends the timing chirp and sweep to the selected output channels. Left uses channel 1, Right uses channel 2, and Both uses the first two channels together or the only channel on a mono device. All other output channels stay silent.

The first microphone channel passes through a fourth-order 1 kHz Butterworth low-pass filter. The analyzer then tracks two signals in parallel, one before and one after the three EQ sections. Both use the same timing estimate from the original recording. Apply EQ switches the displayed measurement immediately. To test a player EQ acoustically, route the sweep through that EQ and leave the analyzer's Apply EQ off.

The tracker estimates delay by matching the 120 ms chirp. It projects samples directly onto sine and cosine references at the known sweep phase using a centered, tapered two-cycle window. No FFT is involved. It reports 761 points spaced 0.5 Hz apart. The spacing describes the display grid. Very narrow resonances can be broadened or displaced by the finite sweep speed and room decay.

The app generates playback at the output rate and calculates the microphone filters and orange EQ curve at the input rate. The EQ curve uses a 0.25 Hz grid starting at 20 Hz. For measurement index `i`, the prediction uses gain index `2 * i`.

At each frequency the analyzer averages linear power across passes, then converts it to dB. **0 dB is the arithmetic mean of the original measurement in dB.** The analyzer subtracts that same value from the original and EQ-filtered readings. The prediction adds EQ gain directly to the displayed original. As more frequencies arrive, the reference can move, but the difference between curves always preserves the level difference at each frequency. The orange curve shows the actual electrical gain, referenced to unity. Absolute SPL requires separate calibration.

## Bitstream plugin implementation

The preset specifies **three cascaded second-order RBJ peaking EQ IIR filters**, implemented in transposed direct form II with double-precision coefficients and state. The reference code is in [eq.rs](src-tauri/src/eq.rs). The design follows the peakingEQ equations in the [Audio EQ Cookbook](https://www.w3.org/TR/audio-eq-cookbook/).

### Preset version 1

```json
{
  "version": 1,
  "type": "rbj-peaking-eq",
  "bands": [
    { "frequencyHz": 63.0, "gainDb": -6.0, "q": 7.0 },
    { "frequencyHz": 120.0, "gainDb": 0.0, "q": 4.0 },
    { "frequencyHz": 240.0, "gainDb": 0.0, "q": 4.0 }
  ]
}
```

Read the UTF-8 JSON object by key. Validate version, type, exactly three entries, finite numbers, and the following inclusive ranges.

| Key | Range | Meaning |
| --- | --- | --- |
| `frequencyHz` | 20–400 | Center frequency in Hz |
| `gainDb` | −18 to 0 | Signed gain in dB. Zero gives unity. |
| `q` | 0.5–20 | RBJ peaking EQ Q, dimensionless |

The plugin consumes only these band parameters. The measurement low-pass filter, displayed average, timing chirp and UI switch are local to the analyzer.

### Calculate coefficients at the processing sample rate

For each band, let `Fs` be the actual sample rate of the audio entering the filter. Room Modes Analyzer uses the microphone input rate. A player plugin should use the current PCM processing rate. Recalculate coefficients when the rate or band settings change. Require a positive sample rate and a center frequency below Nyquist.

```text
A     = 10^(gainDb / 40)
w0    = 2 * pi * frequencyHz / Fs
alpha = sin(w0) / (2 * q)
a0    = 1 + alpha / A

b0 = (1 + alpha * A) / a0
b1 = -2 * cos(w0) / a0
b2 = (1 - alpha * A) / a0
a1 = b1
a2 = (1 - alpha / A) / a0
```

These coefficients already include division by a0. The normalized denominator is `1 + a1 z^-1 + a2 z^-2`. For one input sample x, run the following in array order, passing each band's y to the next band as x.

```text
y  = b0 * x + z1
z1 = b1 * x - a1 * y + z2
z2 = b2 * x - a2 * y
```

Initialize z1 and z2 to zero for every band and channel. Preserve the states across audio blocks. Channels may share coefficients but each needs independent state. The analyzer resets state for each new recording pass. For a live player, crossfade when replacing an active filter bank to avoid abrupt transitions.

### Numerical check

For 48,000 Hz PCM, 63 Hz center, −6 dB gain, and Q 7, the first section gives approximately

```text
b0 =  0.999585310937955
b1 = -1.998269344895598
b2 =  0.998751984776986
a1 = -1.998269344895598
a2 =  0.998337295714941
```

With the other two bands at unity, a steady 63 Hz sine should settle to a peak amplitude ratio of about 0.501187. Compare the output after the filter transient has decayed.

## Build from source

Build on the operating system where you plan to run the app. Windows is the primary target. The Linux and macOS instructions are for local development. These steps produce a native executable. Tauri embeds the HTML, CSS and JavaScript from [ui](ui) during compilation, so rebuild after UI changes. No npm step or Tauri CLI is required.

### Windows

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++** and a Windows SDK. Check that the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) is installed. When installing Rust, select the MSVC toolchain. Use PowerShell for the [shared build steps](#compile-and-run).

### Linux

On Ubuntu or Debian with WebKitGTK 4.1 available, install the build tools, Tauri libraries and ALSA development headers.

```sh
sudo apt update
sudo apt install build-essential pkg-config git curl wget file \
  libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev
```

For other distributions, follow the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/#linux) and install the [ALSA development package required by CPAL](https://docs.rs/crate/cpal/0.15.3), such as `alsa-lib-devel` on Fedora. Run the app in a graphical desktop session with access to your audio devices.

### macOS (OS X)

Install the Xcode Command Line Tools from Terminal. Wait for the installer to finish before continuing.

```sh
xcode-select --install
```

Use the native Rust toolchain for your Mac (Apple silicon or Intel). The Cargo build produces a standalone executable. When you start a measurement, allow microphone access if prompted. For a terminal launch, check **System Settings → Privacy & Security → Microphone** for your terminal app.

### Compile and run

Install the latest stable Rust and Cargo with [rustup](https://rustup.rs/) and reopen your terminal. If you already have rustup, run `rustup update stable`. With Git installed, get the source or open your existing checkout.

```sh
git clone https://github.com/shotto42/room_modes_analyzer.git
cd room_modes_analyzer
```

From the repository root, run the tests and build with the dependency versions in [Cargo.lock](src-tauri/Cargo.lock).

```sh
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
```

| Platform | Launch from the repository root |
| --- | --- |
| Windows (PowerShell) | `.\src-tauri\target\release\room-modes.exe` |
| Linux or macOS (Terminal) | `./src-tauri/target/release/room-modes` |

### Additional checks

For formatting and JavaScript syntax checks, use rustfmt and Node.js from the project root.

```powershell
cargo fmt --check --manifest-path src-tauri/Cargo.toml
node --check ui/app.js
```

The Rust tests use synthetic signals, including comparisons of plotted gain with filtered sine waves at 44.1, 48 and 96 kHz. To check actual playback and capture, [run a measurement](#run-a-measurement) with the intended devices.

## License

Room Modes Analyzer is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`).

Commercial use is allowed. If you distribute a modified version, you must license the entire covered work under GPLv3. If you distribute binaries, you must make the complete corresponding source available to recipients as described in section 6 of the license.
