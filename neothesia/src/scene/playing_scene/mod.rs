use midi_file::midly::MidiMessage;
use neothesia_core::render::{
    GlowRenderer, GuidelineRenderer, HeldKey, NoteLabels, QuadRenderer, TextRenderer,
};
use std::time::Duration;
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
    render::WaterfallRenderer,
    scene::MouseToMidiEventState,
    song::{PlayerConfig, Song, duet_split},
    utils::window::WinitEvent,
};

mod keyboard;
pub use keyboard::Keyboard;

pub(crate) mod midi_player;
use midi_player::MidiPlayer;

mod rewind_controller;
use rewind_controller::RewindController;

pub(crate) mod sounds;
use sounds::SongSounds;

pub(crate) mod toast_manager;
use toast_manager::ToastManager;

mod animation;
pub(crate) mod party;
use party::{KeyInfo, Party};

mod top_bar;

pub struct PlayingScene {
    keyboard: Keyboard,
    waterfall: WaterfallRenderer,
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
        let song = duet.unwrap_or_else(|| original_song.clone());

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

        let notes_to_play = song
            .config
            .tracks
            .iter()
            .filter(|t| t.player == PlayerConfig::Human)
            .map(|t| song.file.tracks[t.track_id].notes.len())
            .sum::<usize>();
        let party = ctx.config.party_stage().then(|| {
            let mut party = Party::new(ctx, notes_to_play > 0);
            if ctx.mode.boss && notes_to_play > 0 {
                party = party.with_boss(notes_to_play);
            }
            if let Some(split) = split {
                party = party.with_duet(split);
            }
            party
        });

        let sounds = SongSounds::new(ctx, &song.file);
        let mut toast_manager = ToastManager::default();
        if split.is_some() {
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

        Self {
            keyboard,
            guidelines,
            note_labels,
            text_renderer,
            nuon_renderer: NuonRenderer::new(ctx),

            waterfall,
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
        }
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
        let mut required = self.player.play_along().required_keys().peekable();
        let is_shifted = !is_duet
            && required.peek().is_some()
            && required.all(|required| required != key && required % 12 == key % 12);

        if is_outside || is_shifted {
            self.toast_manager.hint(locals::playing::check_octave());
        }
    }

    fn update_party(&mut self, ctx: &Context, delta: Duration) {
        let mut feedback = self.player.play_along_mut().take_feedback();
        if !self.player.is_paused() {
            self.player.band_feedback(&feedback);
        }
        let Some(party) = &mut self.party else {
            return;
        };

        if self.player.is_paused() {
            // Free to try things out
            feedback.clear();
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
            &mut self.nuon,
        );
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
        if self.top_bar.is_looper_active() && self.player.time() > self.top_bar.loop_end_timestamp()
        {
            self.player.set_time(self.top_bar.loop_start_timestamp());
            self.keyboard.reset_notes();
        }

        if self.player.play_along().are_required_keys_pressed() {
            let delta = delta.mul_f32(ctx.config.speed_multiplier());
            let midi_events = self.player.update(delta);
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
        self.update_party(ctx, delta);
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

        if self.player.is_finished()
            && !self.player.is_paused()
            && self.party.as_mut().is_none_or(Party::finish)
        {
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
