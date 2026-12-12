use std::f64::consts::TAU;

pub const POINTS: usize = 761;
pub const DURATION: f64 = 12.0;
const LEAD: f64 = 0.40;
const PILOT: f64 = 0.12;
const END: f64 = DURATION + 0.05;

fn slope() -> f64 {
    (400.0_f64 / 20.0).ln() / DURATION
}

fn phase(t: f64) -> f64 {
    let k = slope();
    let inside = t.clamp(0., DURATION);
    TAU * (20.0 * (k * inside).exp_m1() / k + 20.0 * t.min(0.) + 400.0 * (t - DURATION).max(0.))
}

// Brief descending timing chirp, followed by silence before the 20 Hz lead-in.
fn pilot(t: f64) -> f32 {
    let fade = (t.min(PILOT - t) / 0.01).clamp(0., 1.);
    (0.06 * fade * (TAU * t * (400. - 180. * t / PILOT)).sin()) as f32
}

pub fn sweep(rate: usize) -> Vec<f32> {
    (0..((END + LEAD) * rate as f64).round() as usize)
        .map(|i| {
            let time = i as f64 / rate as f64;
            if time < PILOT {
                return pilot(time);
            }
            let t = time - LEAD;
            let fade = ((t + 0.12).min(END - t) / 0.02).clamp(0., 1.);
            (0.1 * fade * phase(t).sin()) as f32
        })
        .collect()
}

// Fourth-order Butterworth, two bilinear-transformed second-order sections.
pub fn low_pass(rate: usize) -> impl FnMut(f32) -> f32 {
    let k = (TAU * 500.0 / rate as f64).tan();
    let mut stages = [0.5411961001, 1.3065629649].map(|q| {
        let scale = 1.0 / (1.0 + k / q + k * k);
        (
            k * k * scale,
            2.0 * (k * k - 1.0) * scale,
            (1.0 - k / q + k * k) * scale,
            0.0,
            0.0,
        )
    });
    move |sample| {
        let mut x = sample as f64;
        for (gain, a1, a2, z1, z2) in &mut stages {
            let b = x * *gain;
            x = b + *z1;
            *z1 = 2.0 * b - *a1 * x + *z2;
            *z2 = b - *a2 * x;
        }
        x as f32
    }
}

// Match the pilot on the filtered microphone timeline, including the filter delay.
// A coarse search followed by local refinement avoids a full-rate scan.
fn arrival(samples: &[f32], rate: usize) -> usize {
    let stride = (rate / 6000).max(1);
    let template: Vec<_> = (0..(rate as f64 * PILOT) as usize)
        .step_by(stride)
        .map(|i| pilot(i as f64 / rate as f64))
        .collect();
    let score = |offset: usize| {
        template
            .iter()
            .enumerate()
            .map(|(i, x)| x * samples[offset + i * stride])
            .sum::<f32>()
            .abs()
    };
    let last = rate * 4 / 10;
    let coarse = (0..=last)
        .step_by(stride)
        .map(|i| (i, score(i)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0;
    (coarse.saturating_sub(stride)..=(coarse + stride).min(last))
        .map(|i| (i, score(i)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0
}

pub struct Tracker {
    rate: usize,
    origin: Option<usize>,
    pub next: usize,
}

impl Tracker {
    pub fn new(rate: usize) -> Self {
        Self {
            rate,
            origin: None,
            next: 0,
        }
    }

    pub fn align_with(&mut self, reference: &Self) {
        self.origin = reference.origin;
    }

    // Fit sine and cosine at the known sweep phase. Center the window on the
    // requested frequency so waiting for samples does not shift the frequency.
    pub fn advance(&mut self, samples: &[f32], sum: &mut [f64], pass: u32, levels: &mut Vec<f32>) {
        if samples.len() < self.rate * 55 / 100 {
            return;
        }
        let rate = self.rate as f64;
        let origin = *self
            .origin
            .get_or_insert_with(|| arrival(samples, self.rate));
        while self.next < POINTS {
            let hz = 20. + self.next as f64 * 0.5;
            let time = (hz / 20.).ln() / slope();
            let center = origin + ((LEAD + time) * rate).round() as usize;
            let radius = (rate / hz).round() as usize;
            if samples.len() <= center + radius {
                break;
            }
            let mut sine = 0.;
            let mut cosine = 0.;
            let mut weight = 0.;
            for (j, &sample) in samples[center - radius..=center + radius]
                .iter()
                .enumerate()
            {
                let delta = j as f64 - radius as f64;
                let w = 1. + (TAU * 0.5 * delta / radius as f64).cos();
                let (s, c) = phase(time + delta / rate).sin_cos();
                sine += w * sample as f64 * s;
                cosine += w * sample as f64 * c;
                weight += w;
            }
            let power = 4. * (sine * sine + cosine * cosine) / (weight * weight);
            sum[self.next] += power;
            let db = (10. * (sum[self.next] / pass as f64).max(1e-16).log10()) as f32;
            if self.next == levels.len() {
                levels.push(db);
            } else {
                levels[self.next] = db;
            }
            self.next += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_shape() {
        for rate in [44100, 48000, 96000] {
            let gain = |hz: f64| {
                let mut filter = low_pass(rate);
                let energy: f32 = (0..rate)
                    .map(|i| filter((TAU * hz * i as f64 / rate as f64).sin() as f32))
                    .skip(rate / 2)
                    .map(|x| x * x)
                    .sum();
                10.0 * (energy * 4.0 / rate as f32).log10()
            };
            assert!(gain(400.) > -0.01);
            assert!((gain(1000.) + 3.01).abs() < 0.02);
            assert!(gain(4000.) - gain(2000.) < -24.);
        }
    }

    fn recording(rate: usize, delay: usize, gain: f32) -> Vec<f32> {
        let mut samples = vec![0.; delay];
        samples.extend(sweep(rate).into_iter().map(|x| x * gain));
        samples.into_iter().map(low_pass(rate)).collect()
    }

    #[test]
    fn tracking_and_incremental_averaging() {
        let mut sum = vec![0.; POINTS];
        let mut levels = Vec::new();
        for (pass, rate, delay) in [(1, 44100, 5600), (2, 48000, 12789)] {
            let samples = recording(rate, delay, pass as f32);
            let mut tracker = Tracker::new(rate);
            let before = levels.clone();
            tracker.advance(&samples[..rate * 6], &mut sum, pass, &mut levels);
            let end = tracker.next;
            assert!(end > 50 && end < 150);
            if pass == 2 {
                assert_eq!(levels[end..], before[end..]);
            }
            let frozen = levels[..end].to_vec();
            tracker.advance(&samples, &mut sum, pass, &mut levels);
            assert_eq!(levels[..end], frozen);
            assert_eq!(tracker.next, POINTS);
            let target = if pass == 1 { -20. } else { -16.0206 };
            assert!(levels.iter().all(|db| (db - target).abs() < 0.05));
        }
    }

    #[test]
    fn delayed_peak_is_assigned_to_the_right_frequency() {
        let rate = 48000;
        let delay = 11341;
        let mut samples = recording(rate, delay, 1.);
        let peak_time = LEAD + (320.0_f64 / 20.).ln() / slope();
        for (i, sample) in samples[delay..].iter_mut().enumerate() {
            let dt = i as f64 / rate as f64 - peak_time;
            *sample *= 1. + (-2000. * dt * dt).exp() as f32;
        }
        let mut levels = Vec::new();
        Tracker::new(rate).advance(&samples, &mut [0.; POINTS], 1, &mut levels);
        let peak = levels
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert_eq!(20. + peak as f64 / 2., 320.);
    }
}
