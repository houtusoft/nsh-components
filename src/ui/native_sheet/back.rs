//! 预测返回只预览当前操作。确认后保持最后一帧，直到退出或上层拒绝关闭。
#[derive(Default)]
pub(super) struct Preview {
    pub page: bool,
    pub committed: bool,
    eased: f32,
}

impl Preview {
    pub fn follow(&mut self, progress: f32) {
        if !self.committed && !self.page {
            self.eased = progress.clamp(0., 1.).sqrt();
        }
    }

    // 与 NSH ModalBackPreview 一致，面板绕底边中心缩放。
    pub fn transform(&self, density: f32) -> (f32, f32, f32) {
        (
            58. * density * self.eased,
            1. - 0.05 * self.eased,
            1. - 0.10 * self.eased,
        )
    }

    pub fn reset(&mut self) {
        self.committed = false;
        self.eased = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_never_previews_a_sheet_close() {
        let mut preview = Preview {
            page: true,
            ..Default::default()
        };
        for p in [0., 0.2, 0.9, 1.] {
            preview.follow(p);
            assert_eq!(preview.transform(3.), (0., 1., 1.));
        }
    }

    #[test]
    fn confirmation_keeps_the_last_frame_until_reset() {
        let mut preview = Preview::default();
        preview.follow(0.25);
        assert_eq!(preview.transform(2.), (58., 0.975, 0.95));
        preview.committed = true;
        preview.follow(0.);
        assert_eq!(preview.transform(2.), (58., 0.975, 0.95));
        preview.reset();
        assert_eq!(preview.transform(2.), (0., 1., 1.));
        preview.follow(1.2);
        assert_eq!(preview.transform(1.), (58., 0.95, 0.9));
    }
}
