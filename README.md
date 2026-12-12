# Room Modes Analyzer

Room Modes Analyzer measures the bass response at a listening position with a microphone and a logarithmic 20–400 Hz sine sweep. Use the graph to identify peaks, preview three parametric EQ cuts, and export a JSON preset for a player. **Apply EQ** processes the microphone recording. The loudspeakers play the same sweep for both traces.

## Run a measurement

1. Place the microphone at ear height at your listening position. Start with a low playback volume.
2. Check **Microphone** and **Output** in the header. The app initially selects the Windows default devices.
3. Use **−** and **+** under **Sweeps to average** to choose 1–10 passes. The status line below the controls shows the estimated duration. The default three passes take about 39 seconds.
4. Press **Start** at the top right. Each pass begins with a short audible timing chirp followed by a 12-second sweep. The status line shows the current pass. The vertical marker and frequency readout follow the latest measured point.
5. Watch the green trace build from left to right. Each subsequent pass updates the running average as it reaches each frequency. Points ahead of the marker retain their previous average. Hover over the completed graph to read frequency and relative level.

**Stop** cancels the entire set. Cancellation or an audio error restores the last completed result when available. If the microphone clips, lower input gain or playback volume before restarting. For a silent input or timeout, check the selected device and Windows microphone access. Both devices must support floating-point audio in their default stream configurations.

## Adjust and compare EQ

The three orange handles start at 60, 120 and 240 Hz, each at 0 dB and Q 4. Each handle represents one band. Select its numbered readout below the graph to bring a closely spaced handle to the front. The centers stay in order, at least 0.5 Hz apart.

| Adjustment | Mouse | Keyboard with a band selected |
| --- | --- | --- |
| Frequency | Drag horizontally | Left or Right in 0.5 Hz steps |
| Gain | Drag down to cut, up to reduce the cut | Up or Down in 0.1 dB steps |
| Q | Scroll over the handle or readout in 0.1 steps. Hold Shift for steps of 1. | Page Up or Page Down in 0.1 steps |
| Disable one band | Drag up to 0 dB | Delete |

Use the purple prediction to adjust the filters after a measurement. Press **Start** again to capture the response with those settings. During capture, device selection, sweep count and band editing are locked. Toggle **Apply EQ** during or after the run to compare both versions of the same recording.

Choose **Save EQ…** to export the three current bands as a JSON file, even with **Apply EQ** off. The suggested filename is `room-modes.json`. The file contains the EQ parameters only. Save before closing the app to keep your settings.

## Reading the graph

The horizontal axis is linear in Hz. The vertical axis scales automatically. **All response traces share 0 dB at the original measurement's average level.** For example, an original peak at +8 dB with a combined cut of 6 dB gives a predicted level of +2 dB.

| Trace | Meaning |
| --- | --- |
| Green | Original measurement by default. With **Apply EQ** selected and matching settings, this shows the recording processed by the three filters. |
| Gray | Original measurement for direct comparison while green shows the filtered recording. |
| Orange | Combined gain of the three filters. Overlapping cuts add in dB and can exceed the 18 dB single-band limit. |
| Purple | **Predicted with EQ** adds the orange gain to the original response at each frequency. It appears when editing a completed measurement or previewing a cut with the filtered recording hidden. Hover to compare measured and predicted values. |

After you edit a band, the app hides the old filtered result. The prediction updates immediately. Run a fresh measurement to compare the recording processed with the new settings. The prediction uses steady-state filter gain. The measured result can differ because the sweep changes frequency while the filters and room are responding.

## Choosing the number of cuts and Q

Start with one repeatable bass peak. Add a second or third band only for another distinct peak that remains audible. Leave unused bands at 0 dB. Repeating sweeps at a single point improves repeatability. To check whether a correction helps across the listening area, run separate measurements with the microphone slightly to either side of the usual head position.

Start with a modest cut, for example −3 dB at Q 4. Adjust Q until the width of the orange dip matches the excess above nearby frequencies. For a −6 dB cut centered at 60 Hz with Q 6, the two −3 dB points are approximately 10 Hz apart. At Q 20 they are about 3 Hz apart. As a practical approximation in this frequency range, Q equals center frequency divided by width at half the cut in dB. [RBJ bandwidth convention](https://www.w3.org/TR/audio-eq-cookbook/)

For routine adjustments, try Q 2–10. Reserve Q 10–20 for narrow peaks whose frequency and width repeat reliably. Above about 200 Hz, check nearby positions especially carefully before applying a narrow correction. These are starting suggestions. The app allows Q 0.5–20. Listen to the result at matched volume and check the total cut where bands overlap. [Room EQ Wizard filter guidance](https://www.roomeqwizard.com/help/help_en-GB/html/eqwindow.html)

## What the graph measures

The playback path sends the same timing chirp and sweep to the first two output channels, or the single channel on a mono device. The first microphone channel passes through a fourth-order 1 kHz Butterworth low-pass filter. The analyzer then tracks two signals in parallel, one before and one after the three EQ sections. Both use the same timing estimate from the original recording. Apply EQ switches the displayed measurement immediately. To test a player EQ acoustically, route the sweep through that EQ and leave the analyzer's Apply EQ off.

The tracker estimates delay by matching the 120 ms chirp. It projects samples onto sine and cosine references at the known sweep phase using a centered, tapered two-cycle window. It reports 761 points spaced 0.5 Hz apart. The spacing describes the display grid. Very narrow resonances can be broadened or displaced by the finite sweep speed and room decay.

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

## Build and test on Windows

Install Rust with the MSVC toolchain, Visual Studio C++ Build Tools, a Windows SDK, and WebView2 Runtime. From the project root run

```powershell
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
.\src-tauri\target\release\room-modes.exe
```

The Windows app uses Tauri 2 and native Rust audio processing. The build embeds the HTML, CSS and JavaScript in [ui](ui). Rebuild the executable after interface changes.
