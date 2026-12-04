use wgpu::{
    Adapter, Backends, Device, DeviceDescriptor, ExperimentalFeatures, Features, Instance,
    InstanceDescriptor, Limits, PowerPreference, Queue, RequestAdapterError, RequestAdapterOptions,
    RequestDeviceError, Surface, Trace,
};

use crate::r#in::controllers::application_controller::application::errors::gpu_handler_error::GPUHandlerError;

pub struct GPUHandler {
    instance: Instance, // Entry point to the GPU API. Manages GPU instances and adapters. Discovers and manages GPU backends.
    adapter: Option<Adapter>, // physical GPU
    device: Option<Device>, // GPU functionality gate
    queue: Option<Queue>, // Rendering queue
}

impl GPUHandler {
    /// Constructor for the GPU handler
    pub fn new() -> Self {
        // Handle to our GPU / instance of WGPU
        let instance = Self::init_wgpu_instance();

        // Handle of Graphic card, get info about it
        // let adapter = Self::get_gpu_adapter(&instance, &surface).await?;

        Self {
            instance,
            adapter: None,
            device: None,
            queue: None,
        }
    }

    /// Getter for WGPU instance
    pub fn init_wgpu_instance() -> Instance {
        Instance::new(InstanceDescriptor {
            backends: Backends::PRIMARY, // BackendBit::PRIMARY => Vulkan + Metal + DX12 + Browser WebGPU
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        })
    }

    /// Init the gpu handler, fetch Adapter, Device and Queue
    pub async fn init(&mut self, surface: &Surface<'_>) -> Result<(), GPUHandlerError> {
        self.init_gpu_adapter(surface).await?;
        self.init_device_and_queue().await?;
        Ok(())
    }

    /// Init gpu adapter
    async fn init_gpu_adapter(&mut self, surface: &Surface<'_>) -> Result<(), RequestAdapterError> {
        let adapter: Adapter = self
            .instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::default(),
                compatible_surface: Some(surface),
                force_fallback_adapter: false,
                apply_limit_buckets: true,
            })
            .await?;

        self.adapter = Some(adapter);
        Ok(())
    }

    /// Init device and rendering queue
    pub async fn init_device_and_queue(&mut self) -> Result<(), RequestDeviceError> {
        if let Some(ref adapter) = self.adapter {
            let result = adapter
                .request_device(&DeviceDescriptor {
                    label: None,
                    required_features: Features::empty(),
                    experimental_features: ExperimentalFeatures::disabled(),
                    required_limits: Limits::default(),
                    memory_hints: Default::default(),
                    trace: Trace::Off,
                })
                .await?;
            self.device = Some(result.0);
            self.queue = Some(result.1);
        }
        Ok(())
    }

    /// Getter for WGPU instance
    pub fn get_wgpu_instance(&self) -> &Instance {
        &self.instance
    }

    /// Getter for gpu adapter = physical GPU reprensentation
    pub fn get_gpu_adapter(&self) -> Result<&Adapter, GPUHandlerError> {
        match &self.adapter {
            Some(adapter) => Ok(adapter),
            None => Err(GPUHandlerError::GPUHandlerNotInitializedError),
        }
    }

    /// Getter for the device = GPU functionality gate
    pub fn get_device(&self) -> Result<&Device, GPUHandlerError> {
        match &self.device {
            Some(device) => Ok(device),
            None => Err(GPUHandlerError::GPUHandlerNotInitializedError),
        }
    }

    /// Getter for rendering queue
    pub fn get_queue(&self) -> Result<&Queue, GPUHandlerError> {
        match &self.queue {
            Some(queue) => Ok(queue),
            None => Err(GPUHandlerError::GPUHandlerNotInitializedError),
        }
    }
}
