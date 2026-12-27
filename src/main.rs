//! Falacias: las pantallas del juego, hechas con Bevy. Las reglas están en `reglas/`.

mod combate;
mod estilo;
mod fin;
mod inicio;
mod partida;

use bevy::{asset::AssetMetaCheck, prelude::*};
use reglas::{combate::Respuesta, datos::Datos, mazo::Mazo};

/// En qué pantalla está el jugador.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pantalla {
    #[default]
    Carga,
    Titulo,
    Mazo,
    Combate,
    Fin,
}

/// Lo que hace un botón. También se puede lanzar con el teclado.
#[derive(Component, Message, Clone, Debug, PartialEq)]
pub enum Accion {
    IrAlMazo,
    AlternarCarta(String),
    Jugar,
    Responder(Respuesta),
    UsarCarta(usize),
    Seguir,
}

#[derive(Resource, Deref)]
pub struct Contenido(pub Datos);

#[derive(Resource, Deref, DerefMut)]
pub struct MiMazo(pub Mazo);

fn main() {
    let datos = Datos::cargar();
    let mazo = Mazo::inicial(&datos);

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Falacias".into(),
                        canvas: Some("#juego".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // No hay archivos .meta: sin esto, el navegador los buscaría uno a uno.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(MiMazo(mazo))
        .insert_resource(Contenido(datos))
        .init_state::<Pantalla>()
        .add_message::<Accion>()
        .add_plugins((
            estilo::plugin,
            inicio::plugin,
            partida::plugin,
            combate::plugin,
            fin::plugin,
        ))
        .run();
}
