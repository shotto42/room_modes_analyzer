const { invoke } = window.__TAURI__.core;
const canvas = document.querySelector("canvas");
const ctx = canvas.getContext("2d");
const element = id => document.getElementById(id);
const start = element("start");
const statusLine = element("status");
let count = 3;
let busy = false;
let cursor;
let sweepHz;
const speakers = element("speakers");
const channel = element("channel");
const mic = element("mic");

const enabled = element("enabled");
const hint = element("hint");
const help = hint.textContent;
const bands = [60, 120, 240].map(frequencyHz => ({ frequencyHz, gainDb: 0, q: 4 }));
let traces = [[], []];
let measuredBands;
let curve = [];
let rate;
let curveRequest = 0;
let rateRequest = 0;
let active = 0;
let drag;
let axes;
const points = [];
const labels = [];

async function updateCurve() {
  const id = ++curveRequest;
  if (!rate) {
    curve = [];
    draw();
    return;
  }
  try {
    const values = await invoke("eq_curve", { bands, rate });
    if (id === curveRequest) {
      curve = values;
      draw();
    }
  } catch (error) {
    if (id === curveRequest) hint.textContent = String(error);
  }
}

async function inputRate() {
  const id = ++rateRequest;
  ++curveRequest;
  rate = undefined;
  curve = [];
  if (!mic.value) return draw();
  try {
    const hz = await invoke("input_rate", { inputDevice: JSON.parse(mic.value) });
    if (id !== rateRequest) return;
    rate = hz;
    updateCurve();
  } catch (error) {
    if (id === rateRequest) {
      hint.textContent = String(error);
      draw();
    }
  }
}

function clamp(value, min, max) {
  return Math.min(max, Math.max(min, value));
}

function edit(index, change) {
  if (busy) return;
  active = index;
  const band = bands[index];
  Object.assign(band, change);
  const lower = index === 0 ? 20 : bands[index - 1].frequencyHz + 0.5;
  const upper = index === bands.length - 1 ? 400 : bands[index + 1].frequencyHz - 0.5;
  band.frequencyHz = clamp(Math.round(band.frequencyHz * 2) / 2, lower, upper);
  band.gainDb = clamp(Math.round(band.gainDb * 10) / 10, -18, 0);
  band.q = clamp(Math.round(band.q * 10) / 10, 0.5, 20);
  hint.textContent = help;
  draw();
  updateCurve();
}

bands.forEach((band, index) => {
  const point = document.createElement("button");
  const label = document.createElement("button");
  points.push(point);
  labels.push(label);
  element("points").append(point);
  element("bands").append(label);
  point.textContent = index + 1;
  point.onpointerdown = event => {
    if (busy || event.button !== 0) return;
    active = index;
    cursor = undefined;
    drag = { ...axes, x: event.clientX, y: event.clientY, ...band };
    point.setPointerCapture(event.pointerId);
    draw();
  };
  point.onpointermove = event => {
    if (!drag || !point.hasPointerCapture(event.pointerId)) return;
    edit(index, {
      frequencyHz: drag.frequencyHz + (event.clientX - drag.x) * drag.hzPerPixel,
      gainDb: drag.gainDb - (event.clientY - drag.y) * drag.dbPerPixel
    });
  };
  point.onlostpointercapture = () => { drag = undefined; draw(); };
  label.onclick = () => { active = index; draw(); point.focus(); };
  for (const control of [point, label]) {
    control.onwheel = event => {
      event.preventDefault();
      edit(index, { q: band.q - Math.sign(event.deltaY) * (event.shiftKey ? 1 : 0.1) });
    };
    control.onkeydown = event => {
      const changes = {
        ArrowLeft: { frequencyHz: band.frequencyHz - 0.5 },
        ArrowRight: { frequencyHz: band.frequencyHz + 0.5 },
        ArrowUp: { gainDb: band.gainDb + 0.1 },
        ArrowDown: { gainDb: band.gainDb - 0.1 },
        PageUp: { q: band.q + 0.1 },
        PageDown: { q: band.q - 0.1 },
        Delete: { gainDb: 0 }
      };
      if (changes[event.key]) {
        event.preventDefault();
        edit(index, changes[event.key]);
      }
    };
  }
});

element("save").onclick = async () => {
  const save = element("save");
  save.disabled = true;
  try {
    const path = await invoke("save_eq", { bands });
    if (path) hint.textContent = "Saved " + path;
  } catch (error) {
    hint.textContent = String(error);
  } finally {
    save.disabled = false;
  }
};
enabled.onchange = draw;

function relativeResponses([original, filtered]) {
  if (!original.length) return [[], []];
  const reference = original.reduce((sum, db) => sum + db, 0) / original.length;
  const relative = db => db - reference;
  return [original.map(relative), filtered.map(relative)];
}

function predictedResponse(measured, gain) {
  // Both grids start at 20 Hz. EQ gain has twice the measurement resolution.
  if (!measured.length || gain.length < 2 * measured.length - 1) return [];
  return measured.map((db, i) => db + gain[2 * i]);
}

function draw() {
  const match = measuredBands === JSON.stringify(bands);
  const filtered = enabled.checked && match && !drag;
  const [original, withEq] = relativeResponses(traces);
  const response = filtered ? withEq : original;
  element("comparison").hidden = !filtered || !response.length;
  element("trace").textContent = filtered ? "With EQ (dB)" : "Measured (dB)";
  const preview = !busy && !filtered && (drag || bands.some(band => band.gainDb < 0))
    ? predictedResponse(original, curve) : [];
  element("prediction").hidden = !preview.length;
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const ratio = window.devicePixelRatio;
  canvas.width = width * ratio;
  canvas.height = height * ratio;
  ctx.scale(ratio, ratio);
  const left = 42, right = width - 18, top = 14, bottom = height - 30;
  const low = Math.min(-18, ...response, ...original, ...curve, ...preview) - 1;
  const high = Math.max(6, ...response, ...original, ...preview) + 2;
  const step = [1, 2, 3, 5, 10, 15, 20, 30, 50, 100].find(
    value => (high - low) / value <= Math.max(4, Math.min(10, (bottom - top) / 32))
  ) || 100;
  const min = Math.min(drag?.min ?? Infinity, Math.floor(low / step) * step);
  const max = Math.max(drag?.max ?? -Infinity, Math.ceil(high / step) * step);
  const x = hz => left + (hz - 20) / 380 * (right - left);
  const y = db => top + (max - db) / (max - min) * (bottom - top);
  function line(a, b, c, d, color = "#2b3541") {
    ctx.strokeStyle = color;
    ctx.beginPath();
    ctx.moveTo(a, b);
    ctx.lineTo(c, d);
    ctx.stroke();
  }
  ctx.fillStyle = "#a1afbf";
  ctx.font = "12px Consolas, monospace";
  ctx.textAlign = "right";
  for (let db = min; db <= max; db += step) {
    line(left, y(db), right, y(db), db === 0 ? "#516274" : "#2b3541");
    ctx.fillText(db > 0 ? "+" + db : db, left - 10, y(db) + 4);
  }
  ctx.textAlign = "center";
  for (let hz = 20; hz <= 400; hz += 20) {
    line(x(hz), top, x(hz), bottom);
    if (width > 800 || hz === 20 || hz % 40 === 0)
      ctx.fillText(hz, x(hz), bottom + 20);
  }
  element("reading").textContent = "20 – 400 Hz";
  if (sweepHz !== undefined) {
    line(x(sweepHz), top, x(sweepHz), bottom, "#ffbf91");
    element("reading").textContent = sweepHz.toFixed(1) + " Hz";
  }
  axes = { min, max, hzPerPixel: 380 / (right - left), dbPerPixel: (max - min) / (bottom - top) };
  function plot(values, spacing, color, thickness) {
    if (!values.length) return;
    ctx.beginPath();
    values.forEach((db, i) => ctx.lineTo(x(20 + i * spacing), y(db)));
    ctx.strokeStyle = color;
    ctx.lineWidth = thickness;
    ctx.stroke();
  }
  if (filtered) plot(original, 0.5, "#8094ae", 1.4);
  plot(response, 0.5, "#63e7bf", 1.8);
  plot(preview, 0.5, "#c2a2ff", 1.8);
  plot(curve, 0.25, "#ffbf78", 1.6);
  bands.forEach((band, i) => {
    const point = points[i];
    point.style.left = x(band.frequencyHz) + "px";
    point.style.top = y(band.gainDb) + "px";
    const text = band.frequencyHz + " Hz  " + band.gainDb.toFixed(1) + " dB  Q " + band.q.toFixed(1);
    point.setAttribute("aria-label", "Band " + (i + 1) + " " + text);
    if (labels[i].dataset.value !== text) {
      labels[i].innerHTML = "<b>" + (i + 1) + "</b>" + text;
      labels[i].dataset.value = text;
    }
    for (const control of [point, labels[i]]) {
      control.classList.toggle("active", active === i);
      control.disabled = busy;
    }
  });
  if (response.length && !busy && !drag && cursor >= left && cursor <= right) {
    const index = Math.round((cursor - left) / (right - left) * 760);
    const hz = 20 + index / 2;
    const db = response[index];
    line(x(hz), top, x(hz), bottom, "#adc4d2");
    ctx.fillStyle = "#fff";
    ctx.beginPath();
    ctx.arc(x(hz), y(db), 4, 0, Math.PI * 2);
    ctx.fill();
    element("reading").textContent = hz.toFixed(1) + " Hz   /   " + db.toFixed(1) + " dB";
    if (preview.length) {
      element("reading").textContent += "   /   Predicted " + preview[index].toFixed(1) + " dB";
    }
  }
}
new ResizeObserver(draw).observe(canvas);
canvas.onpointermove = event => { cursor = event.offsetX; draw(); };
canvas.onpointerleave = () => { cursor = undefined; draw(); };

function populate(select, names, preferred) {
  const previous = select.value;
  const seen = new Map();
  select.replaceChildren();
  for (const name of names) {
    const index = seen.get(name) || 0;
    seen.set(name, index + 1);
    const label = index ? name + " (" + (index + 1) + ")" : name;
    select.add(new Option(label, JSON.stringify([name, index])));
  }
  select.value = previous || JSON.stringify([preferred, 0]);
  if (select.selectedIndex < 0 && names.length) {
    select.add(new Option("Select a device", ""), 0);
    select.selectedIndex = 0;
  }
  if (!names.length) select.add(new Option("No device connected", ""));
}

async function devices() {
  try {
    const [inputs, input, outputs, output] = await invoke("device_names");
    if (busy) return;
    populate(mic, inputs, input);
    populate(speakers, outputs, output);
    inputRate();
  } catch (error) {
    if (busy) return;
    for (const select of [mic, speakers]) select.replaceChildren(new Option("Unavailable", ""));
    statusLine.textContent = String(error);
  }
  controls();
}
mic.onchange = () => { controls(); inputRate(); };
speakers.onchange = controls;

function controls() {
  for (const select of [mic, speakers, channel]) select.disabled = busy || !select.options?.length;
  start.disabled = !mic.value || !speakers.value;
  element("count").value = count;
  element("minus").disabled = busy || count === 1;
  element("plus").disabled = busy || count === 10;
  start.textContent = busy ? "Stop" : "Start";
  start.classList.toggle("busy", busy);
}
function configure(delta) {
  count += delta;
  controls();
  statusLine.className = "";
  statusLine.textContent = "Mic at ear height · About " + count * 13 + " seconds";
}
element("minus").onclick = () => configure(-1);
element("plus").onclick = () => configure(1);
window.onfocus = () => { if (!busy) devices(); };
devices();
configure(0);

start.onclick = async () => {
  if (busy) {
    start.disabled = true;
    await invoke("cancel");
    return;
  }
  const previous = traces;
  const outputChannel = channel.value;
  const previousBands = measuredBands;
  measuredBands = JSON.stringify(bands);
  const previousLegend = element("legend").textContent;
  traces = [[], []];
  busy = true;
  controls();
  element("legend").textContent = "Live · Auto scale";
  statusLine.className = "";
  statusLine.textContent = "Starting audio…";
  draw();
  const updates = new window.__TAURI__.core.Channel();
  updates.onmessage = ([n, offset, delta, actualRate]) => {
    if (rate !== actualRate) {
      ++rateRequest;
      rate = actualRate;
      updateCurve();
    }
    delta.forEach((values, i) => traces[i].splice(offset, values.length, ...values));
    sweepHz = 20 + Math.max(0, offset + delta[0].length - 1) / 2;
    statusLine.textContent = "Measuring sweep " + n + " of " + count;
    element("legend").textContent = n === 1 ? "Live · First sweep" : "Live · Averaging " + n + " sweeps";
    draw();
  };
  try {
    traces = await invoke("measure", {
      count, bands, updates, outputChannel,
      microphone: JSON.parse(mic.value),
      outputDevice: JSON.parse(speakers.value)
    });
    element("legend").textContent = outputChannel + " · " + count + (count === 1 ? " sweep" : " sweeps averaged");
    draw();
    statusLine.textContent = "Complete. Move over the curve to read the level at each frequency.";
  } catch (error) {
    traces = previous;
    measuredBands = previousBands;
    element("legend").textContent = previousLegend;
    statusLine.className = error === "Cancelled" ? "" : "error";
    statusLine.textContent = String(error) + (previous[0].length ? " · Showing previous result" : "");
  } finally {
    updates.onmessage = () => {};
    sweepHz = undefined;
    busy = false;
    controls();
    draw();
    devices();
  }
};



