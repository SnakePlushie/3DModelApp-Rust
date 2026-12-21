use std::{cell::RefCell, fs, path::Path, rc::Rc};

use image::RgbaImage;
use wgpu::{
    AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, Extent3d,
    FilterMode, MipmapFilterMode, Origin3d, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension,
};

use crate::r#in::{
    controllers::application_controller::application::{
        errors::texture_manager_error::TextureManagerError, helpers::gpu_handler::GPUHandler,
    },
    output::texture::texture_output::TextureOutput,
};

pub struct TextureManager;

impl TextureManager {
    fn load_texture(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
        textures: Vec<TextureOutput>,
    ) -> Result<(TextureView, Sampler), TextureManagerError> {
        let mut images = Vec::with_capacity(textures.len() + 1);
        let mut array_width = 1;
        let mut array_height = 1;

        if textures.len() == 0 {
            images.push(RgbaImage::from_pixel(
                1,
                1,
                image::Rgba([255, 255, 255, 255]),
            ));
        }

        for (index, texture) in textures.iter().enumerate() {
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../textures")
                .join(texture.path.clone());

            let bytes = fs::read(path)?;
            let image = image::load_from_memory(&bytes)?.to_rgba8();
            let (width, height) = image.dimensions();

            if index == 0 {
                array_width = width;
                array_height = height;
            } else if width != array_width || height != array_height {
                return Err(TextureManagerError::TextureDimensionsMismatchError);
            }

            images.push(image);
        }

        let texture_size = Extent3d {
            width: array_width,
            height: array_height,
            depth_or_array_layers: images.len() as u32,
        };

        let texture = gpu_handler
            .borrow()
            .get_device()?
            .create_texture(&TextureDescriptor {
                size: texture_size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                // Most images are stored using sRGB
                format: TextureFormat::Rgba8UnormSrgb,
                // TEXTURE_BINDING = use this texture in shaders
                // COPY_DST = copy data to this texture
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                label: Some("diffuse_texture"),
                view_formats: &[],
            });

        let gpu_handler = gpu_handler.borrow();
        let queue = gpu_handler.get_queue()?;

        for (_, image) in images.iter().enumerate() {
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: Origin3d::ZERO,
                    aspect: TextureAspect::All,
                },
                image,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * array_width),
                    rows_per_image: Some(array_height),
                },
                texture_size,
            );
        }

        let texture_view = texture.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        });
        let sampler = gpu_handler
            .get_device()?
            .create_sampler(&SamplerDescriptor {
                address_mode_u: AddressMode::ClampToEdge,
                address_mode_v: AddressMode::ClampToEdge,
                address_mode_w: AddressMode::ClampToEdge,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Nearest,
                mipmap_filter: MipmapFilterMode::Nearest,
                ..Default::default()
            });

        Ok((texture_view, sampler))
    }

    pub fn get_texture_bind_group_layout(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
    ) -> Result<BindGroupLayout, TextureManagerError> {
        let texture_bind_group_layout = gpu_handler
            .borrow_mut()
            .get_device()?
            .create_bind_group_layout(&BindGroupLayoutDescriptor {
                entries: &[
                    BindGroupLayoutEntry {
                        binding: 0,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            multisampled: false,
                            view_dimension: TextureViewDimension::D2Array,
                            sample_type: TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 1,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: Some("texture_bind_group_layout"),
            });

        Ok(texture_bind_group_layout)
    }

    pub fn get_texture_bind_group(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
        texture: TextureOutput,
    ) -> Result<BindGroup, TextureManagerError> {
        let (texture_view, sampler) = self.load_texture(gpu_handler.clone(), [texture].to_vec())?;

        self.get_bind_group(gpu_handler, texture_view, sampler)
    }

    pub fn get_textures_bind_group(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
        textures: Vec<TextureOutput>,
    ) -> Result<BindGroup, TextureManagerError> {
        let (texture_view, sampler) = self.load_texture(gpu_handler.clone(), textures)?;
        self.get_bind_group(gpu_handler, texture_view, sampler)
    }

    fn get_bind_group(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
        texture_view: TextureView,
        sampler: Sampler,
    ) -> Result<BindGroup, TextureManagerError> {
        let texture_bind_group_layout = self.get_texture_bind_group_layout(gpu_handler.clone())?;

        let bind_group =
            gpu_handler
                .borrow_mut()
                .get_device()?
                .create_bind_group(&BindGroupDescriptor {
                    layout: &texture_bind_group_layout,
                    entries: &[
                        BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::TextureView(&texture_view),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: BindingResource::Sampler(&sampler),
                        },
                    ],
                    label: Some("diffuse_bind_group"),
                });

        Ok(bind_group)
    }
}
