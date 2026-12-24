// The headers of H.264 and H.265 a hardware encoder is given as they are to put in front of its pictures ( VA-API packed headers ), and
// to put in front of a key frame when the encoder writes none: the parameter sets, the header of a slice. A bit writer, the sets for
// one slice a picture, no B-frames, one reference, no field, 4:2:0 of 8 bits, no scaling lists. Only std is used: the tests of this
// file run on any system.

/// The bits of a header, the first bit the highest of the first byte.
#[derive(Default)]
pub struct BitWriter {
    bytes: Vec<u8>,
    bits:  usize,
}

impl BitWriter {
    pub fn new() -> Self { Self::default() }

    /// The low `n` bits of `value`, `n` 0 to 32.
    pub fn put(&mut self, value: u32, n: u32) {
        for i in (0..n).rev() {
            if self.bits % 8 == 0 {
                self.bytes.push(0);
            }
            if (value >> i) & 1 != 0 {
                *self.bytes.last_mut().unwrap() |= 0x80 >> (self.bits % 8);
            }
            self.bits += 1;
        }
    }

    pub fn flag(&mut self, f: bool) { self.put(f as u32, 1) }

    /// ue( v ): Exp-Golomb, the code of `value + 1` behind as many zeros as it has bits less one.
    pub fn ue(&mut self, value: u32) {
        let v = value as u64 + 1;
        let n = 64 - v.leading_zeros();
        self.put(0, n - 1);
        if n > 32 {
            self.put((v >> 32) as u32, n - 32);
            self.put(v as u32, 32);
        } else {
            self.put(v as u32, n);
        }
    }

    /// se( v ): 1, -1, 2, -2 ... as 1, 2, 3, 4 ...
    pub fn se(&mut self, value: i32) { self.ue(if value > 0 { (value as u32) * 2 - 1 } else { value.unsigned_abs() * 2 }) }

    /// The bits written.
    pub fn bits(&self) -> usize { self.bits }

    /// rbsp_trailing_bits(): a one, then zeros to the end of the byte. HEVC ends a slice header the same way: byte_alignment().
    pub fn trailing(&mut self) {
        self.put(1, 1);
        while self.bits % 8 != 0 {
            self.put(0, 1);
        }
    }

    /// The bytes; the last is partly used when the bits are not a multiple of 8.
    pub fn bytes(&self) -> &[u8] { &self.bytes }
}

/// `rbsp` behind the emulation prevention bytes: a 3 after two zeros when a byte of 0 to 3 follows. How many were put.
fn escape(rbsp: &[u8], out: &mut Vec<u8>) -> usize {
    let (mut zeros, mut put) = (0, 0);
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            put += 1;
            zeros = 0;
        }
        out.push(b);
        zeros = if b == 0 { zeros + 1 } else { 0 };
    }
    put
}

/// A NAL unit in Annex B form: the start code, the header of the unit, the payload with the emulation prevention. The payload ends
/// with its trailing bits.
fn nal(header: &[u8], payload: &BitWriter) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 1];
    out.extend_from_slice(header);
    escape(payload.bytes(), &mut out);
    out
}

/// The same for the header of a slice, which the encoder goes on with: the unit, and the length in bits of what is to be given the
/// encoder - the start code and the header of the unit included, the emulation prevention bytes too.
fn slice_nal(header: &[u8], payload: &BitWriter) -> (Vec<u8>, u32) {
    let mut out = vec![0, 0, 0, 1];
    out.extend_from_slice(header);
    let put = escape(payload.bytes(), &mut out);
    (out, ((4 + header.len() + put) * 8 + payload.bits()) as u32)
}

/// The types of the NAL units of an Annex B stream.
pub fn nal_types(data: &[u8], hevc: bool) -> Vec<u8> {
    let mut types = Vec::new();
    let mut i = 0;
    while i + 3 < data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
            types.push(if hevc { (data[i + 3] >> 1) & 0x3f } else { data[i + 3] & 0x1f });
            i += 3;
        } else {
            i += 1;
        }
    }
    types
}

/// The sequence parameter set is in `data`: of H.265 the unit of type 33, of H.264 the unit of type 7.
pub fn has_sps(data: &[u8], hevc: bool) -> bool { nal_types(data, hevc).contains(if hevc { &33 } else { &7 }) }

/// A key frame an encoder gave without parameter sets gets `sets` in front; one that has its own is left as it is.
pub fn with_parameter_sets(data: Vec<u8>, sets: &[u8], hevc: bool) -> Vec<u8> {
    if has_sps(&data, hevc) {
        return data;
    }
    let mut out = Vec::with_capacity(sets.len() + data.len());
    out.extend_from_slice(sets);
    out.extend_from_slice(&data);
    out
}

/// The fields of a C structure of bit fields as one 32 bit word, the first field in the lowest bits: ( value, width ) of each.
pub fn pack(fields: &[(u32, u32)]) -> u32 {
    let mut word = 0u64;
    let mut at = 0;
    for &(value, width) in fields {
        debug_assert!(width >= 1 && (value as u64) < (1u64 << width), "a field of {width} bits holds {value}");
        word |= (value as u64) << at;
        at += width;
    }
    debug_assert!(at <= 32);
    word as u32
}

/// The size of the picture, in the units the codecs code it: a multiple of 16 for the encoder, the display cropped from it.
pub fn align16(n: u32) -> u32 { n.div_ceil(16) * 16 }

/// The bits of the colour of the video: BT.709, limited range, as the converter makes it.
fn put_colour(w: &mut BitWriter) {
    w.flag(true); // video_signal_type_present_flag
    w.put(5, 3); // video_format: unspecified
    w.flag(false); // video_full_range_flag
    w.flag(true); // colour_description_present_flag
    w.put(1, 8); // colour_primaries
    w.put(1, 8); // transfer_characteristics
    w.put(1, 8); // matrix_coefficients
}

pub const LOG2_FRAME_NUM: u32 = 8;
pub const LOG2_POC_LSB: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum H264Profile {
    ConstrainedBaseline,
    Main,
    High,
}

impl H264Profile {
    pub fn idc(self) -> u8 {
        match self {
            Self::ConstrainedBaseline => 66,
            Self::Main => 77,
            Self::High => 100,
        }
    }

    /// The constraint flags, the byte after the profile: constrained baseline sets 0 and 1.
    fn constraints(self) -> u8 {
        match self {
            Self::ConstrainedBaseline => 0xC0,
            _ => 0,
        }
    }
}

/// The level of H.264 the picture needs: ( level_idc, macroblocks a second, macroblocks of a frame ) of Table A-1.
const H264_LEVELS: [(u8, u32, u32); 9] =
    [(30, 40_500, 1_620), (31, 108_000, 3_600), (32, 216_000, 5_120), (40, 245_760, 8_192), (42, 522_240, 8_704), (50, 589_824, 22_080), (51, 983_040, 36_864), (52, 2_073_600, 36_864), (62, 16_711_680, 139_264)];

/// The lowest level that holds `width` × `height` at `fps`; the highest when none does.
pub fn h264_level(width: u32, height: u32, fps: u32) -> u8 {
    let frame = (width.div_ceil(16) * height.div_ceil(16)).max(1);
    let rate = frame as u64 * fps.max(1) as u64;
    H264_LEVELS.iter().find(|&&(_, per_second, per_frame)| frame <= per_frame && rate <= per_second as u64).map_or(H264_LEVELS[H264_LEVELS.len() - 1].0, |l| l.0)
}

/// The parameters of an H.264 stream and the headers made from them.
#[derive(Clone, Debug)]
pub struct H264 {
    pub profile: H264Profile,
    pub level:   u8,
    /// The picture shown.
    pub width:   u32,
    pub height:  u32,
    /// The picture coded: multiples of 16.
    pub coded_w: u32,
    pub coded_h: u32,
}

impl H264 {
    pub fn new(profile: H264Profile, width: u32, height: u32, fps: u32) -> Self {
        let (coded_w, coded_h) = (align16(width), align16(height));
        Self { profile, level: h264_level(coded_w, coded_h, fps), width, height, coded_w, coded_h }
    }

    /// Cropping in the units of the syntax: 4:2:0 and frames only make them 2 pixels.
    pub fn crop(&self) -> (u32, u32) { ((self.coded_w - self.width) / 2, (self.coded_h - self.height) / 2) }

    /// The sequence parameter set, one reference frame, the order of the output the order of the pictures.
    pub fn sps(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.put(self.profile.idc() as u32, 8);
        w.put(self.profile.constraints() as u32, 8);
        w.put(self.level as u32, 8);
        w.ue(0); // seq_parameter_set_id
        if self.profile == H264Profile::High {
            w.ue(1); // chroma_format_idc
            w.ue(0); // bit_depth_luma_minus8
            w.ue(0); // bit_depth_chroma_minus8
            w.flag(false); // qpprime_y_zero_transform_bypass_flag
            w.flag(false); // seq_scaling_matrix_present_flag
        }
        w.ue(LOG2_FRAME_NUM - 4);
        w.ue(0); // pic_order_cnt_type
        w.ue(LOG2_POC_LSB - 4);
        w.ue(1); // max_num_ref_frames
        w.flag(false); // gaps_in_frame_num_value_allowed_flag
        w.ue(self.coded_w / 16 - 1);
        w.ue(self.coded_h / 16 - 1);
        w.flag(true); // frame_mbs_only_flag
        w.flag(true); // direct_8x8_inference_flag
        let (right, bottom) = self.crop();
        w.flag(right != 0 || bottom != 0); // frame_cropping_flag
        if right != 0 || bottom != 0 {
            w.ue(0);
            w.ue(right);
            w.ue(0);
            w.ue(bottom);
        }
        w.flag(true); // vui_parameters_present_flag
        w.flag(false); // aspect_ratio_info_present_flag
        w.flag(false); // overscan_info_present_flag
        put_colour(&mut w);
        w.flag(false); // chroma_loc_info_present_flag
        w.flag(false); // timing_info_present_flag
        w.flag(false); // nal_hrd_parameters_present_flag
        w.flag(false); // vcl_hrd_parameters_present_flag
        w.flag(false); // pic_struct_present_flag
        // the decoder shows a picture as it has it: nothing is reordered, one picture is kept for the next
        w.flag(true); // bitstream_restriction_flag
        w.flag(true); // motion_vectors_over_pic_boundaries_flag
        w.ue(0); // max_bytes_per_pic_denom
        w.ue(0); // max_bits_per_mb_denom
        w.ue(15); // log2_max_mv_length_horizontal
        w.ue(15); // log2_max_mv_length_vertical
        w.ue(0); // max_num_reorder_frames
        w.ue(1); // max_dec_frame_buffering
        w.trailing();
        nal(&[0x67], &w)
    }

    /// The picture parameter set: CAVLC, one reference, the control of the deblocking in the slices; High: the transform of 8 × 8.
    pub fn pps(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.ue(0); // pic_parameter_set_id
        w.ue(0); // seq_parameter_set_id
        w.flag(false); // entropy_coding_mode_flag
        w.flag(false); // bottom_field_pic_order_in_frame_present_flag
        w.ue(0); // num_slice_groups_minus1
        w.ue(0); // num_ref_idx_l0_default_active_minus1
        w.ue(0); // num_ref_idx_l1_default_active_minus1
        w.flag(false); // weighted_pred_flag
        w.put(0, 2); // weighted_bipred_idc
        w.se(0); // pic_init_qp_minus26
        w.se(0); // pic_init_qs_minus26
        w.se(0); // chroma_qp_index_offset
        w.flag(true); // deblocking_filter_control_present_flag
        w.flag(false); // constrained_intra_pred_flag
        w.flag(false); // redundant_pic_cnt_present_flag
        if self.transform_8x8() {
            w.flag(true); // transform_8x8_mode_flag
            w.flag(false); // pic_scaling_matrix_present_flag
            w.se(0); // second_chroma_qp_index_offset
        }
        w.trailing();
        nal(&[0x68], &w)
    }

    /// The transform of 8 × 8 is on in the picture parameter set.
    pub fn transform_8x8(&self) -> bool { self.profile == H264Profile::High }

    /// SPS and PPS: what goes in front of a key frame.
    pub fn parameter_sets(&self) -> Vec<u8> {
        let mut out = self.sps();
        out.extend_from_slice(&self.pps());
        out
    }

    /// The header of the slice of a picture - the one slice of it - and its length in bits. The slice data follows at the bit.
    /// `poc_lsb` is the order count of the picture to `LOG2_POC_LSB` bits.
    pub fn slice_header(&self, idr: bool, frame_num: u32, idr_pic_id: u32, poc_lsb: u32) -> (Vec<u8>, u32) {
        let mut w = BitWriter::new();
        w.ue(0); // first_mb_in_slice
        w.ue(if idr { 7 } else { 5 }); // slice_type: I, P - of the whole picture
        w.ue(0); // pic_parameter_set_id
        w.put(frame_num & ((1 << LOG2_FRAME_NUM) - 1), LOG2_FRAME_NUM);
        if idr {
            w.ue(idr_pic_id);
        }
        w.put(poc_lsb & ((1 << LOG2_POC_LSB) - 1), LOG2_POC_LSB);
        if !idr {
            w.flag(false); // num_ref_idx_active_override_flag
            w.flag(false); // ref_pic_list_modification_flag_l0
        }
        if idr {
            w.flag(false); // no_output_of_prior_pics_flag
            w.flag(false); // long_term_reference_flag
        } else {
            w.flag(false); // adaptive_ref_pic_marking_mode_flag
        }
        w.se(0); // slice_qp_delta
        w.ue(0); // disable_deblocking_filter_idc
        w.se(0); // slice_alpha_c0_offset_div2
        w.se(0); // slice_beta_offset_div2
        slice_nal(&[if idr { 0x65 } else { 0x41 }], &w)
    }
}

/// The level of H.265: ( general_level_idc, the luma samples of a picture, the luma samples a second ) of Table A-8.
const HEVC_LEVELS: [(u8, u32, u64); 9] =
    [(93, 983_040, 33_177_600), (120, 2_228_224, 66_846_720), (123, 2_228_224, 133_693_440), (150, 8_912_896, 267_386_880), (153, 8_912_896, 534_773_760), (156, 8_912_896, 1_069_547_520), (180, 35_651_584, 1_069_547_520), (183, 35_651_584, 2_139_095_040), (186, 35_651_584, 4_278_190_080)];

/// The lowest level that holds `width` × `height` at `fps`; the highest when none does.
pub fn hevc_level(width: u32, height: u32, fps: u32) -> u8 {
    let samples = width as u64 * height as u64;
    let rate = samples * fps.max(1) as u64;
    HEVC_LEVELS.iter().find(|&&(_, per_picture, per_second)| samples <= per_picture as u64 && rate <= per_second).map_or(HEVC_LEVELS[HEVC_LEVELS.len() - 1].0, |l| l.0)
}

/// The blocks of H.265, the size of the tree block and of the others as the syntax gives them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HevcBlocks {
    pub log2_min_cb_minus3: u8,
    pub log2_diff_max_min_cb: u8,
    pub log2_min_tb_minus2: u8,
    pub log2_diff_max_min_tb: u8,
    pub depth_inter: u8,
    pub depth_intra: u8,
}

impl HevcBlocks {
    /// 64 × 64 tree blocks ( or 32 × 32 ), blocks of 8 × 8 to 64 × 64, transforms of 4 × 4 to 32 × 32.
    pub fn default_for(log2_ctb: u8) -> Self {
        let log2_ctb = log2_ctb.clamp(5, 6);
        Self { log2_min_cb_minus3: 0, log2_diff_max_min_cb: log2_ctb - 3, log2_min_tb_minus2: 0, log2_diff_max_min_tb: 3, depth_inter: 2, depth_intra: 2 }
    }

    /// What the driver tells in VAConfigAttribEncHEVCBlockSizes ( each field 2 bits ): the blocks within its limits, and the ones
    /// the standard allows; the defaults when what it tells does not make blocks.
    pub fn from_attribute(value: u32) -> Self {
        let field = |shift: u32| (value >> shift) & 3;
        let log2_ctb = (field(0) + 3) as u8;
        let log2_min_ctb = (field(2) + 3) as u8;
        let log2_min_cb = (field(4) + 3) as u8;
        let log2_max_tb = (field(6) + 2) as u8;
        let log2_min_tb = (field(8) + 2) as u8;
        let depth = |max: u32, min: u32| 2u32.clamp(min.min(max), max) as u8;
        let (inter_max, inter_min, intra_max, intra_min) = (field(10), field(12), field(14), field(16));
        if value == 0 || !(4..=6).contains(&log2_ctb) || log2_min_ctb > log2_ctb || log2_min_cb > log2_ctb || log2_min_tb >= log2_ctb || log2_max_tb < log2_min_tb {
            return Self::default_for(6);
        }
        // the smallest block is larger than the smallest transform ( 7.4.3.2.1 ); the largest transform is 32 at most
        let min_cb = log2_min_cb.max(log2_min_tb + 1);
        let max_tb = log2_max_tb.min(5).min(log2_ctb);
        Self {
            log2_min_cb_minus3: min_cb - 3,
            log2_diff_max_min_cb: log2_ctb - min_cb,
            log2_min_tb_minus2: log2_min_tb - 2,
            log2_diff_max_min_tb: max_tb - log2_min_tb,
            depth_inter: depth(inter_max, inter_min).min(log2_ctb - log2_min_tb),
            depth_intra: depth(intra_max, intra_min).min(log2_ctb - log2_min_tb),
        }
    }

    pub fn log2_ctb(&self) -> u32 { self.log2_min_cb_minus3 as u32 + 3 + self.log2_diff_max_min_cb as u32 }

    /// The depth of the changes of the quantizer inside a tree block: the granularity of the rate control.
    pub fn qp_delta_depth(&self) -> u8 { self.log2_diff_max_min_cb.min(2) }
}

/// The parameters of an H.265 stream ( Main profile ) and the headers made from them.
#[derive(Clone, Debug)]
pub struct Hevc {
    pub level:   u8,
    pub width:   u32,
    pub height:  u32,
    pub coded_w: u32,
    pub coded_h: u32,
    pub blocks:  HevcBlocks,
    pub amp:     bool,
    /// The pictures after the first are B slices of two equal lists: what a low-power encoder of Intel takes in place of P slices.
    pub b_slices: bool,
}

impl Hevc {
    pub fn new(width: u32, height: u32, fps: u32, blocks: HevcBlocks, amp: bool, b_slices: bool) -> Self {
        let (coded_w, coded_h) = (align16(width), align16(height));
        Self { level: hevc_level(coded_w, coded_h, fps), width, height, coded_w, coded_h, blocks, amp, b_slices }
    }

    pub fn crop(&self) -> (u32, u32) { ((self.coded_w - self.width) / 2, (self.coded_h - self.height) / 2) }

    /// profile_tier_level( 1, 0 ): Main, the Main Still compatibility flag not set, progressive frames, 44 reserved bits.
    fn profile_tier_level(&self, w: &mut BitWriter) {
        w.put(0, 2); // general_profile_space
        w.flag(false); // general_tier_flag
        w.put(1, 5); // general_profile_idc: Main
        w.put(0x6000_0000, 32); // general_profile_compatibility_flag: Main and Main 10
        w.flag(true); // general_progressive_source_flag
        w.flag(false); // general_interlaced_source_flag
        w.flag(false); // general_non_packed_constraint_flag
        w.flag(true); // general_frame_only_constraint_flag
        w.put(0, 32);
        w.put(0, 12); // the 43 reserved bits and general_inbld_flag
        w.put(self.level as u32, 8); // general_level_idc
    }

    pub fn vps(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.put(0, 4); // vps_video_parameter_set_id
        w.flag(true); // vps_base_layer_internal_flag
        w.flag(true); // vps_base_layer_available_flag
        w.put(0, 6); // vps_max_layers_minus1
        w.put(0, 3); // vps_max_sub_layers_minus1
        w.flag(true); // vps_temporal_id_nesting_flag
        w.put(0xFFFF, 16); // vps_reserved_0xffff_16bits
        self.profile_tier_level(&mut w);
        w.flag(true); // vps_sub_layer_ordering_info_present_flag
        w.ue(1); // vps_max_dec_pic_buffering_minus1
        w.ue(0); // vps_max_num_reorder_pics
        w.ue(0); // vps_max_latency_increase_plus1
        w.put(0, 6); // vps_max_layer_id
        w.ue(0); // vps_num_layer_sets_minus1
        w.flag(false); // vps_timing_info_present_flag
        w.flag(false); // vps_extension_flag
        w.trailing();
        nal(&[32 << 1, 1], &w)
    }

    pub fn sps(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.put(0, 4); // sps_video_parameter_set_id
        w.put(0, 3); // sps_max_sub_layers_minus1
        w.flag(true); // sps_temporal_id_nesting_flag
        self.profile_tier_level(&mut w);
        w.ue(0); // sps_seq_parameter_set_id
        w.ue(1); // chroma_format_idc
        w.ue(self.coded_w);
        w.ue(self.coded_h);
        let (right, bottom) = self.crop();
        w.flag(right != 0 || bottom != 0); // conformance_window_flag
        if right != 0 || bottom != 0 {
            w.ue(0);
            w.ue(right);
            w.ue(0);
            w.ue(bottom);
        }
        w.ue(0); // bit_depth_luma_minus8
        w.ue(0); // bit_depth_chroma_minus8
        w.ue(LOG2_POC_LSB - 4);
        w.flag(true); // sps_sub_layer_ordering_info_present_flag
        w.ue(1); // sps_max_dec_pic_buffering_minus1
        w.ue(0); // sps_max_num_reorder_pics
        w.ue(0); // sps_max_latency_increase_plus1
        let b = &self.blocks;
        w.ue(b.log2_min_cb_minus3 as u32);
        w.ue(b.log2_diff_max_min_cb as u32);
        w.ue(b.log2_min_tb_minus2 as u32);
        w.ue(b.log2_diff_max_min_tb as u32);
        w.ue(b.depth_inter as u32);
        w.ue(b.depth_intra as u32);
        w.flag(false); // scaling_list_enabled_flag
        w.flag(self.amp); // amp_enabled_flag
        w.flag(false); // sample_adaptive_offset_enabled_flag
        w.flag(false); // pcm_enabled_flag
        // one set of reference pictures: the picture before
        w.ue(1); // num_short_term_ref_pic_sets
        w.ue(1); // num_negative_pics
        w.ue(0); // num_positive_pics
        w.ue(0); // delta_poc_s0_minus1
        w.flag(true); // used_by_curr_pic_s0_flag
        w.flag(false); // long_term_ref_pics_present_flag
        w.flag(false); // sps_temporal_mvp_enabled_flag
        w.flag(false); // strong_intra_smoothing_enabled_flag
        w.flag(true); // vui_parameters_present_flag
        w.flag(false); // aspect_ratio_info_present_flag
        w.flag(false); // overscan_info_present_flag
        put_colour(&mut w);
        w.flag(false); // chroma_loc_info_present_flag
        w.flag(false); // neutral_chroma_indication_flag
        w.flag(false); // field_seq_flag
        w.flag(false); // frame_field_info_present_flag
        w.flag(false); // default_display_window_flag
        w.flag(false); // vui_timing_info_present_flag
        w.flag(false); // bitstream_restriction_flag
        w.flag(false); // sps_extension_present_flag
        w.trailing();
        nal(&[33 << 1, 1], &w)
    }

    pub fn pps(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.ue(0); // pps_pic_parameter_set_id
        w.ue(0); // pps_seq_parameter_set_id
        w.flag(false); // dependent_slice_segments_enabled_flag
        w.flag(false); // output_flag_present_flag
        w.put(0, 3); // num_extra_slice_header_bits
        w.flag(false); // sign_data_hiding_enabled_flag
        w.flag(false); // cabac_init_present_flag
        w.ue(0); // num_ref_idx_l0_default_active_minus1
        w.ue(0); // num_ref_idx_l1_default_active_minus1
        w.se(0); // init_qp_minus26
        w.flag(false); // constrained_intra_pred_flag
        w.flag(false); // transform_skip_enabled_flag
        w.flag(true); // cu_qp_delta_enabled_flag: the rate control moves the quantizer
        w.ue(self.blocks.qp_delta_depth() as u32); // diff_cu_qp_delta_depth
        w.se(0); // pps_cb_qp_offset
        w.se(0); // pps_cr_qp_offset
        w.flag(false); // pps_slice_chroma_qp_offsets_present_flag
        w.flag(false); // weighted_pred_flag
        w.flag(false); // weighted_bipred_flag
        w.flag(false); // transquant_bypass_enabled_flag
        w.flag(false); // tiles_enabled_flag
        w.flag(false); // entropy_coding_sync_enabled_flag
        w.flag(true); // pps_loop_filter_across_slices_enabled_flag
        w.flag(false); // deblocking_filter_control_present_flag
        w.flag(false); // pps_scaling_list_data_present_flag
        w.flag(false); // lists_modification_present_flag
        w.ue(0); // log2_parallel_merge_level_minus2
        w.flag(false); // slice_segment_header_extension_present_flag
        w.flag(false); // pps_extension_present_flag
        w.trailing();
        nal(&[34 << 1, 1], &w)
    }

    /// VPS, SPS and PPS: what goes in front of a key frame.
    pub fn parameter_sets(&self) -> Vec<u8> {
        let mut out = self.vps();
        out.extend_from_slice(&self.sps());
        out.extend_from_slice(&self.pps());
        out
    }

    /// The slice type of the pictures that are not the first: 0 B, 1 P.
    pub fn inter_slice_type(&self) -> u8 { if self.b_slices { 0 } else { 1 } }

    /// The header of the slice of a picture - the one slice of it - and its length in bits, the alignment bits at the end counted:
    /// the slice data begins at the next byte.
    pub fn slice_header(&self, idr: bool, poc_lsb: u32) -> (Vec<u8>, u32) {
        let mut w = BitWriter::new();
        w.flag(true); // first_slice_segment_in_pic_flag
        if idr {
            w.flag(false); // no_output_of_prior_pics_flag
        }
        w.ue(0); // slice_pic_parameter_set_id
        w.ue(if idr { 2 } else { self.inter_slice_type() as u32 });
        if !idr {
            w.put(poc_lsb & ((1 << LOG2_POC_LSB) - 1), LOG2_POC_LSB);
            w.flag(true); // short_term_ref_pic_set_sps_flag: the only set of the SPS
            w.flag(false); // num_ref_idx_active_override_flag
            if self.b_slices {
                w.flag(false); // mvd_l1_zero_flag
            }
        }
        w.ue(0); // five_minus_max_num_merge_cand
        w.se(0); // slice_qp_delta
        w.flag(true); // slice_loop_filter_across_slices_enabled_flag
        w.trailing(); // byte_alignment()
        slice_nal(&[(if idr { 19 } else { 1 }) << 1, 1], &w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bits of a header read back: the reader of the tests, written apart from the writer.
    struct Reader<'a> {
        bytes: &'a [u8],
        at:    usize,
    }

    impl<'a> Reader<'a> {
        /// `nal` without its start code, the header of the unit and the emulation prevention.
        fn of(nal: &[u8], header_len: usize) -> (Vec<u8>, Vec<u8>) {
            assert_eq!(&nal[..4], &[0, 0, 0, 1]);
            let mut rbsp = Vec::new();
            let mut zeros = 0;
            for &b in &nal[4 + header_len..] {
                if zeros >= 2 && b == 3 {
                    zeros = 0;
                    continue;
                }
                zeros = if b == 0 { zeros + 1 } else { 0 };
                rbsp.push(b);
            }
            (nal[4..4 + header_len].to_vec(), rbsp)
        }

        fn new(bytes: &'a [u8]) -> Self { Self { bytes, at: 0 } }

        fn bit(&mut self) -> u32 {
            let b = (self.bytes[self.at / 8] >> (7 - self.at % 8)) & 1;
            self.at += 1;
            b as u32
        }

        fn u(&mut self, n: u32) -> u32 { (0..n).fold(0, |v, _| (v << 1) | self.bit()) }

        fn ue(&mut self) -> u32 {
            let mut zeros = 0;
            while self.bit() == 0 {
                zeros += 1;
            }
            ((1u64 << zeros) - 1 + self.u(zeros) as u64) as u32
        }

        fn se(&mut self) -> i32 {
            let k = self.ue();
            if k % 2 == 1 { (k / 2 + 1) as i32 } else { -((k / 2) as i32) }
        }

        /// What is left is the trailing bits: a one, then zeros to the end of the byte.
        fn trailing(&mut self) {
            assert_eq!(self.bit(), 1);
            while self.at % 8 != 0 {
                assert_eq!(self.bit(), 0);
            }
            assert_eq!(self.at, self.bytes.len() * 8);
        }
    }

    #[test]
    fn exp_golomb_codes() {
        let mut w = BitWriter::new();
        for v in [0, 1, 2, 3, 4, 7, 8] {
            w.ue(v);
        }
        // 1 010 011 00100 00101 0001000 0001001 and the padding
        assert_eq!(w.bits(), 1 + 3 + 3 + 5 + 5 + 7 + 7);
        assert_eq!(w.bytes(), &[0b1010_0110, 0b0100_0010, 0b1000_1000, 0b0001_0010]);
        let mut w = BitWriter::new();
        for v in [0, 1, -1, 2, -2] {
            w.se(v);
        }
        // 1 010 011 00100 00101
        assert_eq!(w.bytes(), &[0b1010_0110, 0b0100_0010, 0b1000_0000]);
        let mut w = BitWriter::new();
        w.ue(u32::MAX);
        assert_eq!(w.bits(), 65);
        let mut r = Reader::new(w.bytes());
        assert_eq!(r.ue(), u32::MAX);
    }

    #[test]
    fn put_and_trailing() {
        let mut w = BitWriter::new();
        w.put(0b101, 3);
        w.put(0xABCD, 16);
        w.put(0xFFFF_FFFF, 32);
        w.put(7, 0);
        assert_eq!(w.bits(), 51);
        w.trailing();
        assert_eq!(w.bits() % 8, 0);
        let mut r = Reader::new(w.bytes());
        assert_eq!(r.u(3), 0b101);
        assert_eq!(r.u(16), 0xABCD);
        assert_eq!(r.u(32), 0xFFFF_FFFF);
        r.trailing();
    }

    #[test]
    fn packs_bit_fields() {
        // as a C compiler lays out `unsigned a : 2; unsigned b : 1; unsigned c : 4; unsigned d : 1`
        assert_eq!(pack(&[(3, 2), (0, 1), (9, 4), (1, 1)]), 3 | (9 << 3) | (1 << 7));
        assert_eq!(pack(&[(1, 1); 32]), u32::MAX);
        assert_eq!(pack(&[]), 0);
    }

    #[test]
    fn emulation_prevention() {
        let mut out = Vec::new();
        assert_eq!(escape(&[0, 0, 1, 0, 0, 0, 0, 0, 4, 0, 0, 3, 7], &mut out), 4);
        assert_eq!(out, [0, 0, 3, 1, 0, 0, 3, 0, 0, 3, 0, 4, 0, 0, 3, 3, 7]);
        let mut out = Vec::new();
        assert_eq!(escape(&[1, 2, 0, 3], &mut out), 0);
        assert_eq!(out, [1, 2, 0, 3]);
    }

    #[test]
    fn h264_pps_is_the_known_one() {
        // the PPS of a baseline stream as the encoders write it
        let p = H264::new(H264Profile::ConstrainedBaseline, 1920, 1080, 30);
        assert_eq!(p.pps(), [0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
        // High adds the transform of 8 x 8 and the second chroma offset
        let p = H264::new(H264Profile::High, 1920, 1080, 30);
        let (head, rbsp) = Reader::of(&p.pps(), 1);
        assert_eq!(head, [0x68]);
        let mut r = Reader::new(&rbsp);
        assert_eq!((r.ue(), r.ue(), r.bit(), r.bit(), r.ue(), r.ue(), r.ue(), r.bit(), r.u(2)), (0, 0, 0, 0, 0, 0, 0, 0, 0));
        assert_eq!((r.se(), r.se(), r.se(), r.bit(), r.bit(), r.bit()), (0, 0, 0, 1, 0, 0));
        assert_eq!((r.bit(), r.bit(), r.se()), (1, 0, 0));
        r.trailing();
    }

    #[test]
    fn h264_levels() {
        assert_eq!(h264_level(1280, 720, 30), 31);
        assert_eq!(h264_level(1920, 1088, 30), 40);
        assert_eq!(h264_level(1920, 1088, 60), 42);
        assert_eq!(h264_level(3840, 2160, 30), 51);
        assert_eq!(h264_level(3840, 2160, 60), 52);
        assert_eq!(h264_level(16, 16, 1), 30);
    }

    fn check_sps(profile: H264Profile, width: u32, height: u32) {
        let p = H264::new(profile, width, height, 30);
        let (head, rbsp) = Reader::of(&p.sps(), 1);
        assert_eq!(head, [0x67]);
        let mut r = Reader::new(&rbsp);
        assert_eq!(r.u(8), profile.idc() as u32);
        assert_eq!(r.u(8), if profile == H264Profile::ConstrainedBaseline { 0xC0 } else { 0 });
        assert_eq!(r.u(8), p.level as u32);
        assert_eq!(r.ue(), 0);
        if profile == H264Profile::High {
            assert_eq!((r.ue(), r.ue(), r.ue(), r.bit(), r.bit()), (1, 0, 0, 0, 0));
        }
        assert_eq!(r.ue(), LOG2_FRAME_NUM - 4);
        assert_eq!(r.ue(), 0);
        assert_eq!(r.ue(), LOG2_POC_LSB - 4);
        assert_eq!(r.ue(), 1);
        assert_eq!(r.bit(), 0);
        assert_eq!(r.ue() + 1, p.coded_w / 16);
        assert_eq!(r.ue() + 1, p.coded_h / 16);
        assert_eq!((r.bit(), r.bit()), (1, 1));
        let (right, bottom) = p.crop();
        assert_eq!(r.bit(), (right != 0 || bottom != 0) as u32);
        if right != 0 || bottom != 0 {
            assert_eq!((r.ue(), r.ue(), r.ue(), r.ue()), (0, right, 0, bottom));
            // the cropped picture is the display
            assert_eq!(p.coded_w - 2 * right, width);
            assert_eq!(p.coded_h - 2 * bottom, height);
        }
        // the VUI: colour of BT.709, the restrictions of a stream with nothing reordered
        assert_eq!((r.bit(), r.bit(), r.bit()), (1, 0, 0));
        assert_eq!((r.bit(), r.u(3), r.bit(), r.bit(), r.u(8), r.u(8), r.u(8)), (1, 5, 0, 1, 1, 1, 1));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.bit(), r.bit()), (0, 0, 0, 0, 0));
        assert_eq!((r.bit(), r.bit(), r.ue(), r.ue(), r.ue(), r.ue(), r.ue(), r.ue()), (1, 1, 0, 0, 15, 15, 0, 1));
        r.trailing();
    }

    #[test]
    fn h264_sps_reads_back() {
        for profile in [H264Profile::ConstrainedBaseline, H264Profile::Main, H264Profile::High] {
            check_sps(profile, 1920, 1080);
            check_sps(profile, 1280, 720);
            check_sps(profile, 3840, 2160);
            check_sps(profile, 1366, 768);
            check_sps(profile, 2560, 1440);
        }
        // the first bytes of the SPS of a 1080p stream of constrained baseline at level 4.0: 67 42 C0 28
        let p = H264::new(H264Profile::ConstrainedBaseline, 1920, 1080, 30);
        assert_eq!(&p.sps()[..8], &[0, 0, 0, 1, 0x67, 0x42, 0xC0, 0x28]);
    }

    #[test]
    fn h264_slice_headers() {
        let p = H264::new(H264Profile::Main, 1920, 1080, 30);
        let (nal, bits) = p.slice_header(true, 0, 5, 0);
        assert_eq!(&nal[..5], &[0, 0, 0, 1, 0x65]);
        let (_, rbsp) = Reader::of(&nal, 1);
        let mut r = Reader::new(&rbsp);
        assert_eq!((r.ue(), r.ue(), r.ue(), r.u(8), r.ue(), r.u(8)), (0, 7, 0, 0, 5, 0));
        assert_eq!((r.bit(), r.bit(), r.se(), r.ue(), r.se(), r.se()), (0, 0, 0, 0, 0, 0));
        // the bits counted are the start code, the unit header and what was written: here the end falls inside the last byte
        assert_eq!(bits as usize, 5 * 8 + r.at);
        let (nal, bits) = p.slice_header(false, 300, 0, 600);
        assert_eq!(&nal[..5], &[0, 0, 0, 1, 0x41]);
        let (_, rbsp) = Reader::of(&nal, 1);
        let mut r = Reader::new(&rbsp);
        // frame_num and the order count wrap at 8 bits
        assert_eq!((r.ue(), r.ue(), r.ue(), r.u(8), r.u(8)), (0, 5, 0, 300 & 255, 600 & 255));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.se(), r.ue(), r.se(), r.se()), (0, 0, 0, 0, 0, 0, 0));
        assert_eq!(bits as usize, 5 * 8 + r.at);
    }

    #[test]
    fn hevc_levels() {
        assert_eq!(hevc_level(1920, 1088, 30), 120);
        assert_eq!(hevc_level(1920, 1088, 60), 123);
        assert_eq!(hevc_level(3840, 2160, 30), 150);
        assert_eq!(hevc_level(3840, 2160, 60), 153);
        assert_eq!(hevc_level(640, 368, 30), 93);
    }

    #[test]
    fn hevc_vps_is_the_known_one() {
        // x265 writes `40 01 0c 01 ff ff 01 60 00 00 03 00 90 00 00 03 00 00 03 00 5d` for level 3.1 up to the level
        let mut p = Hevc::new(640, 360, 30, HevcBlocks::default_for(6), false, false);
        p.level = 93;
        let vps = p.vps();
        assert_eq!(&vps[..4], &[0, 0, 0, 1]);
        assert_eq!(&vps[4..4 + 21], &[0x40, 0x01, 0x0c, 0x01, 0xff, 0xff, 0x01, 0x60, 0x00, 0x00, 0x03, 0x00, 0x90, 0x00, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x5d]);
    }

    fn read_ptl(r: &mut Reader, level: u8) {
        assert_eq!((r.u(2), r.bit(), r.u(5), r.u(32)), (0, 0, 1, 0x6000_0000));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.bit()), (1, 0, 0, 1));
        assert_eq!((r.u(32), r.u(12), r.u(8)), (0, 0, level as u32));
    }

    fn check_hevc(width: u32, height: u32, blocks: HevcBlocks, amp: bool) {
        let p = Hevc::new(width, height, 30, blocks, amp, false);
        let (head, rbsp) = Reader::of(&p.sps(), 2);
        assert_eq!(head, [66, 1]);
        let mut r = Reader::new(&rbsp);
        assert_eq!((r.u(4), r.u(3), r.bit()), (0, 0, 1));
        read_ptl(&mut r, p.level);
        assert_eq!((r.ue(), r.ue(), r.ue(), r.ue()), (0, 1, p.coded_w, p.coded_h));
        let (right, bottom) = p.crop();
        assert_eq!(r.bit(), (right != 0 || bottom != 0) as u32);
        if right != 0 || bottom != 0 {
            assert_eq!((r.ue(), r.ue(), r.ue(), r.ue()), (0, right, 0, bottom));
            assert_eq!(p.coded_w - 2 * right, width);
            assert_eq!(p.coded_h - 2 * bottom, height);
        }
        assert_eq!((r.ue(), r.ue(), r.ue(), r.bit(), r.ue(), r.ue(), r.ue()), (0, 0, LOG2_POC_LSB - 4, 1, 1, 0, 0));
        let b = blocks;
        assert_eq!((r.ue(), r.ue(), r.ue(), r.ue(), r.ue(), r.ue()), (b.log2_min_cb_minus3 as u32, b.log2_diff_max_min_cb as u32, b.log2_min_tb_minus2 as u32, b.log2_diff_max_min_tb as u32, b.depth_inter as u32, b.depth_intra as u32));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.bit()), (0, amp as u32, 0, 0));
        assert_eq!((r.ue(), r.ue(), r.ue(), r.ue(), r.bit()), (1, 1, 0, 0, 1));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.bit()), (0, 0, 0, 1));
        // the VUI: the colour of BT.709, nothing else
        assert_eq!((r.bit(), r.bit(), r.bit(), r.u(3), r.bit(), r.bit(), r.u(8), r.u(8), r.u(8)), (0, 0, 1, 5, 0, 1, 1, 1, 1));
        for _ in 0..8 {
            assert_eq!(r.bit(), 0);
        }
        r.trailing();
    }

    #[test]
    fn hevc_sps_reads_back() {
        for (w, h) in [(1920, 1080), (1280, 720), (3840, 2160), (1366, 768), (640, 360)] {
            check_hevc(w, h, HevcBlocks::default_for(6), false);
            check_hevc(w, h, HevcBlocks::default_for(5), true);
        }
    }

    #[test]
    fn hevc_pps_reads_back() {
        let p = Hevc::new(1920, 1080, 30, HevcBlocks::default_for(6), false, false);
        let (head, rbsp) = Reader::of(&p.pps(), 2);
        assert_eq!(head, [68, 1]);
        let mut r = Reader::new(&rbsp);
        assert_eq!((r.ue(), r.ue(), r.bit(), r.bit(), r.u(3), r.bit(), r.bit(), r.ue(), r.ue(), r.se()), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.ue(), r.se(), r.se()), (0, 0, 1, 2, 0, 0));
        assert_eq!((r.bit(), r.bit(), r.bit(), r.bit(), r.bit(), r.bit(), r.bit(), r.bit()), (0, 0, 0, 0, 0, 0, 1, 0));
        assert_eq!((r.bit(), r.bit(), r.ue(), r.bit(), r.bit()), (0, 0, 0, 0, 0));
        r.trailing();
    }

    #[test]
    fn hevc_slice_headers() {
        for b in [false, true] {
            let p = Hevc::new(1920, 1080, 30, HevcBlocks::default_for(5), false, b);
            let (nal, bits) = p.slice_header(true, 0);
            assert_eq!(&nal[..6], &[0, 0, 0, 1, 19 << 1, 1]);
            let (_, rbsp) = Reader::of(&nal, 2);
            let mut r = Reader::new(&rbsp);
            assert_eq!((r.bit(), r.bit(), r.ue(), r.ue(), r.ue(), r.se(), r.bit()), (1, 0, 0, 2, 0, 0, 1));
            r.trailing();
            // the alignment is counted: the data starts at a byte
            assert_eq!(bits % 8, 0);
            let (nal, bits) = p.slice_header(false, 261);
            assert_eq!(&nal[..6], &[0, 0, 0, 1, 1 << 1, 1]);
            let (_, rbsp) = Reader::of(&nal, 2);
            let mut r = Reader::new(&rbsp);
            assert_eq!((r.bit(), r.ue(), r.ue(), r.u(8), r.bit(), r.bit()), (1, 0, if b { 0 } else { 1 }, 261 & 255, 1, 0));
            if b {
                assert_eq!(r.bit(), 0);
            }
            assert_eq!((r.ue(), r.se(), r.bit()), (0, 0, 1));
            r.trailing();
            assert_eq!(bits % 8, 0);
        }
    }

    #[test]
    fn hevc_blocks_from_the_driver() {
        // the limits of the driver: tree blocks of 16 to 64, blocks of 8, transforms of 4 to 32
        let attr = |ctb: u32, min_ctb: u32, min_cb: u32, max_tb: u32, min_tb: u32| ctb | (min_ctb << 2) | (min_cb << 4) | (max_tb << 6) | (min_tb << 8) | (2 << 10) | (1 << 12) | (2 << 14) | (1 << 16);
        let b = HevcBlocks::from_attribute(attr(3, 1, 0, 3, 0));
        assert_eq!(b, HevcBlocks { log2_min_cb_minus3: 0, log2_diff_max_min_cb: 3, log2_min_tb_minus2: 0, log2_diff_max_min_tb: 3, depth_inter: 2, depth_intra: 2 });
        assert_eq!(b.log2_ctb(), 6);
        assert_eq!(b.qp_delta_depth(), 2);
        // a tree block of 32
        let b = HevcBlocks::from_attribute(attr(2, 1, 0, 3, 0));
        assert_eq!(b.log2_ctb(), 5);
        // nothing told, or nonsense: the defaults
        assert_eq!(HevcBlocks::from_attribute(0), HevcBlocks::default_for(6));
        assert_eq!(HevcBlocks::from_attribute(attr(0, 0, 0, 0, 0)), HevcBlocks::default_for(6));
    }

    #[test]
    fn parameter_sets_are_put_in_front_once() {
        let h = H264::new(H264Profile::Main, 640, 360, 30);
        let sets = h.parameter_sets();
        assert_eq!(nal_types(&sets, false), [7, 8]);
        let idr = vec![0, 0, 0, 1, 0x65, 0x88, 0x84];
        let out = with_parameter_sets(idr.clone(), &sets, false);
        assert_eq!(nal_types(&out, false), [7, 8, 5]);
        assert!(out.ends_with(&idr));
        // one that has them is left alone
        assert_eq!(with_parameter_sets(out.clone(), &sets, false), out);
        let e = Hevc::new(640, 360, 30, HevcBlocks::default_for(6), false, false);
        let sets = e.parameter_sets();
        assert_eq!(nal_types(&sets, true), [32, 33, 34]);
        let out = with_parameter_sets(vec![0, 0, 1, 19 << 1, 1, 0xAF], &sets, true);
        assert_eq!(nal_types(&out, true), [32, 33, 34, 19]);
    }
}
