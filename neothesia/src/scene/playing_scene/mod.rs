use midi_file::midly::MidiMessage;
use neothesia_core::render::{
    Backdrop, DemoStyle, GlowRenderer, GuidelineRenderer, HeldKey, NoteLabels, NoteList,
    QuadRenderer, TextRenderer,
};
use std::{ops::Range, time::Duration};
use winit::{
    event::WindowEvent,
    keyboard::{Key, NamedKey},
};

use self::top_bar::TopBar;
use crate::{input_manager::InputChange, locals, utils::keep_awake::KeepAwake};

use super::{NuonRenderer, Scene};
use crate::{
    NeothesiaEvent,
    context::Context,
    crew, library,
    render::WaterfallRenderer,
    scene::MouseToMidiEventState,
    song::{PlayerConfig, Song, duet_split},
    utils::window::WinitEvent,
};

mod keyboard;
pub use keyboard::Keyboard;

pub(crate) mod midi_player;
use midi_player::{Feedback, MidiPlayer};

mod rewind_controller;
use rewind_controller::RewindController;

pub(crate) mod sounds;
use sounds::SongSounds;

pub(crate) mod toast_manager;
use toast_manager::ToastManager;

mod animation;
pub(crate) mod party;
use party::{KeyInfo, NextStep, Party, PracticeStatus, SongPosition};

mod practice;
use practice::{Outcome, Practice, Span, Tracker};

mod top_bar;

pub struct PlayingScene {
    keyboard: Keyboard,
    waterfall: WaterfallRenderer,
    /// The waterfall shows less of them while a part is practiced
    all_notes: NoteList,
    guidelines: GuidelineRenderer,
    text_renderer: TextRenderer,
    nuon_renderer: NuonRenderer,

    note_labels: Option<NoteLabels>,

    /// What was chosen in the menu, before it got shared between two players
    original_song: Song,
    player: MidiPlayer,
    rewind_controller: RewindController,
    quad_renderer_bg: QuadRenderer,
    quad_renderer_fg: QuadRenderer,
    glow: Option<GlowRenderer>,
    party: Option<Party>,
    toast_manager: ToastManager,

    nuon: nuon::Ui,
    mouse_to_midi_state: MouseToMidiEventState,

    deduced_chord_name: String,

    top_bar: TopBar,
    sounds: SongSounds,

    since_input_check: Duration,
    since_last_note: Duration,
    keep_awake: Option<KeepAwake>,

    /// Beginnings of the bars, in seconds
    measures: Vec<f32>,
    /// Beginnings of the notes that the player has to play, in seconds
    notes_to_play: Vec<f32>,
    tracker: Tracker,
    practice: Option<Practice>,
}

impl PlayingScene {
    pub fn new(ctx: &mut Context, original_song: Song) -> Self {
        let (first_key, last_key) = ctx.config.piano_range().into_inner();
        let duet = ctx
            .mode
            .duet
            .then(|| original_song.duet(first_key, last_key))
            .flatten();
        let split = duet.as_ref().and_then(|_| duet_split(first_key, last_key));
        let song = duet.unwrap_or_else(|| match ctx.mode.both_hands {
            true => original_song.both_hands(),
            false => original_song.clone(),
        });

        let keyboard = Keyboard::new(ctx, song.config.clone());

        let keyboard_layout = keyboard.layout();

        let guidelines = GuidelineRenderer::new(
            keyboard_layout.clone(),
            *keyboard.pos(),
            ctx.config.vertical_guidelines(),
            ctx.config.horizontal_guidelines(),
            song.file.measures.clone(),
        );

        let hidden_tracks: Vec<usize> = song
            .config
            .tracks
            .iter()
            .filter(|t| !t.visible)
            .map(|t| t.track_id)
            .collect();

        let mut waterfall = WaterfallRenderer::new(
            &ctx.gpu,
            &song.file.tracks,
            &hidden_tracks,
            &ctx.config,
            &ctx.transform,
            keyboard_layout.clone(),
        );

        let text_renderer = ctx.text_renderer_factory.new_renderer();

        let note_labels = ctx.config.note_labels().then_some(NoteLabels::new(
            *keyboard.pos(),
            waterfall.notes(),
            ctx.config.waterfall_note_naming(),
            ctx.text_renderer_factory.new_renderer(),
        ));

        let all_notes = waterfall.notes().clone();
        let notes_to_play = song
            .config
            .tracks
            .iter()
            .filter(|t| t.player == PlayerConfig::Human)
            .flat_map(|t| song.file.tracks[t.track_id].notes.iter())
            .map(|note| note.start.as_secs_f32())
            .collect::<Vec<_>>();
        let measures = song
            .file
            .measures
            .iter()
            .map(Duration::as_secs_f32)
            .collect();
        let backdrop = library::tag(&song.file, "stage")
            .and_then(DemoStyle::from_name)
            .map_or(Backdrop::Winter, Backdrop::Demo);
        let party = ctx.config.party_stage().then(|| {
            let mut party = Party::new(ctx, !notes_to_play.is_empty(), backdrop);
            party.set_text(&scroller_text(ctx, &song));
            if ctx.mode.boss && !notes_to_play.is_empty() {
                party = party.with_boss(notes_to_play.len());
            }
            if let Some(split) = split {
                party = party.with_duet(split);
            }
            party
        });

        let sounds = SongSounds::new(ctx, &song.file);
        let mut toast_manager = ToastManager::default();
        if ctx.output_manager.is_silenced() {
            toast_manager.hint(locals::playing::no_sound());
        } else if split.is_some() {
            toast_manager.hint(locals::playing::duet_hint());
        } else if let Some(name) = sounds.name() {
            toast_manager.hint(locals::playing::sound(&name));
        }

        let mut player = MidiPlayer::new(
            ctx.output_manager.connection().clone(),
            song,
            keyboard_layout.range.clone(),
            ctx.config.separate_channels(),
        );
        player.set_band_volume(band_volume(ctx));
        waterfall.update(player.time_without_lead_in());

        let quad_renderer_bg = ctx.quad_renderer_factory.new_renderer();
        let quad_renderer_fg = ctx.quad_renderer_factory.new_renderer();

        let glow = ctx.config.glow().then_some(GlowRenderer::new(
            &ctx.gpu,
            &ctx.transform,
            keyboard.layout(),
        ));

        let mut this = Self {
            keyboard,
            guidelines,
            note_labels,
            text_renderer,
            nuon_renderer: NuonRenderer::new(ctx),

            waterfall,
            all_notes,
            original_song,
            player,
            rewind_controller: RewindController::new(),
            quad_renderer_bg,
            quad_renderer_fg,
            glow,
            party,
            toast_manager,

            nuon: nuon::Ui::new(),
            mouse_to_midi_state: MouseToMidiEventState::default(),
            deduced_chord_name: String::new(),

            top_bar: TopBar::new(),
            sounds,

            since_input_check: Duration::ZERO,
            since_last_note: Duration::ZERO,
            keep_awake: None,

            measures,
            notes_to_play,
            tracker: Tracker::default(),
            practice: None,
        };
        if std::mem::take(&mut ctx.mode.practice) {
            this.start_practice(ctx);
        }
        this
    }

    fn is_duet(&self) -> bool {
        let split = self.party.as_ref().and_then(|p| p.duet_split());
        split.is_some()
    }

    /// Goes to a moment of the song, forgets everything that was played before
    fn start_from(&mut self, time: f32) {
        self.tracker.clear();
        let time = self.player.leed_in().as_secs_f32() + time;
        self.player.set_time(Duration::from_secs_f32(time.max(0.0)));
        self.player.resume();
        self.keyboard.reset_notes();
    }

    /// With a part given, only its notes fall
    fn show_notes(&mut self, ctx: &Context, part: Option<Range<Duration>>) {
        let notes = match part {
            Some(part) => self.all_notes.filtered(|note| part.contains(&note.start)),
            None => self.all_notes.clone(),
        };
        if let Some(note_labels) = &mut self.note_labels {
            note_labels.set_notes(&notes);
        }
        let layout = self.keyboard.layout().clone();
        self.waterfall.set_note_list(notes, &ctx.config, layout);
    }

    fn start_over(&mut self, ctx: &Context) {
        self.practice = None;
        self.player.set_play_range(Duration::ZERO..Duration::MAX);
        self.show_notes(ctx, None);
        self.start_from(-self.player.leed_in().as_secs_f32());
        if let Some(party) = &mut self.party {
            party.set_practice(None);
            party.restart();
        }
    }

    /// Parts that went badly the last time
    fn start_practice(&mut self, ctx: &Context) {
        let song = ctx.config.player().songs.get(&self.original_song.file.name);
        let parts = song.map(|song| song.trouble.clone()).unwrap_or_default();
        if self.is_duet() {
            return;
        }
        self.practice = Practice::new(parts);
        if self.practice.is_some() {
            self.start_part(ctx);
            self.toast_manager.hint(locals::party::practice_hint());
        }
    }

    fn start_part(&mut self, ctx: &Context) {
        let Some((practice, (from, to))) = self
            .practice
            .as_ref()
            .and_then(|practice| Some((practice, practice.part()?)))
        else {
            return;
        };
        if let Some(party) = &mut self.party {
            party.restart();
            party.set_practice(Some(PracticeStatus {
                part: practice.progress(),
                speed: practice.speed(),
                steps_done: practice.steps_done(),
            }));
        }
        let run_up = practice::RUN_UP * practice.speed();
        let edge = |at: f32| Duration::from_secs_f32((at - practice::EDGE).max(0.0));
        let part = edge(from)..edge(to);
        self.player.set_play_range(part.clone());
        self.show_notes(ctx, Some(part));
        self.start_from(from - run_up);
    }

    fn update_practice(&mut self, ctx: &mut Context) {
        let Some(part) = self.practice.as_ref().and_then(Practice::part) else {
            return;
        };
        let is_over = self.player.time_without_lead_in() >= part.1 || self.player.is_finished();
        if !is_over || !self.player.play_along().are_required_keys_pressed() {
            return;
        }
        let (from, to) = part;
        let is_inside = |at: &&f32| (from..to).contains(*at);
        let notes = self.notes_to_play.iter().filter(is_inside).count();
        let mistakes = self.tracker.mistakes();

        let Some(practice) = &mut self.practice else {
            return;
        };
        let outcome = practice.pass(mistakes, notes);
        let is_done = practice.part().is_none();

        if outcome == Outcome::Learned {
            self.forget_trouble(ctx, part);
        }
        if let Some(party) = &mut self.party
            && matches!(outcome, Outcome::Learned | Outcome::Faster)
        {
            party.dash();
        }
        self.toast_manager.hint(if is_done {
            locals::party::practice_done()
        } else {
            match outcome {
                Outcome::Again => locals::party::practice_again(),
                Outcome::Faster => locals::party::practice_faster(),
                Outcome::Slower => locals::party::practice_slower(),
                Outcome::Learned => locals::party::practice_learned(),
                Outcome::Skipped => locals::party::practice_skipped(),
            }
        });

        if is_done {
            self.start_over(ctx);
        } else {
            self.start_part(ctx);
        }
    }

    fn forget_trouble(&self, ctx: &mut Context, part: Span) {
        let songs = &mut ctx.config.player_mut().songs;
        if let Some(song) = songs.get_mut(&self.original_song.file.name) {
            song.trouble.retain(|trouble| *trouble != part);
            ctx.config.save();
        }
    }

    /// Call once, after the last note
    fn save_result(&mut self, ctx: &mut Context) {
        let is_duet = self.is_duet();
        let Some(party) = &mut self.party else {
            return;
        };
        let score = *party.score();
        // Skipping to the end is not playing
        let is_played = score.hits as usize * 2 >= self.notes_to_play.len();
        if is_duet || !is_played {
            return;
        }

        let trouble = self
            .tracker
            .trouble(&self.measures, self.player.length().as_secs_f32());
        let can_practice = !trouble.is_empty();

        let player = ctx.config.player_mut();
        let stars_before = player.stars();
        let song = player
            .songs
            .entry(self.original_song.file.name.clone())
            .or_default();
        let is_record = song.plays > 0 && score.points > song.points;
        song.plays += 1;
        song.stars = song.stars.max(score.stars());
        song.points = song.points.max(score.points);
        song.trouble = trouble;
        let stars = player.stars();
        // Could be lost if the app was killed later
        ctx.config.save();

        let mut news = Vec::new();
        if is_record {
            news.push(locals::party::new_record());
        }
        let rewards = crew::rewards(stars_before, stars);
        news.extend(rewards.iter().map(|id| locals::party::reward(id)));
        if rewards.is_empty()
            && stars > stars_before
            && let Some(missing) = crew::next_reward(stars)
        {
            news.push(locals::party::next_reward(missing));
        }
        party.set_news(news, can_practice);
    }

    fn position(&self) -> SongPosition {
        let at = self.player.time_without_lead_in().max(0.0);
        position(&self.measures, at)
    }

    fn update_glow(&mut self, delta: Duration) {
        let Some(glow) = &mut self.glow else {
            return;
        };

        glow.clear();

        let keys = &self.keyboard.layout().keys;
        let states = self.keyboard.key_states();

        for (key, state) in keys.iter().zip(states) {
            let Some(color) = state.pressed_by_file() else {
                continue;
            };

            glow.push(
                key.id(),
                *color,
                key.x(),
                self.keyboard.pos().y,
                key.width(),
                delta,
            );
        }
    }

    fn update_keep_awake(&mut self, delta: Duration) {
        self.since_last_note += delta;

        // An abandoned song should not keep the display on forever
        let is_active = self.since_last_note < Duration::from_secs(3 * 60);
        if !is_active {
            self.keep_awake = None;
        } else if self.keep_awake.is_none() {
            self.keep_awake = Some(KeepAwake::new());
        }
    }

    fn update_input_connection(&mut self, ctx: &mut Context, delta: Duration) {
        self.since_input_check += delta;
        if self.since_input_check < Duration::from_secs(1) {
            return;
        }
        self.since_input_check = Duration::ZERO;

        match ctx.input_manager.refresh_connection() {
            Some(InputChange::Lost) => {
                // Their note offs are never going to come
                self.keyboard.release_user_notes();
                self.toast_manager.hint(locals::playing::input_lost());
            }
            Some(InputChange::Restored) => {
                self.sounds.connect(ctx);
                self.toast_manager.hint(locals::playing::input_restored());
            }
            None => {}
        }
    }

    /// Mini keyboards have an octave switch, which is easy to move by accident
    fn check_octave(&mut self, message: &MidiMessage) {
        let MidiMessage::NoteOn { key, .. } = message else {
            return;
        };
        let key = key.as_int();
        let is_outside = !self.keyboard.range().contains(key);
        // The other player has the same notes an octave or two away
        let is_duet = self
            .party
            .as_ref()
            .is_some_and(|p| p.duet_split().is_some());
        let is_shifted = !is_duet && self.player.play_along().is_octave_off(key);

        if is_outside || is_shifted {
            self.toast_manager.hint(locals::playing::check_octave());
        }
    }

    fn update_party(&mut self, ctx: &Context, delta: Duration) -> Option<NextStep> {
        let mut feedback = self.player.play_along_mut().take_feedback();
        if !self.player.is_paused() {
            self.player.band_feedback(&feedback);
        }
        let at = self.player.time_without_lead_in();
        let position = self.position();
        let Some(party) = &mut self.party else {
            return None;
        };

        if self.player.is_paused() {
            // Free to try things out
            feedback.clear();
        } else {
            let is_waiting = !self.player.play_along().are_required_keys_pressed();
            self.tracker.update(at, is_waiting, delta.as_secs_f32());
        }
        for feedback in &feedback {
            match feedback {
                Feedback::Hit(_) => self.tracker.hit(),
                Feedback::Miss(_) => self.tracker.miss(at),
            }
        }
        if !self.player.is_finished() && party.is_showing_results() {
            self.tracker.clear();
        }
        if !self.player.is_finished() {
            party.resume_after_results();
        }

        let layout = self.keyboard.layout();
        let key_info = |note: u8| {
            let id = note.checked_sub(layout.range.start())? as usize;
            let key = layout.keys.get(id)?;
            let color = self.keyboard.key_states()[id].pressed_by_file();
            Some(KeyInfo {
                x: key.x() + key.width() / 2.0,
                color: color.map_or([0.82, 0.35, 0.87], |c| [c.r, c.g, c.b]),
            })
        };
        party.feedback(feedback, key_info);

        // Keys the song waits for, and keys held together with the song
        let awaited = self.player.play_along().required_keys();
        let mut held: Vec<_> = awaited
            .filter_map(key_info)
            .map(|key| HeldKey {
                x: key.x,
                is_awaited: true,
            })
            .collect();
        for (key, state) in layout.keys.iter().zip(self.keyboard.key_states()) {
            if state.pressed_by_user().is_some() && state.pressed_by_file().is_some() {
                held.push(HeldKey {
                    x: key.x() + key.width() / 2.0,
                    is_awaited: false,
                });
            }
        }

        party.update(
            ctx,
            delta,
            self.keyboard.pos().y,
            layout.width / layout.range.white_count() as f32,
            &held,
            self.player.is_paused(),
            position,
            &mut self.nuon,
        )
    }

    /// Shows which keys belong to whom
    fn duet_divider(&mut self) {
        let Some(split) = self.party.as_ref().and_then(|p| p.duet_split()) else {
            return;
        };
        let layout = self.keyboard.layout();
        let Some(key) = layout
            .keys
            .get(split.saturating_sub(layout.range.start()) as usize)
        else {
            return;
        };
        let pos = self.keyboard.pos();
        nuon::quad()
            .pos(key.x() - 2.0, 0.0)
            .size(4.0, pos.y + layout.height)
            .color([255, 255, 255, 110])
            .build(&mut self.nuon);
    }

    fn update_chord_identifier(&mut self, enabled: bool) {
        if !enabled {
            return;
        }

        let start = self.keyboard.layout().range.start();
        let notes = self
            .keyboard
            .key_states()
            .iter()
            .enumerate()
            .filter(|(_, state)| state.pressed_by_user().is_some())
            .map(|(id, _)| id as u8 + start)
            .collect::<Vec<_>>();

        self.deduced_chord_name = super::freeplay::chords::deduce_name(&notes).unwrap_or_default();
    }

    #[profiling::function]
    fn update_midi_player(&mut self, ctx: &Context, delta: Duration) -> f32 {
        if self.practice.is_none()
            && self.top_bar.is_looper_active()
            && self.player.time() > self.top_bar.loop_end_timestamp()
        {
            self.player.set_time(self.top_bar.loop_start_timestamp());
            self.keyboard.reset_notes();
        }

        if !self.player.is_waiting() {
            let speed = self.practice.as_ref().map_or(1.0, Practice::speed);
            let delta = delta.mul_f32(ctx.config.speed_multiplier() * speed);
            let part = self.player.play_range().clone();
            let mut midi_events = self.player.update(delta);
            // Keys do not light up for notes that are not shown
            midi_events.retain(|event| {
                let is_on = matches!(event.message, MidiMessage::NoteOn { .. });
                !is_on || part.contains(&event.timestamp)
            });
            self.keyboard.file_midi_events(&ctx.config, &midi_events);
        } else {
            self.player
                .wait(delta.mul_f32(ctx.config.speed_multiplier()));
        }

        self.player.time_without_lead_in() + ctx.config.animation_offset()
    }

    #[profiling::function]
    fn resize(&mut self, ctx: &mut Context) {
        self.keyboard.resize(ctx);

        self.guidelines.set_layout(self.keyboard.layout().clone());
        self.guidelines.set_pos(*self.keyboard.pos());
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.set_pos(*self.keyboard.pos());
        }

        self.waterfall
            .resize(&ctx.config, self.keyboard.layout().clone());
    }
}

/// `at` is in seconds, parts of a bar are counted as well
fn position(measures: &[f32], at: f32) -> SongPosition {
    let next = measures.partition_point(|start| *start <= at);
    let bar = next.saturating_sub(1);
    let (Some(from), Some(to)) = (measures.get(bar), measures.get(bar + 1)) else {
        // After the last one, or the file has none
        let bar_time = match measures {
            [.., a, b] if b > a => b - a,
            _ => 2.0,
        };
        let from = measures.last().copied().unwrap_or_default();
        return SongPosition {
            bar: bar as f32 + (at - from) / bar_time,
            bar_time,
        };
    };
    let bar_time = (to - from).max(0.001);
    SongPosition {
        bar: bar as f32 + (at - from).max(0.0) / bar_time,
        bar_time,
    }
}

/// There is no demo without greetings
fn scroller_text(ctx: &Context, song: &Song) -> String {
    let (title, author, _) = library::split_name(&song.file.name);
    let names = |id: &dyn Fn(usize) -> bool| {
        ctx.config
            .players()
            .iter()
            .enumerate()
            .filter(|(i, player)| id(*i) && !player.name.is_empty())
            .map(|(_, player)| player.name.clone())
            .collect::<Vec<_>>()
    };
    let current = ctx.config.current_player();
    let player = names(&|i| i == current).join("");
    locals::party::scroller(&title, &author, &player, &names(&|i| i != current))
}

/// 0..=1
fn band_volume(ctx: &Context) -> f32 {
    [0.0, 0.4, 0.7, 1.0][ctx.config.band_volume() as usize]
}

impl Scene for PlayingScene {
    #[profiling::function]
    fn update(&mut self, ctx: &mut Context, delta: Duration) {
        self.quad_renderer_bg.clear();
        self.quad_renderer_fg.clear();

        self.update_keep_awake(delta);
        self.update_input_connection(ctx, delta);
        self.sounds.update(delta);
        self.rewind_controller.update(&mut self.player, ctx, delta);

        self.update_practice(ctx);
        let time = self.update_midi_player(ctx, delta);
        self.waterfall.update(time);
        self.guidelines.update(
            &mut self.quad_renderer_bg,
            ctx.config.animation_speed(),
            ctx.window_state.scale_factor as f32,
            time,
            ctx.window_state.logical_size,
        );
        self.keyboard
            .update(&mut self.quad_renderer_fg, &mut self.text_renderer);
        self.update_chord_identifier(ctx.config.chord_identifier());
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.update(
                ctx.window_state.physical_size,
                ctx.window_state.scale_factor as f32,
                self.keyboard.renderer(),
                ctx.config.animation_speed(),
                time,
            );
        }

        self.update_glow(delta);

        self.duet_divider();
        TopBar::update(self, ctx);
        let next_step = self.update_party(ctx, delta);
        self.toast_manager
            .update(&mut self.nuon, ctx.window_state.logical_size.width);

        if ctx.config.chord_identifier() {
            nuon::label()
                .text(&self.deduced_chord_name)
                .font_size(25.0)
                .y(self.keyboard.pos().y - 35.0)
                .height(25.0)
                .width(ctx.window_state.logical_size.width)
                .build(&mut self.nuon);
        }

        super::render_nuon(&mut self.nuon, &mut self.nuon_renderer, ctx);

        self.quad_renderer_bg.prepare();
        self.quad_renderer_fg.prepare();

        if let Some(glow) = &mut self.glow {
            glow.prepare();
        }

        #[cfg(debug_assertions)]
        self.text_renderer.queue_fps(
            ctx.fps_ticker.avg(),
            self.top_bar
                .topbar_expand_animation
                .animate_bool(5.0, 80.0, ctx.frame_timestamp),
        );
        self.text_renderer.update(
            ctx.window_state.physical_size,
            ctx.window_state.scale_factor as f32,
        );

        let mut leave = false;
        match next_step {
            Some(NextStep::Again) => self.start_over(ctx),
            Some(NextStep::Practice) => self.start_practice(ctx),
            Some(NextStep::Menu) => leave = true,
            None => {
                if self.practice.is_none() && self.player.is_finished() && !self.player.is_paused()
                {
                    let is_showing = |party: &Option<Party>| {
                        party.as_ref().is_some_and(|p| p.is_showing_results())
                    };
                    let was_showing = is_showing(&self.party);
                    leave = self.party.as_mut().is_none_or(Party::finish);
                    if !was_showing && is_showing(&self.party) {
                        self.save_result(ctx);
                    }
                }
            }
        }
        if leave {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(self.original_song.clone())))
                .ok();
        }
    }

    #[profiling::function]
    fn render<'pass>(&'pass mut self, rpass: &mut wgpu_jumpstart::RenderPass<'pass>) {
        if let Some(party) = &self.party {
            party.render_background(rpass);
        }
        self.quad_renderer_bg.render(rpass);
        self.waterfall.render(rpass);
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.render(rpass);
        }
        self.quad_renderer_fg.render(rpass);
        if let Some(glow) = &self.glow {
            glow.render(rpass);
        }
        if let Some(party) = &self.party {
            party.render_foreground(rpass);
        }
        self.text_renderer.render(rpass);

        self.nuon_renderer.render(rpass);
    }

    fn window_event(&mut self, ctx: &mut Context, event: &WindowEvent) {
        self.rewind_controller
            .handle_window_event(ctx, event, &mut self.player);

        if self.rewind_controller.is_rewinding() {
            self.keyboard.reset_notes();
        }

        if event.back_mouse_pressed() || event.key_released(Key::Named(NamedKey::Escape)) {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(self.original_song.clone())))
                .ok();
        }

        if event.key_released(Key::Named(NamedKey::Space)) {
            self.player.pause_resume();
        }

        handle_settings_input(ctx, &mut self.toast_manager, &mut self.waterfall, event);
        super::handle_pc_keyboard_to_midi_event(ctx, event);
        super::handle_mouse_to_midi_event(
            &mut self.keyboard,
            &mut self.mouse_to_midi_state,
            ctx,
            event,
        );

        if event.window_resized() || event.scale_factor_changed() {
            self.resize(ctx)
        }

        super::handle_nuon_window_event(&mut self.nuon, event, ctx);
    }

    fn midi_event(&mut self, ctx: &mut Context, channel: u8, message: &MidiMessage) {
        self.since_last_note = Duration::ZERO;
        self.check_octave(message);
        let echo = !ctx.input_manager.plays_by_itself();
        self.player.user_midi_event(channel, message, echo);
        self.keyboard.user_midi_event(message);
    }
}

fn handle_settings_input(
    ctx: &mut Context,
    toast_manager: &mut ToastManager,
    waterfall: &mut WaterfallRenderer,
    event: &WindowEvent,
) {
    if event.key_released(Key::Named(NamedKey::ArrowUp))
        || event.key_released(Key::Named(NamedKey::ArrowDown))
    {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            0.5
        } else {
            0.1
        };

        if event.key_released(Key::Named(NamedKey::ArrowUp)) {
            ctx.config
                .set_speed_multiplier(ctx.config.speed_multiplier() + amount);
        } else {
            ctx.config
                .set_speed_multiplier(ctx.config.speed_multiplier() - amount);
        }

        toast_manager.speed_toast(ctx.config.speed_multiplier());
        return;
    }

    if event.key_released(Key::Named(NamedKey::PageUp))
        || event.key_released(Key::Named(NamedKey::PageDown))
    {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            500.0
        } else {
            100.0
        };

        if event.key_released(Key::Named(NamedKey::PageUp)) {
            ctx.config
                .set_animation_speed(ctx.config.animation_speed() + amount);
        } else {
            ctx.config
                .set_animation_speed(ctx.config.animation_speed() - amount);
        }

        waterfall
            .pipeline()
            .set_speed(&ctx.gpu.queue, ctx.config.animation_speed());
        toast_manager.animation_speed_toast(ctx.config.animation_speed());
        return;
    }

    if let Some(ch @ ("_" | "-" | "+" | "=")) = event.character_released() {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            0.1
        } else {
            0.01
        };

        if matches!(ch, "-" | "_") {
            ctx.config
                .set_animation_offset(ctx.config.animation_offset() - amount);
        } else {
            ctx.config
                .set_animation_offset(ctx.config.animation_offset() + amount);
        }

        toast_manager.offset_toast(ctx.config.animation_offset());
    }
}
