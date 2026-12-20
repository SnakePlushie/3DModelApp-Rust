use log::{error, info};
use std::{cell::RefCell, mem::size_of, rc::Rc};
use wgpu::{
    BindGroupLayout, BlendState, Buffer, BufferAddress, BufferUsages, Color, ColorTargetState,
    ColorWrites, CommandEncoder, CommandEncoderDescriptor, Device, Face, FragmentState, FrontFace,
    LoadOp, MultisampleState, Operations, PipelineCompilationOptions, PipelineLayoutDescriptor,
    PolygonMode, PrimitiveState, PrimitiveTopology, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor,
    ShaderSource, StoreOp, TextureFormat, TextureView, TextureViewDescriptor, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexState, VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::r#in::{
    controllers::application_controller::application::{
        errors::{renderer_error::RendererError, texture_manager_error::TextureManagerError},
        helpers::{
            gpu_handler::GPUHandler, surface_manager::SurfaceManager,
            texture_manager::TextureManager,
        },
    },
    output::vertex::vertex_output::VertexOutput,
};
use crate::r#in::{
    output::vertex::{
        get_vertex_indices_output::GetVertexIndicesOutput, get_vertices_output::GetVerticesOutput,
    },
    services::vertex::{
        get_vertex_indices_service::GetVertexIndicesService,
        get_vertices_service::GetVerticesService,
    },
};

pub struct Renderer {
    render_pipeline: RenderPipeline, // Defines the GPU rendering pipeline. Describes shaders, vertex formats, primitive assembly, etc.
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    gpu_handler: Rc<RefCell<GPUHandler>>,
    surface_manager: Rc<RefCell<SurfaceManager>>,
    texture_manager: Rc<RefCell<TextureManager>>,
    get_vertex_indices_service: GetVertexIndicesService,
}

impl Renderer {
    /// Constructor for the renderer
    pub fn new(
        gpu_handler: Rc<RefCell<GPUHandler>>,
        surface_manager: Rc<RefCell<SurfaceManager>>,
        texture_manager: Rc<RefCell<TextureManager>>,
        mut get_vertices_service: GetVerticesService,
        mut get_vertex_indices_service: GetVertexIndicesService,
    ) -> Result<Self, RendererError> {
        let render_pipeline: RenderPipeline;
        {
            let surface_manager_ref = surface_manager.borrow();
            let surface_configuration = surface_manager_ref.get_surface_configuration()?;
            let texture_bind_group_layout = texture_manager
                .borrow()
                .get_texture_bind_group_layout(gpu_handler.clone())?;

            render_pipeline = Self::get_render_pipeline(
                gpu_handler.borrow().get_device()?,
                &surface_configuration.format,
                &texture_bind_group_layout,
            );
        }

        let vertices_output = get_vertices_service.get_vertices().unwrap_or_else(|error| {
            error!("{}", error.to_string());
            return GetVerticesOutput { value: vec![] };
        });

        let indices_output = get_vertex_indices_service
            .get_vertex_indices()
            .unwrap_or_else(|error| {
                error!("{}", error.to_string());
                return GetVertexIndicesOutput { value: vec![] };
            });

        let vertex_buffer =
            gpu_handler
                .borrow()
                .get_device()?
                .create_buffer_init(&BufferInitDescriptor {
                    label: Some("Vertex Buffer"),
                    contents: bytemuck::cast_slice(&vertices_output.value.as_slice()),
                    usage: BufferUsages::VERTEX,
                });
        let index_buffer = gpu_handler.borrow().get_device()?.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Index Buffer"),
                contents: bytemuck::cast_slice(&indices_output.value.as_slice()),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        Ok(Self {
            render_pipeline,
            vertex_buffer,
            index_buffer,
            gpu_handler,
            surface_manager,
            texture_manager,
            get_vertex_indices_service,
        })
    }

    /// Redraw the window
    pub fn render(&mut self) -> Result<(), RendererError> {
        if !self.surface_manager.borrow().is_surface_configured() {
            info!("Render: Surface was not configured");
            return Ok(());
        }

        // The frame
        let surface_texture = match self.surface_manager.borrow_mut().get_surface_texture() {
            Some(surface_texture) => surface_texture,
            None => {
                info!("Render: Coudln't fetch the frame");
                return Ok(());
            }
        };

        let view = surface_texture
            .texture
            .create_view(&TextureViewDescriptor::default());

        // Map command to gpu understandable
        let mut encoder = self
            .gpu_handler
            .borrow()
            .get_device()?
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // Has method for the drawing
        self.set_render_pass(&mut encoder, &view)?;

        // submit will accept anything that implements IntoIter
        self.gpu_handler
            .borrow()
            .get_queue()?
            .submit(std::iter::once(encoder.finish())); // submit commands for the gpu
        self.gpu_handler
            .borrow()
            .get_queue()?
            .present(surface_texture); // display the frame

        Ok(())
    }

    /// Getter for the render pipeline
    fn get_render_pipeline(
        device: &Device,
        config_format: &TextureFormat,
        texture_bind_group_layout: &BindGroupLayout,
    ) -> RenderPipeline {
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Shader"),
            source: ShaderSource::Wgsl(include_str!("../../../../../../shader/shader.wgsl").into()),
        });

        let render_pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[Some(texture_bind_group_layout)],
            immediate_size: 0,
        });

        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            // vertex shader
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),                    // 1.
                buffers: &[Some(Self::get_vertex_descriptor())], // 2.
                compilation_options: PipelineCompilationOptions::default(),
            },
            // fragment shader
            fragment: Some(FragmentState {
                // 3.
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    // 4.
                    format: *config_format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: PipelineCompilationOptions::default(),
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList, // 1.
                strip_index_format: None,
                front_face: FrontFace::Ccw, // 2.
                cull_mode: Some(Face::Back),
                // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
                polygon_mode: PolygonMode::Fill,
                // Requires Features::DEPTH_CLIP_CONTROL
                unclipped_depth: false,
                // Requires Features::CONSERVATIVE_RASTERIZATION
                conservative: false,
            },
            depth_stencil: None, // 1.
            multisample: MultisampleState {
                count: 1,                         // 2.
                mask: !0,                         // 3.
                alpha_to_coverage_enabled: false, // 4.
            },
            multiview_mask: None, // 5.
            cache: None,          // 6.
        })
    }

    /// Do the render pass
    fn set_render_pass(
        &mut self,
        encoder: &mut CommandEncoder,
        view: &TextureView,
    ) -> Result<(), TextureManagerError> {
        let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    // background
                    load: LoadOp::Clear(Color {
                        r: 0.05,
                        g: 0.05,
                        b: 0.25,
                        a: 0.4,
                    }),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        let output = self
            .get_vertex_indices_service
            .get_vertex_indices()
            .unwrap_or_else(|error| {
                error!("{}", error.to_string());
                return GetVertexIndicesOutput { value: vec![] };
            });

        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(
            0,
            &self
                .texture_manager
                .borrow()
                .get_texture_bind_group(self.gpu_handler.clone(), "test.jpg")?,
            &[],
        ); // NEW!
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16); // 1.
        render_pass.draw_indexed(0..output.value.len() as u32, 0, 0..1); // 2.
        Ok(())
    }

    fn get_vertex_descriptor() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: size_of::<VertexOutput>() as BufferAddress, // 1.
            step_mode: VertexStepMode::Vertex,                        // 2.
            attributes: &[
                // 3.
                VertexAttribute {
                    offset: 0,                       // 4.
                    shader_location: 0,              // 5.
                    format: VertexFormat::Float32x3, // 6.
                },
                VertexAttribute {
                    offset: size_of::<[f32; 3]>() as BufferAddress,
                    shader_location: 1,
                    format: VertexFormat::Float32x3,
                },
                VertexAttribute {
                    offset: size_of::<[f32; 6]>() as BufferAddress,
                    shader_location: 2,
                    format: VertexFormat::Float32x2,
                },
            ],
        }
    }
}
