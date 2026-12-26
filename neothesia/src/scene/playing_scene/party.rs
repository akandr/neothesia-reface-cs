//! Kids friendly stage: the crew cheers when the notes are right, and Professor Fałsz
//! (a grumpy metronome) shows up when they are not.

use std::time::Duration;

use bytes::Bytes;
use neothesia_core::{
    Rect,
    render::{Burst, HeldKey, Image, ImageRenderer, PartyStageRenderer, StageFrame},
};

use super::midi_player::Feedback;
use crate::{context::Context, locals};

const RESULTS_TIME: f32 = 12.0;
const DASH_TIME: f32 = 1.5;
const POPUP_TIME: f32 = 0.8;

/// Center of the key, and the color of its note
pub struct KeyInfo {
    pub x: f32,
    pub color: [f32; 3],
}

/// Points flying up from the key
struct Popup {
    x: f32,
    age: f32,
    points: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Score {
    pub hits: u32,
    pub misses: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub points: u32,
    /// 0..=1, how happy the crew is
    pub mood: f32,
    misses_in_row: u32,
}

impl Score {
    fn new() -> Self {
        Self {
            mood: 0.4,
            ..Default::default()
        }
    }

    fn apply(&mut self, feedback: &Feedback) {
        match feedback {
            Feedback::Hit(_) => {
                self.hits += 1;
                self.combo += 1;
                self.misses_in_row = 0;
                self.best_combo = self.best_combo.max(self.combo);
                self.points += 10 * self.multiplier();
                self.mood = (self.mood + 0.09).min(1.0);
            }
            Feedback::Miss(_) => {
                self.misses += 1;
                self.combo = 0;
                self.misses_in_row += 1;
                self.mood = (self.mood - 0.16).max(0.0);
            }
        }
    }

    fn multiplier(&self) -> u32 {
        (1 + self.combo / 10).min(4)
    }

    /// One slip is fine, the professor needs two in a row
    fn villain_wins(&self) -> bool {
        self.misses_in_row >= 2
    }

    /// 1..=3, finishing a song is always worth a star
    pub fn stars(&self) -> u32 {
        let accuracy = self.hits as f32 / (self.hits + self.misses).max(1) as f32;
        match accuracy {
            a if a >= 0.9 => 3,
            a if a >= 0.6 => 2,
            _ => 1,
        }
    }
}

struct Actor {
    calm: Image,
    excited: Image,
    is_excited: bool,
}

impl Actor {
    fn new(ctx: &Context, calm: &'static [u8], excited: &'static [u8]) -> Self {
        let image = |bytes| Image::new(&ctx.gpu.device, &ctx.gpu.queue, Bytes::from_static(bytes));
        Self {
            calm: image(calm),
            excited: image(excited),
            is_excited: false,
        }
    }

    /// `x` is the center, `y` the feet. `squash` > 0 makes the actor low and wide
    fn place(&mut self, excited: bool, x: f32, y: f32, size: f32, squash: f32) {
        self.is_excited = excited;
        let (w, h) = (size * (1.0 + squash), size * (1.0 - squash));
        let image = if excited {
            &mut self.excited
        } else {
            &mut self.calm
        };
        image.set_rect(
            Rect::new((x - w / 2.0, y - h).into(), (w, h).into()),
            [0.0; 4],
        );
    }

    fn image(&self) -> &Image {
        if self.is_excited {
            &self.excited
        } else {
            &self.calm
        }
    }
}

pub struct Party {
    stage: PartyStageRenderer,
    images: ImageRenderer,
    crew: [Actor; 3],
    villain: Actor,

    score: Score,
    has_player: bool,
    time: f32,
    /// Smoothed values
    energy: f32,
    gloom: f32,
    fever: f32,
    since_hit: f32,
    /// Zipek sprints across the screen every ten hits in a row
    dash: Option<f32>,
    popups: Vec<Popup>,
    results_for: Option<f32>,
}

macro_rules! art {
    ($name:literal) => {
        include_bytes!(concat!("../../../../assets/party/", $name, ".png"))
    };
}

impl Party {
    pub fn new(ctx: &Context, has_player: bool) -> Self {
        Self {
            stage: PartyStageRenderer::new(&ctx.gpu),
            images: ImageRenderer::new(&ctx.gpu.device, ctx.gpu.texture_format, &ctx.transform),
            crew: [
                Actor::new(ctx, art!("bum_idle"), art!("bum_cheer")),
                Actor::new(ctx, art!("zipek_idle"), art!("zipek_cheer")),
                Actor::new(ctx, art!("nutka_idle"), art!("nutka_cheer")),
            ],
            villain: Actor::new(ctx, art!("falsz_grump"), art!("falsz_laugh")),
            score: Score::new(),
            has_player,
            time: 0.0,
            energy: 0.4,
            gloom: 0.0,
            fever: 0.0,
            since_hit: 10.0,
            dash: None,
            popups: Vec::new(),
            results_for: None,
        }
    }

    pub fn feedback(&mut self, events: Vec<Feedback>, key_info: impl Fn(u8) -> Option<KeyInfo>) {
        if !self.has_player || self.results_for.is_some() {
            return;
        }

        for event in events {
            let points = self.score.points;
            self.score.apply(&event);

            match event {
                Feedback::Hit(note) => {
                    self.since_hit = 0.0;
                    if self.score.combo.is_multiple_of(10) {
                        self.dash = Some(0.0);
                    }
                    if let Some(KeyInfo { x, color }) = key_info(note) {
                        self.stage.burst(x, Burst::Hit(color));
                        self.popups.push(Popup {
                            x,
                            age: 0.0,
                            points: self.score.points - points,
                        });
                    }
                }
                Feedback::Miss(note) => {
                    if let Some(KeyInfo { x, .. }) = key_info(note) {
                        self.stage.burst(x, Burst::Miss);
                    }
                }
            }
        }
    }

    /// Call when the song is over. Returns true once the results were shown for long enough
    pub fn finish(&mut self) -> bool {
        if !self.has_player || self.score.hits + self.score.misses == 0 {
            return true;
        }
        self.results_for.get_or_insert(0.0);
        self.results_for.is_some_and(|t| t > RESULTS_TIME)
    }

    /// The song goes on, for example it got rewound from the results screen
    pub fn resume_after_results(&mut self) {
        if self.results_for.take().is_some() {
            self.score = Score::new();
        }
    }

    pub fn is_showing_results(&self) -> bool {
        self.results_for.is_some()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        ctx: &Context,
        delta: Duration,
        keyboard_y: f32,
        key_width: f32,
        held: &[HeldKey],
        paused: bool,
        ui: &mut nuon::Ui,
    ) {
        // Long frames would make the smoothing overshoot
        let delta = delta.as_secs_f32().min(0.1);
        let win = ctx.window_state.logical_size;

        self.time += delta;
        self.since_hit += delta;

        let results = self.is_showing_results();
        let villain = self.score.villain_wins() && !results;
        let mood = if results || !self.has_player {
            1.0
        } else {
            self.score.mood
        };

        if let Some(time) = self.results_for.as_mut() {
            // Fireworks
            let before = (*time * 3.0) as u32;
            *time += delta;
            let after = (*time * 3.0) as u32;
            if before != after {
                let hue = (after as f32 * 0.37).fract() * std::f32::consts::TAU;
                let color = [0.0, 2.1, 4.2].map(|phase| 0.6 + 0.4 * (hue + phase).cos());
                let x = win.width * (0.1 + 0.8 * (after as f32 * 0.618).fract());
                self.stage.burst(x, Burst::Hit(color));
            }
        }

        let ease = 1.0 - (-3.0 * delta).exp();
        self.energy += (mood - self.energy) * ease;
        self.gloom += (f32::from(villain) - self.gloom) * ease;

        let fever = f32::from(self.score.combo >= 10 || results);
        self.fever += (fever - self.fever) * ease;

        self.dash = self.dash.map(|t| t + delta).filter(|t| *t < DASH_TIME);
        for popup in self.popups.iter_mut() {
            popup.age += delta;
        }
        self.popups.retain(|popup| popup.age < POPUP_TIME);

        self.stage.update(&StageFrame {
            size: [
                ctx.window_state.physical_size.width as f32,
                ctx.window_state.physical_size.height as f32,
            ],
            scale: ctx.window_state.scale_factor as f32,
            keyboard_y,
            delta: if paused { 0.0 } else { delta },
            energy: self.energy,
            gloom: self.gloom,
            fever: self.fever,
            key_width,
            held,
        });

        self.place_actors(win.width, keyboard_y, mood, villain, results);

        if self.has_player {
            self.hud(ui, win.width);
            self.popups(ui, keyboard_y);
        }
        if results {
            self.results(ui, win.width, keyboard_y);
        }
    }

    fn place_actors(&mut self, w: f32, floor: f32, mood: f32, villain: bool, results: bool) {
        let size = (floor * 0.34).min(w * 0.17);
        let spots = if results {
            [0.27, 0.5, 0.73]
        } else {
            [0.62, 0.77, 0.92]
        };
        let excited = !villain && (mood > 0.65 || self.since_hit < 0.45);
        let hit = (1.0 - self.since_hit / 0.45).max(0.0);

        for (i, (actor, spot)) in self.crew.iter_mut().zip(spots).enumerate() {
            let phase = self.time * (3.0 + 5.0 * mood) + i as f32 * 1.1;
            // Jumping with a squash on landing, scared crew just shivers
            let jump = phase.sin().abs() * (0.03 + 0.17 * mood) + hit * 0.10;
            let squash = (1.0 - phase.sin().abs()).powi(4) * 0.10;
            let shiver = self.gloom * (self.time * 38.0 + i as f32).sin() * 3.0;
            actor.place(
                excited,
                w * spot + shiver,
                floor + size * 0.04 - jump * size * (1.0 - self.gloom),
                size,
                squash + self.gloom * 0.06,
            );
        }

        if let Some(time) = self.dash.filter(|_| !results) {
            let t = time / DASH_TIME;
            let hop = (time * 13.0).sin().abs();
            self.crew[1].place(
                true,
                w * (-0.15 + 1.3 * t),
                floor * 0.72 - hop * size * 0.22,
                size * 1.35,
                (hop - 0.5) * -0.16,
            );
        }

        // Flies in from above on the left, and leaves the same way
        let bob = (self.time * 2.3).sin() * 0.05 + 0.12;
        let y = floor * (0.62 + bob) * self.gloom - size * 0.3 * (1.0 - self.gloom);
        self.villain.place(
            (self.time * 1.7).sin() > -0.3,
            w * 0.24 + (self.time * 1.3).sin() * w * 0.04,
            y,
            size * 1.35,
            (self.time * 9.0).sin() * 0.02,
        );
    }

    fn hud(&self, ui: &mut nuon::Ui, w: f32) {
        let pop = 1.0 + 0.25 * (1.0 - self.since_hit / 0.2).max(0.0);
        let label = |ui: &mut nuon::Ui, x, y, size, color: [u8; 3], text: String| {
            // Drop shadow
            for (offset, color) in [(2.0, [10, 6, 30]), (0.0, color)] {
                nuon::label()
                    .text(text.clone())
                    .font_size(size)
                    .pos(x + offset, y + offset)
                    .size(280.0, 44.0)
                    .color(color)
                    .bold(true)
                    .build(ui);
            }
        };

        // The results have it all
        if !self.is_showing_results() {
            let points = locals::party::points(self.score.points);
            label(ui, w - 290.0, 82.0, 28.0, [255, 221, 87], points);
        }

        if self.score.combo >= 3 && !self.is_showing_results() {
            let text = locals::party::combo(self.score.combo, self.score.multiplier());
            label(
                ui,
                w - 290.0,
                118.0,
                (24.0 * pop / 2.0).round() * 2.0,
                [120, 240, 255],
                text,
            );
        }

        if !self.is_showing_results() {
            let cheer = match self.score.combo {
                10..13 => Some(locals::party::cheer(0)),
                25..28 => Some(locals::party::cheer(1)),
                50..53 => Some(locals::party::cheer(2)),
                _ if self.score.villain_wins() => Some(locals::party::villain()),
                _ => None,
            };
            if let Some(cheer) = cheer {
                label(ui, w / 2.0 - 140.0, 90.0, 34.0, [255, 255, 255], cheer);
            }
        }
    }

    fn popups(&self, ui: &mut nuon::Ui, floor: f32) {
        for popup in &self.popups {
            let t = popup.age / POPUP_TIME;
            let pop = (t * 6.0).min(1.0) + 0.35 * (1.0 - (t * 4.0).min(1.0));
            let alpha = ((1.0 - t) * 2.5).min(1.0);
            let rise = 60.0 + 120.0 * (1.0 - (1.0 - t).powi(3));
            for (offset, [r, g, b]) in [(2.0, [10, 6, 30]), (0.0, [255, 232, 120])] {
                nuon::label()
                    .text(format!("+{}", popup.points))
                    .font_size((30.0 * pop / 3.0).round() * 3.0)
                    .pos(popup.x - 60.0 + offset, floor - rise + offset)
                    .size(120.0, 44.0)
                    .color([r, g, b, (alpha * 255.0) as u8])
                    .bold(true)
                    .build(ui);
            }
        }
    }

    fn results(&self, ui: &mut nuon::Ui, win_w: f32, floor: f32) {
        let (w, h) = (460.0, 190.0);
        let (x, y) = ((win_w - w) / 2.0, (floor * 0.36 - h / 2.0).max(85.0));

        nuon::quad()
            .pos(x, y)
            .size(w, h)
            .color([24, 14, 62, 225])
            .border_radius([22.0; 4])
            .border_color([120, 240, 255])
            .border_width(3.0)
            .build(ui);

        let shown = self.results_for.unwrap_or_default();
        let line = |ui: &mut nuon::Ui, dy, size, color: [u8; 3], text| {
            nuon::label()
                .text(text)
                .font_size(size)
                .pos(x, y + dy)
                .size(w, 40.0)
                .color(color)
                .bold(true)
                .build(ui);
        };

        line(ui, 14.0, 32.0, [255, 255, 255], locals::party::finished());

        for i in 0..3 {
            // Stars light up one by one
            let lit = i < self.score.stars() && shown > 0.4 + i as f32 * 0.4;
            let cx = win_w / 2.0 + (i as f32 - 1.0) * 62.0;
            nuon::label()
                .icon(crate::icons::star_icon())
                .font_size(46.0)
                .pos(cx - 30.0, y + 58.0)
                .size(60.0, 52.0)
                .color(if lit { [255, 205, 50] } else { [74, 62, 116] })
                .build(ui);
        }

        let summary =
            locals::party::summary(self.score.points, self.score.hits, self.score.best_combo);
        line(ui, 128.0, 20.0, [190, 220, 255], summary);
    }

    pub fn render_background<'a>(&'a self, rpass: &mut wgpu_jumpstart::RenderPass<'a>) {
        self.stage.render_stage(rpass);
        for actor in &self.crew {
            self.images.render(rpass, actor.image());
        }
        if self.gloom > 0.02 {
            self.images.render(rpass, self.villain.image());
        }
    }

    pub fn render_foreground<'a>(&'a self, rpass: &mut wgpu_jumpstart::RenderPass<'a>) {
        self.stage.render_bursts(rpass);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn villain_needs_two_misses_in_a_row() {
        let mut score = Score::new();
        score.apply(&Feedback::Miss(61));
        assert!(!score.villain_wins());
        score.apply(&Feedback::Hit(60));
        score.apply(&Feedback::Miss(61));
        assert!(!score.villain_wins());
        score.apply(&Feedback::Miss(61));
        assert!(score.villain_wins());
        score.apply(&Feedback::Hit(60));
        assert!(!score.villain_wins());
    }

    #[test]
    fn combo_multiplies_points() {
        let mut score = Score::new();
        for _ in 0..10 {
            score.apply(&Feedback::Hit(60));
        }
        assert_eq!((score.points, score.combo), (9 * 10 + 20, 10));
        score.apply(&Feedback::Miss(61));
        assert_eq!((score.combo, score.best_combo), (0, 10));
        assert_eq!(score.stars(), 3);
    }
}
