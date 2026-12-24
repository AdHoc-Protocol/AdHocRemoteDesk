// H.264 by openh264, in software: BGRx → I420 ( BT.709, limited range, ./yuv.rs ) by the host, then the encoder - screen content, real time,
// no B-frames. A display larger than 3840 × 2160 is encoded at half its size: openh264 takes no larger frame. Built with the
// feature `native` only: openh264 is a library of C.

use crate::video::{Error, Unit};

/// Macroblocks of the largest frame: 3840 × 2160.
#[cfg(feature = "native")]
const MAX_MACROBLOCKS: u32 = 3840 * 2160 / 256;

#[cfg(feature = "native")]
pub struct Encoder {
    inner:      openh264::encoder::Encoder,
    pub width:  u32,
    pub height: u32,
    /// The size of the frames it takes.
    pub input:  (u32, u32),
    /// 1 or 2: the frame is halved.
    scale:      u32,
    yuv:        Vec<u8>,
    key:        bool,
    /// The target of the rate control, bits a second: the maximum of the layer is the same, as openh264-rs sets it.
    bitrate:    u32,
}

/// The options of openh264 for the bitrate, with their SBitrateInfo: openh264-sys2 is no dependency of the host.
#[cfg(feature = "native")]
const ENCODER_OPTION_BITRATE: std::os::raw::c_int = 5;
#[cfg(feature = "native")]
const ENCODER_OPTION_MAX_BITRATE: std::os::raw::c_int = 6;
#[cfg(feature = "native")]
const SPATIAL_LAYER_0: std::os::raw::c_int = 0;
#[cfg(feature = "native")]
const SPATIAL_LAYER_ALL: std::os::raw::c_int = 4;
#[cfg(feature = "native")]
#[repr(C)]
struct BitrateInfo {
    layer:   std::os::raw::c_int,
    bitrate: std::os::raw::c_int,
}

#[cfg(feature = "native")]
impl Encoder {
    /// For frames of `width` × `height`.
    pub fn new(width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self, Error> {
        use openh264::encoder::{BitRate, EncoderConfig, FrameRate, IntraFramePeriod, UsageType, VuiConfig};
        let scale = if width * height / 256 > MAX_MACROBLOCKS { 2 } else { 1 };
        let (w, h) = ((width / scale) & !1, (height / scale) & !1);
        let config = EncoderConfig::new()
            .bitrate(BitRate::from_bps(bitrate))
            .max_frame_rate(FrameRate::from_hz(fps as f32))
            .usage_type(UsageType::ScreenContentRealTime)
            .intra_frame_period(IntraFramePeriod::from_num_frames(fps * 10))
            .vui(VuiConfig::bt709());
        let inner = openh264::encoder::Encoder::with_api_config(openh264::OpenH264API::from_source(), config)?;
        Ok(Self { inner, width: w, height: h, input: (width, height), scale, yuv: vec![0; (w * h * 3 / 2) as usize], key: true, bitrate })
    }

    pub fn key_frame(&mut self) { self.key = true; }

    /// The target of the rate control from the next frame on: no new encoder, no key frame. `false` - not taken: the encoder has
    /// not encoded yet.
    pub fn set_bitrate(&mut self, bitrate: u32) -> bool {
        let bitrate = bitrate.clamp(1, i32::MAX as u32);
        // openh264 refuses a target above the maximum of the layer: a higher one raises the maximum first, a lower one lowers it after
        let order = if bitrate > self.bitrate { [(ENCODER_OPTION_MAX_BITRATE, SPATIAL_LAYER_0), (ENCODER_OPTION_BITRATE, SPATIAL_LAYER_ALL)] } else { [(ENCODER_OPTION_BITRATE, SPATIAL_LAYER_ALL), (ENCODER_OPTION_MAX_BITRATE, SPATIAL_LAYER_0)] };
        let api = unsafe { self.inner.raw_api() };
        for (option, layer) in order {
            let mut info = BitrateInfo { layer, bitrate: bitrate as std::os::raw::c_int };
            // SAFETY: the option reads the structure during the call only; the bitrate is a parameter the rate control follows
            if unsafe { api.set_option(option, &mut info as *mut BitrateInfo as *mut std::os::raw::c_void) } != 0 {
                return false;
            }
        }
        self.bitrate = bitrate;
        true
    }

    /// Encodes a frame of BGRx ( RGBx when `rgb` ), `stride` bytes a row, of the size the encoder was made for: the access unit
    /// goes to `out`.
    pub fn encode(&mut self, bgrx: &[u8], stride: usize, rgb: bool, out: &mut Vec<Unit>) -> Result<(), Error> {
        let (w, h) = (self.width as usize, self.height as usize);
        if !super::yuv::convert(bgrx, stride, w, h, self.scale as usize, rgb, super::yuv::Layout::I420, &mut self.yuv) {
            return Err("the frame is smaller than the encoder was made for".into());
        }
        let (luma, chroma) = self.yuv.split_at(w * h);
        let (u, v) = chroma.split_at(w * h / 4);
        let frame = openh264::formats::YUVSlices::new((luma, u, v), (w, h), (w, w / 2, w / 2));
        if std::mem::take(&mut self.key) {
            self.inner.force_intra_frame();
        }
        let stream = self.inner.encode(&frame)?;
        use openh264::encoder::FrameType;
        let keyframe = match stream.frame_type() {
            FrameType::IDR | FrameType::I => true,
            FrameType::P | FrameType::IPMixed => false,
            _ => return Ok(()), // skipped: nothing changed enough
        };
        let mut data = crate::video::buffer();
        stream.write_vec(&mut data);
        out.push(Unit { data, keyframe });
        Ok(())
    }
}

#[cfg(not(feature = "native"))]
pub struct Encoder {
    pub width:  u32,
    pub height: u32,
    pub input:  (u32, u32),
}

#[cfg(not(feature = "native"))]
impl Encoder {
    pub fn new(_width: u32, _height: u32, _fps: u32, _bitrate: u32) -> Result<Self, Error> { Err("the host is built without H.264: the feature `native`".into()) }
    pub fn key_frame(&mut self) {}
    pub fn set_bitrate(&mut self, _bitrate: u32) -> bool { true }
    pub fn encode(&mut self, _bgrx: &[u8], _stride: usize, _rgb: bool, _out: &mut Vec<Unit>) -> Result<(), Error> { Ok(()) }
}
