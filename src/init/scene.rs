use std::{cell::RefCell, rc::Rc};

use application::interfaces::out::vertex_repository::VertexRepository;
use domain::{
    entities::vertex::Vertex,
    value_objects::{color::Color, position::Position, texture_coordinates::TextureCoordinates},
};
use infrastructure::out::heap::vertex_heap_repository::VertexHeapRepository;

pub struct InitScene;

impl InitScene {
    pub fn init(repository: Rc<RefCell<VertexHeapRepository>>) {
        let mut repository = repository.borrow_mut();
        repository.add_vertex(Vertex::new(
            Position {
                x: -0.0868241,
                y: 0.49240386,
                z: 0.0,
            },
            Some(Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            }),
            Some(TextureCoordinates {
                u: 0.4131759,
                v: 0.99240386,
            }),
        ));
        repository.add_vertex(Vertex::new(
            Position {
                x: -0.49513406,
                y: 0.06958647,
                z: 0.0,
            },
            Some(Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            }),
            Some(TextureCoordinates {
                u: 0.0048659444,
                v: 0.56958647,
            }),
        ));
        repository.add_vertex(Vertex::new(
            Position {
                x: -0.21918549,
                y: -0.44939706,
                z: 0.0,
            },
            Some(Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            }),
            Some(TextureCoordinates {
                u: 0.28081453,
                v: 0.05060294,
            }),
        ));
        repository.add_vertex(Vertex::new(
            Position {
                x: 0.35966998,
                y: -0.3473291,
                z: 0.0,
            },
            Some(Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            }),
            Some(TextureCoordinates {
                u: 0.85967,
                v: 0.1526709,
            }),
        ));
        repository.add_vertex(Vertex::new(
            Position {
                x: 0.44147372,
                y: 0.2347359,
                z: 0.0,
            },
            Some(Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            }),
            Some(TextureCoordinates {
                u: 0.9414737,
                v: 0.7347359,
            }),
        ));

        repository.add_vertex_indices(&mut [0, 1, 4, 1, 2, 4, 2, 3, 4].to_vec());
    }
}
