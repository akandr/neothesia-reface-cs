use std::time::Duration;

use super::PlayingScene;
use crate::{
    context::Context,
    icons, locals,
    reface_cs::{self, RefaceCs, Sound},
};

/// Config value for the sound set on the panel
const OWN_SOUND: &str = "own";

/// Sound of the synthesizer that the song is played on, if we know how to change it
pub struct SongSounds {
    reface: Option<RefaceCs>,
    song: String,
    suggested: &'static Sound,
}

impl SongSounds {
    pub fn new(ctx: &Context, file: &midi_file::MidiFile) -> Self {
        let mut this = Self {
            reface: None,
            song: file.name.clone(),
            suggested: reface_cs::sound_for_song(file),
        };
        this.connect(ctx);
        this
    }

    /// For playing without any song, `None` if we do not know how to play on the synthesizer
    pub fn reface(ctx: &Context, sound: &str) -> Option<RefaceCs> {
        let mut reface = ctx
            .input_manager
            .connected_port()
            .and_then(RefaceCs::connect)?;
        reface.select(reface_cs::sound(sound));
        Some(reface)
    }

    /// Has to be called again after the synthesizer was unplugged
    pub fn connect(&mut self, ctx: &Context) {
        let old = self.reface.take();
        self.reface = ctx
            .input_manager
            .connected_port()
            .and_then(RefaceCs::connect);
        if let Some(reface) = &mut self.reface {
            reface.continue_from(old.as_ref());
            reface.select(match ctx.config.song_sound(&self.song) {
                Some(OWN_SOUND) => None,
                Some(id) => Some(reface_cs::sound(id).unwrap_or(self.suggested)),
                None => Some(self.suggested),
            });
        }
    }

    pub fn update(&mut self, delta: Duration) {
        if let Some(reface) = &mut self.reface {
            reface.update(delta);
        }
    }

    /// Name of the current sound, `None` if there is nothing to change
    pub fn name(&self) -> Option<String> {
        let selected = self.reface.as_ref()?.selected();
        Some(selected.map_or_else(locals::playing::own_sound, |s| s.name.clone()))
    }

    fn step(&mut self, ctx: &mut Context, step: isize) {
        let Some(reface) = &mut self.reface else {
            return;
        };

        let sounds = reface_cs::sounds();
        // 0 is the panel
        let current = reface
            .selected()
            .and_then(|selected| sounds.iter().position(|s| s.id == selected.id))
            .map_or(0, |id| id + 1);
        let next = (current as isize + step).rem_euclid(sounds.len() as isize + 1) as usize;
        let sound = next.checked_sub(1).map(|id| &sounds[id]);
        reface.select(sound);

        let id = sound.map_or(OWN_SOUND, |s| s.id.as_str());
        ctx.config
            .set_song_sound(&self.song, (id != self.suggested.id).then_some(id));
    }

    pub fn ui(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let Some(name) = this.sounds.name() else {
            return;
        };

        let button = || {
            nuon::button()
                .size(24.0, 20.0)
                .color([67, 67, 67])
                .hover_color([87, 87, 87])
                .preseed_color([97, 97, 97])
        };
        let label_w = 170.0;

        nuon::translate().pos(36.0, 5.0).build(ui, |ui| {
            if button()
                .icon(icons::caret_left_icon())
                .border_radius([10.0, 0.0, 0.0, 10.0])
                .build(ui)
            {
                this.sounds.step(ctx, -1);
            }
            nuon::quad()
                .x(24.0)
                .size(label_w, 20.0)
                .color([67, 67, 67])
                .build(ui);
            nuon::label()
                .text(name)
                .x(24.0)
                .size(label_w, 20.0)
                .bold(true)
                .build(ui);
            if button()
                .x(24.0 + label_w)
                .icon(icons::caret_right_icon())
                .border_radius([0.0, 10.0, 10.0, 0.0])
                .build(ui)
            {
                this.sounds.step(ctx, 1);
            }
        });
    }
}
