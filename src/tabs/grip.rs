//! Shared contact geometry for the continuous slider and the page scrubber.
#[derive(Default)]
pub(super) struct Grip<T> {
    at: f32,
    offset: f32,
    original: Option<T>,
}

impl<T: Copy> Grip<T> {
    pub(super) fn new(at: f32, thumb: f32, value: T) -> Self {
        let offset = at - thumb;
        let grabbed = offset.abs() <= 13.5;
        Self {
            at,
            offset: if grabbed { offset } else { 0. },
            original: grabbed.then_some(value),
        }
    }

    // A grab anywhere on the thumb must preserve the exact value. A round
    // trip through a physical position can lose precision on long page lists.
    // Relax the contact towards the middle during a drag, as on the tabs.
    pub(super) fn sample(&self, at: f32, value_at: impl FnOnce(f32) -> T) -> (f32, T) {
        let x = at - self.offset * (-(at - self.at).abs() / 54.).exp();
        let value = if at == self.at
            && let Some(value) = self.original
        {
            value
        } else {
            value_at(x)
        };
        (x, value)
    }
}
