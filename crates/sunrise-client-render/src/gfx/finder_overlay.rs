//! Bounded-resolution utility outlines, outside the world's temporal/upscale history.
use super::*;

pub(super) struct FinderOverlay {
    pub(super) format: wgpu::TextureFormat,
    lines: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    line_layout: wgpu::BindGroupLayout,
    image_layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    vertices: wgpu::Buffer,
    capacity: usize,
    sampler: wgpu::Sampler,
    target: Option<(wgpu::Texture, wgpu::TextureView, wgpu::BindGroup)>,
}

/// Double the actual world resolution on each axis, never beyond the output.
fn layer_size(world: [u32; 2], output: [u32; 2]) -> [u32; 2] {
    std::array::from_fn(|i| world[i].saturating_mul(2).min(output[i]).max(1))
}
impl FinderOverlay {
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let line_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Finder lines layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Finder composite layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Finder lines"),
            source: wgpu::ShaderSource::Wgsl(include_str!("finder_overlay.wgsl").into()),
        });
        let blit = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Finder composite"),
            source: wgpu::ShaderSource::Wgsl(include_str!("finder_composite.wgsl").into()),
        });
        let pipeline = |label,
                        shader: &wgpu::ShaderModule,
                        layout: &wgpu::BindGroupLayout,
                        vertex,
                        fragment,
                        buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                        blend,
                        writes,
                        topology| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[Some(layout)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: writes,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let attributes = wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Unorm8x4,3=>Float32];
        let buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: 32,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        })];
        let lines = pipeline(
            "Finder lines",
            &shader,
            &line_layout,
            "line_vertex",
            "line_fragment",
            &buffers,
            wgpu::BlendState::ALPHA_BLENDING,
            wgpu::ColorWrites::ALL,
            wgpu::PrimitiveTopology::TriangleStrip,
        );
        let composite = pipeline(
            "Finder composite",
            &blit,
            &image_layout,
            "blit_vertex",
            "blit_fragment",
            &[],
            wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
            wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN | wgpu::ColorWrites::BLUE,
            wgpu::PrimitiveTopology::TriangleList,
        );
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Finder view"),
            size: 96,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Finder segments"),
            size: 32,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Finder linear sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            format,
            lines,
            composite,
            line_layout,
            image_layout,
            uniform,
            vertices,
            capacity: 1,
            sampler,
            target: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        world_size: [u32; 2],
        output_size: [u32; 2],
        projection: Mat4,
        segments: &[[f32; 8]],
        through_walls: bool,
        linear_light: bool,
    ) {
        let size = layer_size(world_size, output_size);
        if self
            .target
            .as_ref()
            .is_none_or(|(texture, _, _)| [texture.width(), texture.height()] != size)
        {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Finder layer"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Finder layer image"),
                layout: &self.image_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.target = Some((texture, view, group));
        }
        if segments.len() > self.capacity {
            self.capacity = segments.len().next_power_of_two();
            self.vertices = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Finder segments"),
                size: self.capacity as u64 * 32,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        let mut params = [0.0f32; 24];
        params[..16].copy_from_slice(&projection.to_cols_array());
        params[16..20].copy_from_slice(&[
            size[0] as f32,
            size[1] as f32,
            output_size[0] as f32,
            output_size[1] as f32,
        ]);
        params[20] = f32::from(through_walls);
        params[21] = f32::from(linear_light);
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&params));
        queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(segments));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Finder depth / camera"),
            layout: &self.line_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
            ],
        });
        let (_, image, image_group) = self.target.as_ref().unwrap();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Finder high resolution lines"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: image,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.lines);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(0..4, 0..segments.len() as u32);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Finder composite, preserve HDR alpha"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.composite);
        pass.set_bind_group(0, image_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finder_shaders_validate_for_depth_and_alpha_compositing() {
        for source in [
            include_str!("finder_overlay.wgsl"),
            include_str!("finder_composite.wgsl"),
        ] {
            let module = naga::front::wgsl::parse_str(source).unwrap();
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap();
        }
    }

    #[test]
    fn finder_resolution_doubles_world_and_caps_each_axis_at_output() {
        assert_eq!(layer_size([480, 270], [1920, 1080]), [960, 540]);
        assert_eq!(layer_size([1440, 810], [1920, 1080]), [1920, 1080]);
        assert_eq!(layer_size([1920, 1080], [1920, 1080]), [1920, 1080]);
    }
}
