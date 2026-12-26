use bytemuck::{Pod, Zeroable};
use wgpu_jumpstart::{Gpu, Shape, Uniform, wgpu};

const MAX_BURSTS: usize = 24;
const MAX_HELD: usize = 8;

pub enum Burst {
    /// Light, stars and confetti in the color of the note
    Hit([f32; 3]),
    /// Cartoon explosion with flames and smoke
    Miss,
}

/// A key with a continuous effect, `x` is the logical center of it
pub struct HeldKey {
    pub x: f32,
    /// The song waits for the player to press it
    pub is_awaited: bool,
}

/// Animated winter race track, drawn behind the notes, with star bursts above them
pub struct PartyStageRenderer {
    stage_pipeline: wgpu::RenderPipeline,
    bursts_pipeline: wgpu::RenderPipeline,
    fullscreen_quad: Shape,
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
}

impl PartyStageRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        let shader = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("PartyStageRenderer::shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("./shader.wgsl").into()),
            });

        let uniform = Uniform::new(
            &gpu.device,
            StageUniform::default(),
            wgpu::ShaderStages::FRAGMENT,
        );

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

        Self {
            stage_pipeline: pipeline("fs_stage"),
            bursts_pipeline: pipeline("fs_bursts"),
            fullscreen_quad: Shape::new_fullscreen_quad(&gpu.device),
            uniform,
            queue: gpu.queue.clone(),
            next_burst: 0,
        }
    }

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
    bursts: [[f32; 4]; MAX_BURSTS],
    colors: [[f32; 4]; MAX_BURSTS],
    held: [[f32; 4]; MAX_HELD],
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
            bursts: [[0.0, -1.0, 0.0, 0.0]; MAX_BURSTS],
            colors: [[0.0; 4]; MAX_BURSTS],
            held: [[0.0; 4]; MAX_HELD],
        }
    }
}
