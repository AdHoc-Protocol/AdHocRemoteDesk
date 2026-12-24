// H.264 and H.265 by the GPU: VA-API, on the DRM render node of an Intel or an AMD GPU. libva and libva-drm are opened when the program
// runs ( libloading ): none is linked, none is needed to build or to start - a machine without them has no hardware encoder, and the
// CPU encoder takes the video. The probe at the first use tries every render node: an encoder is made and gives two frames, and what
// does not work is not offered. The frames are those of the capture, converted to NV12 by the CPU ( ./yuv.rs ) and written to the
// surface; the headers of the stream are written by the host ( ./headers.rs ) and given as packed headers when the driver takes
// them, the driver writes its own when it does not, and a key frame has its parameter sets in front in any case. One reference
// frame, no B-frames, constant bitrate that can change from the next frame, a key frame on demand.

use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use libloading::Library;

use super::headers::{align16, pack, with_parameter_sets, Hevc, HevcBlocks, H264, H264Profile};
use super::yuv::{self, Layout};
use crate::video::{Codec, Error, Unit};

type Status = c_int;
type Display = *mut c_void;
type Id = u32;

const INVALID: Id = 0xFFFF_FFFF;
const ATTRIB_NOT_SUPPORTED: u32 = 0x8000_0000;

const PROFILE_H264_MAIN: i32 = 6;
const PROFILE_H264_HIGH: i32 = 7;
const PROFILE_H264_CONSTRAINED_BASELINE: i32 = 13;
const PROFILE_HEVC_MAIN: i32 = 17;
const ENTRYPOINT_ENC_SLICE: i32 = 6;
const ENTRYPOINT_ENC_SLICE_LP: i32 = 8;

const ATTRIB_RT_FORMAT: u32 = 0;
const ATTRIB_RATE_CONTROL: u32 = 5;
const ATTRIB_PACKED_HEADERS: u32 = 10;
const ATTRIB_MAX_PICTURE_WIDTH: u32 = 18;
const ATTRIB_MAX_PICTURE_HEIGHT: u32 = 19;
const ATTRIB_HEVC_FEATURES: u32 = 50;
const ATTRIB_HEVC_BLOCK_SIZES: u32 = 51;

const RT_FORMAT_YUV420: u32 = 1;
const RC_CBR: u32 = 2;
const PACKED_SEQUENCE: u32 = 1;
const PACKED_PICTURE: u32 = 2;
const PACKED_SLICE: u32 = 4;

const FOURCC_NV12: u32 = 0x3231_564E;
const PROGRESSIVE: c_int = 1;

const BUFFER_CODED: c_int = 21;
const BUFFER_SEQUENCE: c_int = 22;
const BUFFER_PICTURE: c_int = 23;
const BUFFER_SLICE: c_int = 24;
const BUFFER_PACKED_PARAMETER: c_int = 25;
const BUFFER_PACKED_DATA: c_int = 26;
const BUFFER_MISC: c_int = 27;

const MISC_FRAME_RATE: u32 = 0;
const MISC_RATE_CONTROL: u32 = 1;
const MISC_HRD: u32 = 5;
const PACKED_HEADER_SEQUENCE: u32 = 1;
const PACKED_HEADER_PICTURE: u32 = 2;
const PACKED_HEADER_SLICE: u32 = 3;

const SURFACE_ATTRIB_PIXEL_FORMAT: u32 = 1;
const SURFACE_ATTRIB_SETTABLE: u32 = 2;
const GENERIC_VALUE_INTEGER: i32 = 1;

const PICTURE_H264_INVALID: u32 = 1;
const PICTURE_H264_SHORT_TERM_REFERENCE: u32 = 8;
const PICTURE_HEVC_INVALID: u32 = 1;
const PICTURE_HEVC_RPS_ST_CURR_BEFORE: u32 = 0x10;

/// The surfaces: the one the frame is written to, and two for the pictures the encoder reconstructs - the last is the reference.
const SURFACES: usize = 3;
/// The quantizers the rate control keeps between.
const QP_MIN: u32 = 10;
const QP_MAX: u32 = 51;

#[repr(C)]
struct ConfigAttrib {
    kind:  u32,
    value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ImageFormat {
    fourcc:         u32,
    byte_order:     u32,
    bits_per_pixel: u32,
    depth:          u32,
    red_mask:       u32,
    green_mask:     u32,
    blue_mask:      u32,
    alpha_mask:     u32,
    reserved:       [u32; 4],
}

#[repr(C)]
struct Image {
    image_id:            u32,
    format:              ImageFormat,
    buf:                 u32,
    width:               u16,
    height:              u16,
    data_size:           u32,
    num_planes:          u32,
    pitches:             [u32; 3],
    offsets:             [u32; 3],
    num_palette_entries: i32,
    entry_bytes:         i32,
    component_order:     [i8; 4],
    reserved:            [u32; 4],
}

#[repr(C)]
struct GenericValue {
    kind:  i32,
    /// The union: the integer is in its first four bytes.
    value: u64,
}

#[repr(C)]
struct SurfaceAttrib {
    kind:  u32,
    flags: u32,
    value: GenericValue,
}

#[repr(C)]
struct CodedSegment {
    size:       u32,
    bit_offset: u32,
    status:     u32,
    reserved:   u32,
    buf:        *mut c_void,
    next:       *mut c_void,
    padding:    [u32; 4],
}

#[repr(C)]
struct PackedParameter {
    kind:                u32,
    bit_length:          u32,
    has_emulation_bytes: u8,
    reserved:            [u32; 4],
}

/// VAEncMiscParameterBuffer with VAEncMiscParameterRateControl behind its type.
#[repr(C)]
struct MiscRateControl {
    kind:               u32,
    bits_per_second:    u32,
    target_percentage:  u32,
    window_size:        u32,
    initial_qp:         u32,
    min_qp:             u32,
    basic_unit_size:    u32,
    flags:              u32,
    icq_quality_factor: u32,
    max_qp:             u32,
    quality_factor:     u32,
    target_frame_size:  u32,
    reserved:           [u32; 4],
}

#[repr(C)]
struct MiscHrd {
    kind:                   u32,
    initial_buffer_fullness: u32,
    buffer_size:            u32,
    reserved:               [u32; 4],
}

#[repr(C)]
struct MiscFrameRate {
    kind:      u32,
    framerate: u32,
    flags:     u32,
    reserved:  [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PictureH264 {
    picture_id: u32,
    frame_idx:  u32,
    flags:      u32,
    top:        i32,
    bottom:     i32,
    reserved:   [u32; 4],
}

impl PictureH264 {
    const NONE: Self = Self { picture_id: INVALID, frame_idx: 0, flags: PICTURE_H264_INVALID, top: 0, bottom: 0, reserved: [0; 4] };
}

#[repr(C)]
struct SequenceH264 {
    seq_parameter_set_id: u8,
    level_idc:            u8,
    intra_period:         u32,
    intra_idr_period:     u32,
    ip_period:            u32,
    bits_per_second:      u32,
    max_num_ref_frames:   u32,
    picture_width_in_mbs:  u16,
    picture_height_in_mbs: u16,
    seq_fields:           u32,
    bit_depth_luma_minus8:   u8,
    bit_depth_chroma_minus8: u8,
    num_ref_frames_in_pic_order_cnt_cycle: u8,
    offset_for_non_ref_pic:         i32,
    offset_for_top_to_bottom_field: i32,
    offset_for_ref_frame:           [i32; 256],
    frame_cropping_flag:     u8,
    frame_crop_left_offset:  u32,
    frame_crop_right_offset: u32,
    frame_crop_top_offset:   u32,
    frame_crop_bottom_offset: u32,
    vui_parameters_present_flag: u8,
    vui_fields:          u32,
    aspect_ratio_idc:    u8,
    sar_width:           u32,
    sar_height:          u32,
    num_units_in_tick:   u32,
    time_scale:          u32,
    reserved:            [u32; 4],
}

#[repr(C)]
struct PictureParamH264 {
    curr_pic:         PictureH264,
    reference_frames: [PictureH264; 16],
    coded_buf:        u32,
    pic_parameter_set_id: u8,
    seq_parameter_set_id: u8,
    last_picture:     u8,
    frame_num:        u16,
    pic_init_qp:      u8,
    num_ref_idx_l0_active_minus1: u8,
    num_ref_idx_l1_active_minus1: u8,
    chroma_qp_index_offset:        i8,
    second_chroma_qp_index_offset: i8,
    pic_fields:       u32,
    reserved:         [u32; 4],
}

#[repr(C)]
struct SliceParamH264 {
    macroblock_address: u32,
    num_macroblocks:    u32,
    macroblock_info:    u32,
    slice_type:         u8,
    pic_parameter_set_id: u8,
    idr_pic_id:         u16,
    pic_order_cnt_lsb:  u16,
    delta_pic_order_cnt_bottom: i32,
    delta_pic_order_cnt: [i32; 2],
    direct_spatial_mv_pred_flag:      u8,
    num_ref_idx_active_override_flag: u8,
    num_ref_idx_l0_active_minus1:     u8,
    num_ref_idx_l1_active_minus1:     u8,
    ref_pic_list0:      [PictureH264; 32],
    ref_pic_list1:      [PictureH264; 32],
    luma_log2_weight_denom:   u8,
    chroma_log2_weight_denom: u8,
    luma_weight_l0_flag:      u8,
    luma_weight_l0:           [i16; 32],
    luma_offset_l0:           [i16; 32],
    chroma_weight_l0_flag:    u8,
    chroma_weight_l0:         [[i16; 2]; 32],
    chroma_offset_l0:         [[i16; 2]; 32],
    luma_weight_l1_flag:      u8,
    luma_weight_l1:           [i16; 32],
    luma_offset_l1:           [i16; 32],
    chroma_weight_l1_flag:    u8,
    chroma_weight_l1:         [[i16; 2]; 32],
    chroma_offset_l1:         [[i16; 2]; 32],
    cabac_init_idc:           u8,
    slice_qp_delta:           i8,
    disable_deblocking_filter_idc: u8,
    slice_alpha_c0_offset_div2: i8,
    slice_beta_offset_div2:   i8,
    reserved:                 [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PictureHevc {
    picture_id:    u32,
    pic_order_cnt: i32,
    flags:         u32,
    reserved:      [u32; 4],
}

impl PictureHevc {
    const NONE: Self = Self { picture_id: INVALID, pic_order_cnt: 0, flags: PICTURE_HEVC_INVALID, reserved: [0; 4] };
}

#[repr(C)]
struct SequenceHevc {
    general_profile_idc: u8,
    general_level_idc:   u8,
    general_tier_flag:   u8,
    intra_period:        u32,
    intra_idr_period:    u32,
    ip_period:           u32,
    bits_per_second:     u32,
    pic_width_in_luma_samples:  u16,
    pic_height_in_luma_samples: u16,
    seq_fields:          u32,
    log2_min_luma_coding_block_size_minus3:   u8,
    log2_diff_max_min_luma_coding_block_size: u8,
    log2_min_transform_block_size_minus2:     u8,
    log2_diff_max_min_transform_block_size:   u8,
    max_transform_hierarchy_depth_inter:      u8,
    max_transform_hierarchy_depth_intra:      u8,
    pcm_sample_bit_depth_luma_minus1:         u32,
    pcm_sample_bit_depth_chroma_minus1:       u32,
    log2_min_pcm_luma_coding_block_size_minus3: u32,
    log2_max_pcm_luma_coding_block_size_minus3: u32,
    vui_parameters_present_flag: u8,
    vui_fields:          u32,
    aspect_ratio_idc:    u8,
    sar_width:           u32,
    sar_height:          u32,
    vui_num_units_in_tick: u32,
    vui_time_scale:      u32,
    min_spatial_segmentation_idc: u16,
    max_bytes_per_pic_denom:      u8,
    max_bits_per_min_cu_denom:    u8,
    scc_fields:          u32,
    reserved:            [u32; 7],
}

#[repr(C)]
struct PictureParamHevc {
    decoded_curr_pic:   PictureHevc,
    reference_frames:   [PictureHevc; 15],
    coded_buf:          u32,
    collocated_ref_pic_index: u8,
    last_picture:       u8,
    pic_init_qp:        u8,
    diff_cu_qp_delta_depth: u8,
    pps_cb_qp_offset:   i8,
    pps_cr_qp_offset:   i8,
    num_tile_columns_minus1: u8,
    num_tile_rows_minus1:    u8,
    column_width_minus1: [u8; 19],
    row_height_minus1:   [u8; 21],
    log2_parallel_merge_level_minus2: u8,
    ctu_max_bitsize_allowed:          u8,
    num_ref_idx_l0_default_active_minus1: u8,
    num_ref_idx_l1_default_active_minus1: u8,
    slice_pic_parameter_set_id: u8,
    nal_unit_type:      u8,
    pic_fields:         u32,
    hierarchical_level_plus1: u8,
    va_byte_reserved:   u8,
    scc_fields:         u16,
    reserved:           [u32; 15],
}

#[repr(C)]
struct SliceParamHevc {
    slice_segment_address: u32,
    num_ctu_in_slice:      u32,
    slice_type:            u8,
    slice_pic_parameter_set_id: u8,
    num_ref_idx_l0_active_minus1: u8,
    num_ref_idx_l1_active_minus1: u8,
    ref_pic_list0:         [PictureHevc; 15],
    ref_pic_list1:         [PictureHevc; 15],
    luma_log2_weight_denom:       u8,
    delta_chroma_log2_weight_denom: i8,
    delta_luma_weight_l0:  [i8; 15],
    luma_offset_l0:        [i8; 15],
    delta_chroma_weight_l0: [[i8; 2]; 15],
    chroma_offset_l0:      [[i8; 2]; 15],
    delta_luma_weight_l1:  [i8; 15],
    luma_offset_l1:        [i8; 15],
    delta_chroma_weight_l1: [[i8; 2]; 15],
    chroma_offset_l1:      [[i8; 2]; 15],
    max_num_merge_cand:    u8,
    slice_qp_delta:        i8,
    slice_cb_qp_offset:    i8,
    slice_cr_qp_offset:    i8,
    slice_beta_offset_div2: i8,
    slice_tc_offset_div2:  i8,
    slice_fields:          u32,
    pred_weight_table_bit_offset: u32,
    pred_weight_table_bit_length: u32,
    reserved:              [u32; 6],
}

/// A structure of C of numbers only, all zero.
fn zeroed<T>() -> T {
    // SAFETY: only the structures above are made so: integers, arrays of them and pointers that may be null
    unsafe { std::mem::zeroed() }
}

type MessageCallback = Option<unsafe extern "C" fn(*mut c_void, *const c_char)>;

/// The functions of libva and libva-drm.
struct Va {
    _va:                 Library,
    _drm:                Library,
    get_display_drm:     unsafe extern "C" fn(c_int) -> Display,
    initialize:          unsafe extern "C" fn(Display, *mut c_int, *mut c_int) -> Status,
    terminate:           unsafe extern "C" fn(Display) -> Status,
    error_str:           unsafe extern "C" fn(Status) -> *const c_char,
    query_vendor_string: unsafe extern "C" fn(Display) -> *const c_char,
    set_error_callback:  unsafe extern "C" fn(Display, MessageCallback, *mut c_void) -> *mut c_void,
    set_info_callback:   unsafe extern "C" fn(Display, MessageCallback, *mut c_void) -> *mut c_void,
    max_num_profiles:    unsafe extern "C" fn(Display) -> c_int,
    query_config_profiles: unsafe extern "C" fn(Display, *mut i32, *mut c_int) -> Status,
    max_num_entrypoints: unsafe extern "C" fn(Display) -> c_int,
    query_config_entrypoints: unsafe extern "C" fn(Display, i32, *mut i32, *mut c_int) -> Status,
    get_config_attributes: unsafe extern "C" fn(Display, i32, i32, *mut ConfigAttrib, c_int) -> Status,
    create_config:       unsafe extern "C" fn(Display, i32, i32, *mut ConfigAttrib, c_int, *mut Id) -> Status,
    destroy_config:      unsafe extern "C" fn(Display, Id) -> Status,
    create_surfaces:     unsafe extern "C" fn(Display, c_uint, c_uint, c_uint, *mut Id, c_uint, *mut SurfaceAttrib, c_uint) -> Status,
    destroy_surfaces:    unsafe extern "C" fn(Display, *mut Id, c_int) -> Status,
    create_context:      unsafe extern "C" fn(Display, Id, c_int, c_int, c_int, *mut Id, c_int, *mut Id) -> Status,
    destroy_context:     unsafe extern "C" fn(Display, Id) -> Status,
    create_buffer:       unsafe extern "C" fn(Display, Id, c_int, c_uint, c_uint, *mut c_void, *mut Id) -> Status,
    map_buffer:          unsafe extern "C" fn(Display, Id, *mut *mut c_void) -> Status,
    unmap_buffer:        unsafe extern "C" fn(Display, Id) -> Status,
    destroy_buffer:      unsafe extern "C" fn(Display, Id) -> Status,
    begin_picture:       unsafe extern "C" fn(Display, Id, Id) -> Status,
    render_picture:      unsafe extern "C" fn(Display, Id, *mut Id, c_int) -> Status,
    end_picture:         unsafe extern "C" fn(Display, Id) -> Status,
    sync_surface:        unsafe extern "C" fn(Display, Id) -> Status,
    derive_image:        unsafe extern "C" fn(Display, Id, *mut Image) -> Status,
    create_image:        unsafe extern "C" fn(Display, *mut ImageFormat, c_int, c_int, *mut Image) -> Status,
    destroy_image:       unsafe extern "C" fn(Display, Id) -> Status,
    put_image:           unsafe extern "C" fn(Display, Id, Id, c_int, c_int, c_uint, c_uint, c_int, c_int, c_uint, c_uint) -> Status,
    max_num_image_formats: unsafe extern "C" fn(Display) -> c_int,
    query_image_formats: unsafe extern "C" fn(Display, *mut ImageFormat, *mut c_int) -> Status,
}

/// The symbol `name` of `lib`.
unsafe fn symbol<T: Copy>(lib: &Library, name: &str) -> Result<T, String> {
    lib.get::<T>(name.as_bytes()).map(|s| *s).map_err(|e| format!("{name}: {e}"))
}

fn load() -> Result<Va, String> {
    // SAFETY: the libraries run the code of their own when opened; the types of the functions are those of va.h and va_drm.h
    unsafe {
        let va = Library::new("libva.so.2").map_err(|e| format!("libva.so.2: {e}"))?;
        let drm = Library::new("libva-drm.so.2").map_err(|e| format!("libva-drm.so.2: {e}"))?;
        Ok(Va {
            get_display_drm: symbol(&drm, "vaGetDisplayDRM")?,
            initialize: symbol(&va, "vaInitialize")?,
            terminate: symbol(&va, "vaTerminate")?,
            error_str: symbol(&va, "vaErrorStr")?,
            query_vendor_string: symbol(&va, "vaQueryVendorString")?,
            set_error_callback: symbol(&va, "vaSetErrorCallback")?,
            set_info_callback: symbol(&va, "vaSetInfoCallback")?,
            max_num_profiles: symbol(&va, "vaMaxNumProfiles")?,
            query_config_profiles: symbol(&va, "vaQueryConfigProfiles")?,
            max_num_entrypoints: symbol(&va, "vaMaxNumEntrypoints")?,
            query_config_entrypoints: symbol(&va, "vaQueryConfigEntrypoints")?,
            get_config_attributes: symbol(&va, "vaGetConfigAttributes")?,
            create_config: symbol(&va, "vaCreateConfig")?,
            destroy_config: symbol(&va, "vaDestroyConfig")?,
            create_surfaces: symbol(&va, "vaCreateSurfaces")?,
            destroy_surfaces: symbol(&va, "vaDestroySurfaces")?,
            create_context: symbol(&va, "vaCreateContext")?,
            destroy_context: symbol(&va, "vaDestroyContext")?,
            create_buffer: symbol(&va, "vaCreateBuffer")?,
            map_buffer: symbol(&va, "vaMapBuffer")?,
            unmap_buffer: symbol(&va, "vaUnmapBuffer")?,
            destroy_buffer: symbol(&va, "vaDestroyBuffer")?,
            begin_picture: symbol(&va, "vaBeginPicture")?,
            render_picture: symbol(&va, "vaRenderPicture")?,
            end_picture: symbol(&va, "vaEndPicture")?,
            sync_surface: symbol(&va, "vaSyncSurface")?,
            derive_image: symbol(&va, "vaDeriveImage")?,
            create_image: symbol(&va, "vaCreateImage")?,
            destroy_image: symbol(&va, "vaDestroyImage")?,
            put_image: symbol(&va, "vaPutImage")?,
            max_num_image_formats: symbol(&va, "vaMaxNumImageFormats")?,
            query_image_formats: symbol(&va, "vaQueryImageFormats")?,
            _va: va,
            _drm: drm,
        })
    }
}

/// libva, once; it stays loaded: the drivers it opened are not unloaded safely.
fn va() -> Result<&'static Va, Error> {
    static VA: OnceLock<Result<Va, String>> = OnceLock::new();
    VA.get_or_init(load).as_ref().map_err(|e| Error::from(e.clone()))
}

/// What libva said last: the reason behind a status.
static LAST_MESSAGE: Mutex<String> = Mutex::new(String::new());

unsafe extern "C" fn on_error(_: *mut c_void, message: *const c_char) {
    if message.is_null() {
        return;
    }
    // SAFETY: libva gives a string of C
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    if let Ok(mut last) = LAST_MESSAGE.lock() {
        last.clear();
        last.push_str(text.trim());
    }
}

unsafe extern "C" fn on_info(_: *mut c_void, _: *const c_char) {}

fn check(va: &Va, status: Status, what: &str) -> Result<(), Error> {
    if status == 0 {
        return Ok(());
    }
    // SAFETY: vaErrorStr gives a string of C that stays
    let text = unsafe {
        let p = (va.error_str)(status);
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    };
    let note = LAST_MESSAGE.lock().map(|m| m.clone()).unwrap_or_default();
    Err(if note.is_empty() { format!("{what}: {text}") } else { format!("{what}: {text} ( {note} )") }.into())
}

/// A DRM render node, and libva on it.
struct Device {
    /// The node: libva uses it until the display ends.
    _fd:    OwnedFd,
    dpy:    Display,
    vendor: String,
}

// SAFETY: the display is used by one thread at a time: the one that holds the encoder
unsafe impl Send for Device {}

impl Device {
    fn open(va: &Va, node: &str) -> Result<Self, Error> {
        let file = std::fs::OpenOptions::new().read(true).write(true).open(node)?;
        let fd = OwnedFd::from(file);
        // SAFETY: the functions are those of libva; the display is ended by `Drop` once it is initialized
        unsafe {
            let dpy = (va.get_display_drm)(fd.as_raw_fd());
            if dpy.is_null() {
                return Err("vaGetDisplayDRM gave no display".into());
            }
            (va.set_error_callback)(dpy, Some(on_error), std::ptr::null_mut());
            (va.set_info_callback)(dpy, Some(on_info), std::ptr::null_mut());
            let (mut major, mut minor) = (0, 0);
            check(va, (va.initialize)(dpy, &mut major, &mut minor), "vaInitialize")?;
            let p = (va.query_vendor_string)(dpy);
            let vendor = if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
            Ok(Self { _fd: fd, dpy, vendor })
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        if let Ok(va) = va() {
            // SAFETY: the display was initialized
            unsafe { (va.terminate)(self.dpy) };
        }
    }
}

/// What a render node can encode, with one of the profiles and entry points of the codec.
#[derive(Clone, Debug)]
pub struct Candidate {
    node:     String,
    pub codec: Codec,
    profile:  i32,
    entry:    i32,
    /// The packed headers the driver takes.
    packed:   u32,
    /// The largest picture; 0 - not told.
    max:      (u32, u32),
    blocks:   u32,
    features: u32,
    pub vendor: String,
}

impl Candidate {
    /// What the encoder is called in the line of the display.
    pub fn name(&self) -> String {
        let entry = if self.entry == ENTRY_LOW_POWER { "low power" } else { "full" };
        format!("{} VA-API ( {}, {entry}, {} )", if self.codec == Codec::H265 { "H.265" } else { "H.264" }, self.vendor, self.node.rsplit('/').next().unwrap_or(""))
    }
}

const ENTRY_LOW_POWER: i32 = ENTRYPOINT_ENC_SLICE_LP;

/// The render nodes of the machine, the lowest first; the ones of NVIDIA are left out - their VA-API only decodes.
fn nodes() -> Vec<String> {
    let mut found: Vec<(u32, String)> = Vec::new();
    if let Ok(dir) = std::fs::read_dir("/dev/dri") {
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(number) = name.strip_prefix("renderD").and_then(|n| n.parse::<u32>().ok()) else { continue };
            let vendor = std::fs::read_to_string(format!("/sys/class/drm/{name}/device/vendor")).unwrap_or_default();
            if vendor.trim().eq_ignore_ascii_case("0x10de") {
                continue;
            }
            found.push((number, format!("/dev/dri/{name}")));
        }
    }
    found.sort();
    found.into_iter().map(|(_, path)| path).collect()
}

/// The ways the codecs can be encoded on a device, the best first: the profiles of H.264 from High down, the low power entry
/// point before the other.
fn candidates(va: &Va, dev: &Device, node: &str) -> Vec<Candidate> {
    let mut found = Vec::new();
    // SAFETY: the buffers are as long as libva says they may need to be
    unsafe {
        let n = (va.max_num_profiles)(dev.dpy);
        if !(1..=512).contains(&n) {
            return found;
        }
        let mut profiles = vec![0i32; n as usize];
        let mut count = 0;
        if (va.query_config_profiles)(dev.dpy, profiles.as_mut_ptr(), &mut count) != 0 {
            return found;
        }
        profiles.truncate(count.clamp(0, n) as usize);
        let wanted: [(Codec, &[i32]); 2] = [(Codec::H264, &[PROFILE_H264_HIGH, PROFILE_H264_MAIN, PROFILE_H264_CONSTRAINED_BASELINE]), (Codec::H265, &[PROFILE_HEVC_MAIN])];
        for (codec, list) in wanted {
            for &profile in list.iter().filter(|p| profiles.contains(p)) {
                let m = (va.max_num_entrypoints)(dev.dpy);
                if !(1..=64).contains(&m) {
                    continue;
                }
                let mut entries = vec![0i32; m as usize];
                let mut count = 0;
                if (va.query_config_entrypoints)(dev.dpy, profile, entries.as_mut_ptr(), &mut count) != 0 {
                    continue;
                }
                entries.truncate(count.clamp(0, m) as usize);
                for entry in [ENTRYPOINT_ENC_SLICE_LP, ENTRYPOINT_ENC_SLICE].into_iter().filter(|e| entries.contains(e)) {
                    let kinds = [ATTRIB_RT_FORMAT, ATTRIB_RATE_CONTROL, ATTRIB_PACKED_HEADERS, ATTRIB_MAX_PICTURE_WIDTH, ATTRIB_MAX_PICTURE_HEIGHT, ATTRIB_HEVC_BLOCK_SIZES, ATTRIB_HEVC_FEATURES];
                    let mut attribs: Vec<ConfigAttrib> = kinds.iter().map(|&kind| ConfigAttrib { kind, value: 0 }).collect();
                    if (va.get_config_attributes)(dev.dpy, profile, entry, attribs.as_mut_ptr(), attribs.len() as c_int) != 0 {
                        continue;
                    }
                    let told = |i: usize| if attribs[i].value == ATTRIB_NOT_SUPPORTED { 0 } else { attribs[i].value };
                    // 4:2:0 of 8 bits and a constant bitrate: what the video is
                    if told(0) & RT_FORMAT_YUV420 == 0 || told(1) & RC_CBR == 0 {
                        continue;
                    }
                    found.push(Candidate {
                        node: node.to_string(),
                        codec,
                        profile,
                        entry,
                        packed: told(2) & (PACKED_SEQUENCE | PACKED_PICTURE | PACKED_SLICE),
                        max: (told(3), told(4)),
                        blocks: told(5),
                        features: told(6),
                        vendor: dev.vendor.clone(),
                    });
                }
            }
        }
    }
    found
}

/// What the machine encodes, found once.
pub struct Hardware {
    pub h264: Option<Candidate>,
    pub hevc: Option<Candidate>,
    /// Why not, when libva is there and nothing came of it: what to tell of a machine that should have an encoder.
    pub trouble: String,
}

impl Hardware {
    /// The machine has an encoder of `codec` that gave frames.
    pub fn has(&self, codec: Codec) -> bool {
        match codec {
            Codec::H264 => self.h264.is_some(),
            Codec::H265 => self.hevc.is_some(),
        }
    }
}

static NO_GPU: AtomicBool = AtomicBool::new(false);

/// `--software`: the GPU is not asked, not even to be probed. Before the first call of `hardware()`.
pub fn software_only() { NO_GPU.store(true, Ordering::Relaxed); }

/// The encoders the GPUs of the machine have, probed at the first call: every node, every way of encoding, until one gives frames.
/// The environment variable `RDP_NO_VAAPI` turns the hardware off too.
pub fn hardware() -> &'static Hardware {
    static HARDWARE: OnceLock<Hardware> = OnceLock::new();
    HARDWARE.get_or_init(|| {
        let none = |trouble: String| Hardware { h264: None, hevc: None, trouble };
        if NO_GPU.load(Ordering::Relaxed) || std::env::var_os("RDP_NO_VAAPI").is_some_and(|v| !v.is_empty() && v != "0") {
            return none(String::new());
        }
        // never a panic of the probe takes the video down: the CPU goes on
        std::panic::catch_unwind(probe).unwrap_or_else(|_| none("the probe failed".into()))
    })
}

fn probe() -> Hardware {
    let va = match va() {
        Ok(va) => va,
        // no libva: a machine like most, nothing to tell
        Err(_) => return Hardware { h264: None, hevc: None, trouble: String::new() },
    };
    let mut all = Vec::new();
    let mut trouble: Vec<String> = Vec::new();
    for node in nodes() {
        match Device::open(va, &node) {
            Ok(dev) => all.extend(candidates(va, &dev, &node)),
            Err(e) => trouble.push(format!("{}: {e}", node.rsplit('/').next().unwrap_or(&node))),
        }
    }
    let mut pick = |codec: Codec| {
        for c in all.iter().filter(|c| c.codec == codec) {
            match trial(c) {
                Ok(()) => return Some(c.clone()),
                Err(e) => trouble.push(format!("{} profile {}: {e}", c.name(), c.profile)),
            }
        }
        None
    };
    let (h264, hevc) = (pick(Codec::H264), pick(Codec::H265));
    let trouble = if h264.is_none() && hevc.is_none() { trouble.join("; ") } else { String::new() };
    Hardware { h264, hevc, trouble }
}

/// An encoder made and given two frames of a picture: the first a key frame.
fn trial(c: &Candidate) -> Result<(), Error> {
    let (w, h) = (640usize, 360usize);
    let mut e = Encoder::open(c, w as u32, h as u32, 30, 2_000_000)?;
    let mut frame = vec![0u8; w * h * 4];
    let mut out = Vec::new();
    for round in 0..2usize {
        for (i, p) in frame.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i % w, i / w);
            p.copy_from_slice(&[(x / 3 + round * 9) as u8, (y / 2) as u8, ((x ^ y) + round) as u8, 0]);
        }
        e.encode(&frame, w * 4, false, &mut out)?;
    }
    let hevc = c.codec == Codec::H265;
    let first = out.first().ok_or("no frame came")?;
    let types = super::headers::nal_types(&first.data, hevc);
    let key = if hevc { 19 } else { 5 };
    if !first.keyframe || !types.contains(&key) || !super::headers::has_sps(&first.data, hevc) {
        return Err(format!("the key frame is not one: units {types:?}").into());
    }
    match out.get(1) {
        Some(second) if !second.data.is_empty() && !second.keyframe => Ok(()),
        _ => Err("the second frame did not come".into()),
    }
}

/// How a frame gets to the surface.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Upload {
    /// The surface as an image of its own memory.
    Derive,
    /// An image made and put to the surface.
    Put,
}

enum Kind {
    H264(H264),
    Hevc(Hevc),
}

/// One encoder: a context of VA-API for the frames of one size.
pub struct Encoder {
    /// The size of the pictures it makes.
    pub width:  u32,
    pub height: u32,
    /// The size of the frames it takes.
    pub input:  (u32, u32),
    scale:      usize,
    kind:       Kind,
    coded_w:    u32,
    coded_h:    u32,
    fps:        u32,
    bitrate:    u32,
    config:     Id,
    context:    Id,
    surfaces:   Option<[Id; SURFACES]>,
    coded:      Id,
    packed:     u32,
    candidate:  Candidate,
    upload:     Upload,
    /// The sets of parameters of the stream, for the key frames the driver gives none.
    sets:       Vec<u8>,
    nv12:       Vec<u8>,
    /// The pictures since the key frame, this one not counted; the surface of the reconstruction of this picture.
    since_idr:  u32,
    recon:      usize,
    has_ref:    bool,
    force_idr:  bool,
    idr_period: u32,
    idr_pic_id: u16,
    /// The rate control is told its target again with the next picture.
    rate_dirty: bool,
    /// Made last: it ends last, the destruction of the rest needs the display.
    dev:        Device,
}

// SAFETY: the display and the ids belong to the encoder; one thread at a time uses it
unsafe impl Send for Encoder {}

impl Encoder {
    /// An encoder of `codec` for frames of `width` × `height`; the best way of the probe is used. An error when the machine has none.
    pub fn new(codec: Codec, width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self, Error> {
        let hardware = hardware();
        let c = match codec {
            Codec::H264 => hardware.h264.as_ref(),
            Codec::H265 => hardware.hevc.as_ref(),
        };
        match c {
            Some(c) => Self::open(c, width, height, fps, bitrate),
            None if hardware.trouble.is_empty() => Err("no VA-API encoder".into()),
            None => Err(format!("no VA-API encoder: {}", hardware.trouble).into()),
        }
    }

    pub fn name(&self) -> String { self.candidate.name() }

    fn open(c: &Candidate, width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self, Error> {
        let va = va()?;
        // a picture the hardware takes: halved when it is too large
        let too_large = |w: u32, h: u32| (c.max.0 != 0 && align16(w) > c.max.0) || (c.max.1 != 0 && align16(h) > c.max.1);
        let mut scale = 1u32;
        while too_large(width / scale, height / scale) && scale < 2 {
            scale *= 2;
        }
        let (w, h) = ((width / scale) & !1, (height / scale) & !1);
        if w < 16 || h < 16 || too_large(w, h) || w > 0xFFFF || h > 0xFFFF {
            return Err(format!("a picture of {width} × {height} is not for the hardware encoder").into());
        }
        let fps = fps.clamp(1, 240);
        let hevc = c.codec == Codec::H265;
        let kind = if hevc {
            let vendor_intel = c.vendor.to_ascii_lowercase().contains("intel");
            let blocks = if c.blocks != 0 { HevcBlocks::from_attribute(c.blocks) } else { HevcBlocks::default_for(if vendor_intel && c.entry == ENTRYPOINT_ENC_SLICE { 5 } else { 6 }) };
            // the low power encoder of Intel has B slices only: the pictures after the first are B slices of one reference
            Kind::Hevc(Hevc::new(w, h, fps, blocks, (c.features >> 4) & 3 == 2, c.entry == ENTRYPOINT_ENC_SLICE_LP))
        } else {
            let profile = match c.profile {
                PROFILE_H264_HIGH => H264Profile::High,
                PROFILE_H264_MAIN => H264Profile::Main,
                _ => H264Profile::ConstrainedBaseline,
            };
            Kind::H264(H264::new(profile, w, h, fps))
        };
        let sets = match &kind {
            Kind::H264(p) => p.parameter_sets(),
            Kind::Hevc(p) => p.parameter_sets(),
        };
        let (coded_w, coded_h) = (align16(w), align16(h));
        let dev = Device::open(va, &c.node)?;
        let mut e = Self {
            width: w,
            height: h,
            input: (width, height),
            scale: scale as usize,
            kind,
            coded_w,
            coded_h,
            fps,
            bitrate: bitrate.clamp(100_000, 1_000_000_000),
            config: INVALID,
            context: INVALID,
            surfaces: None,
            coded: INVALID,
            packed: c.packed,
            candidate: c.clone(),
            upload: Upload::Derive,
            sets,
            nv12: vec![0; yuv::size(w as usize, h as usize)],
            since_idr: 0,
            recon: 0,
            has_ref: false,
            force_idr: true,
            idr_period: (fps * 10).max(2),
            idr_pic_id: 0,
            rate_dirty: true,
            dev,
        };
        // SAFETY: the functions are those of libva, the arguments as va.h has them; what is made is ended by `Drop` of `e`
        unsafe {
            let mut attribs = vec![ConfigAttrib { kind: ATTRIB_RT_FORMAT, value: RT_FORMAT_YUV420 }, ConfigAttrib { kind: ATTRIB_RATE_CONTROL, value: RC_CBR }];
            if c.packed != 0 {
                attribs.push(ConfigAttrib { kind: ATTRIB_PACKED_HEADERS, value: c.packed });
            }
            check(va, (va.create_config)(e.dev.dpy, c.profile, c.entry, attribs.as_mut_ptr(), attribs.len() as c_int, &mut e.config), "vaCreateConfig")?;
            let mut format = SurfaceAttrib { kind: SURFACE_ATTRIB_PIXEL_FORMAT, flags: SURFACE_ATTRIB_SETTABLE, value: GenericValue { kind: GENERIC_VALUE_INTEGER, value: FOURCC_NV12 as u64 } };
            let mut ids = [INVALID; SURFACES];
            check(va, (va.create_surfaces)(e.dev.dpy, RT_FORMAT_YUV420, coded_w, coded_h, ids.as_mut_ptr(), SURFACES as c_uint, &mut format, 1), "vaCreateSurfaces")?;
            e.surfaces = Some(ids);
            check(va, (va.create_context)(e.dev.dpy, e.config, coded_w as c_int, coded_h as c_int, PROGRESSIVE, ids.as_mut_ptr(), SURFACES as c_int, &mut e.context), "vaCreateContext")?;
            let size = (coded_w * coded_h * 3 / 2).max(1 << 18);
            check(va, (va.create_buffer)(e.dev.dpy, e.context, BUFFER_CODED, size, 1, std::ptr::null_mut(), &mut e.coded), "vaCreateBuffer ( coded )")?;
        }
        Ok(e)
    }

    /// The next picture is a key frame.
    pub fn key_frame(&mut self) { self.force_idr = true; }

    /// The target of the rate control from the next picture on. Always taken.
    pub fn set_bitrate(&mut self, bitrate: u32) -> bool {
        let bitrate = bitrate.clamp(100_000, 1_000_000_000);
        if bitrate != self.bitrate {
            self.bitrate = bitrate;
            self.rate_dirty = true;
        }
        true
    }

    /// Encodes a frame of BGRx ( RGBx when `rgb` ), `stride` bytes a row, of the size the encoder was made for: the access unit goes
    /// to `out`. A failure leaves the next picture a key frame.
    pub fn encode(&mut self, bgrx: &[u8], stride: usize, rgb: bool, out: &mut Vec<Unit>) -> Result<(), Error> {
        let (w, h) = (self.width as usize, self.height as usize);
        if !yuv::convert(bgrx, stride, w, h, self.scale, rgb, Layout::Nv12, &mut self.nv12) {
            return Err("the frame is smaller than the encoder was made for".into());
        }
        let idr = std::mem::take(&mut self.force_idr) || !self.has_ref || self.since_idr >= self.idr_period;
        let mut data = crate::video::buffer();
        data.clear();
        match self.picture(idr, &mut data) {
            Ok(()) => {
                if !data.is_empty() {
                    let data = if idr { with_parameter_sets(data, &self.sets, matches!(self.kind, Kind::Hevc(_))) } else { data };
                    out.push(Unit { data, keyframe: idr });
                }
                Ok(())
            }
            Err(e) => {
                self.has_ref = false;
                self.force_idr = true;
                Err(e)
            }
        }
    }

    /// A buffer of `kind` holding `value`.
    fn buffer<T>(&self, va: &Va, kind: c_int, value: &T, ids: &mut Vec<Id>) -> Result<(), Error> {
        self.buffer_of(va, kind, value as *const T as *const u8, std::mem::size_of::<T>(), ids)
    }

    fn buffer_of(&self, va: &Va, kind: c_int, data: *const u8, size: usize, ids: &mut Vec<Id>) -> Result<(), Error> {
        let mut id = INVALID;
        // SAFETY: libva copies `size` bytes from `data`, which are valid
        let status = unsafe { (va.create_buffer)(self.dev.dpy, self.context, kind, size as c_uint, 1, data as *mut c_void, &mut id) };
        if id != INVALID {
            ids.push(id);
        }
        check(va, status, "vaCreateBuffer")
    }

    /// A packed header: its parameters, then the bytes.
    fn packed_header(&self, va: &Va, kind: u32, bytes: &[u8], bits: u32, ids: &mut Vec<Id>) -> Result<(), Error> {
        let param = PackedParameter { kind, bit_length: bits, has_emulation_bytes: 1, reserved: [0; 4] };
        self.buffer(va, BUFFER_PACKED_PARAMETER, &param, ids)?;
        self.buffer_of(va, BUFFER_PACKED_DATA, bytes.as_ptr(), bytes.len(), ids)
    }

    /// The rate control, its buffer of the decoder, and the frame rate: with a key frame, and again when the bitrate changed.
    fn rate_buffers(&self, va: &Va, with_frame_rate: bool, ids: &mut Vec<Id>) -> Result<(), Error> {
        let mut rc: MiscRateControl = zeroed();
        rc.kind = MISC_RATE_CONTROL;
        rc.bits_per_second = self.bitrate;
        rc.target_percentage = 100;
        rc.window_size = 500;
        rc.initial_qp = 26;
        rc.min_qp = QP_MIN;
        rc.max_qp = QP_MAX;
        // no frame skipped, no bits stuffed: the frame rate is the video's
        rc.flags = pack(&[(0, 1), (1, 1), (1, 1)]);
        self.buffer(va, BUFFER_MISC, &rc, ids)?;
        let mut hrd: MiscHrd = zeroed();
        hrd.kind = MISC_HRD;
        hrd.buffer_size = self.bitrate / 2;
        hrd.initial_buffer_fullness = hrd.buffer_size / 4 * 3;
        self.buffer(va, BUFFER_MISC, &hrd, ids)?;
        if with_frame_rate {
            let mut fr: MiscFrameRate = zeroed();
            fr.kind = MISC_FRAME_RATE;
            fr.framerate = self.fps;
            self.buffer(va, BUFFER_MISC, &fr, ids)?;
        }
        Ok(())
    }

    /// One picture: the frame uploaded, the parameters given, the pictures encoded, the bytes of it appended to `data`.
    fn picture(&mut self, idr: bool, data: &mut Vec<u8>) -> Result<(), Error> {
        let va = va()?;
        self.upload_frame(va)?;
        if idr {
            self.since_idr = 0;
            self.idr_pic_id = self.idr_pic_id.wrapping_add(1);
        }
        let mut ids = Vec::with_capacity(16);
        let result = self.submit(va, idr, &mut ids, data);
        for id in ids {
            // SAFETY: the buffers were made on this display; the picture is done
            unsafe { (va.destroy_buffer)(self.dev.dpy, id) };
        }
        result?;
        self.since_idr += 1;
        self.recon ^= 1;
        self.has_ref = true;
        self.rate_dirty = false;
        Ok(())
    }

    fn submit(&self, va: &Va, idr: bool, ids: &mut Vec<Id>, data: &mut Vec<u8>) -> Result<(), Error> {
        let surfaces = self.surfaces.ok_or("no surfaces")?;
        let (source, current, reference) = (surfaces[0], surfaces[1 + self.recon], surfaces[1 + (self.recon ^ 1)]);
        match &self.kind {
            Kind::H264(p) => self.h264_buffers(va, p, idr, current, reference, ids)?,
            Kind::Hevc(p) => self.hevc_buffers(va, p, idr, current, reference, ids)?,
        }
        // SAFETY: libva takes the ids made on this context; the coded buffer is read once the surface is done
        unsafe {
            check(va, (va.begin_picture)(self.dev.dpy, self.context, source), "vaBeginPicture")?;
            let rendered = check(va, (va.render_picture)(self.dev.dpy, self.context, ids.as_mut_ptr(), ids.len() as c_int), "vaRenderPicture");
            // a picture begun is ended, whatever came of the buffers
            let ended = check(va, (va.end_picture)(self.dev.dpy, self.context), "vaEndPicture");
            rendered?;
            ended?;
            check(va, (va.sync_surface)(self.dev.dpy, source), "vaSyncSurface")?;
            let mut mapped: *mut c_void = std::ptr::null_mut();
            check(va, (va.map_buffer)(self.dev.dpy, self.coded, &mut mapped), "vaMapBuffer ( coded )")?;
            let mut segment = mapped as *const CodedSegment;
            // a bounded walk: a driver that loops its list is no reason to hang
            for _ in 0..64 {
                if segment.is_null() {
                    break;
                }
                let s = &*segment;
                if s.size > 0 && !s.buf.is_null() {
                    data.extend_from_slice(std::slice::from_raw_parts(s.buf as *const u8, s.size as usize));
                }
                segment = s.next as *const CodedSegment;
            }
            (va.unmap_buffer)(self.dev.dpy, self.coded);
        }
        Ok(())
    }

    fn h264_buffers(&self, va: &Va, p: &H264, idr: bool, current: Id, reference: Id, ids: &mut Vec<Id>) -> Result<(), Error> {
        let n = self.since_idr;
        let (frame_num, poc) = (n & 255, 2 * n as i32);
        if idr {
            let mut seq: SequenceH264 = zeroed();
            seq.level_idc = p.level;
            seq.intra_period = self.idr_period;
            seq.intra_idr_period = self.idr_period;
            seq.ip_period = 1;
            seq.bits_per_second = self.bitrate;
            seq.max_num_ref_frames = 1;
            seq.picture_width_in_mbs = (self.coded_w / 16) as u16;
            seq.picture_height_in_mbs = (self.coded_h / 16) as u16;
            // chroma_format_idc, frame_mbs_only_flag, mb_adaptive, scaling matrix, direct_8x8_inference_flag, log2_max_frame_num_minus4,
            // pic_order_cnt_type, log2_max_pic_order_cnt_lsb_minus4, delta_pic_order_always_zero_flag
            seq.seq_fields = pack(&[(1, 2), (1, 1), (0, 1), (0, 1), (1, 1), (super::headers::LOG2_FRAME_NUM - 4, 4), (0, 2), (super::headers::LOG2_POC_LSB - 4, 4), (0, 1)]);
            let (right, bottom) = p.crop();
            seq.frame_cropping_flag = (right != 0 || bottom != 0) as u8;
            seq.frame_crop_right_offset = right;
            seq.frame_crop_bottom_offset = bottom;
            seq.vui_parameters_present_flag = 1;
            // aspect_ratio_info_present_flag, timing_info_present_flag, bitstream_restriction_flag, log2_max_mv_length_horizontal,
            // log2_max_mv_length_vertical, fixed_frame_rate_flag, low_delay_hrd_flag, motion_vectors_over_pic_boundaries_flag
            seq.vui_fields = pack(&[(0, 1), (0, 1), (1, 1), (15, 5), (15, 5), (0, 1), (0, 1), (1, 1)]);
            self.buffer(va, BUFFER_SEQUENCE, &seq, ids)?;
            if self.packed & PACKED_SEQUENCE != 0 {
                let sps = p.sps();
                self.packed_header(va, PACKED_HEADER_SEQUENCE, &sps, sps.len() as u32 * 8, ids)?;
            }
            if self.packed & PACKED_PICTURE != 0 {
                let pps = p.pps();
                self.packed_header(va, PACKED_HEADER_PICTURE, &pps, pps.len() as u32 * 8, ids)?;
            }
        }
        if idr || self.rate_dirty {
            self.rate_buffers(va, idr, ids)?;
        }
        let mut pic: PictureParamH264 = zeroed();
        pic.curr_pic = PictureH264 { picture_id: current, frame_idx: frame_num, flags: 0, top: poc, bottom: poc, reserved: [0; 4] };
        pic.reference_frames = [PictureH264::NONE; 16];
        let reference_picture = PictureH264 { picture_id: reference, frame_idx: n.wrapping_sub(1) & 255, flags: PICTURE_H264_SHORT_TERM_REFERENCE, top: poc - 2, bottom: poc - 2, reserved: [0; 4] };
        if !idr {
            pic.reference_frames[0] = reference_picture;
        }
        pic.coded_buf = self.coded;
        pic.frame_num = frame_num as u16;
        pic.pic_init_qp = 26;
        // idr_pic_flag, reference_pic_flag, entropy_coding_mode_flag ( CAVLC ), weighted_pred_flag, weighted_bipred_idc,
        // constrained_intra_pred_flag, transform_8x8_mode_flag, deblocking_filter_control_present_flag, redundant_pic_cnt_present_flag,
        // pic_order_present_flag, pic_scaling_matrix_present_flag
        pic.pic_fields = pack(&[(idr as u32, 1), (1, 2), (0, 1), (0, 1), (0, 2), (0, 1), (p.transform_8x8() as u32, 1), (1, 1), (0, 1), (0, 1), (0, 1)]);
        self.buffer(va, BUFFER_PICTURE, &pic, ids)?;
        if self.packed & PACKED_SLICE != 0 {
            let (header, bits) = p.slice_header(idr, frame_num, self.idr_pic_id as u32, poc as u32);
            self.packed_header(va, PACKED_HEADER_SLICE, &header, bits, ids)?;
        }
        let mut slice: SliceParamH264 = zeroed();
        slice.num_macroblocks = (self.coded_w / 16) * (self.coded_h / 16);
        slice.macroblock_info = INVALID;
        slice.slice_type = if idr { 2 } else { 0 };
        slice.idr_pic_id = self.idr_pic_id;
        slice.pic_order_cnt_lsb = (poc as u32 & ((1 << super::headers::LOG2_POC_LSB) - 1)) as u16;
        slice.ref_pic_list0 = [PictureH264::NONE; 32];
        slice.ref_pic_list1 = [PictureH264::NONE; 32];
        if !idr {
            slice.ref_pic_list0[0] = reference_picture;
        }
        self.buffer(va, BUFFER_SLICE, &slice, ids)
    }

    fn hevc_buffers(&self, va: &Va, p: &Hevc, idr: bool, current: Id, reference: Id, ids: &mut Vec<Id>) -> Result<(), Error> {
        let n = self.since_idr;
        let poc = n as i32;
        let b = &p.blocks;
        if idr {
            let mut seq: SequenceHevc = zeroed();
            seq.general_profile_idc = 1;
            seq.general_level_idc = p.level;
            seq.intra_period = self.idr_period;
            seq.intra_idr_period = self.idr_period;
            seq.ip_period = 1;
            seq.bits_per_second = self.bitrate;
            seq.pic_width_in_luma_samples = self.coded_w as u16;
            seq.pic_height_in_luma_samples = self.coded_h as u16;
            // chroma_format_idc, separate_colour_plane_flag, bit depths, scaling_list_enabled_flag, strong_intra_smoothing_enabled_flag,
            // amp_enabled_flag, sample_adaptive_offset_enabled_flag, pcm_enabled_flag, pcm_loop_filter_disabled_flag,
            // sps_temporal_mvp_enabled_flag, low_delay_seq, hierachical_flag
            seq.seq_fields = pack(&[(1, 2), (0, 1), (0, 3), (0, 3), (0, 1), (0, 1), (p.amp as u32, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1), (0, 1)]);
            seq.log2_min_luma_coding_block_size_minus3 = b.log2_min_cb_minus3;
            seq.log2_diff_max_min_luma_coding_block_size = b.log2_diff_max_min_cb;
            seq.log2_min_transform_block_size_minus2 = b.log2_min_tb_minus2;
            seq.log2_diff_max_min_transform_block_size = b.log2_diff_max_min_tb;
            seq.max_transform_hierarchy_depth_inter = b.depth_inter;
            seq.max_transform_hierarchy_depth_intra = b.depth_intra;
            self.buffer(va, BUFFER_SEQUENCE, &seq, ids)?;
            if self.packed & PACKED_SEQUENCE != 0 {
                let mut sets = p.vps();
                sets.extend_from_slice(&p.sps());
                self.packed_header(va, PACKED_HEADER_SEQUENCE, &sets, sets.len() as u32 * 8, ids)?;
            }
            if self.packed & PACKED_PICTURE != 0 {
                let pps = p.pps();
                self.packed_header(va, PACKED_HEADER_PICTURE, &pps, pps.len() as u32 * 8, ids)?;
            }
        }
        if idr || self.rate_dirty {
            self.rate_buffers(va, idr, ids)?;
        }
        let mut pic: PictureParamHevc = zeroed();
        pic.decoded_curr_pic = PictureHevc { picture_id: current, pic_order_cnt: poc, flags: 0, reserved: [0; 4] };
        pic.reference_frames = [PictureHevc::NONE; 15];
        let reference_picture = PictureHevc { picture_id: reference, pic_order_cnt: poc - 1, flags: PICTURE_HEVC_RPS_ST_CURR_BEFORE, reserved: [0; 4] };
        if !idr {
            pic.reference_frames[0] = reference_picture;
        }
        pic.coded_buf = self.coded;
        pic.collocated_ref_pic_index = 0xFF;
        pic.pic_init_qp = 26;
        pic.diff_cu_qp_delta_depth = b.qp_delta_depth();
        pic.nal_unit_type = if idr { 19 } else { 1 };
        // idr_pic_flag, coding_type ( 1 I, 2 P ), reference_pic_flag, dependent_slice_segments_enabled_flag, sign_data_hiding_enabled_flag,
        // constrained_intra_pred_flag, transform_skip_enabled_flag, cu_qp_delta_enabled_flag, weighted_pred_flag, weighted_bipred_flag,
        // transquant_bypass_enabled_flag, tiles_enabled_flag, entropy_coding_sync_enabled_flag, loop_filter_across_tiles_enabled_flag,
        // pps_loop_filter_across_slices_enabled_flag
        pic.pic_fields = pack(&[(idr as u32, 1), (if idr { 1 } else { 2 }, 3), (1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1)]);
        self.buffer(va, BUFFER_PICTURE, &pic, ids)?;
        if self.packed & PACKED_SLICE != 0 {
            let (header, bits) = p.slice_header(idr, poc as u32);
            self.packed_header(va, PACKED_HEADER_SLICE, &header, bits, ids)?;
        }
        let mut slice: SliceParamHevc = zeroed();
        let ctb = b.log2_ctb();
        slice.num_ctu_in_slice = self.coded_w.div_ceil(1 << ctb) * self.coded_h.div_ceil(1 << ctb);
        slice.slice_type = if idr { 2 } else { p.inter_slice_type() };
        slice.ref_pic_list0 = [PictureHevc::NONE; 15];
        slice.ref_pic_list1 = [PictureHevc::NONE; 15];
        if !idr {
            slice.ref_pic_list0[0] = reference_picture;
            if p.b_slices {
                slice.ref_pic_list1[0] = reference_picture;
            }
        }
        slice.max_num_merge_cand = 5;
        // last_slice_of_pic_flag, dependent_slice_segment_flag, colour_plane_id, slice_temporal_mvp_enabled_flag, slice_sao_luma_flag,
        // slice_sao_chroma_flag, num_ref_idx_active_override_flag, mvd_l1_zero_flag, cabac_init_flag, slice_deblocking_filter_disabled_flag,
        // slice_loop_filter_across_slices_enabled_flag
        slice.slice_fields = pack(&[(1, 1), (0, 1), (0, 2), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 2), (1, 1)]);
        self.buffer(va, BUFFER_SLICE, &slice, ids)
    }

    /// The frame, converted, to the surface of the source.
    fn upload_frame(&mut self, va: &Va) -> Result<(), Error> {
        let source = self.surfaces.ok_or("no surfaces")?[0];
        if self.upload == Upload::Derive {
            match self.derive_upload(va, source) {
                Ok(()) => return Ok(()),
                // the driver gives no image of the surface: one is made and put, from now on
                Err(_) => self.upload = Upload::Put,
            }
        }
        self.put_upload(va, source)
    }

    /// The planes of `image` filled from the frame.
    fn fill(&self, va: &Va, image: &Image) -> Result<(), Error> {
        if image.format.fourcc != FOURCC_NV12 || image.num_planes < 2 {
            return Err("the image is not NV12".into());
        }
        let mut mapped: *mut c_void = std::ptr::null_mut();
        // SAFETY: the image buffer is mapped for its `data_size` bytes, and not used while it is
        unsafe {
            check(va, (va.map_buffer)(self.dev.dpy, image.buf, &mut mapped), "vaMapBuffer ( image )")?;
            let planes = std::slice::from_raw_parts_mut(mapped as *mut u8, image.data_size as usize);
            let done = yuv::pad_nv12(&self.nv12, self.width as usize, self.height as usize, planes, self.coded_w as usize, self.coded_h as usize, image.offsets[0] as usize, image.pitches[0] as usize, image.offsets[1] as usize, image.pitches[1] as usize);
            (va.unmap_buffer)(self.dev.dpy, image.buf);
            if done { Ok(()) } else { Err("the image is smaller than the picture".into()) }
        }
    }

    fn derive_upload(&self, va: &Va, source: Id) -> Result<(), Error> {
        let mut image: Image = zeroed();
        // SAFETY: the image is destroyed once it is filled
        unsafe {
            check(va, (va.derive_image)(self.dev.dpy, source, &mut image), "vaDeriveImage")?;
            let filled = self.fill(va, &image);
            (va.destroy_image)(self.dev.dpy, image.image_id);
            filled
        }
    }

    fn put_upload(&self, va: &Va, source: Id) -> Result<(), Error> {
        // SAFETY: the formats are as many as libva says; the image is destroyed once it is put
        unsafe {
            let n = (va.max_num_image_formats)(self.dev.dpy).clamp(0, 256);
            let mut formats: Vec<ImageFormat> = (0..n).map(|_| zeroed()).collect();
            let mut count = 0;
            check(va, (va.query_image_formats)(self.dev.dpy, formats.as_mut_ptr(), &mut count), "vaQueryImageFormats")?;
            formats.truncate(count.clamp(0, n) as usize);
            let mut format = *formats.iter().find(|f| f.fourcc == FOURCC_NV12).ok_or("the driver has no image of NV12")?;
            let mut image: Image = zeroed();
            check(va, (va.create_image)(self.dev.dpy, &mut format, self.coded_w as c_int, self.coded_h as c_int, &mut image), "vaCreateImage")?;
            let put = self.fill(va, &image).and_then(|()| {
                check(va, (va.put_image)(self.dev.dpy, source, image.image_id, 0, 0, self.coded_w, self.coded_h, 0, 0, self.coded_w, self.coded_h), "vaPutImage")
            });
            (va.destroy_image)(self.dev.dpy, image.image_id);
            put
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        let Ok(va) = va() else { return };
        // SAFETY: the ids were made on this display and are not used again
        unsafe {
            if self.coded != INVALID {
                (va.destroy_buffer)(self.dev.dpy, self.coded);
            }
            if self.context != INVALID {
                (va.destroy_context)(self.dev.dpy, self.context);
            }
            if let Some(mut ids) = self.surfaces.take() {
                (va.destroy_surfaces)(self.dev.dpy, ids.as_mut_ptr(), SURFACES as c_int);
            }
            if self.config != INVALID {
                (va.destroy_config)(self.dev.dpy, self.config);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    /// The sizes and the places of the fields of the structures of va.h, va_enc_h264.h and va_enc_hevc.h on a 64 bit system, as the
    /// C compiler of Ubuntu 24.04 gives them with libva 2.20.
    #[test]
    fn structures_have_the_layout_of_c() {
        use std::mem::offset_of;
        assert_eq!(size_of::<ConfigAttrib>(), 8);
        assert_eq!(size_of::<ImageFormat>(), 48);
        assert_eq!(size_of::<Image>(), 120);
        assert_eq!(size_of::<SurfaceAttrib>(), 24);
        assert_eq!(size_of::<CodedSegment>(), 48);
        assert_eq!(size_of::<PackedParameter>(), 28);
        // the misc buffers: the type, then the structure
        assert_eq!(size_of::<MiscRateControl>(), 4 + 60);
        assert_eq!(size_of::<MiscHrd>(), 4 + 24);
        assert_eq!(size_of::<MiscFrameRate>(), 4 + 24);
        assert_eq!(size_of::<PictureH264>(), 36);
        assert_eq!(size_of::<PictureHevc>(), 28);
        assert_eq!(size_of::<SequenceH264>(), 1132);
        assert_eq!(size_of::<PictureParamH264>(), 648);
        assert_eq!(size_of::<SliceParamH264>(), 3140);
        assert_eq!(size_of::<SequenceHevc>(), 116);
        assert_eq!(size_of::<PictureParamHevc>(), 576);
        assert_eq!(size_of::<SliceParamHevc>(), 1076);
        assert_eq!((offset_of!(Image, buf), offset_of!(Image, data_size), offset_of!(Image, pitches), offset_of!(Image, offsets)), (52, 60, 68, 80));
        assert_eq!((offset_of!(SurfaceAttrib, value), offset_of!(CodedSegment, buf), offset_of!(CodedSegment, next)), (8, 16, 24));
        assert_eq!((offset_of!(SequenceH264, seq_fields), offset_of!(SequenceH264, offset_for_ref_frame), offset_of!(SequenceH264, frame_cropping_flag)), (28, 44, 1068));
        assert_eq!((offset_of!(SequenceH264, vui_fields), offset_of!(SequenceH264, time_scale)), (1092, 1112));
        assert_eq!((offset_of!(PictureParamH264, coded_buf), offset_of!(PictureParamH264, frame_num), offset_of!(PictureParamH264, pic_fields)), (612, 620, 628));
        assert_eq!((offset_of!(SliceParamH264, idr_pic_id), offset_of!(SliceParamH264, delta_pic_order_cnt_bottom), offset_of!(SliceParamH264, ref_pic_list0)), (14, 20, 36));
        assert_eq!((offset_of!(SliceParamH264, luma_log2_weight_denom), offset_of!(SliceParamH264, chroma_weight_l1), offset_of!(SliceParamH264, cabac_init_idc)), (2340, 2862, 3118));
        assert_eq!((offset_of!(SequenceHevc, seq_fields), offset_of!(SequenceHevc, pcm_sample_bit_depth_luma_minus1), offset_of!(SequenceHevc, vui_fields)), (24, 36, 56));
        assert_eq!((offset_of!(SequenceHevc, min_spatial_segmentation_idc), offset_of!(SequenceHevc, scc_fields)), (80, 84));
        assert_eq!((offset_of!(PictureParamHevc, coded_buf), offset_of!(PictureParamHevc, column_width_minus1), offset_of!(PictureParamHevc, pic_fields), offset_of!(PictureParamHevc, scc_fields)), (448, 460, 508, 514));
        assert_eq!((offset_of!(SliceParamHevc, ref_pic_list0), offset_of!(SliceParamHevc, luma_log2_weight_denom), offset_of!(SliceParamHevc, max_num_merge_cand)), (12, 852, 1034));
        assert_eq!((offset_of!(SliceParamHevc, slice_fields), offset_of!(SliceParamHevc, pred_weight_table_bit_offset)), (1040, 1044));
    }

    /// Against a stand-in of libva that checks what it is given ( see the tests of the container: `LD_LIBRARY_PATH` has it, and
    /// /dev/dri/renderD128 is a file ). Not run by `cargo test`.
    #[test]
    #[ignore]
    fn encodes_against_the_stand_in() {
        let hardware = hardware();
        eprintln!("h264: {:?}
hevc: {:?}
trouble: {}", hardware.h264.as_ref().map(|c| c.name()), hardware.hevc.as_ref().map(|c| c.name()), hardware.trouble);
        let hevc_expected = std::env::var_os("MOCK_NO_HEVC").is_none();
        assert!(hardware.h264.is_some());
        assert_eq!(hardware.hevc.is_some(), hevc_expected);
        for codec in [Codec::H264, Codec::H265] {
            if codec == Codec::H265 && !hevc_expected {
                assert!(Encoder::new(codec, 640, 360, 30, 1_000_000).is_err());
                continue;
            }
            for (w, h) in [(1920u32, 1080u32), (1366, 768), (641, 361), (640, 360), (3840, 2160)] {
                let mut e = Encoder::new(codec, w, h, 30, 4_000_000).unwrap();
                assert_eq!(e.input, (w, h));
                let stride = w as usize * 4 + 16;
                let mut frame = vec![0u8; stride * h as usize];
                let mut out = Vec::new();
                // the frames of a large picture are many to convert in a debug build
                for n in 0..if w > 2000 { 12 } else { 40usize } {
                    for (i, b) in frame.iter_mut().enumerate() {
                        *b = ((i * 7 + n * 13) % 251) as u8;
                    }
                    if n == 10 {
                        e.key_frame();
                    }
                    if n == 20 {
                        assert!(e.set_bitrate(2_000_000));
                    }
                    if n == 30 {
                        assert!(e.set_bitrate(6_000_000));
                    }
                    out.clear();
                    e.encode(&frame, stride, n % 2 == 0, &mut out).unwrap();
                    assert_eq!(out.len(), 1, "frame {n}");
                    let key = n == 0 || n == 10;
                    assert_eq!(out[0].keyframe, key, "frame {n}");
                    let types = super::super::headers::nal_types(&out[0].data, codec == Codec::H265);
                    match (codec, key) {
                        (Codec::H264, true) => assert_eq!(types, [7, 8, 5], "frame {n}"),
                        (Codec::H264, false) => assert_eq!(types, [1], "frame {n}"),
                        (Codec::H265, true) => assert_eq!(types, [32, 33, 34, 19], "frame {n}"),
                        (Codec::H265, false) => assert_eq!(types, [1], "frame {n}"),
                    }
                }
                // the display is the frame, even, or half of it
                assert!(e.width == w & !1 || e.width == (w / 2) & !1);
            }
        }
    }
}
