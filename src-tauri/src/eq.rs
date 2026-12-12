use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;
use std::io::Write;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Band {
    frequency_hz: f64,
    gain_db: f64,
    q: f64,
}

pub type Bands = [Band; 3];

pub fn validate(bands: &Bands) -> Result<(), String> {
    for band in bands {
        if !(20.0..=400.0).contains(&band.frequency_hz)
            || !(-18.0..=0.0).contains(&band.gain_db)
            || !(0.5..=20.0).contains(&band.q)
        {
            return Err("EQ settings outside supported range".into());
        }
    }
    Ok(())
}

// RBJ peaking EQ, normalized by a0, transposed direct form II.
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn new(band: Band, rate: usize) -> Self {
        let a = 10f64.powf(band.gain_db / 40.);
        let w = TAU * band.frequency_hz / rate as f64;
        let alpha = w.sin() / (2. * band.q);
        let a0 = 1. + alpha / a;
        Self {
            b0: (1. + alpha * a) / a0,
            b1: -2. * w.cos() / a0,
            b2: (1. - alpha * a) / a0,
            a2: (1. - alpha / a) / a0,
            z1: 0.,
            z2: 0.,
        }
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        // The middle numerator and denominator coefficients are identical.
        self.z1 = self.b1 * (x - y) + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    fn gain(&self, w: f64) -> f64 {
        let (sin, cos) = w.sin_cos();
        let power = |first: f64, last: f64| {
            ((first + last) * cos + self.b1).powi(2) + ((first - last) * sin).powi(2)
        };
        10. * (power(self.b0, self.b2) / power(1., self.a2)).log10()
    }
}

pub fn cascade(rate: usize, bands: Bands) -> impl FnMut(f32) -> f32 {
    let mut filters = bands.map(|b| Biquad::new(b, rate));
    move |sample| {
        let mut x = sample as f64;
        for filter in &mut filters {
            x = filter.process(x);
        }
        x as f32
    }
}

#[tauri::command]
pub fn eq_curve(bands: Bands, rate: u32) -> Result<Vec<f64>, String> {
    validate(&bands)?;
    if rate < 8000 {
        return Err("Unsupported input sample rate".into());
    }
    let filters = bands.map(|b| Biquad::new(b, rate as usize));
    Ok((0..=1520)
        .map(|i| {
            let w = TAU * (20. + i as f64 / 4.) / rate as f64;
            filters.iter().map(|f| f.gain(w)).sum()
        })
        .collect())
}

fn preset(bands: Bands) -> String {
    serde_json::json!({
        "version":1,
        "type":"rbj-peaking-eq",
        "bands":bands
    })
    .to_string()
}

#[tauri::command]
pub async fn save_eq(bands: Bands) -> Result<Option<String>, String> {
    validate(&bands)?;
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_title("Save EQ preset")
        .add_filter("JSON", &["json"])
        .set_file_name("room-modes.json")
        .save_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path();
    let folder = path.parent().ok_or("Select a folder for the preset")?;
    let mut tmp = tempfile::NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
    tmp.write_all(preset(bands).as_bytes())
        .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(Some(path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plotted_response_matches_filtered_audio() {
        let band = Band {
            frequency_hz: 63.,
            gain_db: -6.,
            q: 7.,
        };
        let flat = Band {
            gain_db: 0.,
            ..band
        };
        let bands = [band, flat, flat];
        for rate in [44100, 48000, 96000] {
            let curve = eq_curve(bands, rate).unwrap();
            assert!((curve[172] + 6.).abs() < 1e-8);
            for hz in [63, 70] {
                let mut signal: Vec<_> = (0..rate * 2)
                    .map(|i| (TAU * hz as f64 * i as f64 / rate as f64).sin() as f32)
                    .collect();
                let mut filter = cascade(rate as usize, bands);
                for x in &mut signal {
                    *x = filter(*x);
                }
                let power: f64 = signal[rate as usize..]
                    .iter()
                    .map(|x| (*x as f64).powi(2))
                    .sum();
                let measured = 10. * (2. * power / rate as f64).log10();
                assert!((measured - curve[(hz - 20) * 4]).abs() < 0.001);
            }
        }
    }

    #[test]
    fn preset_preserves_parameters_and_cuts_add() {
        let bands = [Band {
            frequency_hz: 125.5,
            gain_db: -3.5,
            q: 4.2,
        }; 3];
        let json: serde_json::Value = serde_json::from_str(&preset(bands)).unwrap();
        assert_eq!(
            json["bands"][2],
            serde_json::json!({"frequencyHz":125.5,"gainDb":-3.5,"q":4.2})
        );
        assert!((eq_curve(bands, 48000).unwrap()[422] + 10.5).abs() < 1e-7);
    }
}
