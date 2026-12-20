use serde::Serialize;
use serde_json::Value;

const FRAME_MS: f32 = 10.0;

#[derive(Clone, Debug, Serialize)]
pub struct PauseSettings {
    pub enabled: bool,
    pub comma_target_ms: u32,
    pub sentence_target_ms: u32,
    pub sentence_min_ms: u32,
    pub paragraph_target_ms: u32,
    pub paragraph_min_ms: u32,
    pub max_ms: u32,
    pub em_dash_ms: u32,
    pub paren_ms: u32,
    pub long_comma_words: u32,
    pub long_comma_ms: u32,
}

impl Default for PauseSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            comma_target_ms: 120,
            sentence_target_ms: 350,
            sentence_min_ms: 250,
            paragraph_target_ms: 500,
            paragraph_min_ms: 800,
            max_ms: 2000,
            em_dash_ms: 200,
            paren_ms: 350,
            long_comma_words: 12,
            long_comma_ms: 250,
        }
    }
}

fn number(value: Option<&Value>, fallback: u32, low: u32, high: u32) -> u32 {
    match value {
        Some(Value::Number(n)) => n.as_u64().unwrap_or(fallback as u64) as u32,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(fallback),
        Some(Value::Bool(false)) => 0,
        _ => fallback,
    }
    .clamp(low, high)
}

impl PauseSettings {
    pub fn from_value(value: Option<&Value>, default_enabled: bool) -> Self {
        let mut settings = Self::default();
        settings.enabled = default_enabled;
        let Some(value) = value else {
            return settings;
        };
        settings.enabled = match value.get("enabled") {
            Some(Value::Bool(flag)) => *flag,
            _ => default_enabled,
        };
        settings.comma_target_ms = number(value.get("comma_target_ms"), 120, 0, 1000);
        settings.sentence_target_ms = number(value.get("sentence_target_ms"), 350, 0, 1500);
        settings.sentence_min_ms = number(value.get("sentence_min_ms"), 250, 0, 1500);
        settings.paragraph_target_ms = number(value.get("paragraph_target_ms"), 500, 0, 2000);
        settings.paragraph_min_ms = number(value.get("paragraph_min_ms"), 800, 0, 3000);
        settings.max_ms = number(value.get("max_ms"), 2000, 20, 5000);
        settings.em_dash_ms = number(value.get("em_dash_ms"), 200, 0, 1000);
        settings.paren_ms = number(value.get("paren_ms"), 350, 0, 1500);
        settings.long_comma_words = number(value.get("long_comma_words"), 12, 0, 100);
        settings.long_comma_ms = number(value.get("long_comma_ms"), 250, 0, 2000);
        settings
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    fn wanted_ms(&self, duration_ms: f32) -> u32 {
        if duration_ms < self.sentence_min_ms as f32 {
            self.comma_target_ms
        } else if duration_ms < self.paragraph_min_ms as f32 {
            self.sentence_target_ms
        } else {
            self.paragraph_target_ms
        }
    }

    pub fn shorten(&self, audio: &[f32], rate: u32) -> Vec<f32> {
        if !self.enabled
            || audio.is_empty()
            || rate == 0
            || self.comma_target_ms == 0
            || self.max_ms < self.sentence_min_ms
        {
            return audio.to_vec();
        }
        let frame = ((rate as f32 * FRAME_MS / 1000.0) as usize).max(1);
        let count = audio.len() / frame;
        if count < 3 {
            return audio.to_vec();
        }
        let mut rms = Vec::with_capacity(count);
        let mut peak = 0.0f32;
        for index in 0..count {
            let slice = &audio[index * frame..(index + 1) * frame];
            let value = (slice.iter().map(|s| s * s).sum::<f32>() / frame as f32).sqrt();
            peak = peak.max(value);
            rms.push(value);
        }
        if peak <= 1e-6 {
            return audio.to_vec();
        }
        let threshold = (peak * 0.015).max(0.0015);

        let mut out = Vec::with_capacity(audio.len());
        let mut kept = 0;
        let mut index = 0;
        while index < count {
            if rms[index] >= threshold {
                index += 1;
                continue;
            }
            let from = index;
            while index < count && rms[index] < threshold {
                index += 1;
            }
            let run = (index - from) as f32 * FRAME_MS;
            if from == 0
                || index == count
                || run < self.sentence_min_ms as f32
                || run > self.max_ms as f32
            {
                continue;
            }
            let keep = ((self.wanted_ms(run) as f32 / FRAME_MS).round() as usize).max(1);
            if index - from > keep {
                out.extend_from_slice(&audio[kept..(from + keep) * frame]);
                kept = index * frame;
            }
        }
        if kept == 0 {
            return audio.to_vec();
        }
        out.extend_from_slice(&audio[kept..]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_internal_silence_is_shortened() {
        let rate = 24_000u32;
        let mut audio = vec![0.2f32; rate as usize / 2];
        audio.extend(std::iter::repeat(0.0).take(rate as usize / 2));
        audio.extend(std::iter::repeat(0.2).take(rate as usize / 2));
        let settings = PauseSettings::default();
        let short = settings.shorten(&audio, rate);
        assert_eq!(short.len(), audio.len() - 3600);

        let mut audio = vec![0.2f32; rate as usize / 2];
        audio.extend(std::iter::repeat(0.0).take(rate as usize / 2));
        assert_eq!(settings.shorten(&audio, rate).len(), audio.len());
    }

    #[test]
    fn settings_round_trip_through_json() {
        let settings = PauseSettings::from_value(
            Some(&serde_json::json!({
                "enabled": false, "comma_target_ms": 90, "max_ms": 9000
            })),
            true,
        );
        assert!(!settings.enabled);
        assert_eq!(settings.comma_target_ms, 90);
        assert_eq!(settings.max_ms, 5000);
        assert_eq!(settings.sentence_target_ms, 350);
        assert_eq!(
            PauseSettings::from_value(Some(&settings.to_value()), true).to_value(),
            settings.to_value()
        );
    }
}
