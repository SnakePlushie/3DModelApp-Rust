use std::{cell::RefCell, fs, path::Path, rc::Rc};

use wgpu::{
    AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, Extent3d,
    FilterMode, MipmapFilterMode, Origin3d, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension,
};

use crate::r#in::controllers::application_controller::application::{
    errors::texture_manager_error::TextureManagerError, helpers::gpu_handler::GPUHandler,
};

pub struct TextureManager;

impl TextureManager {
    fn load_texture(
        &self,
        gpu_handler: Rc<RefCell<GPUHandler>>,
        file: &str,
    ) -> Result<(TextureView, Sampler), TextureManagerError> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../textures")
            .join(file);
        let bytes = fs::read(path)?;
        let image = image::load_from_memory(&bytes)?;

        let rgba = image.to_rgba8();

        use image::GenericImageView;
        let dimensions = image.dimensions();

        let texture_size = Extent3d {
            width: dimensions.0,
            height: dimensions.1,
            // All textures are stored as 3D, we represent our 2D texture
            // by setting depth to 1.
            depth_or_array_layers: 1,
        };
        let texture = gpu_handler
            .borrow()
            .get_device()?
            .create_texture(&TextureDescriptor {
                size: texture_size,
                mip_level_count: 1, // We'll talk about this a little later
                sample_count: 1,
                dimension: TextureDimension::D2,
                // Most images are stored using sRGB, so we need to reflect that here.
                format: TextureFormat::Rgba8UnormSrgb,
                // TEXTURE_BINDING tells wgpu that we want to use this texture in shaders
                // COPY_DST means that we want to copy data to this texture
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                label: Some("diffuse_texture"),
                // This is the same as with the SurfaceConfig. It
                // specifies what texture formats can be used to
                // create TextureViews for this texture. The base
                // texture format (Rgba8UnormSrgb in this case) is
                // always supported. Note that using a different
                // texture format is not supported on the WebGL2
                // backend.
                view_formats: &[],
                // Allows you to specify the dimensions texture
                // views can use. Use `None` to have wgpu
                // set this for you.
                // texture_binding_view_dimension: None,
            });

        gpu_handler.borrow().get_queue()?.write_texture(
            // Tells wgpu where to copy the pixel data
            TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            // The actual pixel data
            &rgba,
            // The layout of the texture
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * dimensions.0),
                rows_per_image: Some(dimensions.1),
            },
            texture_size,
        );
        // We don't need to configure the texture view much, so let's
        // let wgpu define it.
        let texture_view = texture.create_view(&TextureViewDescriptor::default());
        let sampler = gpu_handler
            .borrow()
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
                            view_dimension: TextureViewDimension::D2,
                            sample_type: TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 1,
                        visibility: ShaderStages::FRAGMENT,
                        // This should match the filterable field of the
                        // corresponding Texture entry above.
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
        file: &str,
    ) -> Result<BindGroup, TextureManagerError> {
        let (texture_view, sampler) = self.load_texture(gpu_handler.clone(), file)?;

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
