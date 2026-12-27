//! La pantalla de «Sácalos de quicio».

use crate::{
    Accion, Contenido, Pantalla,
    estilo::*,
    partida::{Fase, Partida, Reloj},
};
use bevy::{prelude::*, text::LineHeight, ui::InteractionDisabled};
use reglas::{
    combate::{Estado, Respuesta, Resultado},
    datos::Efecto,
};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Pantalla::Combate), montar)
        .add_systems(
            Update,
            (
                pintar.run_if(resource_exists_and_changed::<Partida>),
                mover_reloj,
            )
                .run_if(in_state(Pantalla::Combate)),
        )
        .add_systems(Update, animar_retrato);
}

/// Las partes de la pantalla que se vuelven a pintar cuando pasa algo.
#[derive(Component, Clone, Copy)]
enum Zona {
    Vidas,
    Bocadillo,
    Respuestas,
    Cartas,
    Aviso,
}

#[derive(Component)]
struct BarraReloj;

/// El dibujo del enemigo, con sus movimientos.
#[derive(Component, Default)]
pub struct Retrato {
    pub golpes: u32,
    pub sacudida: f32,
    /// Segundos desde que se marcha, si se marcha.
    pub se_va: Option<f32>,
}

fn montar(mut commands: Commands, arte: Res<Arte>, mut partida: ResMut<Partida>) {
    commands
        .spawn(tablero(Pantalla::Combate))
        .with_children(|raiz| {
            raiz.spawn(lienzo()).with_children(|lienzo| {
                let quien = format!("{}, {}", partida.enemigo.nombre, partida.enemigo.papel);
                lienzo
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        ..en(40.0, 0.0, 700.0, 62.0)
                    })
                    .with_child(arte.texto(&quien, Letra::Titulo, 28.0, ORO));
                lienzo.spawn((
                    Zona::Vidas,
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: px(8),
                        ..en(940.0, 0.0, 300.0, 62.0)
                    },
                ));
                lienzo.spawn((
                    Retrato::default(),
                    en(50.0, 86.0, 480.0, 458.0),
                    ImageNode::new(arte.enemigo(&partida.enemigo.id, partida.gesto())),
                    UiTransform::default(),
                    Pickable::IGNORE,
                ));
                // El pico del bocadillo, detrás de él.
                lienzo.spawn((
                    en(566.0, 150.0, 40.0, 40.0),
                    UiTransform::from_rotation(Rot2::degrees(45.0)),
                    BackgroundColor(HUESO),
                ));
                lienzo.spawn((
                    Zona::Bocadillo,
                    Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        row_gap: px(10),
                        padding: UiRect::axes(px(28), px(18)),
                        border_radius: BorderRadius::all(px(24)),
                        ..en(580.0, 90.0, 660.0, 206.0)
                    },
                    BackgroundColor(HUESO),
                    sombra(),
                ));
                lienzo.spawn((
                    Zona::Respuestas,
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(10),
                        ..en(580.0, 326.0, 660.0, 212.0)
                    },
                ));
                lienzo
                    .spawn((
                        Node {
                            border_radius: BorderRadius::MAX,
                            overflow: Overflow::clip(),
                            ..en(604.0, 304.0, 612.0, 10.0)
                        },
                        BackgroundColor(TINTA.with_alpha(0.6)),
                    ))
                    .with_child((
                        BarraReloj,
                        Node {
                            width: percent(0),
                            height: percent(100),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(ORO),
                    ));
                lienzo.spawn((
                    Zona::Cartas,
                    Node {
                        column_gap: px(16),
                        ..en(40.0, 562.0, 1200.0, 146.0)
                    },
                ));
                lienzo.spawn((
                    Zona::Aviso,
                    Node {
                        justify_content: JustifyContent::Center,
                        ..en(40.0, 500.0, 520.0, 44.0)
                    },
                    Pickable::IGNORE,
                ));
            });
        });
    partida.set_changed();
}

fn pintar(
    mut commands: Commands,
    zonas: Query<(Entity, &Zona)>,
    mut retrato: Query<&mut ImageNode, With<Retrato>>,
    arte: Res<Arte>,
    contenido: Res<Contenido>,
    partida: Res<Partida>,
) {
    for mut imagen in &mut retrato {
        imagen.image = arte.enemigo(&partida.enemigo.id, partida.gesto());
    }
    for (entidad, zona) in &zonas {
        commands
            .entity(entidad)
            .despawn_children()
            .with_children(|padre| match zona {
                Zona::Vidas => vidas(padre, &arte, &contenido, &partida),
                Zona::Bocadillo => bocadillo(padre, &arte, &partida),
                Zona::Respuestas => match &partida.fase {
                    Fase::Saludo => saludo(padre, &arte),
                    Fase::Turno => respuestas(padre, &arte, &contenido, &partida),
                    Fase::Reaccion(resultado) => {
                        reaccion(padre, &arte, &contenido, &partida, *resultado);
                    }
                },
                Zona::Cartas => cartas(padre, &arte, &contenido, &partida),
                Zona::Aviso => aviso(padre, &arte, &partida),
            });
    }
}

fn vidas(padre: &mut ChildSpawnerCommands, arte: &Arte, contenido: &Contenido, partida: &Partida) {
    for i in 0..contenido.ajustes.vidas {
        let icono = if i < partida.combate.vidas() {
            &arte.vida
        } else {
            &arte.vida_rota
        };
        padre.spawn((
            Node {
                width: px(42),
                height: px(42),
                ..default()
            },
            ImageNode::new(icono.clone()),
        ));
    }
}

fn bocadillo(padre: &mut ChildSpawnerCommands, arte: &Arte, partida: &Partida) {
    if partida.fase == Fase::Saludo {
        padre.spawn(arte.texto(&partida.replica, Letra::Normal, 30.0, TINTA));
        return;
    }
    let frase = &partida.combate.turno().frase;
    if let Some(contexto) = &frase.contexto {
        padre.spawn(arte.texto(contexto, Letra::Cursiva, 22.0, NOCHE));
    }
    // Al resolver la frase, se marca la parte exacta que hacía trampa.
    let resuelta = matches!(partida.fase, Fase::Reaccion(_)) && !frase.fragmento.is_empty();
    match frase.texto.split_once(&frase.fragmento) {
        Some((antes, despues)) if resuelta => {
            padre
                .spawn(arte.texto(antes, Letra::Normal, 28.0, TINTA))
                .with_children(|texto| {
                    texto.spawn((
                        TextSpan::new(&frase.fragmento),
                        arte.letra(Letra::Fuerte, 28.0),
                        TextColor(ROJO),
                        LineHeight::RelativeToFont(1.12),
                    ));
                    texto.spawn((
                        TextSpan::new(despues),
                        arte.letra(Letra::Normal, 28.0),
                        TextColor(TINTA),
                        LineHeight::RelativeToFont(1.12),
                    ));
                });
        }
        _ => {
            padre.spawn(arte.texto(&frase.texto, Letra::Normal, 28.0, TINTA));
        }
    }
}

fn saludo(padre: &mut ChildSpawnerCommands, arte: &Arte) {
    padre
        .spawn((panel(NOCHE), BackgroundColor(NOCHE.with_alpha(0.92))))
        .with_children(|panel| {
            panel.spawn(arte.texto(
                "Señala la trampa de cada frase, o déjala pasar si tiene razón. Abajo tienes tus tres poderes: cada uno se usa una vez.",
                Letra::Normal,
                24.0,
                HUESO,
            ));
            panel.spawn(boton_dorado(arte, "Que hable", Accion::Seguir));
        });
}

fn respuestas(
    padre: &mut ChildSpawnerCommands,
    arte: &Arte,
    contenido: &Contenido,
    partida: &Partida,
) {
    let turno = partida.combate.turno();
    let tinte = |respuesta: &Respuesta| Tinte {
        fondo: match respuesta {
            Respuesta::DejarPasar => Color::srgb(0.13, 0.32, 0.36),
            Respuesta::Acusar { .. } => Color::srgb(0.33, 0.16, 0.42),
        },
        borde: if turno.chivatazo.as_ref() == Some(respuesta) {
            ORO
        } else {
            HUESO.with_alpha(0.35)
        },
    };
    let nodo = |ancho: Val| Node {
        width: ancho,
        height: px(64),
        padding: UiRect::horizontal(px(16)),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::all(px(14)),
        align_items: AlignItems::Center,
        column_gap: px(14),
        ..default()
    };

    padre
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(12),
            row_gap: px(10),
            ..default()
        })
        .with_children(|rejilla| {
            for (i, opcion) in turno.opciones.iter().enumerate() {
                let Respuesta::Acusar { familia, variante } = opcion else {
                    continue;
                };
                let id = variante.as_ref().unwrap_or(familia);
                let nombre = contenido.carta(id).map_or("", |carta| &carta.nombre);
                rejilla
                    .spawn(boton(
                        Accion::Responder(opcion.clone()),
                        nodo(px(324)),
                        tinte(opcion),
                    ))
                    .with_children(|boton| {
                        let tecla = (i + 1).to_string();
                        boton.spawn(arte.texto(&tecla, Letra::Fuerte, 20.0, ORO));
                        boton.spawn(arte.texto(nombre, Letra::Fuerte, 23.0, HUESO));
                    });
            }
        });
    if turno.se_puede_pasar {
        let pasar = Respuesta::DejarPasar;
        padre
            .spawn(boton(
                Accion::Responder(pasar.clone()),
                Node {
                    justify_content: JustifyContent::Center,
                    ..nodo(percent(100))
                },
                tinte(&pasar),
            ))
            .with_child(arte.texto("Tiene razón, lo dejo pasar", Letra::Fuerte, 23.0, HUESO));
    }
}

fn reaccion(
    padre: &mut ChildSpawnerCommands,
    arte: &Arte,
    contenido: &Contenido,
    partida: &Partida,
    resultado: Resultado,
) {
    let frase = &partida.combate.turno().frase;
    let falacia = frase.variante.as_ref().or(frase.familia.as_ref());
    let falacia = falacia.and_then(|id| contenido.carta(id));
    let pista = frase.pista.clone();
    let (titulo, color, detalle) = match resultado {
        Resultado::Acierto => (
            falacia.map_or("¡Cazada!".into(), |f| format!("¡{}!", f.nombre)),
            VERDE,
            falacia.map_or(String::new(), |f| f.que_hace.clone()),
        ),
        Resultado::BienPasada => ("Bien visto".into(), VERDE, "Ahí no había trampa.".into()),
        Resultado::SeCrece => ("Te la ha colado".into(), ROJO, pista),
        Resultado::Fallo { vidas_perdidas: 2 } => ("Pierdes dos vidas".into(), ROJO, pista),
        Resultado::Fallo { .. } => ("Pierdes una vida".into(), ROJO, pista),
        Resultado::Senuelo => ("El golpe, para el señuelo".into(), ORO, pista),
    };

    padre
        .spawn((panel(color), BackgroundColor(NOCHE.with_alpha(0.94))))
        .with_children(|panel| {
            panel.spawn(arte.texto(&titulo, Letra::Titulo, 27.0, color.lighter(0.12)));
            panel.spawn(arte.texto(&detalle, Letra::Normal, 23.0, HUESO));
            panel
                .spawn(Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(20),
                    ..default()
                })
                .with_children(|pie| {
                    pie.spawn((
                        Node {
                            flex_shrink: 1.0,
                            ..default()
                        },
                        arte.texto(
                            &format!("«{}»", partida.replica),
                            Letra::Cursiva,
                            23.0,
                            HUESO,
                        ),
                    ));
                    let seguir = match partida.combate.estado() {
                        Estado::EnJuego => "Sigue",
                        _ => "¿Y ahora?",
                    };
                    pie.spawn(boton_dorado(arte, seguir, Accion::Seguir));
                });
        });
}

fn panel(borde: Color) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(26), px(16)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(18)),
            ..default()
        },
        BorderColor::all(borde),
        sombra(),
    )
}

fn cartas(padre: &mut ChildSpawnerCommands, arte: &Arte, contenido: &Contenido, partida: &Partida) {
    let combate = &partida.combate;
    let activos = combate.activos();
    for (i, en_mano) in combate.mano().iter().enumerate() {
        let Some(carta) = contenido.carta(&en_mano.id) else {
            continue;
        };
        let activa = en_mano.usada && activos.contains(&en_mano.efecto);
        let disponible = partida.fase == Fase::Turno && combate.se_puede_usar(i);
        let nota = match en_mano.efecto {
            _ if activa => Some("En marcha"),
            _ if en_mano.usada => Some("Usada"),
            _ if partida.fase != Fase::Turno || disponible => None,
            Efecto::Brebaje => Some("Aún tienes todas las vidas"),
            Efecto::VueltaAEmpezar => Some("Antes usa otro poder"),
            _ => None,
        };
        let nodo = Node {
            width: px(389),
            height: percent(100),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(16)),
            align_items: AlignItems::Center,
            column_gap: px(14),
            ..default()
        };
        let tinte = Tinte {
            fondo: NOCHE,
            borde: match (activa, disponible) {
                (true, _) => VERDE,
                (_, true) => ORO,
                _ => HUESO.with_alpha(0.25),
            },
        };
        let mut boton = padre.spawn(boton(Accion::UsarCarta(i), nodo, tinte));
        if !disponible {
            boton.insert(InteractionDisabled);
        }
        boton.with_children(|cara| {
            cara_de_carta(cara, arte, carta, 112.0, nota, en_mano.usada && !activa);
        });
    }
}

fn aviso(padre: &mut ChildSpawnerCommands, arte: &Arte, partida: &Partida) {
    let Some(aviso) = &partida.aviso else {
        return;
    };
    padre
        .spawn((
            Node {
                padding: UiRect::axes(px(20), px(8)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(TINTA.with_alpha(0.92)),
            BorderColor::all(ORO),
        ))
        .with_child(arte.texto(aviso, Letra::Fuerte, 21.0, ORO));
}

fn mover_reloj(
    reloj: Res<Reloj>,
    partida: Res<Partida>,
    barra: Single<(&mut Node, &mut BackgroundColor), With<BarraReloj>>,
) {
    let queda = if partida.fase == Fase::Turno && reloj.total > 0.0 {
        (reloj.queda / reloj.total).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (mut nodo, mut color) = barra.into_inner();
    nodo.width = percent(queda * 100.0);
    color.set_if_neq(BackgroundColor(if queda < 0.3 { ROJO } else { ORO }));
}

/// El enemigo respira siempre, tiembla cuando se le caza y sale disparado al marcharse.
fn animar_retrato(
    tiempo: Res<Time>,
    partida: Option<Res<Partida>>,
    mut retratos: Query<(&mut Retrato, &mut UiTransform)>,
) {
    let Some(partida) = partida else {
        return;
    };
    let ahora = tiempo.elapsed_secs();
    // Cuanto más furioso, más deprisa respira.
    let ritmo = match partida.gesto() {
        Gesto::Sereno => 1.6,
        Gesto::Picado => 2.6,
        Gesto::Furioso => 5.0,
        Gesto::Triunfal => 7.0,
    };
    for (mut retrato, mut forma) in &mut retratos {
        if retrato.golpes != partida.golpes {
            retrato.golpes = partida.golpes;
            retrato.sacudida = 1.0;
        }
        retrato.sacudida = (retrato.sacudida - tiempo.delta_secs() * 1.8).max(0.0);

        let mut x = (ahora * 55.0).sin() * 16.0 * retrato.sacudida;
        let mut y = (ahora * ritmo).sin() * 5.0;
        let mut giro = (ahora * ritmo * 0.5).sin() * 1.2;
        if let Some(desde) = &mut retrato.se_va {
            *desde += tiempo.delta_secs();
            // Se queda un momento gritando y luego arranca.
            let marcha = (*desde - 1.6).max(0.0);
            x += (ahora * 60.0).sin() * 5.0 - marcha * marcha * 700.0;
            y -= (marcha * 14.0).sin().abs() * 30.0;
            giro -= (marcha * 30.0).min(14.0);
        }
        forma.translation = Val2::px(x, y);
        forma.rotation = Rot2::degrees(giro);
    }
}
