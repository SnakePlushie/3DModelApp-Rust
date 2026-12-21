use std::{cell::RefCell, rc::Rc};

use infrastructure::{
    r#in::{
        controllers::application_controller::application::mappers::{
            key_mapper::KeyMapper, window_event_mapper::WindowEventMapper,
        },
        presenters::{
            texture::get_textures_presenter::GetTexturesPresenter,
            vertex::{
                get_vertex_indices_presenter::GetVertexIndicesPresenter,
                get_vertices_presenter::GetVerticesPresenter,
            },
        },
        services::{
            texture::{
                get_textures_service::GetTexturesService, get_textures_service::GetTexturesUseCase,
            },
            vertex::{
                get_vertex_indices_service::{GetVertexIndicesService, GetVertexIndicesUseCase},
                get_vertices_service::{GetVerticesService, GetVerticesUseCase},
            },
        },
    },
    out::heap::{
        texture_heap_repository::TextureHeapRepository,
        vertex_heap_repository::VertexHeapRepository,
    },
};

pub struct Factory;

impl Factory {
    fn get_key_mapper() -> KeyMapper {
        return KeyMapper;
    }

    pub fn get_window_event_mapper() -> WindowEventMapper {
        return WindowEventMapper::new(Self::get_key_mapper());
    }
}

// Services
thread_local! {
    static VERTEX_REPOSITORY: Rc<RefCell<VertexHeapRepository>> =
        Rc::new(RefCell::new(VertexHeapRepository::new()));
    static TEXTURE_REPOSITORY: Rc<RefCell<TextureHeapRepository>> =
        Rc::new(RefCell::new(TextureHeapRepository::new()));
}

impl Factory {
    // Vertex
    pub fn get_vertex_repository() -> Rc<RefCell<VertexHeapRepository>> {
        VERTEX_REPOSITORY.with(Rc::clone)
    }

    fn get_vertices_use_case(repository: Rc<RefCell<VertexHeapRepository>>) -> GetVerticesUseCase {
        GetVerticesUseCase::new(repository)
    }

    fn get_vertices_presenter() -> GetVerticesPresenter {
        GetVerticesPresenter::new()
    }

    pub fn get_vertices_service() -> GetVerticesService {
        GetVerticesService::new(
            Self::get_vertices_use_case(Self::get_vertex_repository()),
            Self::get_vertices_presenter(),
        )
    }

    fn get_vertex_indices_use_case(
        repository: Rc<RefCell<VertexHeapRepository>>,
    ) -> GetVertexIndicesUseCase {
        GetVertexIndicesUseCase::new(repository)
    }

    fn get_vertex_indices_presenter() -> GetVertexIndicesPresenter {
        GetVertexIndicesPresenter::new()
    }

    pub fn get_vertex_indices_service() -> GetVertexIndicesService {
        GetVertexIndicesService::new(
            Self::get_vertex_indices_use_case(Self::get_vertex_repository()),
            Self::get_vertex_indices_presenter(),
        )
    }

    // Texture
    pub fn get_texture_repository() -> Rc<RefCell<TextureHeapRepository>> {
        TEXTURE_REPOSITORY.with(Rc::clone)
    }

    fn get_textures_use_case(repository: Rc<RefCell<TextureHeapRepository>>) -> GetTexturesUseCase {
        GetTexturesUseCase::new(repository)
    }

    fn get_textures_presenter() -> GetTexturesPresenter {
        GetTexturesPresenter::new()
    }

    pub fn get_textures_service() -> GetTexturesService {
        GetTexturesService::new(
            Self::get_textures_use_case(Self::get_texture_repository()),
            Self::get_textures_presenter(),
        )
    }
}
