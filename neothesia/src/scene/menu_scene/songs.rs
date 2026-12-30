//! Shelf with all the songs, a click is enough to play

use std::path::PathBuf;

use neothesia_core::config::SongRecord;

use crate::{
    context::Context,
    icons,
    library::{self, Entry},
    locals,
    scene::menu_scene::{MsgFn, on_async},
    song::Song,
    utils::BoxFuture,
};

use super::{
    neo_btn_icon,
    state::{self, UiState},
};

/// One for each group
const COLORS: [[u8; 3]; 8] = [
    [255, 146, 81],
    [93, 188, 255],
    [255, 93, 143],
    [120, 220, 110],
    [190, 130, 255],
    [255, 205, 50],
    [70, 220, 210],
    [240, 120, 220],
];
const TILE_H: f32 = 104.0;
const GAP: f32 = 12.0;
/// What the buttons of the shelf reach, the arrow keys go further
const TEMPO: std::ops::RangeInclusive<f32> = 0.3..=1.5;
const TEMPO_W: f32 = 190.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileAction {
    Play,
    Practice,
}

pub fn choose_folder(data: &mut UiState, ctx: &Context) -> BoxFuture<MsgFn> {
    data.is_loading = true;
    let old = ctx.config.library().cloned();
    let dialog = async move {
        let mut dialog = rfd::AsyncFileDialog::new();
        if let Some(old) = old {
            dialog = dialog.set_directory(old);
        }
        let folder = dialog.pick_folder().await;
        folder.map(|folder| folder.path().to_path_buf())
    };
    on_async(dialog, |folder: Option<PathBuf>, data, ctx| {
        if let Some(folder) = folder {
            ctx.config.set_library(Some(folder));
            ctx.config.save();
            refresh(ctx);
        }
        data.is_loading = false;
    })
}

/// Slower for learning, it stays until changed back
fn tempo(ctx: &mut Context, ui: &mut nuon::Ui) {
    let (side, h) = (38.0, 30.0);
    let now = ctx.config.speed_multiplier();
    let button = |x: f32, radius: [f32; 4], icon: &'static str| {
        nuon::button()
            .x(x)
            .size(side, h)
            .color([17, 17, 17, 150])
            .hover_color([60, 60, 70])
            .preseed_color([80, 80, 90])
            .border_radius(radius)
            .icon(icon)
    };

    let mut step = 0.0;
    if button(0.0, [8.0, 0.0, 0.0, 8.0], icons::minus_icon()).build(ui) {
        step = -0.1;
    }
    if button(TEMPO_W - side, [0.0, 8.0, 8.0, 0.0], icons::plus_icon()).build(ui) {
        step = 0.1;
    }
    if step != 0.0 {
        let tempo = (now + step).clamp(*TEMPO.start(), *TEMPO.end());
        ctx.config.set_speed_multiplier(tempo);
        ctx.config.save();
    }

    nuon::quad()
        .x(side)
        .size(TEMPO_W - side * 2.0, h)
        .color([17, 17, 17, 150])
        .build(ui);
    let is_changed = (now - 1.0).abs() > 0.01;
    nuon::label()
        .text(locals::menu::tempo((now * 100.0).round() as u32))
        .font_size(14.0)
        .bold(is_changed)
        .x(side)
        .size(TEMPO_W - side * 2.0, h)
        .color(if is_changed {
            [255, 170, 60]
        } else {
            [255, 255, 255]
        })
        .build(ui);
}

fn refresh(ctx: &mut Context) {
    let folder = ctx.config.library();
    ctx.shelf.groups = folder.map(|dir| library::scan(dir)).unwrap_or_default();
    ctx.shelf.group = ctx
        .shelf
        .group
        .min(ctx.shelf.groups.len().saturating_sub(1));
}

pub fn open(data: &mut UiState, ctx: &mut Context) {
    refresh(ctx);
    ctx.shelf.is_open = true;
    data.go_to(super::Page::Songs);
}

impl super::MenuScene {
    pub fn songs_page_ui(&mut self, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let margin = 16.0;

        nuon::translate().pos(margin, 12.0).build(ui, |ui| {
            if neo_btn_icon(ui, 60.0, 50.0, icons::left_arrow_icon()) {
                self.leave_songs(ctx);
            }
        });
        nuon::label()
            .text(locals::menu::songs())
            .font_size(30.0)
            .bold(true)
            .pos(margin + 76.0, 12.0)
            .size(200.0, 50.0)
            .text_justify(nuon::TextAlign::Start)
            .build(ui);
        nuon::translate()
            .pos(win_w - super::players::BADGE_W - margin, 8.0)
            .build(ui, |ui| self.player_badge(ctx, ui));

        if ctx.shelf.groups.is_empty() {
            nuon::translate()
                .pos((win_w - 460.0) / 2.0, win_h * 0.4)
                .build(ui, |ui| {
                    if super::neo_btn()
                        .size(460.0, 60.0)
                        .label(locals::menu::choose_folder())
                        .build(ui)
                    {
                        self.futures.push(choose_folder(&mut self.state, ctx));
                    }
                });
            return;
        }

        let top = 76.0 + group_tabs(ctx, ui, win_w, margin) + 10.0;
        let shelf = std::mem::take(&mut ctx.shelf.groups);
        let id = ctx.shelf.group.min(shelf.len() - 1);
        let action = self.tiles(ctx, ui, &shelf[id].songs, COLORS[id % COLORS.len()], top);
        if let Some((song, action)) = action {
            self.open_song(ctx, &shelf[id].songs[song], action);
        }
        ctx.shelf.groups = shelf;

        // Less important ones at the bottom
        nuon::translate().pos(margin, win_h - 40.0).build(ui, |ui| {
            let button = |text: String, x: f32| {
                let layout = nuon::TextLayout::new(text)
                    .size(14.0)
                    .text_justify(nuon::TextAlign::Center)
                    .text_align(nuon::TextAlign::Center);
                nuon::button()
                    .x(x)
                    .size(190.0, 30.0)
                    .color([17, 17, 17, 150])
                    .hover_color([60, 60, 70])
                    .preseed_color([80, 80, 90])
                    .border_radius([8.0; 4])
                    .label_layout(layout)
            };
            if button(locals::menu::select_file(), 0.0).build(ui) {
                let file = super::open_midi_file_picker(&mut self.state, ctx);
                self.futures.push(file);
                self.leave_songs(ctx);
            }
            if button(locals::menu::choose_folder(), 200.0)
                .width(230.0)
                .build(ui)
            {
                self.futures.push(choose_folder(&mut self.state, ctx));
            }
        });
        nuon::translate()
            .pos(win_w - margin - TEMPO_W, win_h - 40.0)
            .build(ui, |ui| tempo(ctx, ui));
    }

    pub fn leave_songs(&mut self, ctx: &mut Context) {
        ctx.shelf.is_open = false;
        self.state.go_back();
    }

    fn open_song(&mut self, ctx: &mut Context, song: &Entry, action: TileAction) {
        match midi_file::MidiFile::new(&song.path) {
            Ok(file) => {
                ctx.config.set_last_opened_song(Some(song.path.clone()));
                ctx.mode.practice = action == TileAction::Practice;
                self.state.song = Some(Song::new_play_along(file));
                state::play(&self.state, ctx);
            }
            Err(err) => log::error!("{:?}: {err}", song.path),
        }
    }

    fn tiles(
        &self,
        ctx: &Context,
        ui: &mut nuon::Ui,
        songs: &[Entry],
        color: [u8; 3],
        top: f32,
    ) -> Option<(usize, TileAction)> {
        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let margin = 16.0;
        let inner_w = win_w - margin * 2.0;
        let columns = ((inner_w / 300.0) as usize).max(1);
        let tile_w = (inner_w - GAP * (columns - 1) as f32) / columns as f32;
        let visible_h = (win_h - top - 48.0).max(0.0);
        let records = &ctx.config.player().songs;

        let mut action = None;
        nuon::translate().y(top).build(ui, |ui| {
            // Every group remembers its own position
            nuon::scroll(nuon::Id::hash(("songs", ctx.shelf.group)))
                .scissor_size(win_w, visible_h)
                .build(ui, |ui| {
                    for (row, songs) in songs.chunks(columns).enumerate() {
                        for (column, song) in songs.iter().enumerate() {
                            let x = margin + column as f32 * (tile_w + GAP);
                            let record = records.get(&song.file_name);
                            nuon::translate().x(x).build(ui, |ui| {
                                if let Some(tile) = tile(ui, song, record, tile_w, color) {
                                    action = Some((row * columns + column, tile));
                                }
                            });
                        }
                        nuon::translate().y(TILE_H + GAP).add_to_current(ui);
                    }
                });
        });
        action
    }
}

/// Returns the height
fn group_tabs(ctx: &mut Context, ui: &mut nuon::Ui, win_w: f32, margin: f32) -> f32 {
    let (h, gap) = (38.0, 8.0);
    let (mut x, mut y) = (margin, 76.0);
    let mut selected = ctx.shelf.group;
    for (i, group) in ctx.shelf.groups.iter().enumerate() {
        let w = 34.0 + group.name.chars().count() as f32 * 10.0;
        if x + w > win_w - margin && x > margin {
            x = margin;
            y += h + gap;
        }
        let event = nuon::click_area(nuon::Id::hash(("group", i)))
            .pos(x, y)
            .size(w, h)
            .build(ui);
        if event.is_clicked() {
            selected = i;
        }
        let color = COLORS[i % COLORS.len()];
        let is_selected = ctx.shelf.group == i;
        let (background, text) = match is_selected {
            true => ([color[0], color[1], color[2], 255], [20, 14, 40]),
            false if event.is_hovered() => ([60, 60, 80, 220], color),
            false => ([17, 17, 17, 160], color),
        };
        nuon::quad()
            .pos(x, y)
            .size(w, h)
            .color(background)
            .border_radius([h / 2.0; 4])
            .build(ui);
        nuon::label()
            .text(&group.name)
            .font_size(18.0)
            .bold(true)
            .color(text)
            .pos(x, y)
            .size(w, h)
            .build(ui);
        x += w + gap;
    }
    ctx.shelf.group = selected;
    y + h - 76.0
}

fn tile(
    ui: &mut nuon::Ui,
    song: &Entry,
    record: Option<&SongRecord>,
    w: f32,
    color: [u8; 3],
) -> Option<TileAction> {
    let id = |part: &str| nuon::Id::hash((&song.path, part));
    // Next to the dots of difficulty
    let (practice_w, practice_h) = ((w - 204.0).min(116.0), 28.0);
    let practice_pos = (w - practice_w - 12.0, TILE_H - practice_h - 12.0);

    // The one on top has to be the first to ask
    let has_trouble = record.is_some_and(|record| !record.trouble.is_empty());
    let practice = has_trouble.then(|| {
        nuon::click_area(id("practice"))
            .pos(practice_pos.0, practice_pos.1)
            .size(practice_w, practice_h)
            .build(ui)
    });
    let event = nuon::click_area(id("tile")).size(w, TILE_H).build(ui);

    let is_lit = event.is_hovered() || event.is_pressed();
    nuon::quad()
        .size(w, TILE_H)
        .color(if is_lit {
            [44, 38, 74, 235]
        } else {
            [22, 18, 40, 215]
        })
        .border_radius([12.0; 4])
        .border_color(color)
        .border_width(if is_lit { 3.0 } else { 0.0 })
        .build(ui);
    nuon::quad()
        .size(7.0, TILE_H)
        .color(color)
        .border_radius([12.0, 0.0, 0.0, 12.0])
        .build(ui);

    let easy_w = if song.is_easy { 58.0 } else { 0.0 };
    let label = |text: &str, y: f32, h: f32, size: f32| {
        nuon::label()
            .text(text)
            .font_size(size)
            .pos(20.0, y)
            .size(w - 32.0, h)
            .text_justify(nuon::TextAlign::Start)
    };
    // Long titles get smaller letters
    let length = song.title.chars().count() as f32;
    let size = ((w - 34.0 - easy_w) / length * 1.75).clamp(13.0, 20.0);
    label(&song.title, 10.0, 26.0, size.floor())
        .bold(true)
        .build(ui);
    label(&song.subtitle, 36.0, 20.0, 14.0)
        .color([170, 165, 200])
        .build(ui);
    if song.is_easy {
        nuon::quad()
            .pos(w - easy_w - 10.0, 12.0)
            .size(easy_w, 22.0)
            .color([60, 150, 80])
            .border_radius([11.0; 4])
            .build(ui);
        nuon::label()
            .text(locals::menu::easy())
            .font_size(13.0)
            .bold(true)
            .pos(w - easy_w - 10.0, 12.0)
            .size(easy_w, 22.0)
            .build(ui);
    }

    let stars = record.map_or(0, |record| record.stars);
    for i in 0..3 {
        nuon::label()
            .icon(icons::star_icon())
            .font_size(24.0)
            .pos(18.0 + 28.0 * i as f32, 64.0)
            .size(26.0, 28.0)
            .color(if i < stars {
                [255, 205, 50]
            } else {
                [66, 58, 100]
            })
            .build(ui);
    }
    // How hard it is
    for i in 0..5 {
        let (size, x) = (8.0, 118.0 + 13.0 * i as f32);
        nuon::quad()
            .pos(x, 74.0)
            .size(size, size)
            .color(if i < song.level { color } else { [66, 58, 100] })
            .border_radius([size / 2.0; 4])
            .build(ui);
    }

    if let Some(practice) = &practice {
        let is_lit = practice.is_hovered() || practice.is_pressed();
        nuon::quad()
            .pos(practice_pos.0, practice_pos.1)
            .size(practice_w, practice_h)
            .color(if is_lit {
                [255, 140, 60]
            } else {
                [226, 104, 34]
            })
            .border_radius([practice_h / 2.0; 4])
            .build(ui);
        nuon::label()
            .text(locals::menu::practice())
            .font_size(if practice_w < 104.0 { 11.0 } else { 13.0 })
            .bold(true)
            .pos(practice_pos.0, practice_pos.1)
            .size(practice_w, practice_h)
            .build(ui);
    } else if let Some(record) = record {
        nuon::label()
            .text(locals::party::points(record.points))
            .font_size(14.0)
            .color([170, 165, 200])
            .pos(w - 122.0, 64.0)
            .size(110.0, 28.0)
            .text_justify(nuon::TextAlign::End)
            .build(ui);
    }

    if practice.is_some_and(|practice| practice.is_clicked()) {
        Some(TileAction::Practice)
    } else {
        event.is_clicked().then_some(TileAction::Play)
    }
}
