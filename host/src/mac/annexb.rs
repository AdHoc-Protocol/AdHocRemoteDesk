// The access units of VideoToolbox in Annex B. The encoder gives NAL units each after its 4-byte big endian length ( AVCC for H.264,
// HVCC for H.265 ); the page takes start codes. No system call here: the tests run on every system.

use crate::video::Codec;

/// The start code that goes where a length was: both are of 4 bytes.
const START: [u8; 4] = [0, 0, 0, 1];

/// The NAL unit with this first byte begins a key frame: an IDR slice of H.264, a slice of an IRAP picture of H.265.
pub fn is_key(codec: Codec, header: u8) -> bool {
    match codec {
        Codec::H264 => header & 0x1f == 5,
        // BLA, IDR and CRA: the types 16 to 21
        Codec::H265 => (16..=21).contains(&((header >> 1) & 0x3f)),
    }
}

/// The NAL unit with this first byte is a parameter set the decoder needs in front of a key frame: SPS and PPS of H.264; VPS, SPS and
/// PPS of H.265. What else the format description of the stream holds ( SEI ) stays out.
pub fn is_parameter_set(codec: Codec, header: u8) -> bool {
    match codec {
        Codec::H264 => matches!(header & 0x1f, 7 | 8),
        Codec::H265 => matches!((header >> 1) & 0x3f, 32..=34),
    }
}

/// `set` after a start code, when it is a parameter set of the codec.
pub fn push_parameter_set(codec: Codec, set: &[u8], data: &mut Vec<u8>) {
    if set.first().is_some_and(|&h| is_parameter_set(codec, h)) {
        data.extend_from_slice(&START);
        data.extend_from_slice(set);
    }
}

/// How far the length-prefixed NAL units in `avcc` are whole, and whether one of them begins a key frame.
pub fn scan(codec: Codec, avcc: &[u8]) -> (usize, bool) {
    let (mut end, mut key) = (0, false);
    while end + 4 <= avcc.len() {
        let n = u32::from_be_bytes([avcc[end], avcc[end + 1], avcc[end + 2], avcc[end + 3]]) as usize;
        if n > avcc.len() - end - 4 {
            break;
        }
        key |= n > 0 && is_key(codec, avcc[end + 4]);
        end += 4 + n;
    }
    (end, key)
}

/// The access unit `avcc` in Annex B, built in `data` ( empty, with the capacity it has ): the start codes of the parameter sets
/// that `sets` appends in front of a key frame, then the NAL units, each after a start code. Whether it is a key frame goes with it;
/// nothing when there is no whole NAL unit.
pub fn convert(codec: Codec, avcc: &[u8], mut data: Vec<u8>, sets: impl FnOnce(&mut Vec<u8>)) -> Option<(Vec<u8>, bool)> {
    let (end, key) = scan(codec, avcc);
    if end == 0 {
        return None;
    }
    data.reserve(end + 96);
    if key {
        sets(&mut data);
    }
    let mut at = data.len();
    data.extend_from_slice(&avcc[..end]);
    while at < data.len() {
        let n = u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
        data[at..at + 4].copy_from_slice(&START);
        at += 4 + n;
    }
    Some((data, key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avcc(units: &[&[u8]]) -> Vec<u8> {
        let mut v = Vec::new();
        for u in units {
            v.extend_from_slice(&(u.len() as u32).to_be_bytes());
            v.extend_from_slice(u);
        }
        v
    }

    #[test]
    fn h264_key_frame_gets_its_sets_and_start_codes() {
        let idr: &[u8] = &[0x65, 1, 2, 3];
        let sei: &[u8] = &[0x06, 9];
        let input = avcc(&[sei, idr]);
        let sets = |d: &mut Vec<u8>| {
            push_parameter_set(Codec::H264, &[0x67, 0x42], d);
            push_parameter_set(Codec::H264, &[0x68, 0xce], d);
        };
        let (data, key) = convert(Codec::H264, &input, Vec::new(), sets).unwrap();
        assert!(key);
        assert_eq!(data, [0, 0, 0, 1, 0x67, 0x42, 0, 0, 0, 1, 0x68, 0xce, 0, 0, 0, 1, 0x06, 9, 0, 0, 0, 1, 0x65, 1, 2, 3]);
    }

    #[test]
    fn h264_delta_frame_has_no_sets() {
        let input = avcc(&[&[0x41, 7, 7]]);
        let (data, key) = convert(Codec::H264, &input, Vec::new(), |_| panic!("no sets for a delta frame")).unwrap();
        assert!(!key);
        assert_eq!(data, [0, 0, 0, 1, 0x41, 7, 7]);
    }

    #[test]
    fn h265_key_frame_gets_vps_sps_pps() {
        // IDR_W_RADL ( 19 ) is 0x26 in the first byte
        let input = avcc(&[&[0x26, 0x01, 5, 5]]);
        let sets = |d: &mut Vec<u8>| {
            push_parameter_set(Codec::H265, &[0x40, 0x01, 1], d); // VPS, 32
            push_parameter_set(Codec::H265, &[0x42, 0x01, 2], d); // SPS, 33
            push_parameter_set(Codec::H265, &[0x44, 0x01, 3], d); // PPS, 34
            push_parameter_set(Codec::H265, &[0x4e, 0x01, 4], d); // prefix SEI, 39: left out
        };
        let (data, key) = convert(Codec::H265, &input, Vec::new(), sets).unwrap();
        assert!(key);
        assert_eq!(
            data,
            [0, 0, 0, 1, 0x40, 1, 1, 0, 0, 0, 1, 0x42, 1, 2, 0, 0, 0, 1, 0x44, 1, 3, 0, 0, 0, 1, 0x26, 1, 5, 5]
        );
    }

    #[test]
    fn h265_delta_frame_is_not_key() {
        // TRAIL_R ( 1 ) is 0x02
        let input = avcc(&[&[0x02, 0x01, 8]]);
        let (data, key) = convert(Codec::H265, &input, Vec::new(), |_| panic!("no sets for a delta frame")).unwrap();
        assert!(!key);
        assert_eq!(data, [0, 0, 0, 1, 0x02, 1, 8]);
    }

    #[test]
    fn key_types() {
        assert!(is_key(Codec::H264, 0x65));
        assert!(!is_key(Codec::H264, 0x41));
        for t in 16..=21u8 {
            assert!(is_key(Codec::H265, t << 1));
        }
        for t in [0u8, 1, 9, 22, 32, 33, 34, 39] {
            assert!(!is_key(Codec::H265, t << 1), "type {t}");
        }
    }

    #[test]
    fn a_cut_unit_is_left_out() {
        let mut input = avcc(&[&[0x41, 1, 2]]);
        input.extend_from_slice(&[0, 0, 0, 9, 0x41, 1]); // the second claims more than there is
        assert_eq!(scan(Codec::H264, &input), (7, false));
        let (data, _) = convert(Codec::H264, &input, Vec::new(), |_| {}).unwrap();
        assert_eq!(data, [0, 0, 0, 1, 0x41, 1, 2]);
    }

    #[test]
    fn nothing_whole_is_nothing() {
        assert!(convert(Codec::H264, &[], Vec::new(), |_| {}).is_none());
        assert!(convert(Codec::H265, &[0, 0, 0, 5, 1], Vec::new(), |_| {}).is_none());
    }

    #[test]
    fn empty_nal_unit_is_walked_over() {
        let input = avcc(&[&[], &[0x41, 3]]);
        let (data, key) = convert(Codec::H264, &input, Vec::new(), |_| {}).unwrap();
        assert!(!key);
        assert_eq!(data, [0, 0, 0, 1, 0, 0, 0, 1, 0x41, 3]);
    }
}
