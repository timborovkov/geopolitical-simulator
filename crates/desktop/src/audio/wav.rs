//! Reads the two kinds of WAV file the game ships: 16-bit PCM and four-bit IMA ADPCM.

/// Sound ready to mix. Stereo frames are interleaved.
#[derive(Debug)]
pub struct Clip {
    pub rate: u32,
    pub channels: usize,
    pub samples: Vec<i16>,
}
impl Clip {
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels
    }
    /// One frame as left and right, or silence outside the clip.
    pub fn frame(&self, at: usize) -> [f32; 2] {
        let start = at * self.channels;
        match self.samples.get(start..start + self.channels) {
            Some([one]) => [f32::from(*one) / 32768.0; 2],
            Some([left, right, ..]) => [f32::from(*left) / 32768.0, f32::from(*right) / 32768.0],
            _ => [0.0; 2],
        }
    }
}
const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
const SHIFT: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

fn half(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}
fn word(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}
/// `None` if the file is damaged or of another kind.
pub fn read(data: &[u8]) -> Option<Clip> {
    if data.get(..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut form, mut fact, mut body) = (None, None, None);
    let mut at = 12;
    while let (Some(name), Some(size)) = (data.get(at..at + 4), word(data, at + 4)) {
        let size = size as usize;
        let chunk = data.get(at + 8..(at + 8).checked_add(size)?)?;
        match name {
            b"fmt " => form = Some(chunk),
            b"fact" => fact = word(chunk, 0),
            b"data" => body = Some(chunk),
            _ => {}
        }
        at += 8 + size + size % 2;
    }
    let (form, body) = (form?, body?);
    let channels = usize::from(half(form, 2)?);
    let rate = word(form, 4)?;
    let block = usize::from(half(form, 12)?);
    if !(1..=2).contains(&channels) || !(8_000..=192_000).contains(&rate) {
        return None;
    }
    let samples = match (half(form, 0)?, half(form, 14)?) {
        (1, 16) => body
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect(),
        (17, 4) if block > 4 * channels && block.is_multiple_of(4 * channels) => {
            let mut samples = unpack(body, block, channels);
            samples.truncate(fact? as usize * channels);
            samples
        }
        _ => return None,
    };
    Some(Clip {
        rate,
        channels,
        samples,
    })
}
fn unpack(body: &[u8], block: usize, channels: usize) -> Vec<i16> {
    let head = 4 * channels;
    let per_block = (block - head) * 2 / channels + 1;
    let mut out = Vec::with_capacity(body.len() / block * per_block * channels);
    for part in body.chunks_exact(block) {
        let start = out.len();
        out.resize(start + per_block * channels, 0);
        for c in 0..channels {
            let mut value = i32::from(i16::from_le_bytes([part[c * 4], part[c * 4 + 1]]));
            let mut index = i32::from(part[c * 4 + 2]).min(88);
            let mut place = start + c;
            out[place] = value as i16;
            // Four bytes of each channel in turn, the low half of a byte first.
            for bytes in part[head + c * 4..].chunks(head) {
                for byte in bytes.iter().take(4) {
                    for code in [byte & 15, byte >> 4] {
                        let step = STEPS[index as usize];
                        let mut change = step >> 3;
                        for (bit, shift) in [(4, 0), (2, 1), (1, 2)] {
                            if code & bit != 0 {
                                change += step >> shift;
                            }
                        }
                        value += if code & 8 == 0 { change } else { -change };
                        value = value.clamp(-32768, 32767);
                        index = (index + SHIFT[usize::from(code & 7)]).clamp(0, 88);
                        place += channels;
                        out[place] = value as i16;
                    }
                }
            }
        }
    }
    out
}
