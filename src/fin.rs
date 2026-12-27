//! Cómo acaba la partida: el enemigo se larga, o se queda celebrándolo.

use crate::{Accion, Pantalla, combate::Retrato, discurso::Dicho, estilo::*, partida::Partida};
use bevy::prelude::*;
use reglas::combate::Estado;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Pantalla::Fin), pintar);
}

fn pintar(mut commands: Commands, arte: Res<Arte>, partida: Res<Partida>) {
    let ganado = partida.combate.estado() == Estado::Ganado;
    let (titulo, color, remate) = if ganado {
        (
            "¡Se ha largado!",
            ORO,
            "Portazo, silencio y tres sillas libres. La mesa es tuya.",
        )
    } else {
        (
            "Has perdido los papeles",
            ROJO.lighter(0.12),
            "Has tirado la servilleta, has gritado «¡pues me voy yo!» y te has ido sin postre.",
        )
    };
    let gesto = if ganado {
        Gesto::Furioso
    } else {
        Gesto::Triunfal
    };

    commands
        .spawn(tablero(Pantalla::Fin))
        .with_children(|raiz| {
            raiz.spawn(lienzo()).with_children(|lienzo| {
                lienzo.spawn((
                    Retrato {
                        se_va: ganado.then_some(0.0),
                        ..default()
                    },
                    en(50.0, 86.0, 480.0, 458.0),
                    ImageNode::new(arte.enemigo(&partida.enemigo.id, gesto)),
                    UiTransform::default(),
                ));
                lienzo.spawn((
                    en(566.0, 150.0, 40.0, 40.0),
                    UiTransform::from_rotation(Rot2::degrees(45.0)),
                    BackgroundColor(HUESO),
                ));
                lienzo
                    .spawn((
                        Node {
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(30), px(18)),
                            border_radius: BorderRadius::all(px(24)),
                            ..en(580.0, 96.0, 660.0, 150.0)
                        },
                        BackgroundColor(HUESO),
                        sombra(),
                    ))
                    .with_children(|bocadillo| {
                        Dicho {
                            texto: &partida.replica,
                            letra: Letra::Fuerte,
                            cuerpo: 34.0,
                            ..default()
                        }
                        .pintar(bocadillo, &arte);
                    });
                lienzo
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::axes(px(30), px(24)),
                            border: UiRect::all(px(3)),
                            border_radius: BorderRadius::all(px(18)),
                            ..en(580.0, 282.0, 660.0, 250.0)
                        },
                        BackgroundColor(NOCHE.with_alpha(0.94)),
                        BorderColor::all(color),
                        sombra(),
                    ))
                    .with_children(|panel| {
                        panel.spawn(arte.texto(titulo, Letra::Titulo, 38.0, color));
                        panel.spawn(arte.texto(remate, Letra::Normal, 26.0, HUESO));
                        panel
                            .spawn(Node {
                                column_gap: px(18),
                                ..default()
                            })
                            .with_children(|pie| {
                                let otra = if ganado { "Que vuelva" } else { "La revancha" };
                                pie.spawn(boton_dorado(&arte, otra, Accion::Jugar));
                                pie.spawn(boton_dorado(&arte, "Cambiar el mazo", Accion::IrAlMazo));
                            });
                    });
            });
        });
}
