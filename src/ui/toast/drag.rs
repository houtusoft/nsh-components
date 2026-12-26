//! 单指横拖。锁定方向后不因手指的轻微纵向漂移切换手势。
#[derive(Default)]
pub(super) struct Drag {
    start: (f32, f32),
    horizontal: Option<bool>,
    pub offset: f32,
    sample: (f32, i64),
    speed: f32,
}

impl Drag {
    pub fn begin(x: f32, y: f32, time: i64) -> Self {
        Self {
            start: (x, y),
            sample: (x, time),
            ..Self::default()
        }
    }

    pub fn update(&mut self, x: f32, y: f32, time: i64) -> Option<f32> {
        let dx = x - self.start.0;
        let dy = y - self.start.1;
        if self.horizontal.is_none() && dx.abs().max(dy.abs()) >= 8. {
            self.horizontal = Some(dx.abs() > dy.abs());
        }
        if self.horizontal != Some(true) {
            return None;
        }
        let elapsed = time - self.sample.1;
        if elapsed >= 12 {
            self.speed = (x - self.sample.0) * 1000. / elapsed as f32;
            self.sample = (x, time);
        }
        self.offset = dx;
        Some(dx)
    }

    pub fn dismiss(&self, time: i64) -> bool {
        self.offset.abs() >= 50.
            || (time - self.sample.1 < 80
                && self.speed.abs() >= 500.
                && self.offset * self.speed > 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_drag_and_flick_in_both_directions() {
        for dir in [-1., 1.] {
            let mut d = Drag::begin(100., 100., 0);
            assert_eq!(d.update(100. + dir * 4., 100., 10), None);
            assert_eq!(d.update(100. + dir * 30., 103., 50), Some(30. * dir));
            assert!(d.dismiss(60));
            assert!(!d.dismiss(160));
            d.update(100. + dir * 52., 130., 250);
            assert!(d.dismiss(500));
        }
    }
    #[test]
    fn vertical_drag_and_reversal_do_not_dismiss() {
        let mut d = Drag::begin(0., 0., 0);
        assert_eq!(d.update(3., 15., 40), None);
        assert_eq!(d.update(90., 30., 80), None);
        assert!(!d.dismiss(90));
        let mut d = Drag::begin(0., 0., 0);
        d.update(60., 2., 100);
        d.update(25., 2., 130);
        assert!(!d.dismiss(135));
    }
}
