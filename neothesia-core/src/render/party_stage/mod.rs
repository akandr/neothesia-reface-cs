use bytemuck::{Pod, Zeroable};
use wgpu_jumpstart::{Gpu, Shape, Uniform, wgpu};

mod font;

const MAX_BURSTS: usize = 24;
const MAX_HELD: usize = 8;

pub enum Burst {
    /// Light, stars and confetti in the color of the note
    Hit([f32; 3]),
    /// Cartoon explosion with flames and smoke
    Miss,
}

/// What is behind the notes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    /// Winter race track, for the crew to jump on
    Winter,
    Demo(DemoStyle),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoStyle {
    Oldschool,
    Farbrausch,
    Amiga,
    Atari,
    Synthwave,
    City,
    Space,
    Desert,
    Sea,
    Campfire,
}

impl DemoStyle {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "demo" => Self::Oldschool,
            "farbrausch" => Self::Farbrausch,
            "amiga" => Self::Amiga,
            "atari" => Self::Atari,
            "synthwave" => Self::Synthwave,
            "city" => Self::City,
            "space" => Self::Space,
            "desert" => Self::Desert,
            "sea" => Self::Sea,
            "campfire" => Self::Campfire,
            _ => return None,
        })
    }

    /// See `part` in the shader
    fn parts(self) -> &'static [u8] {
        match self {
            Self::Oldschool => &[1, 0, 4, 13, 3, 12, 2],
            Self::Farbrausch => &[5, 6, 4, 5, 1],
            Self::Amiga => &[2, 7, 3, 12, 13, 0],
            Self::Atari => &[8, 2, 1, 13],
            Self::Synthwave => &[9, 12, 15],
            Self::City => &[15],
            Self::Space => &[14],
            Self::Desert => &[10],
            Self::Sea => &[16],
            Self::Campfire => &[11],
        }
    }

    /// Logical size, 0 is smooth
    fn pixel(self) -> f32 {
        match self {
            Self::Atari => 5.0,
            Self::Amiga | Self::Oldschool => 2.5,
            _ => 0.0,
        }
    }

    fn monitor(self) -> f32 {
        match self {
            Self::Atari | Self::Amiga | Self::Oldschool => 1.0,
            Self::Synthwave | Self::Farbrausch => 0.5,
            _ => 0.0,
        }
    }

    /// Part, the next one and progress of the change between them
    fn part_at(self, bar: f32, bars_per_part: f32) -> [f32; 3] {
        let parts = self.parts();
        let at = bar.max(0.0) / bars_per_part;
        let part = |i: usize| parts[i % parts.len()] as f32;
        // The change takes the last bar
        let change = ((at.fract() - 1.0) * bars_per_part + 1.0).clamp(0.0, 1.0);
        let i = at as usize;
        [part(i), part(i + 1), change]
    }
}

/// A key with a continuous effect, `x` is the logical center of it
pub struct HeldKey {
    pub x: f32,
    /// The song waits for the player to press it
    pub is_awaited: bool,
}

/// Animated backdrop, drawn behind the notes, with star bursts above them
pub struct PartyStageRenderer {
    stage_pipeline: wgpu::RenderPipeline,
    bursts_pipeline: wgpu::RenderPipeline,
    monitor_pipeline: Option<wgpu::RenderPipeline>,
    fullscreen_quad: Shape,
    backdrop: Backdrop,
    uniform: Uniform<StageUniform>,
    queue: wgpu::Queue,
    next_burst: usize,
}

pub struct StageFrame<'a> {
    /// Physical size of the window
    pub size: [f32; 2],
    pub scale: f32,
    /// Logical position of the keyboard
    pub keyboard_y: f32,
    pub delta: f32,
    pub energy: f32,
    pub gloom: f32,
    pub fever: f32,
    /// Logical width of a white key
    pub key_width: f32,
    pub held: &'a [HeldKey],
    /// Position in the song
    pub bar: f32,
    /// How long a bar takes
    pub bar_time: f32,
}

impl PartyStageRenderer {
    pub fn new(gpu: &Gpu, backdrop: Backdrop) -> Self {
        let shader = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("PartyStageRenderer::shader"),
                source: wgpu::ShaderSource::Wgsl(
                    concat!(include_str!("./shader.wgsl"), include_str!("./demo.wgsl")).into(),
                ),
            });

        let mut data = StageUniform::default();
        if let Backdrop::Demo(style) = backdrop {
            data.look = [style.pixel(), style.monitor(), 0.0, 0.0];
        }
        let uniform = Uniform::new(&gpu.device, data, wgpu::ShaderStages::FRAGMENT);

        let layout = &gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&uniform.bind_group_layout)],
                immediate_size: 0,
            });

        let pipeline = |entry_point| {
            let target = wgpu_jumpstart::default_color_target_state(gpu.texture_format);
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    layout: Some(layout),
                    fragment: Some(wgpu::FragmentState {
                        entry_point: Some(entry_point),
                        ..wgpu_jumpstart::default_fragment(&shader, &[Some(target)])
                    }),
                    ..wgpu_jumpstart::default_render_pipeline(wgpu_jumpstart::default_vertex(
                        &shader,
                        &[Some(Shape::layout())],
                    ))
                })
        };

        let (stage, has_monitor) = match backdrop {
            Backdrop::Winter => ("fs_stage", false),
            Backdrop::Demo(style) => ("fs_demo", style.monitor() > 0.0),
        };

        Self {
            stage_pipeline: pipeline(stage),
            monitor_pipeline: has_monitor.then(|| pipeline("fs_crt")),
            backdrop,
            bursts_pipeline: pipeline("fs_bursts"),
            fullscreen_quad: Shape::new_fullscreen_quad(&gpu.device),
            uniform,
            queue: gpu.queue.clone(),
            next_burst: 0,
        }
    }

    pub fn backdrop(&self) -> Backdrop {
        self.backdrop
    }

    /// Text that flies over the demo, starts from the beginning
    pub fn set_text(&mut self, text: &str) {
        let (text, len) = font::encode(text);
        self.uniform.data.text = text;
        self.uniform.data.scroll = [len as f32, Self::BEFORE_TEXT, 0.0, 0.0];
    }

    /// Distance to the first letter, in dots of the font
    const BEFORE_TEXT: f32 = -90.0;

    /// `x` is a logical position
    pub fn burst(&mut self, x: f32, kind: Burst) {
        let id = self.next_burst;
        let data = &mut self.uniform.data;
        let (kind, [r, g, b]) = match kind {
            Burst::Hit(color) => {
                data.pulse = 1.0;
                (0.0, color)
            }
            Burst::Miss => {
                data.shake = 1.0;
                (1.0, [0.0; 3])
            }
        };
        data.bursts[id % MAX_BURSTS] = [x * data.scale, 0.0, kind, (id % 97) as f32];
        data.colors[id % MAX_BURSTS] = [r, g, b, 1.0];
        self.next_burst += 1;
    }

    pub fn update(&mut self, frame: &StageFrame) {
        let data = &mut self.uniform.data;
        data.size = frame.size;
        data.scale = frame.scale;
        data.horizon = frame.keyboard_y * frame.scale;
        data.time += frame.delta;
        data.travel += frame.delta * (0.35 + frame.energy * 2.2);
        data.energy = frame.energy;
        data.gloom = frame.gloom;
        data.fever = frame.fever;
        data.key_width = frame.key_width * frame.scale;
        data.pulse *= (-7.0 * frame.delta).exp();
        data.shake *= (-6.0 * frame.delta).exp();

        if let Backdrop::Demo(style) = self.backdrop {
            // Parts change every eight bars, or more if they are short
            let bars = (8.0 * (2.0 / frame.bar_time.max(0.1)).max(1.0)).round();
            let [part, next, change] = style.part_at(frame.bar, bars);
            data.demo = [frame.bar, part, next, change];
            let [len, position, ..] = &mut data.scroll;
            *position += frame.delta * 42.0;
            if *position > *len * 6.0 + 90.0 {
                *position = Self::BEFORE_TEXT;
            }
        }

        data.held = [[0.0; 4]; MAX_HELD];
        for (out, key) in data.held.iter_mut().zip(frame.held) {
            let kind = if key.is_awaited { 1.0 } else { 0.0 };
            *out = [key.x * frame.scale, 1.0, kind, key.x % 31.0];
        }

        for burst in data.bursts.iter_mut().filter(|b| b[1] >= 0.0) {
            burst[1] += frame.delta;
            if burst[1] > 1.1 {
                burst[1] = -1.0;
            }
        }

        self.uniform.update(&self.queue);
    }

    pub fn render_stage<'a>(&'a self, rpass: &mut wgpu::RenderPass<'a>) {
        self.draw(rpass, &self.stage_pipeline);
    }

    pub fn render_bursts<'a>(&'a self, rpass: &mut wgpu::RenderPass<'a>) {
        let data = &self.uniform.data;
        if data.bursts.iter().any(|b| b[1] >= 0.0) || data.held.iter().any(|k| k[1] > 0.0) {
            self.draw(rpass, &self.bursts_pipeline);
        }
        if let Some(pipeline) = &self.monitor_pipeline {
            self.draw(rpass, pipeline);
        }
    }

    fn draw<'a>(&'a self, rpass: &mut wgpu::RenderPass<'a>, pipeline: &'a wgpu::RenderPipeline) {
        rpass.set_pipeline(pipeline);
        rpass.set_bind_group(0, &self.uniform.bind_group, &[]);
        rpass.set_vertex_buffer(0, self.fullscreen_quad.vertex_buffer.slice(..));
        rpass.set_index_buffer(
            self.fullscreen_quad.index_buffer.slice(..),
            wgpu::IndexFormat::Uint16,
        );
        rpass.draw_indexed(0..self.fullscreen_quad.indices_len, 0, 0..1);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct StageUniform {
    size: [f32; 2],
    horizon: f32,
    time: f32,
    travel: f32,
    energy: f32,
    gloom: f32,
    scale: f32,
    pulse: f32,
    fever: f32,
    shake: f32,
    key_width: f32,
    demo: [f32; 4],
    look: [f32; 4],
    scroll: [f32; 4],
    bursts: [[f32; 4]; MAX_BURSTS],
    colors: [[f32; 4]; MAX_BURSTS],
    held: [[f32; 4]; MAX_HELD],
    text: font::Packed,
    font: font::Packed,
}

impl Default for StageUniform {
    fn default() -> Self {
        Self {
            size: [1.0; 2],
            horizon: 1.0,
            time: 0.0,
            travel: 0.0,
            energy: 0.0,
            gloom: 0.0,
            scale: 1.0,
            pulse: 0.0,
            fever: 0.0,
            shake: 0.0,
            key_width: 1.0,
            demo: [0.0; 4],
            look: [0.0; 4],
            scroll: [0.0; 4],
            bursts: [[0.0, -1.0, 0.0, 0.0]; MAX_BURSTS],
            colors: [[0.0; 4]; MAX_BURSTS],
            held: [[0.0; 4]; MAX_HELD],
            text: font::encode("").0,
            font: font::packed(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_follow_the_bars() {
        let style = DemoStyle::Atari;
        assert_eq!(style.part_at(-1.0, 8.0), [8.0, 2.0, 0.0]);
        assert_eq!(style.part_at(6.9, 8.0), [8.0, 2.0, 0.0]);
        assert_eq!(style.part_at(7.5, 8.0), [8.0, 2.0, 0.5]);
        assert_eq!(style.part_at(8.0, 8.0), [2.0, 1.0, 0.0]);
        assert_eq!(style.part_at(32.0, 8.0), [8.0, 2.0, 0.0]);
    }
}
