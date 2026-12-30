//! Kids friendly stage: the crew cheers when the notes are right, and Professor Fałsz
//! (a grumpy metronome) shows up when they are not.

use std::time::Duration;

use bytes::Bytes;
use neothesia_core::{
    Rect,
    render::{Backdrop, Burst, HeldKey, Image, ImageRenderer, PartyStageRenderer, StageFrame},
};

use super::midi_player::Feedback;
use crate::{
    context::Context,
    crew::{self, CHARACTERS, Character},
    locals,
};

const RESULTS_TIME: f32 = 12.0;
/// There is something to choose from
const RESULTS_TIME_WITH_PRACTICE: f32 = 25.0;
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

    /// Enough of them to call the computer names
    fn is_crashed(&self) -> bool {
        self.misses_in_row >= 4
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
    hat: Option<(Image, &'static Character)>,
}

impl Actor {
    fn new(ctx: &Context, calm: &'static [u8], excited: &'static [u8]) -> Self {
        let image = |bytes| Image::new(&ctx.gpu.device, &ctx.gpu.queue, Bytes::from_static(bytes));
        Self {
            calm: image(calm),
            excited: image(excited),
            is_excited: false,
            hat: None,
        }
    }

    fn character(ctx: &Context, character: &'static Character, hat: Option<&crew::Hat>) -> Self {
        let mut actor = Self::new(
            ctx,
            character.image(false, hat.is_some()),
            character.image(true, hat.is_some()),
        );
        actor.hat = hat.map(|hat| {
            let bytes = Bytes::from_static(hat.image);
            let image = Image::new(&ctx.gpu.device, &ctx.gpu.queue, bytes);
            (image, character)
        });
        actor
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
        let rect = [x - w / 2.0, y - h, w, h];
        let to_rect = |[x, y, w, h]: [f32; 4]| Rect::new((x, y).into(), (w, h).into());
        image.set_rect(to_rect(rect), [0.0; 4]);
        if let Some((hat, character)) = &mut self.hat {
            hat.set_rect(to_rect(character.hat_rect(rect)), [0.0; 4]);
        }
    }

    fn render<'a>(&'a self, images: &'a ImageRenderer, rpass: &mut wgpu_jumpstart::RenderPass<'a>) {
        images.render(rpass, self.image());
        if let Some((hat, _)) = &self.hat {
            images.render(rpass, hat);
        }
    }

    fn image(&self) -> &Image {
        if self.is_excited {
            &self.excited
        } else {
            &self.calm
        }
    }
}

/// Professor Fałsz, who loses energy with every good note
struct Boss {
    notes: u32,
    /// 0..=1
    energy: f32,
    /// What the bar shows, goes after `energy`
    shown: f32,
    since_hit: f32,
    /// Set once the song is over
    defeated: Option<bool>,
}

impl Boss {
    /// Never lose before the last note, it is supposed to be the final blow
    const LEAST: f32 = 0.03;
    /// Corresponds to two stars
    const DEFEATED_BELOW: f32 = 0.35;

    fn new(notes: u32) -> Self {
        Self {
            notes: notes.max(1),
            energy: 1.0,
            shown: 1.0,
            since_hit: 10.0,
            defeated: None,
        }
    }

    fn apply(&mut self, feedback: &Feedback) {
        let step = 1.0 / self.notes as f32;
        match feedback {
            Feedback::Hit(_) => {
                self.energy = (self.energy - step).max(Self::LEAST);
                self.since_hit = 0.0;
            }
            Feedback::Miss(_) => self.energy = (self.energy + step * 0.5).min(1.0),
        }
    }

    fn finish(&mut self) -> bool {
        let defeated = self.energy <= Self::DEFEATED_BELOW;
        if defeated {
            self.energy = 0.0;
        }
        self.defeated = Some(defeated);
        defeated
    }
}

/// Two players share the keyboard
struct Duet {
    /// The first key of the second player, and where it is on the screen
    split: u8,
    points: [u32; 2],
}

/// What to do after the song
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextStep {
    Again,
    Practice,
    Menu,
}

/// Shown instead of the score while practicing
pub struct PracticeStatus {
    /// Number of the part, and how many are there
    pub part: (usize, usize),
    pub speed: f32,
    /// 0..=1
    pub steps_done: f32,
}

/// Where the song is
pub struct SongPosition {
    pub bar: f32,
    pub bar_time: f32,
}

pub struct Party {
    stage: PartyStageRenderer,
    images: ImageRenderer,
    /// The one in the middle belongs to the player
    crew: [Actor; 3],
    villain: Actor,

    score: Score,
    has_player: bool,
    /// Of the window
    width: f32,
    time: f32,
    /// Smoothed values
    energy: f32,
    gloom: f32,
    villain_presence: f32,
    fever: f32,
    since_hit: f32,
    /// Zipek sprints across the screen every ten hits in a row
    dash: Option<f32>,
    popups: Vec<Popup>,
    results_for: Option<f32>,
    boss: Option<Boss>,
    duet: Option<Duet>,
    practice: Option<PracticeStatus>,
    /// 1.0 is the speed the song was written in
    tempo: f32,
    /// Good news to show with the results
    news: Vec<String>,
    can_practice: bool,
}

/// Same as the notes
const PLAYER_COLORS: [[u8; 3]; 2] = [[93, 188, 255], [255, 146, 81]];

fn boss_bar(ui: &mut nuon::Ui, win_w: f32, boss: &Boss) {
    let (w, h) = ((win_w * 0.34).min(360.0), 22.0);
    let (x, y) = ((win_w - w) / 2.0, 82.0);
    let gap = 3.0;

    nuon::quad()
        .pos(x, y)
        .size(w, h)
        .color([24, 14, 62, 225])
        .border_radius([h / 2.0; 4])
        .border_color([255, 255, 255])
        .border_width(2.0)
        .build(ui);

    // Any narrower would not look round
    let bar_h = h - gap * 2.0;
    let bar_w = (w - gap * 2.0) * boss.shown;
    if bar_w >= bar_h {
        let color = match boss.shown {
            e if e > 0.5 => [190, 70, 230],
            e if e > 0.25 => [255, 140, 50],
            _ => [255, 70, 80],
        };
        nuon::quad()
            .pos(x + gap, y + gap)
            .size(bar_w, bar_h)
            .color(if boss.since_hit < 0.08 {
                [255; 3]
            } else {
                color
            })
            .border_radius([bar_h / 2.0; 4])
            .build(ui);
    }
    nuon::label()
        .text(locals::party::villain())
        .font_size(14.0)
        .pos(x, y)
        .size(w, h)
        .bold(true)
        .build(ui);
}

macro_rules! art {
    ($name:literal) => {
        include_bytes!(concat!("../../../../assets/party/", $name, ".png"))
    };
}

fn practice_panel(ui: &mut nuon::Ui, win_w: f32, practice: &PracticeStatus, tempo: f32) {
    let (w, h) = (320.0, 74.0);
    let (x, y) = ((win_w - w) / 2.0, 82.0);
    nuon::quad()
        .pos(x, y)
        .size(w, h)
        .color([24, 14, 62, 225])
        .border_radius([18.0; 4])
        .border_color([255, 146, 81])
        .border_width(3.0)
        .build(ui);
    let speed = (practice.speed * tempo * 100.0).round() as u32;
    let text = locals::party::practice_status(practice.part, speed);
    nuon::label()
        .text(text)
        .font_size(20.0)
        .pos(x, y + 8.0)
        .size(w, 30.0)
        .bold(true)
        .build(ui);

    let bar_w = w - 40.0;
    let done = (bar_w * practice.steps_done).max(14.0);
    for (w, color) in [(bar_w, [60, 48, 104]), (done, [255, 170, 60])] {
        nuon::quad()
            .pos(x + 20.0, y + 46.0)
            .size(w, 14.0)
            .color(color)
            .border_radius([7.0; 4])
            .build(ui);
    }
}

/// What Amiga showed when it had enough
fn guru_meditation(ui: &mut nuon::Ui, win_w: f32, time: f32, misses: u32) {
    let w = 470.0_f32.min(win_w - 20.0);
    let (x, y) = ((win_w - w) / 2.0, 160.0);
    let is_on = time.fract() < 0.6;
    nuon::quad()
        .pos(x, y)
        .size(w, 82.0)
        .color([0, 0, 0])
        .border_color(if is_on { [255, 20, 10] } else { [40, 0, 0] })
        .border_width(6.0)
        .build(ui);
    let lines = [
        locals::party::guru(),
        format!("Guru Meditation #{:08X}.0000FA15", misses),
    ];
    for (i, line) in lines.into_iter().enumerate() {
        nuon::label()
            .text(line)
            .font_size(18.0)
            .pos(x, y + 14.0 + 26.0 * i as f32)
            .size(w, 26.0)
            .color([255, 40, 25])
            .bold(true)
            .build(ui);
    }
}

impl Party {
    pub fn new(ctx: &Context, has_player: bool, backdrop: Backdrop) -> Self {
        let player = ctx.config.player();
        let lead = crew::character(&player.character);
        // The first ones are friends of everybody
        let mut friends = CHARACTERS.iter().filter(|c| c.id != lead.id);
        let mut friend = || friends.next().unwrap_or(lead);

        Self {
            stage: PartyStageRenderer::new(&ctx.gpu, backdrop),
            images: ImageRenderer::new(&ctx.gpu.device, ctx.gpu.texture_format, &ctx.transform),
            crew: [
                Actor::character(ctx, friend(), None),
                Actor::character(ctx, lead, crew::hat(&player.hat)),
                Actor::character(ctx, friend(), None),
            ],
            villain: Actor::new(ctx, art!("falsz_grump"), art!("falsz_laugh")),
            score: Score::new(),
            has_player,
            width: 0.0,
            time: 0.0,
            energy: 0.4,
            gloom: 0.0,
            villain_presence: 0.0,
            fever: 0.0,
            since_hit: 10.0,
            dash: None,
            popups: Vec::new(),
            results_for: None,
            boss: None,
            duet: None,
            practice: None,
            tempo: ctx.config.speed_multiplier(),
            news: Vec::new(),
            can_practice: false,
        }
    }

    fn is_demo(&self) -> bool {
        matches!(self.stage.backdrop(), Backdrop::Demo(_))
    }

    /// Flies over the demo
    pub fn set_text(&mut self, text: &str) {
        self.stage.set_text(text);
    }

    pub fn score(&self) -> &Score {
        &self.score
    }

    pub fn set_practice(&mut self, practice: Option<PracticeStatus>) {
        self.practice = practice;
    }

    /// For the results
    pub fn set_news(&mut self, news: Vec<String>, can_practice: bool) {
        self.news = news;
        self.can_practice = can_practice;
    }

    /// `notes` is how many there are to play
    pub fn with_boss(mut self, notes: usize) -> Self {
        self.boss = Some(Boss::new(notes as u32));
        self
    }

    /// `split` is the first key of the second player
    pub fn with_duet(mut self, split: u8) -> Self {
        self.duet = Some(Duet {
            split,
            points: [0; 2],
        });
        self
    }

    pub fn duet_split(&self) -> Option<u8> {
        self.duet.as_ref().map(|duet| duet.split)
    }

    /// Something good happened that was not a note
    pub fn dash(&mut self) {
        self.dash = Some(0.0);
    }

    pub fn feedback(&mut self, events: Vec<Feedback>, key_info: impl Fn(u8) -> Option<KeyInfo>) {
        if !self.has_player || self.results_for.is_some() {
            return;
        }

        for event in events {
            let points = self.score.points;
            self.score.apply(&event);
            if let Some(boss) = &mut self.boss {
                boss.apply(&event);
            }
            if let (Some(duet), Feedback::Hit(note)) = (&mut self.duet, &event) {
                let player = usize::from(*note >= duet.split);
                duet.points[player] += self.score.points - points;
            }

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
        if self.results_for.is_none() {
            self.results_for = Some(0.0);
            if let Some(boss) = &mut self.boss
                && boss.finish()
            {
                for i in 1..=5 {
                    self.stage.burst(self.width * i as f32 / 6.0, Burst::Miss);
                }
            }
        }
        let time = if self.can_practice {
            RESULTS_TIME_WITH_PRACTICE
        } else {
            RESULTS_TIME
        };
        self.results_for.is_some_and(|t| t > time)
    }

    /// The song goes on, for example it got rewound from the results screen
    pub fn resume_after_results(&mut self) {
        if self.results_for.is_some() {
            self.restart();
        }
    }

    pub fn restart(&mut self) {
        self.results_for = None;
        self.news.clear();
        self.score = Score::new();
        if let Some(boss) = &mut self.boss {
            *boss = Boss::new(boss.notes);
        }
        if let Some(duet) = &mut self.duet {
            duet.points = [0; 2];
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
        position: SongPosition,
        ui: &mut nuon::Ui,
    ) -> Option<NextStep> {
        // Long frames would make the smoothing overshoot
        let delta = delta.as_secs_f32().min(0.1);
        let win = ctx.window_state.logical_size;

        self.time += delta;
        self.width = win.width;
        self.tempo = ctx.config.speed_multiplier();
        self.since_hit += delta;
        if let Some(boss) = &mut self.boss {
            boss.since_hit += delta;
            boss.shown += (boss.energy - boss.shown) * (1.0 - (-6.0 * delta).exp());
        }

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
            bar: position.bar,
            bar_time: position.bar_time,
        });

        self.place_actors(win.width, keyboard_y, mood, villain, results);

        if self.has_player {
            self.hud(ui, win.width);
            self.popups(ui, keyboard_y);
        }
        if !results {
            return None;
        }
        self.results(ui, win.width, keyboard_y)
    }

    fn place_actors(&mut self, w: f32, floor: f32, mood: f32, villain: bool, results: bool) {
        let size = (floor * 0.34).min(w * 0.17);
        let spots = if results {
            [0.2, 0.5, 0.8]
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
        let mut presence = self.gloom;
        let mut laughs = (self.time * 1.7).sin() > -0.3;
        let mut x = w * 0.24 + (self.time * 1.3).sin() * w * 0.04;
        if let Some(boss) = self.boss.as_ref().filter(|_| self.practice.is_none()) {
            let since_end = self.results_for.unwrap_or_default();
            presence = match boss.defeated {
                Some(true) => (1.0 - since_end * 0.8).max(0.0),
                // Has a good laugh first
                Some(false) => (2.5 - since_end * 0.6).clamp(0.0, 1.0),
                None => (self.time * 0.8).min(1.0),
            };
            let hurt = (1.0 - boss.since_hit / 0.35).max(0.0);
            x += hurt * (self.time * 70.0).sin() * 9.0;
            laughs = boss.defeated == Some(false) || (villain && hurt == 0.0);
        }
        if self.is_demo() && self.boss.is_none() {
            presence = 0.0;
        }
        self.villain_presence = presence;
        let y = floor * (0.62 + bob) * presence - size * 0.3 * (1.0 - presence);
        self.villain
            .place(laughs, x, y, size * 1.35, (self.time * 9.0).sin() * 0.02);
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

        if let Some(practice) = &self.practice {
            practice_panel(ui, w, practice, self.tempo);
            return;
        }
        // Nobody should wonder why the song drags
        if (self.tempo - 1.0).abs() > 0.01 && !self.is_showing_results() {
            let y = if self.duet.is_some() { 150.0 } else { 82.0 };
            let text = locals::menu::tempo((self.tempo * 100.0).round() as u32);
            label(ui, 10.0, y, 20.0, [255, 170, 60], text);
        }
        if self.is_demo() && self.score.is_crashed() && !self.is_showing_results() {
            guru_meditation(ui, w, self.time, self.score.misses);
        }

        // The results have it all
        if !self.is_showing_results() {
            let points = locals::party::points(self.score.points);
            label(ui, w - 290.0, 82.0, 28.0, [255, 221, 87], points);

            if let Some(boss) = &self.boss {
                boss_bar(ui, w, boss);
            }
            if let Some(duet) = &self.duet {
                for (player, points) in duet.points.into_iter().enumerate() {
                    let y = 82.0 + 32.0 * player as f32;
                    let text = locals::party::player(player + 1, points);
                    label(ui, 10.0, y, 24.0, PLAYER_COLORS[player], text);
                }
            }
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
                _ if self.score.villain_wins() && !self.is_demo() => Some(locals::party::villain()),
                _ => None,
            };
            if let Some(cheer) = cheer {
                let y = if self.boss.is_some() { 106.0 } else { 90.0 };
                label(ui, w / 2.0 - 140.0, y, 34.0, [255, 255, 255], cheer);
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

    fn results(&self, ui: &mut nuon::Ui, win_w: f32, floor: f32) -> Option<NextStep> {
        let news_h = 26.0 * self.news.len() as f32;
        let (w, h) = (460.0, 190.0 + news_h);
        let (x, y) = ((win_w - w) / 2.0, (floor * 0.34 - h / 2.0).max(85.0));

        nuon::quad()
            .pos(x, y)
            .size(w, h)
            .color([24, 14, 62, 248])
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

        let title = match self.boss.as_ref().and_then(|boss| boss.defeated) {
            Some(true) => locals::party::boss_defeated(),
            Some(false) => locals::party::boss_escaped(),
            None => locals::party::finished(),
        };
        line(ui, 14.0, 32.0, [255, 255, 255], title);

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
        let dy = if self.duet.is_some() { 114.0 } else { 128.0 };
        line(ui, dy, 20.0, [190, 220, 255], summary);

        if let Some(duet) = &self.duet {
            for (player, points) in duet.points.into_iter().enumerate() {
                nuon::label()
                    .text(locals::party::player(player + 1, points))
                    .font_size(20.0)
                    .pos(x + player as f32 * w / 2.0, y + dy + 32.0)
                    .size(w / 2.0, 40.0)
                    .color(PLAYER_COLORS[player])
                    .bold(true)
                    .build(ui);
            }
        }
        for (i, news) in self.news.iter().enumerate() {
            let dy = 160.0 + 26.0 * i as f32;
            line(ui, dy, 20.0, [255, 205, 50], news.clone());
        }

        let mut buttons = vec![
            (NextStep::Again, locals::party::again(), [58, 110, 220]),
            (NextStep::Menu, locals::party::choose_song(), [90, 70, 170]),
        ];
        if self.can_practice {
            let practice = locals::party::practice();
            buttons.insert(0, (NextStep::Practice, practice, [226, 104, 34]));
        }
        let gap = 10.0;
        let count = buttons.len() as f32;
        let button_w = (w - gap * (count - 1.0)) / count;
        let mut next = None;
        for (i, (step, text, color)) in buttons.into_iter().enumerate() {
            let light = color.map(|c: u8| c.saturating_add(28));
            if nuon::button()
                .id(nuon::Id::hash(("results", i)))
                .pos(x + (button_w + gap) * i as f32, y + h + 12.0)
                .size(button_w, 46.0)
                .color(color)
                .hover_color(light)
                .preseed_color(light)
                .border_radius([14.0; 4])
                .label_layout(
                    nuon::TextLayout::new(text)
                        .size(17.0)
                        .bold(true)
                        .text_justify(nuon::TextAlign::Center)
                        .text_align(nuon::TextAlign::Center),
                )
                .build(ui)
            {
                next = Some(step);
            }
        }
        next
    }

    pub fn render_background<'a>(&'a self, rpass: &mut wgpu_jumpstart::RenderPass<'a>) {
        self.stage.render_stage(rpass);
        if !self.is_demo() {
            for actor in &self.crew {
                actor.render(&self.images, rpass);
            }
        } else if self.is_showing_results() {
            self.crew[1].render(&self.images, rpass);
        }
        if self.villain_presence > 0.02 {
            self.villain.render(&self.images, rpass);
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
    fn boss_waits_for_the_last_note_and_falls_with_two_stars() {
        for (misses_every, defeated) in [(0, true), (2, true), (1, false)] {
            let mut boss = Boss::new(60);
            let mut score = Score::new();
            for note in 0..60 {
                let hit = Feedback::Hit(60);
                boss.apply(&hit);
                score.apply(&hit);
                assert!(boss.energy > 0.0);
                if misses_every > 0 && note % misses_every == 0 {
                    for _ in 0..3 - misses_every {
                        boss.apply(&Feedback::Miss(61));
                        score.apply(&Feedback::Miss(61));
                    }
                }
            }
            assert_eq!(boss.finish(), defeated, "{} stars", score.stars());
            assert_eq!(score.stars() >= 2, defeated);
        }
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
