// The pixels of the capture as the encoders take them: BGRx or RGBx → I420 ( openh264 ) or NV12 ( VA-API ), BT.709 limited range. The
// luma of every pixel, the chroma of each 2 × 2 block averaged; `scale` 2 - the source is halved, the four pixels of a block averaged
// first. The rows of a large frame go to a few threads. Only std is used: the tests of this file run on any system.

use std::sync::OnceLock;

/// The planes of the result.
#[cfg_attr(not(feature = "native"), allow(dead_code))] // I420 is for openh264
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    /// Y, then U, then V: a quarter of the size of Y each.
    I420,
    /// Y, then U and V interleaved: a row of `width` bytes for two rows of Y.
    Nv12,
}

/// Frames of fewer pixels are converted on the calling thread: the threads would cost more than they save.
const THREADED: usize = 1 << 19;

/// The threads a conversion uses at most.
fn threads() -> usize {
    static THREADS: OnceLock<usize> = OnceLock::new();
    *THREADS.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 4))
}

/// The bytes of a converted frame of `width` × `height`, both even.
pub fn size(width: usize, height: usize) -> usize { width * height * 3 / 2 }

/// Converts the frame `src` of BGRx ( RGBx when `rgb` ), `stride` bytes a row, into `out`: `width` × `height` pixels, both even, of
/// a source of `width * scale` × `height * scale` pixels, `scale` 1 or 2. `false` - the sizes do not fit the buffers: nothing is written.
pub fn convert(src: &[u8], stride: usize, width: usize, height: usize, scale: usize, rgb: bool, layout: Layout, out: &mut [u8]) -> bool {
    if width < 2 || height < 2 || width % 2 != 0 || height % 2 != 0 || !(1..=2).contains(&scale) {
        return false;
    }
    let (sw, sh) = (width * scale, height * scale);
    if stride < sw * 4 || src.len() < (sh - 1) * stride + sw * 4 || out.len() < size(width, height) {
        return false;
    }
    let out = &mut out[..size(width, height)];
    match (scale == 2, rgb, layout) {
        (false, false, Layout::I420) => run::<false, false, false>(src, stride, width, height, out),
        (false, true, Layout::I420) => run::<true, false, false>(src, stride, width, height, out),
        (true, false, Layout::I420) => run::<false, false, true>(src, stride, width, height, out),
        (true, true, Layout::I420) => run::<true, false, true>(src, stride, width, height, out),
        (false, false, Layout::Nv12) => run::<false, true, false>(src, stride, width, height, out),
        (false, true, Layout::Nv12) => run::<true, true, false>(src, stride, width, height, out),
        (true, false, Layout::Nv12) => run::<false, true, true>(src, stride, width, height, out),
        (true, true, Layout::Nv12) => run::<true, true, true>(src, stride, width, height, out),
    }
    true
}

/// A run of row pairs of the result: the two rows of luma and the row of chroma ( U and V of their own, or the one NV12 row in `u` )
/// of each, from the pair `pair` on.
struct Band<'a> {
    pair: usize,
    y:    &'a mut [u8],
    u:    &'a mut [u8],
    v:    &'a mut [u8],
}

fn run<const RGB: bool, const NV12: bool, const HALF: bool>(src: &[u8], stride: usize, width: usize, height: usize, out: &mut [u8]) {
    let (luma, chroma) = out.split_at_mut(width * height);
    let (mut u_rest, mut v_rest): (&mut [u8], &mut [u8]) = if NV12 { (chroma, &mut []) } else { chroma.split_at_mut(width * height / 4) };
    let (u_row, v_row) = if NV12 { (width, 0) } else { (width / 2, width / 2) };
    let pairs = height / 2;
    let count = if width * height >= THREADED { threads().min(pairs) } else { 1 };
    let per = pairs.div_ceil(count);
    let mut y_rest = luma;
    let mut bands = Vec::with_capacity(count);
    let mut pair = 0;
    while pair < pairs {
        let n = per.min(pairs - pair);
        let (y, y_next) = y_rest.split_at_mut(n * 2 * width);
        let (u, u_next) = u_rest.split_at_mut(n * u_row);
        let (v, v_next) = v_rest.split_at_mut(n * v_row);
        (y_rest, u_rest, v_rest) = (y_next, u_next, v_next);
        bands.push(Band { pair, y, u, v });
        pair += n;
    }
    if bands.len() <= 1 {
        for b in bands {
            band::<RGB, NV12, HALF>(src, stride, width, b);
        }
        return;
    }
    let mut bands = bands.into_iter();
    let first = bands.next().unwrap();
    std::thread::scope(|s| {
        for b in bands {
            s.spawn(move || band::<RGB, NV12, HALF>(src, stride, width, b));
        }
        band::<RGB, NV12, HALF>(src, stride, width, first);
    });
}

fn band<const RGB: bool, const NV12: bool, const HALF: bool>(src: &[u8], stride: usize, width: usize, b: Band) {
    let Band { pair, y, u, v } = b;
    let (u_row, v_row) = if NV12 { (width, 0) } else { (width / 2, width / 2) };
    let rows = y.chunks_exact_mut(2 * width).zip(u.chunks_exact_mut(u_row));
    // the source rows of a pair: 2, or 4 when it is halved
    let k = if HALF { 4 } else { 2 };
    for (i, (l, u)) in rows.enumerate() {
        let (l0, l1) = l.split_at_mut(width);
        let first = (pair + i) * k * stride;
        if HALF {
            let row = width * 8;
            let s = [&src[first..][..row], &src[first + stride..][..row], &src[first + 2 * stride..][..row], &src[first + 3 * stride..][..row]];
            let v = &mut v[i * v_row..][..v_row];
            half::<RGB, NV12>(s, l0, l1, u, v);
        } else {
            let row = width * 4;
            let s = [&src[first..][..row], &src[first + stride..][..row]];
            let v = &mut v[i * v_row..][..v_row];
            full::<RGB, NV12>(s, l0, l1, u, v);
        }
    }
}

/// The red, green and blue of the pixel at `p[i..i + 4]`.
#[inline(always)]
fn px<const RGB: bool>(p: &[u8], i: usize) -> (i32, i32, i32) {
    let (r, b) = if RGB { (p[i], p[i + 2]) } else { (p[i + 2], p[i]) };
    (r as i32, p[i + 1] as i32, b as i32)
}

/// The average of the 2 × 2 pixels at `i` of the rows `p` and `q`.
#[inline(always)]
fn avg<const RGB: bool>(p: &[u8], q: &[u8], i: usize) -> (i32, i32, i32) {
    let (a, b, c, d) = (px::<RGB>(p, i), px::<RGB>(p, i + 4), px::<RGB>(q, i), px::<RGB>(q, i + 4));
    ((a.0 + b.0 + c.0 + d.0) >> 2, (a.1 + b.1 + c.1 + d.1) >> 2, (a.2 + b.2 + c.2 + d.2) >> 2)
}

#[inline(always)]
fn luma_of((r, g, b): (i32, i32, i32)) -> u8 { (16 + ((47 * r + 157 * g + 16 * b + 128) >> 8)) as u8 }

/// The chroma of the average of four pixels.
#[inline(always)]
fn chroma_of(a: (i32, i32, i32), b: (i32, i32, i32), c: (i32, i32, i32), d: (i32, i32, i32)) -> (u8, u8) {
    let (r, g, b) = ((a.0 + b.0 + c.0 + d.0) >> 2, (a.1 + b.1 + c.1 + d.1) >> 2, (a.2 + b.2 + c.2 + d.2) >> 2);
    ((128 + ((-26 * r - 87 * g + 112 * b + 128) >> 8)).clamp(0, 255) as u8, (128 + ((112 * r - 102 * g - 10 * b + 128) >> 8)).clamp(0, 255) as u8)
}

/// Two rows of the source: two rows of luma, each a loop of its own that vectorizes, then one of chroma while the rows are in the
/// cache. `u` is the row of NV12 when `NV12`, else of U beside `v`.
fn full<const RGB: bool, const NV12: bool>(s: [&[u8]; 2], l0: &mut [u8], l1: &mut [u8], u: &mut [u8], v: &mut [u8]) {
    for (d, p) in l0.iter_mut().zip(s[0].chunks_exact(4)) {
        *d = luma_of(px::<RGB>(p, 0));
    }
    for (d, p) in l1.iter_mut().zip(s[1].chunks_exact(4)) {
        *d = luma_of(px::<RGB>(p, 0));
    }
    let blocks = s[0].chunks_exact(8).zip(s[1].chunks_exact(8));
    if NV12 {
        for ((p0, p1), uv) in blocks.zip(u.chunks_exact_mut(2)) {
            (uv[0], uv[1]) = chroma_of(px::<RGB>(p0, 0), px::<RGB>(p0, 4), px::<RGB>(p1, 0), px::<RGB>(p1, 4));
        }
    } else {
        for (((p0, p1), u), v) in blocks.zip(u.iter_mut()).zip(v.iter_mut()) {
            (*u, *v) = chroma_of(px::<RGB>(p0, 0), px::<RGB>(p0, 4), px::<RGB>(p1, 0), px::<RGB>(p1, 4));
        }
    }
}

/// A block of 2 × 2 pixels encoded: `a`, `b` above, `c`, `d` below - four luma, the chroma of their average.
#[inline(always)]
fn block(a: (i32, i32, i32), b: (i32, i32, i32), c: (i32, i32, i32), d: (i32, i32, i32), y0: &mut [u8], y1: &mut [u8]) -> (u8, u8) {
    y0[0] = luma_of(a);
    y0[1] = luma_of(b);
    y1[0] = luma_of(c);
    y1[1] = luma_of(d);
    chroma_of(a, b, c, d)
}

/// Four rows of the source: two rows of luma and one of chroma.
fn half<const RGB: bool, const NV12: bool>(s: [&[u8]; 4], l0: &mut [u8], l1: &mut [u8], u: &mut [u8], v: &mut [u8]) {
    let sources = s[0].chunks_exact(16).zip(s[1].chunks_exact(16)).zip(s[2].chunks_exact(16).zip(s[3].chunks_exact(16)));
    let blocks = sources.zip(l0.chunks_exact_mut(2).zip(l1.chunks_exact_mut(2)));
    let one = |((p0, p1), (p2, p3)): ((&[u8], &[u8]), (&[u8], &[u8])), (y0, y1): (&mut [u8], &mut [u8])| {
        block(avg::<RGB>(p0, p1, 0), avg::<RGB>(p0, p1, 8), avg::<RGB>(p2, p3, 0), avg::<RGB>(p2, p3, 8), y0, y1)
    };
    if NV12 {
        for ((src, ys), uv) in blocks.zip(u.chunks_exact_mut(2)) {
            (uv[0], uv[1]) = one(src, ys);
        }
    } else {
        for ((src, ys), (u, v)) in blocks.zip(u.iter_mut().zip(v.iter_mut())) {
            (*u, *v) = one(src, ys);
        }
    }
}

/// A frame of NV12 of `width` × `height` ( both even, tight ) into the planes of a surface of `coded_w` × `coded_h` ( at least as large ):
/// the Y plane at `y_off`, the UV plane at `uv_off`, a row `y_pitch` and `uv_pitch` bytes. What the surface has beyond the frame repeats
/// its last column and its last row. `false` - the planes do not fit in `dst`: nothing is written.
pub fn pad_nv12(src: &[u8], width: usize, height: usize, dst: &mut [u8], coded_w: usize, coded_h: usize, y_off: usize, y_pitch: usize, uv_off: usize, uv_pitch: usize) -> bool {
    if width < 2 || height < 2 || coded_w < width || coded_h < height || src.len() < size(width, height) {
        return false;
    }
    if y_pitch < coded_w || uv_pitch < coded_w || y_off + (coded_h - 1) * y_pitch + coded_w > dst.len() || uv_off + (coded_h / 2 - 1) * uv_pitch + coded_w > dst.len() {
        return false;
    }
    let (luma, chroma) = src.split_at(width * height);
    for r in 0..coded_h {
        let row = &luma[r.min(height - 1) * width..][..width];
        let d = &mut dst[y_off + r * y_pitch..][..coded_w];
        d[..width].copy_from_slice(row);
        d[width..].fill(row[width - 1]);
    }
    for r in 0..coded_h / 2 {
        let row = &chroma[r.min(height / 2 - 1) * width..][..width];
        let d = &mut dst[uv_off + r * uv_pitch..][..coded_w];
        d[..width].copy_from_slice(row);
        for pair in d[width..].chunks_exact_mut(2) {
            pair.copy_from_slice(&row[width - 2..]);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of pseudo random bytes.
    fn noise(len: usize, mut seed: u32) -> Vec<u8> {
        (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect()
    }

    /// The reference: pixel by pixel, the formulas written out. `scale` 2 averages the 2 × 2 pixels first.
    fn reference(src: &[u8], stride: usize, width: usize, height: usize, scale: usize, rgb: bool) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let pixel = |x: usize, y: usize| -> (i32, i32, i32) {
            let o = y * stride + x * 4;
            let (r, b) = if rgb { (src[o], src[o + 2]) } else { (src[o + 2], src[o]) };
            (r as i32, src[o + 1] as i32, b as i32)
        };
        // the pixel of the result at (x, y)
        let at = |x: usize, y: usize| -> (i32, i32, i32) {
            if scale == 1 {
                return pixel(x, y);
            }
            let p = [pixel(2 * x, 2 * y), pixel(2 * x + 1, 2 * y), pixel(2 * x, 2 * y + 1), pixel(2 * x + 1, 2 * y + 1)];
            (p.iter().map(|c| c.0).sum::<i32>() >> 2, p.iter().map(|c| c.1).sum::<i32>() >> 2, p.iter().map(|c| c.2).sum::<i32>() >> 2)
        };
        let mut y_plane = vec![0u8; width * height];
        let mut u_plane = vec![0u8; width * height / 4];
        let mut v_plane = vec![0u8; width * height / 4];
        for y in 0..height {
            for x in 0..width {
                let (r, g, b) = at(x, y);
                y_plane[y * width + x] = (16 + ((47 * r + 157 * g + 16 * b + 128) >> 8)) as u8;
            }
        }
        for y in 0..height / 2 {
            for x in 0..width / 2 {
                let p = [at(2 * x, 2 * y), at(2 * x + 1, 2 * y), at(2 * x, 2 * y + 1), at(2 * x + 1, 2 * y + 1)];
                let r = p.iter().map(|c| c.0).sum::<i32>() >> 2;
                let g = p.iter().map(|c| c.1).sum::<i32>() >> 2;
                let b = p.iter().map(|c| c.2).sum::<i32>() >> 2;
                u_plane[y * (width / 2) + x] = (128 + ((-26 * r - 87 * g + 112 * b + 128) >> 8)).clamp(0, 255) as u8;
                v_plane[y * (width / 2) + x] = (128 + ((112 * r - 102 * g - 10 * b + 128) >> 8)).clamp(0, 255) as u8;
            }
        }
        (y_plane, u_plane, v_plane)
    }

    fn check(width: usize, height: usize, scale: usize, rgb: bool, extra_stride: usize) {
        let stride = width * scale * 4 + extra_stride;
        let src = noise(stride * height * scale, (width * 31 + height) as u32);
        let (y, u, v) = reference(&src, stride, width, height, scale, rgb);
        let mut i420 = vec![0u8; size(width, height)];
        assert!(convert(&src, stride, width, height, scale, rgb, Layout::I420, &mut i420));
        assert!(i420[..width * height] == y[..], "luma {width}x{height} scale {scale} rgb {rgb}");
        assert!(i420[width * height..width * height * 5 / 4] == u[..], "U {width}x{height} scale {scale} rgb {rgb}");
        assert!(i420[width * height * 5 / 4..] == v[..], "V {width}x{height} scale {scale} rgb {rgb}");
        let mut nv12 = vec![0u8; size(width, height)];
        assert!(convert(&src, stride, width, height, scale, rgb, Layout::Nv12, &mut nv12));
        assert!(nv12[..width * height] == y[..]);
        for (i, (u, v)) in u.iter().zip(&v).enumerate() {
            assert_eq!((nv12[width * height + 2 * i], nv12[width * height + 2 * i + 1]), (*u, *v), "UV {i} of {width}x{height}");
        }
    }

    #[test]
    fn converts_as_the_reference() {
        for rgb in [false, true] {
            for scale in [1, 2] {
                check(16, 8, scale, rgb, 0);
                check(34, 18, scale, rgb, 12);
                check(6, 2, scale, rgb, 0);
            }
        }
    }

    #[test]
    fn converts_large_frames_by_threads() {
        // above THREADED: the bands of rows are converted by several threads
        check(1024, 640, 1, false, 64);
        check(1026, 644, 1, true, 0);
        check(640, 480, 2, false, 0);
    }

    #[test]
    fn known_pixels() {
        // white and black: limited range ( the chroma of white is 127, 128 by the rounding of the integer formulas )
        let mut out = [0u8; 6];
        let white = [255u8; 16];
        assert!(convert(&white, 8, 2, 2, 1, false, Layout::I420, &mut out));
        assert_eq!(out, [235, 235, 235, 235, 127, 128]);
        let black = [0u8; 16];
        assert!(convert(&black, 8, 2, 2, 1, false, Layout::Nv12, &mut out));
        assert_eq!(out, [16, 16, 16, 16, 128, 128]);
    }

    #[test]
    fn refuses_what_does_not_fit() {
        let src = vec![0u8; 64];
        let mut out = vec![0u8; 24];
        assert!(convert(&src, 16, 4, 4, 1, false, Layout::I420, &mut out));
        assert!(!convert(&src, 16, 4, 4, 1, false, Layout::I420, &mut out[..23]));
        assert!(!convert(&src[..63], 16, 4, 4, 1, false, Layout::I420, &mut out));
        assert!(!convert(&src, 12, 4, 4, 1, false, Layout::I420, &mut out));
        assert!(!convert(&src, 16, 3, 4, 1, false, Layout::I420, &mut out));
    }

    #[test]
    fn pads_the_surface_with_the_edges() {
        let (w, h, cw, ch) = (4usize, 4usize, 8usize, 8usize);
        let mut src = vec![0u8; size(w, h)];
        for (i, b) in src.iter_mut().enumerate() {
            *b = i as u8 + 1;
        }
        let (y_pitch, uv_pitch, uv_off) = (10usize, 12usize, 100usize);
        let mut dst = vec![0xEEu8; 300];
        assert!(pad_nv12(&src, w, h, &mut dst, cw, ch, 0, y_pitch, uv_off, uv_pitch));
        // luma: row 0 is 1 2 3 4, then 4 repeated; the rows below the frame are row 3
        assert_eq!(&dst[..8], &[1, 2, 3, 4, 4, 4, 4, 4]);
        assert_eq!(&dst[y_pitch..y_pitch + 4], &[5, 6, 7, 8]);
        assert_eq!(&dst[7 * y_pitch..7 * y_pitch + 8], &[13, 14, 15, 16, 16, 16, 16, 16]);
        // the bytes between the rows are not written
        assert_eq!(dst[8], 0xEE);
        // chroma: the pair ( 17, 18 ) of the first row repeats ... the last pair ( 19, 20 )
        assert_eq!(&dst[uv_off..uv_off + 8], &[17, 18, 19, 20, 19, 20, 19, 20]);
        assert_eq!(&dst[uv_off + 3 * uv_pitch..uv_off + 3 * uv_pitch + 8], &[21, 22, 23, 24, 23, 24, 23, 24]);
        // too small a destination
        assert!(!pad_nv12(&src, w, h, &mut dst[..50], cw, ch, 0, y_pitch, uv_off, uv_pitch));
    }
}
