// Opus, the codec of the sound both ways: an encoder of the machine's sound, a decoder of the page's microphone. libopus itself
// ( `unsafe-libopus` ): each owns its state, made once - a packet allocates nothing.

use unsafe_libopus::{
    opus_decode, opus_decoder_create, opus_decoder_destroy, opus_encode, opus_encoder_create, opus_encoder_ctl, opus_encoder_destroy,
    OpusDecoder, OpusEncoder, OPUS_APPLICATION_AUDIO, OPUS_OK, OPUS_SET_BITRATE_REQUEST, OPUS_SET_SIGNAL_REQUEST, OPUS_SIGNAL_MUSIC,
};

/// The most bytes of one Opus packet ( RFC 6716 ).
pub const MAX_PACKET: usize = 1_276;

pub struct Encoder {
    st:       *mut OpusEncoder,
    channels: usize,
}

// SAFETY: the state is owned by this value alone and used by one thread at a time ( `&mut self` ).
unsafe impl Send for Encoder {}

impl Encoder {
    /// 48 kHz, `channels` 1 or 2, `bitrate` bits a second: what the machine plays - music, video, games - not only speech.
    pub fn new(channels: usize, bitrate: i32) -> Option<Encoder> {
        let mut error = 0;
        // SAFETY: the arguments are valid for libopus; a null state is checked before any use.
        let st = unsafe { opus_encoder_create(48_000, channels as i32, OPUS_APPLICATION_AUDIO, &mut error) };
        if st.is_null() || error != OPUS_OK {
            return None;
        }
        // SAFETY: `st` is a live encoder.
        unsafe {
            opus_encoder_ctl!(st, OPUS_SET_BITRATE_REQUEST, bitrate);
            opus_encoder_ctl!(st, OPUS_SET_SIGNAL_REQUEST, OPUS_SIGNAL_MUSIC);
        }
        Some(Encoder { st, channels })
    }

    /// `pcm` - one frame, its channels interleaved: 20 ms is 960 samples a channel. The packet goes into `out`; its bytes back.
    pub fn encode(&mut self, pcm: &[i16], out: &mut [u8; MAX_PACKET]) -> Option<usize> {
        let frame = (pcm.len() / self.channels) as i32;
        // SAFETY: `pcm` holds `frame * channels` samples, `out` holds `MAX_PACKET` bytes, `st` is live.
        let n = unsafe { opus_encode(self.st, pcm.as_ptr(), frame, out.as_mut_ptr(), MAX_PACKET as i32) };
        (n > 0).then_some(n as usize)
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: made by `opus_encoder_create`, freed once.
        unsafe { opus_encoder_destroy(self.st) }
    }
}

pub struct Decoder {
    st:       *mut OpusDecoder,
    channels: usize,
}

// SAFETY: as `Encoder`.
unsafe impl Send for Decoder {}

impl Decoder {
    pub fn new(channels: usize) -> Option<Decoder> {
        let mut error = 0;
        // SAFETY: as in `Encoder::new`.
        let st = unsafe { opus_decoder_create(48_000, channels as i32, &mut error) };
        (!st.is_null() && error == OPUS_OK).then_some(Decoder { st, channels })
    }

    /// A packet was lost: the decoder makes up `frame` samples a channel of what it heard before, into `pcm` - the sound goes on
    /// where a gap would click. `frame` is a multiple of 2.5 ms: 120 samples at 48 kHz.
    pub fn conceal(&mut self, pcm: &mut [i16], frame: usize) -> Option<usize> {
        if frame == 0 || frame * self.channels > pcm.len() {
            return None;
        }
        // SAFETY: `pcm` holds `frame * channels` samples; no packet - a null pointer and no length - is what libopus takes for a lost one.
        let n = unsafe { opus_decode(self.st, std::ptr::null(), 0, pcm.as_mut_ptr(), frame as i32, 0) };
        (n > 0).then_some(n as usize)
    }

    /// One packet into `pcm`, its channels interleaved: the samples a channel back. `pcm` takes 120 ms - the longest packet.
    pub fn decode(&mut self, packet: &[u8], pcm: &mut [i16]) -> Option<usize> {
        let frames = (pcm.len() / self.channels) as i32;
        // SAFETY: `packet` and `pcm` are valid for their lengths, `st` is live.
        let n = unsafe { opus_decode(self.st, packet.as_ptr(), packet.len() as i32, pcm.as_mut_ptr(), frames, 0) };
        (n > 0).then_some(n as usize)
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: made by `opus_decoder_create`, freed once.
        unsafe { opus_decoder_destroy(self.st) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone of 440 Hz goes through, stereo as the machine's sound: a packet is far smaller than the raw 20 ms, and the tone comes
    /// back close to what went in.
    #[test]
    fn round_trip() {
        let mut encoder = Encoder::new(2, 128_000).unwrap();
        let mut decoder = Decoder::new(2).unwrap();
        let mut packet = [0u8; MAX_PACKET];
        let mut back = vec![0i16; 960 * 2 * 6];
        let (mut sent, mut energy, mut error) = (0usize, 0f64, 0f64);
        for f in 0..50 {
            let pcm: Vec<i16> = (0..960)
                .flat_map(|i| {
                    let v = ((f * 960 + i) as f64 * 440.0 * std::f64::consts::TAU / 48_000.0).sin() * 12_000.0;
                    [v as i16, v as i16]
                })
                .collect();
            let n = encoder.encode(&pcm, &mut packet).unwrap();
            sent += n;
            let frames = decoder.decode(&packet[..n], &mut back).unwrap();
            assert_eq!(frames, 960);
            if f >= 10 {
                // the codec delays the sound by its lookahead: compare the energy, not sample by sample
                energy += pcm.iter().map(|&v| (v as f64).powi(2)).sum::<f64>();
                error += back[..1920].iter().map(|&v| (v as f64).powi(2)).sum::<f64>();
            }
        }
        assert!(sent / 50 < 3840 / 8, "a packet is {} bytes", sent / 50);
        // a lost packet: the decoder makes up 20 ms, and they are not silence once it has heard a tone
        let made_up = decoder.conceal(&mut back, 960).unwrap();
        assert_eq!(made_up, 960);
        assert!(back[..1920].iter().any(|&v| v != 0));
        assert!(decoder.conceal(&mut back[..100], 960).is_none());
        let ratio = error / energy;
        assert!((0.8..1.2).contains(&ratio), "the tone came back with {ratio} of its energy");
    }
}
