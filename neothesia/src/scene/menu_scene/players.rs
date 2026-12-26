//! Who is playing, what they look like, and what they have already earned

use bytes::Bytes;
use neothesia_core::{
    config::Player,
    render::{Image, ImageIdentifier},
};
use winit::{
    event::{ElementState, WindowEvent},
    keyboard::{Key, NamedKey},
};

use crate::{
    context::Context,
    crew::{self, CHARACTERS, HATS},
    icons, locals,
};

use super::{Page, neo_btn_icon};

pub const BADGE_W: f32 = 230.0;
const BADGE_H: f32 = 58.0;
const MAX_PLAYERS: usize = 6;
const MAX_NAME: usize = 12;

const TEXT: [u8; 3] = [255, 255, 255];
const DIM: [u8; 3] = [170, 165, 200];
const GOLD: [u8; 3] = [255, 205, 50];

/// Name that is being typed
pub struct Typing {
    name: String,
    is_new: bool,
}

#[derive(Debug, PartialEq)]
enum Typed {
    More,
    Done(String),
    Canceled,
}

impl Typing {
    fn press(&mut self, key: Key<&str>, text: &str) -> Typed {
        match key {
            Key::Named(NamedKey::Escape) => return Typed::Canceled,
            Key::Named(NamedKey::Backspace) => {
                self.name.pop();
            }
            Key::Named(NamedKey::Enter) => {
                let name = self.name.trim();
                if !name.is_empty() {
                    return Typed::Done(name.to_owned());
                }
            }
            _ => {
                let left = MAX_NAME.saturating_sub(self.name.chars().count());
                let letters = text.chars().filter(|c| !c.is_control());
                self.name.extend(letters.take(left));
            }
        }
        Typed::More
    }
}

pub fn display_name(player: &Player, id: usize) -> String {
    if player.name.is_empty() {
        locals::menu::player(id)
    } else {
        player.name.clone()
    }
}

fn panel(ui: &mut nuon::Ui, w: f32, h: f32, is_selected: bool, is_lit: bool) {
    nuon::quad()
        .size(w, h)
        .color(match (is_selected, is_lit) {
            (true, _) => [66, 48, 130, 235],
            (false, true) => [44, 38, 74, 235],
            (false, false) => [22, 18, 40, 215],
        })
        .border_radius([14.0; 4])
        .border_color(GOLD)
        .border_width(if is_selected { 3.0 } else { 0.0 })
        .build(ui);
}

fn star_count(ui: &mut nuon::Ui, x: f32, y: f32, stars: u32, color: [u8; 3]) {
    nuon::label()
        .icon(icons::star_icon())
        .font_size(18.0)
        .color(color)
        .pos(x, y)
        .size(22.0, 22.0)
        .build(ui);
    nuon::label()
        .text(stars.to_string())
        .font_size(17.0)
        .bold(true)
        .color(color)
        .pos(x + 24.0, y)
        .size(50.0, 22.0)
        .text_justify(nuon::TextAlign::Start)
        .build(ui);
}

impl super::MenuScene {
    /// Pictures can not be drawn twice in a frame, so that every place needs its own
    fn picture(&mut self, ctx: &Context, place: String, image: &'static [u8]) -> ImageIdentifier {
        let renderer = &mut self.nuon_renderer;
        *self
            .pictures
            .entry((place, image.as_ptr() as usize))
            .or_insert_with(|| {
                renderer.add_image(Image::new(
                    &ctx.gpu.device,
                    &ctx.gpu.queue,
                    Bytes::from_static(image),
                ))
            })
    }

    fn figure(&mut self, ctx: &Context, ui: &mut nuon::Ui, player: &Player, place: &str, s: f32) {
        let character = crew::character(&player.character);
        let hat = crew::hat(&player.hat);
        let body = character.image(true, hat.is_some());
        let body = self.picture(ctx, format!("{place} body"), body);
        nuon::image(body).size(s, s).build(ui);
        if let Some(hat) = hat {
            let [x, y, w, h] = character.hat_rect([0.0, 0.0, s, s]);
            let hat = self.picture(ctx, format!("{place} hat"), hat.image);
            nuon::image(hat).pos(x, y).size(w, h).build(ui);
        }
    }

    /// The current player, click to change
    pub fn player_badge(&mut self, ctx: &mut Context, ui: &mut nuon::Ui) {
        let event = nuon::click_area("player_badge")
            .size(BADGE_W, BADGE_H)
            .build(ui);
        panel(ui, BADGE_W, BADGE_H, false, event.is_hovered());

        let player = ctx.config.player().clone();
        nuon::translate()
            .pos(8.0, 3.0)
            .build(ui, |ui| self.figure(ctx, ui, &player, "badge", 52.0));
        nuon::label()
            .text(display_name(&player, ctx.config.current_player()))
            .font_size(19.0)
            .bold(true)
            .pos(70.0, 6.0)
            .size(BADGE_W - 76.0, 24.0)
            .text_justify(nuon::TextAlign::Start)
            .build(ui);
        star_count(ui, 68.0, 31.0, player.stars(), GOLD);

        if event.is_clicked() {
            self.state.go_to(Page::Players);
        }
    }

    pub fn players_page_ui(&mut self, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;

        nuon::translate().pos(16.0, 12.0).build(ui, |ui| {
            if neo_btn_icon(ui, 60.0, 50.0, icons::left_arrow_icon()) {
                self.leave_players(ctx);
            }
        });
        let title = match self.typing {
            Some(_) => locals::menu::type_name(),
            None if self.removing => {
                let id = ctx.config.current_player();
                locals::menu::remove_question(&display_name(ctx.config.player(), id))
            }
            None => locals::menu::who_plays(),
        };
        nuon::label()
            .text(title)
            .font_size(30.0)
            .bold(true)
            .pos(0.0, 12.0)
            .size(win_w, 50.0)
            .build(ui);

        let players = ctx.config.players().to_vec();
        let can_add = players.len() < MAX_PLAYERS;
        let count = (players.len() + usize::from(can_add)) as f32;
        let gap = 12.0;
        let w = ((win_w - 32.0 + gap) / count - gap).min(180.0);
        let figure = (w - 20.0).min(win_h * 0.22);
        let h = figure + 78.0;
        let left = (win_w - (w + gap) * count + gap) / 2.0;
        let top = 92.0;

        for (i, player) in players.iter().enumerate() {
            let is_current = i == ctx.config.current_player();
            nuon::translate()
                .pos(left + (w + gap) * i as f32, top)
                .build(ui, |ui| {
                    let event = nuon::click_area(nuon::Id::hash(("player", i)))
                        .size(w, h)
                        .build(ui);
                    panel(ui, w, h, is_current, event.is_hovered());
                    nuon::translate()
                        .pos((w - figure) / 2.0, 8.0)
                        .build(ui, |ui| {
                            self.figure(ctx, ui, player, &format!("player {i}"), figure)
                        });

                    let name = match &self.typing {
                        Some(typing) if is_current && !typing.is_new => format!("{}_", typing.name),
                        _ => display_name(player, i),
                    };
                    nuon::label()
                        .text(name)
                        .font_size(21.0)
                        .bold(true)
                        .pos(0.0, figure + 12.0)
                        .size(w, 28.0)
                        .build(ui);
                    star_count(ui, w / 2.0 - 26.0, figure + 44.0, player.stars(), GOLD);

                    if event.is_clicked() {
                        self.typing = None;
                        self.removing = false;
                        ctx.config.set_current_player(i);
                    }
                });
        }

        if can_add {
            nuon::translate()
                .pos(left + (w + gap) * players.len() as f32, top)
                .build(ui, |ui| {
                    let event = nuon::click_area("new_player").size(w, h).build(ui);
                    let typing = self.typing.as_ref().filter(|typing| typing.is_new);
                    panel(ui, w, h, typing.is_some(), event.is_hovered());
                    nuon::label()
                        .text("+")
                        .font_size(64.0)
                        .color(DIM)
                        .pos(0.0, 8.0)
                        .size(w, figure)
                        .build(ui);
                    let (text, color) = match typing {
                        Some(typing) => (format!("{}_", typing.name), TEXT),
                        None => (locals::menu::new_player(), DIM),
                    };
                    nuon::label()
                        .text(text)
                        .font_size(19.0)
                        .bold(true)
                        .color(color)
                        .pos(0.0, figure + 12.0)
                        .size(w, 28.0)
                        .build(ui);
                    if event.is_clicked() {
                        self.removing = false;
                        self.typing = Some(Typing {
                            name: String::new(),
                            is_new: true,
                        });
                    }
                });
        }

        self.wardrobe(ctx, ui, top + h + 16.0);
    }

    /// Characters in the first row, hats in the second one
    fn wardrobe(&mut self, ctx: &mut Context, ui: &mut nuon::Ui, top: f32) {
        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let player = ctx.config.player().clone();
        let stars = player.stars();

        nuon::label()
            .text(locals::menu::character_and_hat())
            .font_size(20.0)
            .color(DIM)
            .pos(0.0, top)
            .size(win_w, 28.0)
            .build(ui);
        let button = |ui: &mut nuon::Ui, x: f32, text: String, is_red: bool| {
            let mut clicked = false;
            let layout = nuon::TextLayout::new(text)
                .size(14.0)
                .text_justify(nuon::TextAlign::Center)
                .text_align(nuon::TextAlign::Center);
            let [color, hover, pressed] = if is_red {
                [[170, 40, 50, 255], [200, 55, 65, 255], [220, 70, 80, 255]]
            } else {
                [[17, 17, 17, 160], [60, 60, 80, 255], [80, 80, 100, 255]]
            };
            nuon::translate().pos(win_w / 2.0 + x, top).build(ui, |ui| {
                clicked = nuon::button()
                    .size(104.0, 28.0)
                    .color(color)
                    .hover_color(hover)
                    .preseed_color(pressed)
                    .border_radius([14.0; 4])
                    .label_layout(layout)
                    .build(ui);
            });
            clicked
        };

        if button(ui, 100.0, locals::menu::rename(), false) {
            self.removing = false;
            self.typing = Some(Typing {
                name: player.name.clone(),
                is_new: false,
            });
        }
        // Somebody has to play
        if ctx.config.players().len() > 1 {
            let text = if self.removing {
                locals::menu::remove_for_sure()
            } else {
                locals::menu::remove()
            };
            if button(ui, 212.0, text, self.removing) {
                if self.removing {
                    ctx.config.remove_player(ctx.config.current_player());
                    ctx.config.save();
                }
                self.typing = None;
                self.removing = !self.removing;
            }
        }

        let top = top + 40.0;
        let gap = 10.0;
        let columns = 7.0;
        let size = ((win_h - top - 16.0 - gap) / 2.0)
            .min((win_w - 32.0 + gap) / columns - gap)
            .clamp(40.0, 130.0);
        let left = |count: f32| (win_w - (size + gap) * count + gap) / 2.0;

        let current = crew::character(&player.character).id;
        for (i, character) in CHARACTERS.iter().enumerate() {
            let x = left(CHARACTERS.len() as f32) + (size + gap) * i as f32;
            let clicked = nuon_at(ui, x, top, |ui| {
                self.option(
                    ctx,
                    ui,
                    character.id,
                    Some(character.calm),
                    size,
                    character.id == current,
                    character.stars.checked_sub(stars + 1).map(|n| n + 1),
                )
            });
            if clicked {
                self.removing = false;
                ctx.config.player_mut().character = character.id.into();
            }
        }

        let hats = std::iter::once(("", 0, None))
            .chain(HATS.iter().map(|hat| (hat.id, hat.stars, Some(hat.image))));
        for (i, (id, needed, image)) in hats.enumerate() {
            let x = left(HATS.len() as f32 + 1.0) + (size + gap) * i as f32;
            let clicked = nuon_at(ui, x, top + size + gap, |ui| {
                self.option(
                    ctx,
                    ui,
                    id,
                    image,
                    size,
                    player.hat == id,
                    needed.checked_sub(stars + 1).map(|n| n + 1),
                )
            });
            if clicked {
                self.removing = false;
                ctx.config.player_mut().hat = id.into();
            }
        }
    }

    /// `missing` stars mean that it can not be chosen yet
    #[allow(clippy::too_many_arguments)]
    fn option(
        &mut self,
        ctx: &Context,
        ui: &mut nuon::Ui,
        id: &str,
        image: Option<&'static [u8]>,
        size: f32,
        is_selected: bool,
        missing: Option<u32>,
    ) -> bool {
        let event = nuon::click_area(nuon::Id::hash(("wardrobe", id)))
            .size(size, size)
            .build(ui);
        panel(ui, size, size, is_selected, event.is_hovered());

        let big = |text: &str, y: f32, h: f32| {
            nuon::label()
                .text(text)
                .font_size((size * 0.42).floor())
                .bold(true)
                .color([110, 100, 160])
                .pos(0.0, y)
                .size(size, h)
        };
        match (image, missing) {
            (_, Some(missing)) => {
                // A surprise
                big("?", size * 0.06, size * 0.55).build(ui);
                star_count(ui, size / 2.0 - 24.0, size * 0.68, missing, DIM);
            }
            (Some(image), None) => {
                let image = self.picture(ctx, format!("wardrobe {id}"), image);
                let s = size - 14.0;
                nuon::image(image).pos(7.0, 7.0).size(s, s).build(ui);
            }
            (None, None) => big("-", 0.0, size).build(ui),
        }
        missing.is_none() && event.is_clicked()
    }

    pub fn leave_players(&mut self, ctx: &mut Context) {
        self.typing = None;
        self.removing = false;
        ctx.config.save();
        self.state.go_back();
    }

    /// Returns true if the event was a part of typing
    pub fn type_name(&mut self, ctx: &mut Context, event: &WindowEvent) -> bool {
        let Some(typing) = &mut self.typing else {
            return false;
        };
        let WindowEvent::KeyboardInput { event, .. } = event else {
            return false;
        };
        if event.state != ElementState::Pressed {
            return true;
        }
        let text = event.text.as_deref().unwrap_or_default();
        match typing.press(event.logical_key.as_ref(), text) {
            Typed::More => {}
            Typed::Canceled => self.typing = None,
            Typed::Done(name) => {
                if typing.is_new {
                    ctx.config.add_player(name);
                } else {
                    ctx.config.player_mut().name = name;
                }
                ctx.config.save();
                self.typing = None;
            }
        }
        true
    }
}

fn nuon_at<T>(ui: &mut nuon::Ui, x: f32, y: f32, build: impl FnOnce(&mut nuon::Ui) -> T) -> T {
    let mut out = None;
    nuon::translate()
        .pos(x, y)
        .build(ui, |ui| out = Some(build(ui)));
    out.expect("built right away")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_a_name() {
        let mut typing = Typing {
            name: String::new(),
            is_new: true,
        };
        let enter = || Key::Named(NamedKey::Enter);
        assert_eq!(typing.press(enter(), "\r"), Typed::More);
        for letter in ["Ż", "a", "b", "x"] {
            assert_eq!(typing.press(Key::Character(letter), letter), Typed::More);
        }
        typing.press(Key::Named(NamedKey::Backspace), "\u{8}");
        typing.press(Key::Named(NamedKey::Space), " ");
        assert_eq!(typing.press(enter(), "\r"), Typed::Done("Żab".into()));
        typing.press(Key::Character("a"), &"a".repeat(50));
        assert_eq!(typing.name.chars().count(), MAX_NAME);
        let escape = Key::Named(NamedKey::Escape);
        assert_eq!(typing.press(escape, ""), Typed::Canceled);
    }
}
