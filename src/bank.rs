//! Read one TKB1 bank at pack selection time. See tools/import_packs.py.
use crate::audio::Clip;
use std::collections::HashMap;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

#[derive(Default)]
pub struct Bank(HashMap<u32, Key>);

struct Key {
    position: f32,
    phases: [Vec<Clip>; 2],
}

fn word(bytes: &mut &[u8]) -> io::Result<u16> {
    let mut data = [0; 2];
    bytes.read_exact(&mut data)?;
    Ok(u16::from_le_bytes(data))
}

impl Bank {
    pub fn load(path: &Path) -> io::Result<Self> {
        Self::parse(&std::fs::read(path)?)
    }

    fn parse(mut bytes: &[u8]) -> io::Result<Self> {
        let invalid = || io::Error::new(ErrorKind::InvalidData, "Invalid Ticky keyboard bank");
        bytes = bytes.strip_prefix(b"TKB1").ok_or_else(invalid)?;
        let count = word(&mut bytes)?;
        let takes = word(&mut bytes)?;
        if count != 104 || takes != 12 {
            return Err(invalid());
        }
        let mut keys = HashMap::with_capacity(count.into());
        let mut press_energy = 0.0_f64;
        let mut press_frames = 0_usize;
        for _ in 0..count {
            let vk = u32::from(word(&mut bytes)?);
            let position = word(&mut bytes)? as i16 as f32 / 100.0;
            let lengths = [word(&mut bytes)?, word(&mut bytes)?];
            if position.abs() > 1.0 || keys.contains_key(&vk) || lengths.contains(&0) {
                return Err(invalid());
            }
            let mut phases = [Vec::new(), Vec::new()];
            for (clips, frames) in phases.iter_mut().zip(lengths) {
                for _ in 0..takes {
                    let (data, rest) = bytes
                        .split_at_checked(usize::from(frames) * 4)
                        .ok_or_else(invalid)?;
                    bytes = rest;
                    let samples = data
                        .chunks_exact(4)
                        .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
                        .collect();
                    clips.push(Clip {
                        samples,
                        rate: 44100,
                        trim: 1.0,
                    });
                }
            }
            for clip in &phases[0] {
                press_frames += clip.samples.len();
                press_energy += clip.samples.iter().map(|s| f64::from(s * s)).sum::<f64>();
            }
            keys.insert(vk, Key { position, phases });
        }
        if !bytes.is_empty() {
            return Err(invalid());
        }
        // The exported switches average about 0.07 RMS. Use a single trim
        // for the whole bank so releases and quieter takes keep their dynamics.
        let rms = (press_energy / press_frames as f64).sqrt() as f32;
        if !rms.is_finite() {
            return Err(invalid());
        }
        let trim = (0.22 / rms.max(0.001)).clamp(1.0, 4.0);
        for key in keys.values_mut() {
            for clip in key.phases.iter_mut().flatten() {
                clip.trim = trim;
            }
        }
        Ok(Self(keys))
    }

    pub fn lookup(&self, vk: u32, up: bool) -> Option<(&[Clip], f32)> {
        // Generic modifiers can arrive instead of their left/right variants.
        let code = match vk {
            16 => 160,
            17 => 162,
            18 => 164,
            _ => vk,
        };
        let key = self.0.get(&code).or_else(|| self.0.get(&9))?;
        Some((&key.phases[usize::from(up)], key.position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_profiles_have_complete_finite_samples() {
        let layout = crate::keyboard::layout(true);
        assert_eq!(layout.len(), 104);
        let preview_keys: std::collections::HashSet<_> =
            layout.into_iter().map(|key| key.code as u32).collect();
        let mut count = 0;
        for pack in crate::packs::load_packs() {
            let Some(file) = pack.manifest.bank else {
                continue;
            };
            let bank = Bank::load(&pack.dir.join(file)).unwrap();
            assert_eq!(bank.0.len(), 104);
            assert_eq!(preview_keys, bank.0.keys().copied().collect());
            assert_eq!(bank.lookup(65, false).unwrap().1, -0.66);
            for key in bank.0.values() {
                for phase in &key.phases {
                    assert_eq!(phase.len(), 12);
                    for clip in phase {
                        assert!(clip.samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
                        assert!(clip.samples.iter().any(|s| s.abs() > 0.001));
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 29952);
    }

    #[test]
    fn truncated_banks_are_rejected() {
        assert!(Bank::parse(b"TKB1h\0\x0c\0").is_err());
    }
}
