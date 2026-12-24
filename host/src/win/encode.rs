// H.264 of the frames: BGRA → NV12 ( BT.709, limited range ), then the H.264 encoder of Media Foundation - Baseline, low
// latency, a key frame when asked. The output is Annex B: start codes, the parameter sets in front of a key frame.

use windows::core::{Interface, Result};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::Variant::{VARIANT, VT_BOOL, VT_UI4};

use crate::video::{Codec, Unit};

/// Starts COM and Media Foundation for the thread that encodes.
pub fn startup() -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        MFStartup(MF_VERSION, MFSTARTUP_FULL)
    }
}

pub struct Encoder {
    transform:  IMFTransform,
    codec:      Option<ICodecAPI>,
    pub width:  u32,
    pub height: u32,
    /// The sample of NV12 the frames are converted into: made once, the encoder takes it again for every frame.
    input:      IMFSample,
    pixels:     IMFMediaBuffer,
    /// The sample the access units come in, when the encoder does not give its own.
    output:     Option<IMFSample>,
    clock:      Clock,
    /// SPS and PPS of the output type: put in front of a key frame that comes without them.
    header:     Vec<u8>,
    /// The frames are halved: the desktop is larger than H.264 takes ( `gpu::MAX_SIDE` ), each pixel the average of a 2 × 2 block.
    half:       bool,
}

impl Encoder {
    /// An encoder of frames `width` × `height`, even; `half` - the frames given are twice as large, halved as they are converted;
    /// `bitrate` bits a second.
    pub fn new(width: u32, height: u32, half: bool, fps: u32, bitrate: u32) -> Result<Self> {
        unsafe {
            let transform: IMFTransform = CoCreateInstance(&CLSID_MSH264EncoderMFT, None, CLSCTX_INPROC_SERVER)?;

            // tuned before the types are set: the encoder of Windows takes low latency only then - after them it holds 16 frames
            // before the first access unit, and a desktop that changes little shows nothing
            let codec = transform.cast::<ICodecAPI>().ok();
            if let Some(codec) = &codec {
                tune(codec, bitrate, eAVEncCommonRateControlMode_LowDelayVBR.0 as u32, fps * 10);
            }
            set_types(&transform, width, height, fps, bitrate, Codec::H264)?;
            let header = sequence_header(&transform);

            let info = transform.GetOutputStreamInfo(0)?;
            let provides = info.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0 as u32) != 0;

            let size = width * height * 3 / 2;
            let pixels = MFCreateMemoryBuffer(size)?;
            pixels.SetCurrentLength(size)?;
            let input = MFCreateSample()?;
            input.AddBuffer(&pixels)?;
            input.SetSampleDuration(10_000_000 / fps.max(1) as i64)?;
            let output = if provides {
                None
            } else {
                let sample = MFCreateSample()?;
                sample.AddBuffer(&MFCreateMemoryBuffer(info.cbSize.max(width * height))?)?;
                Some(sample)
            };

            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;

            Ok(Self { transform, codec, width, height, input, pixels, output, clock: Clock::new(), header, half })
        }
    }

    /// The next frame decodes alone.
    pub fn key_frame(&self) {
        if let Some(codec) = &self.codec {
            unsafe {
                let _ = codec.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &variant_u32(1));
            }
        }
    }

    pub fn set_bitrate(&self, bitrate: u32) {
        if let Some(codec) = &self.codec {
            unsafe {
                let _ = codec.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &variant_u32(bitrate));
            }
        }
    }

    /// Encodes a frame of BGRA, rows `pitch` bytes apart, presented at `present` ( QPC ): the access units it gives. The frame is
    /// converted straight into the sample of the encoder; with low latency the encoder is done with it once it asks for more.
    pub fn encode(&mut self, bgra: &[u8], pitch: usize, present: i64, out: &mut Vec<Unit>) -> Result<()> {
        unsafe {
            let (width, height) = (self.width as usize, self.height as usize);
            let mut data = std::ptr::null_mut();
            self.pixels.Lock(&mut data, None, None)?;
            let nv12 = std::slice::from_raw_parts_mut(data, width * height * 3 / 2);
            if self.half { bgra_to_nv12_half(bgra, pitch, width, height, nv12) } else { bgra_to_nv12(bgra, pitch, width, height, nv12) }
            self.pixels.Unlock()?;
            self.input.SetSampleTime(self.clock.time(present))?;
            self.transform.ProcessInput(0, &self.input, 0)?;
            self.drain(out)
        }
    }

    unsafe fn drain(&mut self, out: &mut Vec<Unit>) -> Result<()> {
        loop {
            // the sample of `output` is lent, not given: no reference is taken or let go for it
            let mut buffers = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: 0,
                pSample:    std::mem::transmute_copy(&self.output),
                dwStatus:   0,
                pEvents:    std::mem::ManuallyDrop::new(None),
            }];
            let mut status = 0u32;
            let result = self.transform.ProcessOutput(0, &mut buffers, &mut status);
            drop(std::mem::ManuallyDrop::take(&mut buffers[0].pEvents));
            let given = if self.output.is_none() { std::mem::ManuallyDrop::take(&mut buffers[0].pSample) } else { None };
            match result {
                Ok(()) => {}
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    // the encoder settled its output type: take it as it is
                    let current = self.transform.GetOutputAvailableType(0, 0)?;
                    self.transform.SetOutputType(0, &current, 0)?;
                    continue;
                }
                Err(e) => return Err(e),
            }
            let Some(sample) = given.as_ref().or(self.output.as_ref()) else { continue };
            out.push(unit_of(sample, &self.header, Codec::H264)?);
        }
    }
}

/// The times of the frames for an encoder, in 100 ns from the first: when each was presented, so the rate control sees the real
/// time between frames at any frame rate.
pub(crate) struct Clock {
    frequency: i64,
    origin:    i64,
    last:      i64,
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(frequency: *mut i64) -> i32;
}

impl Clock {
    pub fn new() -> Self {
        let mut frequency = 0;
        unsafe { QueryPerformanceFrequency(&mut frequency) };
        Self { frequency: frequency.max(1), origin: 0, last: -1 }
    }

    /// The time of the frame presented at `present` ( QPC ). A frame given again - a key frame asked of a still desktop - is of
    /// the moment it is given: the times only go forward.
    pub fn time(&mut self, present: i64) -> i64 {
        if self.last < 0 {
            self.origin = present;
        }
        let mut time = self.since(present);
        if time <= self.last {
            let mut now = 0;
            unsafe { QueryPerformanceCounter(&mut now) };
            time = self.since(now).max(self.last + 1);
        }
        self.last = time;
        time
    }

    fn since(&self, qpc: i64) -> i64 { ((qpc - self.origin) as i128 * 10_000_000 / self.frequency as i128) as i64 }
}

/// The access unit in an output sample of an encoder: the parameter sets put in front of a key frame that came without them.
pub(crate) unsafe fn unit_of(sample: &IMFSample, header: &[u8], codec: Codec) -> Result<Unit> {
    let buffer = sample.ConvertToContiguousBuffer()?;
    let mut data = std::ptr::null_mut();
    let mut length = 0u32;
    buffer.Lock(&mut data, None, Some(&mut length))?;
    let unit = assemble(std::slice::from_raw_parts(data, length as usize), header, codec);
    buffer.Unlock()?;
    Ok(unit)
}

/// The access unit of the Annex B `bytes` of an encoder: `header` - the parameter sets of its output type - in front of a key frame
/// that came without them.
pub(crate) fn assemble(bytes: &[u8], header: &[u8], codec: Codec) -> Unit {
    let (keyframe, sets) = leading(bytes, codec);
    let mut unit = crate::video::buffer();
    if keyframe && !sets {
        unit.reserve(bytes.len() + header.len());
        unit.extend_from_slice(header);
    }
    unit.extend_from_slice(bytes);
    Unit { data: unit, keyframe }
}

/// The types of the NAL units of Annex B bytes, in order: for a check of a stream.
#[cfg(test)]
pub(crate) fn nal_types(bytes: &[u8], codec: Codec) -> Vec<u8> {
    let mut types = Vec::new();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == 0 && bytes[i + 1] == 0 && bytes[i + 2] == 1 {
            types.push(match codec {
                Codec::H264 => bytes[i + 3] & 0x1F,
                Codec::H265 => (bytes[i + 3] >> 1) & 0x3F,
            });
            i += 3;
        } else {
            i += 1;
        }
    }
    types
}

/// The SPS and PPS of the output type of `transform`, when it tells them.
pub(crate) unsafe fn sequence_header(transform: &IMFTransform) -> Vec<u8> {
    let mut header = Vec::new();
    if let Ok(current) = transform.GetOutputCurrentType(0) {
        let mut size = current.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER).unwrap_or(0);
        if size > 0 {
            header.resize(size as usize, 0);
            let _ = current.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut header, Some(&mut size));
            header.truncate(size as usize);
        }
    }
    header
}

/// The media types of H.264 or H.265 out and NV12 in, `width` x `height` at `fps`: Baseline or Main, BT.709 limited range, progressive.
pub(crate) unsafe fn set_types(transform: &IMFTransform, width: u32, height: u32, fps: u32, bitrate: u32, codec: Codec) -> Result<()> {
    let output = MFCreateMediaType()?;
    output.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    output.SetGUID(&MF_MT_SUBTYPE, &subtype(codec))?;
    output.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
    output.SetUINT64(&MF_MT_FRAME_SIZE, (width as u64) << 32 | height as u64)?;
    output.SetUINT64(&MF_MT_FRAME_RATE, (fps as u64) << 32 | 1)?;
    output.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1)?;
    output.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
    output.SetUINT32(&MF_MT_MPEG2_PROFILE, match codec {
        Codec::H264 => eAVEncH264VProfile_Base.0 as u32,
        Codec::H265 => eAVEncH265VProfile_Main_420_8.0 as u32,
    })?;
    output.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
    output.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
    output.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
    output.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
    transform.SetOutputType(0, &output, 0)?;

    let input = MFCreateMediaType()?;
    input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
    input.SetUINT64(&MF_MT_FRAME_SIZE, (width as u64) << 32 | height as u64)?;
    input.SetUINT64(&MF_MT_FRAME_RATE, (fps as u64) << 32 | 1)?;
    input.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1)?;
    input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
    transform.SetInputType(0, &input, 0)
}

/// The media type of the output of an encoder of `codec`.
pub(crate) fn subtype(codec: Codec) -> windows::core::GUID {
    match codec {
        Codec::H264 => MFVideoFormat_H264,
        Codec::H265 => MFVideoFormat_HEVC,
    }
}

/// Low latency, no B-frames, rate control `mode` ( an `eAVEncCommonRateControlMode_*` ), a key frame every `gop` frames and when asked.
pub(crate) unsafe fn tune(codec: &ICodecAPI, bitrate: u32, mode: u32, gop: u32) {
    let _ = codec.SetValue(&CODECAPI_AVLowLatencyMode, &variant_bool(true));
    let _ = codec.SetValue(&CODECAPI_AVEncCommonRateControlMode, &variant_u32(mode));
    let _ = codec.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &variant_u32(bitrate));
    let _ = codec.SetValue(&CODECAPI_AVEncMPVGOPSize, &variant_u32(gop));
    let _ = codec.SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &variant_u32(0));
}

impl Drop for Encoder {
    fn drop(&mut self) {
        unsafe {
            let _ = self.transform.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self.transform.ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
        }
    }
}

/// The NAL units of the Annex B bytes up to the first slice: ( the slice is of a picture that decodes alone, the parameter sets came
/// before it - an SPS for H.264, a VPS, an SPS and a PPS for H.265 ). The scan ends at the slice - the parameter sets are in front
/// of it.
pub(crate) fn leading(bytes: &[u8], codec: Codec) -> (bool, bool) {
    // seen: bit 0 - VPS, bit 1 - SPS, bit 2 - PPS ( H.264 has no VPS )
    let mut seen = 0u8;
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i + 2] > 1 {
            i += 3; // no start code begins at i, i + 1 or i + 2
        } else if bytes[i] == 0 && bytes[i + 1] == 0 && bytes[i + 2] == 1 {
            let first = bytes[i + 3];
            match codec {
                Codec::H264 => match first & 0x1F {
                    1 => return (false, seen & 2 != 0),
                    5 => return (true, seen & 2 != 0),
                    7 => seen |= 2,
                    _ => {}
                },
                // the type is the 6 bits after the first; slices are 0 … 31, 16 … 23 of them decode alone ( BLA, IDR, CRA )
                Codec::H265 => match (first >> 1) & 0x3F {
                    t @ 0..=31 => return ((16..=23).contains(&t), seen == 7),
                    32 => seen |= 1,
                    33 => seen |= 2,
                    34 => seen |= 4,
                    _ => {}
                },
            }
            i += 4;
        } else {
            i += 1;
        }
    }
    (false, seen & 2 != 0)
}

/// The luma of a row of BGRA: Y = 16 + ( 47 R + 157 G + 16 B + 128 ) / 256, BT.709 limited range.
fn luma_row(row: &[u8], out: &mut [u8]) {
    for (p, y) in row.chunks_exact(4).zip(out.iter_mut()) {
        *y = (16 + ((47 * p[2] as i32 + 157 * p[1] as i32 + 16 * p[0] as i32 + 128) >> 8)) as u8;
    }
}

/// The chroma of two rows of BGRA, the colour of each 2×2 block averaged: U = 128 + ( -26 R - 87 G + 112 B + 128 ) / 256,
/// V = 128 + ( 112 R - 102 G - 10 B + 128 ) / 256; U and V in turn in `uv`.
fn chroma_rows(row0: &[u8], row1: &[u8], uv: &mut [u8]) {
    for ((p0, p1), c) in row0.chunks_exact(8).zip(row1.chunks_exact(8)).zip(uv.chunks_exact_mut(2)) {
        let b = (p0[0] as i32 + p0[4] as i32 + p1[0] as i32 + p1[4] as i32) >> 2;
        let g = (p0[1] as i32 + p0[5] as i32 + p1[1] as i32 + p1[5] as i32) >> 2;
        let r = (p0[2] as i32 + p0[6] as i32 + p1[2] as i32 + p1[6] as i32) >> 2;
        // 15 … 240 for any colour: no clamping
        c[0] = (128 + ((-26 * r - 87 * g + 112 * b + 128) >> 8)) as u8;
        c[1] = (128 + ((112 * r - 102 * g - 10 * b + 128) >> 8)) as u8;
    }
}

/// Two rows of the source twice as wide and twice as tall as the picture: each pixel the average of a 2 × 2 block, rounded.
fn halve_rows(row0: &[u8], row1: &[u8], out: &mut [u8]) {
    for ((p0, p1), o) in row0.chunks_exact(8).zip(row1.chunks_exact(8)).zip(out.chunks_exact_mut(4)) {
        for c in 0..4 {
            o[c] = ((p0[c] as u32 + p0[c + 4] as u32 + p1[c] as u32 + p1[c + 4] as u32 + 2) >> 2) as u8;
        }
    }
}

/// The same three on the vector unit of the processor, 8 or 16 pixels at a time; each gives the pixels it did - the scalar ones above
/// do the rest of a row - and the very same bytes.
#[cfg(target_arch = "x86_64")]
mod avx2 {
    use std::arch::x86_64::*;

    /// 32 bytes of `row` from `at`.
    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn load(row: &[u8], at: usize) -> __m256i {
        debug_assert!(at + 32 <= row.len());
        _mm256_loadu_si256(row.as_ptr().add(at) as *const __m256i)
    }

    /// The four words B, G, R, A of a pixel, as the coefficients for `_mm256_madd_epi16`.
    fn coefficients(b: i16, g: i16, r: i16) -> i64 { (b as u16 as i64) | (g as u16 as i64) << 16 | (r as u16 as i64) << 32 }

    /// The luma of 8 pixels in `v`, as 8 dwords ( the pixels 0 - 3 in the low half, 4 - 7 in the high one ).
    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn luma8(v: __m256i, coef: __m256i) -> __m256i {
        let zero = _mm256_setzero_si256();
        let lo = _mm256_madd_epi16(_mm256_unpacklo_epi8(v, zero), coef);
        let hi = _mm256_madd_epi16(_mm256_unpackhi_epi8(v, zero), coef);
        let sum = _mm256_hadd_epi32(lo, hi);
        _mm256_add_epi32(_mm256_srai_epi32::<8>(_mm256_add_epi32(sum, _mm256_set1_epi32(128))), _mm256_set1_epi32(16))
    }

    /// The pixels of `row` in groups of 16 to `out`: how many.
    ///
    /// # Safety
    /// The processor has AVX2.
    #[target_feature(enable = "avx2")]
    pub unsafe fn luma(row: &[u8], out: &mut [u8]) -> usize {
        let n = (row.len() / 4).min(out.len()) / 16 * 16;
        let coef = _mm256_set1_epi64x(coefficients(16, 157, 47));
        for x in (0..n).step_by(16) {
            let (a, b) = (load(row, x * 4), load(row, x * 4 + 32));
            // the qwords come as 0 - 3, 8 - 11, 4 - 7, 12 - 15: put in order
            let ordered = _mm256_permute4x64_epi64::<0xD8>(_mm256_packs_epi32(luma8(a, coef), luma8(b, coef)));
            let bytes = _mm256_packus_epi16(ordered, ordered);
            _mm_storel_epi64(out.as_mut_ptr().add(x) as *mut __m128i, _mm256_castsi256_si128(bytes));
            _mm_storel_epi64(out.as_mut_ptr().add(x + 8) as *mut __m128i, _mm256_extracti128_si256::<1>(bytes));
        }
        n
    }

    /// The 2 × 2 blocks of 8 pixels of two rows, as sums of 4, per block four words B, G, R, A: blocks 0, 1 in the low half, 2, 3 in the high.
    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn blocks(a: __m256i, b: __m256i) -> __m256i {
        let zero = _mm256_setzero_si256();
        let lo = _mm256_add_epi16(_mm256_unpacklo_epi8(a, zero), _mm256_unpacklo_epi8(b, zero));
        let hi = _mm256_add_epi16(_mm256_unpackhi_epi8(a, zero), _mm256_unpackhi_epi8(b, zero));
        let lo = _mm256_add_epi16(lo, _mm256_srli_si256::<8>(lo));
        let hi = _mm256_add_epi16(hi, _mm256_srli_si256::<8>(hi));
        _mm256_unpacklo_epi64(lo, hi)
    }

    /// The pixels of the two rows in groups of 8 to `uv` ( 8 bytes for 8 pixels ): how many.
    ///
    /// # Safety
    /// The processor has AVX2.
    #[target_feature(enable = "avx2")]
    pub unsafe fn chroma(row0: &[u8], row1: &[u8], uv: &mut [u8]) -> usize {
        let n = (row0.len() / 4).min(row1.len() / 4).min(uv.len()) / 8 * 8;
        let u = _mm256_set1_epi64x(coefficients(112, -87, -26));
        let v = _mm256_set1_epi64x(coefficients(-10, -102, 112));
        for x in (0..n).step_by(8) {
            let (a, b) = (load(row0, x * 4), load(row1, x * 4));
            // the colour of a block is its sum divided by 4, rounded down
            let average = _mm256_srli_epi16::<2>(blocks(a, b));
            // per half: U of the blocks 0, 1, then V of them; made U, V, U, V
            let sum = _mm256_hadd_epi32(_mm256_madd_epi16(average, u), _mm256_madd_epi16(average, v));
            let sum = _mm256_add_epi32(_mm256_srai_epi32::<8>(_mm256_add_epi32(sum, _mm256_set1_epi32(128))), _mm256_set1_epi32(128));
            let sum = _mm256_shuffle_epi32::<0xD8>(sum);
            let bytes = _mm256_packus_epi16(_mm256_packs_epi32(sum, sum), _mm256_setzero_si256());
            let (low, high) = (_mm_cvtsi128_si32(_mm256_castsi256_si128(bytes)), _mm_cvtsi128_si32(_mm256_extracti128_si256::<1>(bytes)));
            (uv.as_mut_ptr().add(x) as *mut i32).write_unaligned(low);
            (uv.as_mut_ptr().add(x + 4) as *mut i32).write_unaligned(high);
        }
        n
    }

    /// The pixels of `out` in groups of 8, each the average of a 2 × 2 block of the two rows: how many.
    ///
    /// # Safety
    /// The processor has AVX2.
    #[target_feature(enable = "avx2")]
    pub unsafe fn halve(row0: &[u8], row1: &[u8], out: &mut [u8]) -> usize {
        let n = (row0.len() / 8).min(row1.len() / 8).min(out.len() / 4) / 8 * 8;
        let round = _mm256_set1_epi16(2);
        for x in (0..n).step_by(8) {
            let at = x * 8;
            let first = _mm256_srli_epi16::<2>(_mm256_add_epi16(blocks(load(row0, at), load(row1, at)), round));
            let second = _mm256_srli_epi16::<2>(_mm256_add_epi16(blocks(load(row0, at + 32), load(row1, at + 32)), round));
            // the qwords come as 0, 1 - 4, 5 - 2, 3 - 6, 7: put in order
            let bytes = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(first, second));
            _mm256_storeu_si256(out.as_mut_ptr().add(x * 4) as *mut __m256i, bytes);
        }
        n
    }
}

/// Whether the rows are made on the vector unit: this processor has AVX2.
fn vector_unit() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// What the vector unit does of the rows: the pixels it did of the luma of each row and of the chroma - the scalar code does the rest.
#[cfg(target_arch = "x86_64")]
fn convert_vector(row0: &[u8], row1: &[u8], y0: &mut [u8], y1: &mut [u8], uv: &mut [u8]) -> (usize, usize, usize) {
    // SAFETY: only called when `vector_unit` said so.
    unsafe { (avx2::luma(row0, y0), avx2::luma(row1, y1), avx2::chroma(row0, row1, uv)) }
}

#[cfg(not(target_arch = "x86_64"))]
fn convert_vector(_: &[u8], _: &[u8], _: &mut [u8], _: &mut [u8], _: &mut [u8]) -> (usize, usize, usize) { (0, 0, 0) }

/// The luma of `row0` and `row1` and the chroma of the two: `simd` - on the vector unit where there is one.
fn convert_pair(row0: &[u8], row1: &[u8], y0: &mut [u8], y1: &mut [u8], uv: &mut [u8], simd: bool) {
    let (l0, l1, c) = if simd { convert_vector(row0, row1, y0, y1, uv) } else { (0, 0, 0) };
    luma_row(&row0[l0 * 4..], &mut y0[l0..]);
    luma_row(&row1[l1 * 4..], &mut y1[l1..]);
    chroma_rows(&row0[c * 4..], &row1[c * 4..], &mut uv[c..]);
}

/// The pixels the vector unit halved of the two rows - the scalar code does the rest.
#[cfg(target_arch = "x86_64")]
fn halve_vector(row0: &[u8], row1: &[u8], out: &mut [u8]) -> usize {
    // SAFETY: only called when `vector_unit` said so.
    unsafe { avx2::halve(row0, row1, out) }
}

#[cfg(not(target_arch = "x86_64"))]
fn halve_vector(_: &[u8], _: &[u8], _: &mut [u8]) -> usize { 0 }

/// BGRA, rows `pitch` bytes apart → NV12 of `width` × `height` ( even ), BT.709 limited range: the luma of every pixel, the chroma
/// of each 2×2 block averaged.
pub fn bgra_to_nv12(bgra: &[u8], pitch: usize, width: usize, height: usize, nv12: &mut [u8]) { to_nv12(bgra, pitch, width, height, nv12, vector_unit()) }

fn to_nv12(bgra: &[u8], pitch: usize, width: usize, height: usize, nv12: &mut [u8], simd: bool) {
    let (luma, chroma) = nv12.split_at_mut(width * height);
    for ((pair, lumas), uv) in luma.chunks_exact_mut(width * 2).enumerate().zip(chroma.chunks_exact_mut(width)) {
        let row0 = &bgra[pair * 2 * pitch..][..width * 4];
        let row1 = &bgra[(pair * 2 + 1) * pitch..][..width * 4];
        let (y0, y1) = lumas.split_at_mut(width);
        convert_pair(row0, row1, y0, y1, uv, simd);
    }
}

/// BGRA, rows `pitch` bytes apart, of `2 width` × `2 height` at least → NV12 of `width` × `height` ( even ), halved: each pixel the
/// average of a 2 × 2 block, the chroma of each 4 × 4 block. BT.709 limited range, as `bgra_to_nv12`.
pub fn bgra_to_nv12_half(bgra: &[u8], pitch: usize, width: usize, height: usize, nv12: &mut [u8]) { to_nv12_half(bgra, pitch, width, height, nv12, vector_unit()) }

fn to_nv12_half(bgra: &[u8], pitch: usize, width: usize, height: usize, nv12: &mut [u8], simd: bool) {
    let (luma, chroma) = nv12.split_at_mut(width * height);
    // two rows of the halved picture at a time, made as BGRA: then they are converted as any other
    let mut small = vec![0u8; width * 8];
    for ((pair, lumas), uv) in luma.chunks_exact_mut(width * 2).enumerate().zip(chroma.chunks_exact_mut(width)) {
        let rows: [&[u8]; 4] = std::array::from_fn(|k| &bgra[(pair * 4 + k) * pitch..][..width * 8]);
        let (row0, row1) = small.split_at_mut(width * 4);
        for (a, b, out) in [(rows[0], rows[1], &mut *row0), (rows[2], rows[3], &mut *row1)] {
            let done = if simd { halve_vector(a, b, out) } else { 0 };
            halve_rows(&a[done * 8..], &b[done * 8..], &mut out[done * 4..]);
        }
        let (y0, y1) = lumas.split_at_mut(width);
        convert_pair(row0, row1, y0, y1, uv, simd);
    }
}

pub(crate) fn variant_u32(value: u32) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        (*v.Anonymous.Anonymous).vt = VT_UI4;
        (*v.Anonymous.Anonymous).Anonymous.ulVal = value;
    }
    v
}

fn variant_bool(value: bool) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        (*v.Anonymous.Anonymous).vt = VT_BOOL;
        (*v.Anonymous.Anonymous).Anonymous.boolVal = if value { windows::Win32::Foundation::VARIANT_TRUE } else { windows::Win32::Foundation::VARIANT_FALSE };
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of BGRA, `w` × `h`, each pixel of `colour( x, y )`.
    fn frame(w: usize, h: usize, colour: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                out.extend(colour(x, y));
            }
        }
        out
    }

    /// Halved: a 2 × 2 block of one colour is a pixel of that colour, as `bgra_to_nv12` makes it of the same colour whole.
    #[test]
    fn a_frame_halved() {
        let (w, h) = (16, 8);
        // blocks of 2 × 2 of their own colour
        let big = frame(w * 2, h * 2, |x, y| [(x / 2 * 16) as u8, (y / 2 * 30) as u8, ((x / 2 + y / 2) * 9) as u8, 255]);
        let small = frame(w, h, |x, y| [(x * 16) as u8, (y * 30) as u8, ((x + y) * 9) as u8, 255]);
        let (mut halved, mut whole) = (vec![0; w * h * 3 / 2], vec![0; w * h * 3 / 2]);
        bgra_to_nv12_half(&big, w * 2 * 4, w, h, &mut halved);
        bgra_to_nv12(&small, w * 4, w, h, &mut whole);
        assert_eq!(halved, whole);
    }

    /// The software encoder of Windows gives an access unit for each frame at once: for a halved large desktop, and a small one.
    #[test]
    fn the_software_encoder_encodes() {
        startup().unwrap();
        for (w, h, half) in [(640usize, 360usize, false), (2160, 1280, true)] {
            let (sw, sh) = if half { (w * 2, h * 2) } else { (w, h) };
            let bgra = frame(sw, sh, |x, y| [(x % 256) as u8, (y % 256) as u8, 128, 255]);
            let mut encoder = Encoder::new(w as u32, h as u32, half, 30, 4_000_000).unwrap();
            // low latency: each frame gives its access unit at once - a desktop that changes little is shown too
            let mut out = Vec::new();
            for i in 0..3 {
                encoder.encode(&bgra, sw * 4, 1_000_000 + i * 333_333, &mut out).unwrap();
                assert_eq!(out.len(), i as usize + 1, "{w}×{h}: frame {i} gave no access unit at once");
            }
            assert!(out[0].keyframe, "{w}×{h}: the first is not a key frame");
        }
    }

    /// An H.265 access unit: start codes of 3 and 4 bytes, the NAL header of two bytes - the type in the 6 bits after the first.
    fn hevc(types: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, &t) in types.iter().enumerate() {
            out.extend_from_slice(if i == 0 { &[0, 0, 0, 1] } else { &[0, 0, 1] });
            out.extend_from_slice(&[t << 1, 1, 0x80 | t, 0x55]);
        }
        out
    }

    #[test]
    fn nal_scan_h265() {
        // VPS, SPS, PPS, then an IDR: a key frame with its parameter sets
        assert_eq!(leading(&hevc(&[32, 33, 34, 19]), Codec::H265), (true, true));
        // IDR without N_LP, CRA, BLA all decode alone
        for t in [16, 17, 18, 19, 20, 21] {
            assert_eq!(leading(&hevc(&[32, 33, 34, t]), Codec::H265), (true, true), "type {t}");
        }
        // a key frame without a VPS has not all of them
        assert_eq!(leading(&hevc(&[33, 34, 19]), Codec::H265), (true, false));
        assert_eq!(leading(&hevc(&[19]), Codec::H265), (true, false));
        // trailing pictures: not key frames - the scan ends at the first slice, an SEI or AUD before it is passed
        assert_eq!(leading(&hevc(&[35, 1]), Codec::H265), (false, false));
        assert_eq!(leading(&hevc(&[39, 0]), Codec::H265), (false, false));
        assert_eq!(leading(&hevc(&[]), Codec::H265), (false, false));
        assert_eq!(nal_types(&hevc(&[32, 33, 34, 19, 1]), Codec::H265), vec![32, 33, 34, 19, 1]);
    }

    #[test]
    fn nal_scan_h264() {
        let unit = |types: &[u8]| -> Vec<u8> { types.iter().flat_map(|&t| [0, 0, 0, 1, 0x60 | t, 0x11]).collect() };
        assert_eq!(leading(&unit(&[7, 8, 5]), Codec::H264), (true, true));
        assert_eq!(leading(&unit(&[5]), Codec::H264), (true, false));
        assert_eq!(leading(&unit(&[1]), Codec::H264), (false, false));
        // the H.265 reading of the same bytes is another: the type 7 of H.264 is a reserved slice of H.265
        assert_eq!(leading(&unit(&[6, 1]), Codec::H264), (false, false));
    }

    /// A key frame that comes without its parameter sets gets the ones of the output type in front; one that has them, and any other
    /// frame, is as it came.
    #[test]
    fn the_header_goes_in_front_of_a_key_frame() {
        let header = hevc(&[32, 33, 34]);
        let bare = hevc(&[19]);
        let unit = assemble(&bare, &header, Codec::H265);
        assert!(unit.keyframe);
        assert_eq!(nal_types(&unit.data, Codec::H265), vec![32, 33, 34, 19]);
        let full = hevc(&[32, 33, 34, 19]);
        let unit = assemble(&full, &header, Codec::H265);
        assert!(unit.keyframe);
        assert_eq!(unit.data, full);
        let delta = hevc(&[1]);
        let unit = assemble(&delta, &header, Codec::H265);
        assert!(!unit.keyframe);
        assert_eq!(unit.data, delta);
        // no header known: the key frame as it came
        assert_eq!(assemble(&bare, &[], Codec::H265).data, bare);
    }

    /// The vector unit gives the bytes of the scalar code, for widths that are not a multiple of its step too.
    #[test]
    fn the_vector_unit_and_the_scalar_code_agree() {
        if !vector_unit() {
            return;
        }
        let mut seed = 99u32;
        let mut noise = |n: usize| -> Vec<u8> {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect()
        };
        for (w, h) in [(2usize, 2usize), (6, 4), (18, 4), (34, 6), (50, 8), (126, 4), (130, 6), (640, 8)] {
            // a pitch wider than the row, as a texture has it
            let pitch = w * 4 + 12;
            let bgra = noise(pitch * h);
            let (mut vector, mut scalar) = (vec![0u8; w * h * 3 / 2], vec![1u8; w * h * 3 / 2]);
            to_nv12(&bgra, pitch, w, h, &mut vector, true);
            to_nv12(&bgra, pitch, w, h, &mut scalar, false);
            assert_eq!(vector, scalar, "{w}×{h}");
            let pitch = w * 8 + 20;
            let big = noise(pitch * h * 2);
            to_nv12_half(&big, pitch, w, h, &mut vector, true);
            to_nv12_half(&big, pitch, w, h, &mut scalar, false);
            assert_eq!(vector, scalar, "{w}×{h} halved");
        }
        // the extremes: black, white, and each of the primaries
        for colour in [[0u8, 0, 0, 255], [255, 255, 255, 255], [255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 0, 0], [0, 255, 255, 0]] {
            let bgra: Vec<u8> = colour.iter().copied().cycle().take(64 * 4 * 4).collect();
            let (mut vector, mut scalar) = (vec![0u8; 64 * 4 * 3 / 2], vec![1u8; 64 * 4 * 3 / 2]);
            to_nv12(&bgra, 64 * 4, 64, 4, &mut vector, true);
            to_nv12(&bgra, 64 * 4, 64, 4, &mut scalar, false);
            assert_eq!(vector, scalar, "{colour:?}");
        }
    }

    /// What the converters cost: `cargo test --release --lib convert_costs -- --ignored --nocapture`. Frames of noise: the cost does not depend on them.
    #[test]
    #[ignore]
    fn convert_costs() {
        use std::time::Instant;
        let mut seed = 1u32;
        let mut noise = |n: usize| -> Vec<u8> {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect()
        };
        for (w, h, half) in [(1920usize, 1080usize, false), (2560, 1440, false), (3840, 2160, false), (2048, 1080, true), (3840, 2160, true)] {
            let (sw, sh) = if half { (w * 2, h * 2) } else { (w, h) };
            let bgra = noise(sw * sh * 4);
            let mut nv12 = vec![0u8; w * h * 3 / 2];
            let n = 30;
            for (name, simd) in [("scalar", false), ("vector", true)] {
                let run = |nv12: &mut [u8]| if half { to_nv12_half(&bgra, sw * 4, w, h, nv12, simd) } else { to_nv12(&bgra, sw * 4, w, h, nv12, simd) };
                run(&mut nv12); // the pages are touched once before the time is taken
                let t = Instant::now();
                for _ in 0..n {
                    run(&mut nv12);
                    std::hint::black_box(&nv12);
                }
                println!("{sw}x{sh} -> {w}x{h}{} {name}: {:.2} ms", if half { " halved" } else { "" }, t.elapsed().as_secs_f64() * 1000.0 / n as f64);
            }
        }
    }
}
