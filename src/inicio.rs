//! La portada y la elección del mazo.

use crate::{Accion, Contenido, MiMazo, Pantalla, estilo::*};
use bevy::{prelude::*, ui::InteractionDisabled};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Pantalla::Titulo), pintar_titulo)
        .add_systems(OnEnter(Pantalla::Mazo), montar_mazo)
        .add_systems(
            Update,
            (
                ir_al_mazo,
                (
                    cambiar_mazo,
                    pintar_mazo.run_if(resource_exists_and_changed::<MiMazo>),
                )
                    .chain()
                    .run_if(in_state(Pantalla::Mazo)),
            ),
        );
}

fn ir_al_mazo(mut acciones: MessageReader<Accion>, mut siguiente: ResMut<NextState<Pantalla>>) {
    if acciones.read().any(|accion| *accion == Accion::IrAlMazo) {
        siguiente.set(Pantalla::Mazo);
    }
}

fn pintar_titulo(mut commands: Commands, arte: Res<Arte>, contenido: Res<Contenido>) {
    commands.spawn(tablero(Pantalla::Titulo)).with_children(|raiz| {
        raiz.spawn(lienzo()).with_children(|lienzo| {
            if let Some(enemigo) = contenido.enemigos.first() {
                lienzo.spawn((
                    en(60.0, 84.0, 480.0, 458.0),
                    ImageNode::new(arte.enemigo(&enemigo.id, Gesto::Triunfal)),
                ));
            }
            lienzo
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    justify_content: JustifyContent::Center,
                    row_gap: px(22),
                    ..en(590.0, 100.0, 570.0, 430.0)
                })
                .with_children(|columna| {
                    columna.spawn((
                        arte.texto("Falacias", Letra::Titulo, 104.0, ORO),
                        TextShadow {
                            offset: Vec2::splat(5.0),
                            color: TINTA,
                        },
                    ));
                    columna.spawn(arte.texto(
                        "Hay un cuñado con tres cabezas en tu mesa. Cázale las trampas hasta que se largue dando un portazo.",
                        Letra::Normal,
                        30.0,
                        HUESO,
                    ));
                    columna.spawn(boton_dorado(&arte, "Sácalo de quicio", Accion::IrAlMazo));
                });
        });
    });
}

/// Lo que se vuelve a pintar cada vez que cambia el mazo.
#[derive(Component)]
struct ZonaMazo;

fn montar_mazo(mut commands: Commands, mut mazo: ResMut<MiMazo>) {
    commands
        .spawn(tablero(Pantalla::Mazo))
        .with_children(|raiz| {
            raiz.spawn((
                ZonaMazo,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::new(px(24), px(24), px(12), px(16)),
                    ..lienzo()
                },
                BackgroundColor(TINTA.with_alpha(0.72)),
            ));
        });
    mazo.set_changed();
}

fn cambiar_mazo(
    mut acciones: MessageReader<Accion>,
    contenido: Res<Contenido>,
    mut mazo: ResMut<MiMazo>,
) {
    for accion in acciones.read() {
        if let Accion::AlternarCarta(carta) = accion {
            mazo.alternar(carta, &contenido);
        }
    }
}

fn pintar_mazo(
    mut commands: Commands,
    zona: Single<Entity, With<ZonaMazo>>,
    arte: Res<Arte>,
    contenido: Res<Contenido>,
    mazo: Res<MiMazo>,
) {
    let ajustes = &contenido.ajustes;
    let cuantas = mazo.cartas().len();
    let listo = mazo.se_puede_jugar(&contenido);

    commands
        .entity(*zona)
        .despawn_children()
        .with_children(|zona| {
            zona.spawn(arte.texto("Tu mazo", Letra::Titulo, 38.0, ORO));
            zona.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(14),
                row_gap: px(12),
                ..default()
            })
            .with_children(|cartas| {
                for familia in &contenido.familias {
                    let carta = &familia.base;
                    let dentro = mazo.contiene(&carta.id);
                    let tinte = Tinte {
                        fondo: if dentro { NOCHE } else { TINTA },
                        borde: if dentro { ORO } else { HUESO.with_alpha(0.25) },
                    };
                    let nodo = Node {
                        width: px(234),
                        height: px(262),
                        padding: UiRect::all(px(10)),
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(px(14)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(8),
                        ..default()
                    };
                    cartas
                        .spawn(boton(Accion::AlternarCarta(carta.id.clone()), nodo, tinte))
                        .with_children(|cara| {
                            cara_de_carta(cara, &arte, carta, 112.0, None, !dentro);
                        });
                }
            });
            zona.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(28),
                ..default()
            })
            .with_children(|pie| {
                let aviso = if listo {
                    format!(
                        "Llevas {cuantas} de {}. En cada partida te tocan {} al azar.",
                        ajustes.mazo_maximo, ajustes.cartas_por_partida
                    )
                } else {
                    format!(
                        "Llevas {cuantas}. Hacen falta al menos {}.",
                        ajustes.mazo_minimo
                    )
                };
                pie.spawn(arte.texto(&aviso, Letra::Normal, 23.0, HUESO));
                let mut jugar = pie.spawn(boton_dorado(&arte, "¡A la mesa!", Accion::Jugar));
                if !listo {
                    jugar.insert((
                        InteractionDisabled,
                        Tinte {
                            fondo: ORO.with_alpha(0.3),
                            borde: HUESO.with_alpha(0.3),
                        },
                    ));
                }
            });
        });
}
