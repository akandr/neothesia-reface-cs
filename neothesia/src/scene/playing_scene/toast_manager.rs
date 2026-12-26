use std::time::Duration;

use crate::locals;

#[derive(Default)]
pub struct ToastManager {
    toast: Option<Toast>,
}

impl ToastManager {
    pub fn update(&mut self, ui: &mut nuon::Ui, window_width: f32) {
        let Some(toast) = self.toast.as_ref() else {
            return;
        };

        let alive = toast.draw(ui, window_width);
        if !alive {
            self.toast = None;
        }
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast::new(text.into(), Duration::from_secs(1)));
    }

    /// Stays for long enough to be noticed while looking at the keyboard
    pub fn hint(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast::new(text.into(), Duration::from_secs(3)));
    }

    pub fn speed_toast(&mut self, speed: f32) {
        self.toast(locals::playing::speed((speed * 100.0).round() / 100.0));
    }

    pub fn animation_speed_toast(&mut self, speed: f32) {
        self.toast(locals::playing::animation_speed(speed));
    }

    pub fn offset_toast(&mut self, offset: f32) {
        self.toast(locals::playing::offset((offset * 100.0).round() / 100.0));
    }
}

struct Toast {
    start_time: std::time::Instant,
    duration: Duration,
    text: String,
}

impl Toast {
    fn new(text: String, duration: Duration) -> Self {
        Self {
            start_time: std::time::Instant::now(),
            duration,
            text,
        }
    }

    fn draw(&self, ui: &mut nuon::Ui, window_width: f32) -> bool {
        if self.start_time.elapsed() >= self.duration {
            return false;
        }

        let font_size = 22.0;
        let w = (self.text.chars().count() as f32 * font_size * 0.6 + 40.0).min(window_width);
        let h = 44.0;

        nuon::translate()
            .pos((window_width - w) / 2.0, 150.0)
            .build(ui, |ui| {
                nuon::quad()
                    .size(w, h)
                    .color([20, 14, 48, 230])
                    .border_radius([h / 2.0; 4])
                    .build(ui);
                nuon::label()
                    .text(self.text.clone())
                    .font_size(font_size)
                    .size(w, h)
                    .bold(true)
                    .build(ui);
            });
        true
    }
}
