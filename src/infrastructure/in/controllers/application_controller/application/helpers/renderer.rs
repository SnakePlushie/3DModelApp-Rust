use application::use_cases::vertex::get_vertices::GetVerticesUseCase;
use log::{error, info};
use std::{cell::RefCell, rc::Rc};
use wgpu::{Buffer, RenderPipeline, TextureFormat, util::DeviceExt};

use crate::r#in::controllers::application_controller::application::{
    errors::renderer_error::RendererError,
    helpers::{gpu_handler::GPUHandler, surface_manager::SurfaceManager},
};
use crate::r#in::{
    output::vertex::get_vertices_output::GetVerticesOutput,
    presenters::vertex::get_vertices_presenter::GetVerticesPresenter,
    services::vertex::get_vertices_service::GetVerticesService,
};

pub struct Renderer {
    render_pipeline: RenderPipeline, // Defines the GPU rendering pipeline. Describes shaders, vertex formats, primitive assembly, etc.
    vertex_buffer: Buffer,
    gpu_handler: Rc<RefCell<GPUHandler>>,
    surface_manager: Rc<RefCell<SurfaceManager>>,
}

impl Renderer {
    /// Constructor for the renderer
    pub fn new(
        gpu_handler: Rc<RefCell<GPUHandler>>,
        surface_manager: Rc<RefCell<SurfaceManager>>,
        get_vertices_service: &mut GetVerticesService<GetVerticesUseCase, GetVerticesPresenter>,
    ) -> Result<Self, RendererError> {
        let render_pipeline: RenderPipeline;
        {
            let surface_manager_ref = surface_manager.borrow();
            let surface_configuration = surface_manager_ref.get_surface_configuration()?;
            render_pipeline = Self::get_render_pipeline(
                gpu_handler.borrow().get_device()?,
                &surface_configuration.format,
            );
        }

        let output = get_vertices_service.get_vertices().unwrap_or_else(|error| {
            error!("{}", error.to_string());
            return GetVerticesOutput { value: vec![] };
        });

        let vertex_buffer = gpu_handler.borrow().get_device()?.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Vertex Buffer"),
                contents: bytemuck::cast_slice(&output.value.as_slice()),
                usage: wgpu::BufferUsages::VERTEX,
            },
        );

        Ok(Self {
            render_pipeline,
            vertex_buffer,
            gpu_handler,
            surface_manager,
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
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Map command to gpu understandable
        let mut encoder = self
            .gpu_handler
            .borrow()
            .get_device()?
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // Has method for the drawing
        self.set_render_pass(&mut encoder, &view);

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
        device: &wgpu::Device,
        config_format: &TextureFormat,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../../../../../../shader/shader.wgsl").into(),
            ),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[],
                immediate_size: 0,
            });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            // vertex shader
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"), // 1.
                buffers: &[],                 // 2.
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            // fragment shader
            fragment: Some(wgpu::FragmentState {
                // 3.
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    // 4.
                    format: *config_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList, // 1.
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw, // 2.
                cull_mode: Some(wgpu::Face::Back),
                // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
                polygon_mode: wgpu::PolygonMode::Fill,
                // Requires Features::DEPTH_CLIP_CONTROL
                unclipped_depth: false,
                // Requires Features::CONSERVATIVE_RASTERIZATION
                conservative: false,
            },
            depth_stencil: None, // 1.
            multisample: wgpu::MultisampleState {
                count: 1,                         // 2.
                mask: !0,                         // 3.
                alpha_to_coverage_enabled: false, // 4.
            },
            multiview_mask: None, // 5.
            cache: None,          // 6.
        })
    }

    /// Do the render pass
    fn set_render_pass(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    // background
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.05,
                        g: 0.05,
                        b: 0.25,
                        a: 0.4,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        render_pass.set_pipeline(&self.render_pipeline); // 2.
        render_pass.draw(0..3, 0..1); // 3.
    }
}
