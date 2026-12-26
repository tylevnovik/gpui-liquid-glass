//! Test-only D3D11 counters. Read on the rendering thread after a capture.
use super::{Backdrop, D3D11_BOX};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    /// Logical BGRA8 bytes in the live backdrop, excluding driver padding.
    pub texture_bytes: u64,
    pub copied_bytes: u64,
    pub copies: u32,
    /// Quad draws excluding the opaque prepass, sprites, shadows and paths.
    pub quad_draws: u32,
}

/// Cumulative counts for the pairs that passed the byte comparison.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pairs {
    pub frames: usize,
    pub reference_bytes: u64,
    pub actual_bytes: u64,
    pub reference_draws: u64,
    pub actual_draws: u64,
}

thread_local! {
    static FRAME: Cell<Frame> = Cell::new(Frame::default());
    static REFERENCE: Cell<bool> = const { Cell::new(false) };
    static PARAMS: Cell<[f32; 4]> = const { Cell::new([0.; 4]) };
    static CHECKED: Cell<Pairs> = Cell::new(Pairs::default());
}

pub fn last_frame() -> Frame {
    FRAME.get()
}

/// Successful pairs on this rendering thread. Display timing is meaningless
/// during a paired run, since every readback renders the same scene twice.
pub fn checked_pairs() -> Pairs {
    CHECKED.get()
}

pub(crate) fn reference() -> bool {
    REFERENCE.get()
}

pub(crate) fn same_pointer(params: [f32; 4]) -> [f32; 4] {
    if !reference() {
        PARAMS.set(params);
    }
    PARAMS.get()
}

/// Compare the same GPUI scene, including all sprites, scroll offsets and
/// animation samples. A second window replay would advance GPUI's own clock.
pub(crate) fn capture(
    mut read: impl FnMut() -> anyhow::Result<image::RgbaImage>,
) -> anyhow::Result<image::RgbaImage> {
    let actual = read()?;
    if std::env::var("GLASS_CHECK_BACKDROP").as_deref() != Ok("1") {
        return Ok(actual);
    }
    let stats = FRAME.get();
    REFERENCE.set(true);
    let expected = read();
    let reference = FRAME.get();
    REFERENCE.set(false);
    FRAME.set(stats);
    let expected = expected?;
    anyhow::ensure!(
        actual.dimensions() == expected.dimensions(),
        "Capture size changed"
    );
    if actual != expected {
        let (x, y, pixel) = actual
            .enumerate_pixels()
            .find(|&(x, y, pixel)| pixel != expected.get_pixel(x, y))
            .unwrap();
        anyhow::bail!(
            "Backdrop differs at ({x}, {y}): {pixel:?} vs {:?}, frame {stats:?}",
            expected.get_pixel(x, y)
        );
    }
    let mut totals = CHECKED.get();
    totals.frames += 1;
    totals.reference_bytes += reference.copied_bytes;
    totals.actual_bytes += stats.copied_bytes;
    totals.reference_draws += u64::from(reference.quad_draws);
    totals.actual_draws += u64::from(stats.quad_draws);
    CHECKED.set(totals);
    Ok(actual)
}
pub(crate) fn begin(backdrop: &Backdrop) {
    let mut frame = Frame::default();
    if let Backdrop::Ready { width, height, .. } = backdrop {
        frame.texture_bytes = 4 * u64::from(*width) * u64::from(*height);
    }
    FRAME.set(frame);
}
pub(crate) fn copy(rect: &D3D11_BOX) {
    let mut frame = FRAME.get();
    frame.copies += 1;
    frame.copied_bytes += 4 * u64::from(rect.right - rect.left) * u64::from(rect.bottom - rect.top);
    FRAME.set(frame);
}
pub(crate) fn draw() {
    let mut frame = FRAME.get();
    frame.quad_draws += 1;
    FRAME.set(frame);
}
