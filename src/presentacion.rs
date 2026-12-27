//! La entrada del enemigo: silueta, fogonazo, nombre a lo grande y reparto de las tres
//! cartas. Al terminar no hay prisa: el jugador lee sus poderes y empieza cuando quiere.

use crate::{
    Accion, Contenido, Pantalla,
    combate::Retrato,
    discurso::{Dicho, Discurso, boton_voz},
    estilo::*,
    partida::Partida,
};
use bevy::{prelude::*, ui::InteractionDisabled};
use reglas::{azar::Azar, combate::Animo, datos::Falacia};

/// Los momentos de la escena, en segundos.
const REVELACION: f32 = 1.7;
const NOMBRE: f32 = 2.0;
const IMPACTO: f32 = NOMBRE + 0.3;
const CARTAS: f32 = 3.3;
const FINAL: f32 = 4.9;
const SALUDO: f32 = IMPACTO + 0.6;

/// Lo que lleva de escena. Todo lo que se mueve depende solo de este número, así que
/// saltársela es ponerlo al final.
#[derive(Resource, Default)]
struct Momento(f32);

/// Un elemento que entra en escena en su momento.
#[derive(Component, Clone, Copy)]
struct Entra {
    cuando: f32,
    dura: f32,
    como: Como,
}

#[derive(Clone, Copy)]
enum Como {
    /// Cae desde muy grande, como un sello.
    Golpe,
    /// Llega desde esa distancia, en píxeles.
    Desliza(f32, f32),
    /// Se da la vuelta, como una carta.
    Voltea,
}

/// El tablero, que tiembla con los golpes.
#[derive(Component)]
struct Tiembla;

#[derive(Component)]
struct Penumbra;

#[derive(Component)]
struct Fogonazo;

#[derive(Component)]
struct Rayos;

/// Una chispa que sube por detrás del enemigo.
#[derive(Component)]
struct Chispa {
    x: f32,
    desfase: f32,
    ritmo: f32,
}

#[derive(Component)]
struct BotonEmpezar;

pub fn plugin(app: &mut App) {
    app.init_resource::<Momento>()
        .add_systems(OnEnter(Pantalla::Presentacion), montar)
        .add_systems(
            Update,
            (avanzar, (entrar, iluminar, mover_chispas, abrir_boton))
                .chain()
                .run_if(in_state(Pantalla::Presentacion)),
        );
}

fn montar(
    mut commands: Commands,
    arte: Res<Arte>,
    contenido: Res<Contenido>,
    partida: Res<Partida>,
    mut momento: ResMut<Momento>,
    mut discurso: ResMut<Discurso>,
    tiempo: Res<Time>,
) {
    momento.0 = 0.0;
    let enemigo = &partida.enemigo;
    let mut azar = Azar::nuevo(tiempo.elapsed().as_nanos() as u64);
    discurso.empezar(&enemigo.saludo, enemigo, Animo::Sereno, SALUDO, &mut azar);

    let toda_la_ventana = || Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };

    commands
        .spawn(tablero(Pantalla::Presentacion))
        .with_children(|raiz| {
            raiz.spawn((Penumbra, toda_la_ventana(), BackgroundColor(TINTA)));
            raiz.spawn((Tiembla, lienzo(), UiTransform::default()))
                .with_children(|lienzo| {
                    retrato(lienzo, &arte, &enemigo.id);
                    titulo(lienzo, &arte, &partida);
                    lienzo.spawn((
                        en(620.0, 184.0, 620.0, 30.0),
                        entra(CARTAS - 0.2, 0.4, Como::Desliza(60.0, 0.0)),
                        children![arte.texto(
                            "Te han tocado estos poderes. Cada uno se usa una vez.",
                            Letra::Normal,
                            22.0,
                            HUESO,
                        )],
                    ));
                    let mano = partida.combate.mano().iter();
                    for (i, carta) in mano.filter_map(|c| contenido.carta(&c.id)).enumerate() {
                        poder(lienzo, &arte, carta, i as f32);
                    }
                    pie(lienzo, &arte, &enemigo.saludo);
                    boton_voz(lienzo, 1196.0, 14.0);
                });
            raiz.spawn((
                Fogonazo,
                toda_la_ventana(),
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ));
        });
}

fn entra(cuando: f32, dura: f32, como: Como) -> impl Bundle {
    (
        Entra { cuando, dura, como },
        UiTransform::default(),
        Visibility::Hidden,
    )
}

fn retrato(padre: &mut ChildSpawnerCommands, arte: &Arte, enemigo: &str) {
    padre.spawn((
        Rayos,
        en(-340.0, -390.0, 1300.0, 1300.0),
        ImageNode::new(arte.rayos.clone()).with_color(Color::NONE),
        UiTransform::default(),
    ));
    for i in 0..28 {
        let i = i as f32;
        padre.spawn((
            Chispa {
                x: (i * 137.0) % 620.0,
                desfase: (i * 0.618).fract(),
                ritmo: 0.16 + (i * 0.37).fract() * 0.2,
            },
            Node {
                border_radius: BorderRadius::MAX,
                ..en(0.0, 0.0, 5.0 + (i * 0.71).fract() * 6.0, 9.0)
            },
            BackgroundColor(Color::NONE),
        ));
    }
    padre
        .spawn((
            en(10.0, 34.0, 600.0, 573.0),
            entra(0.3, 1.2, Como::Desliza(0.0, 640.0)),
        ))
        .with_child((
            Retrato::default(),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            ImageNode::new(arte.enemigo(enemigo, Gesto::Triunfal)).with_color(Color::BLACK),
            UiTransform::default(),
        ));
}

fn titulo(padre: &mut ChildSpawnerCommands, arte: &Arte, partida: &Partida) {
    let enemigo = &partida.enemigo;
    padre.spawn((
        en(620.0, 24.0, 620.0, 32.0),
        entra(0.5, 0.6, Como::Desliza(80.0, 0.0)),
        children![arte.texto(&enemigo.anuncio, Letra::Cursiva, 25.0, HUESO)],
    ));
    padre.spawn((
        Node {
            align_items: AlignItems::Center,
            ..en(620.0, 54.0, 640.0, 76.0)
        },
        entra(NOMBRE, IMPACTO - NOMBRE, Como::Golpe),
        children![(
            arte.texto(&enemigo.nombre, Letra::Titulo, 66.0, ORO),
            TextLayout::no_wrap(),
            TextShadow {
                offset: Vec2::splat(4.0),
                color: TINTA,
            },
        )],
    ));
    padre.spawn((
        en(620.0, 134.0, 620.0, 36.0),
        entra(IMPACTO + 0.25, 0.4, Como::Desliza(80.0, 0.0)),
        children![arte.texto(
            &format!("{}, {}", enemigo.papel, enemigo.titulo),
            Letra::Fuerte,
            27.0,
            HUESO,
        )],
    ));
}

/// Una carta grande, con la criatura descrita, para leerla con calma.
fn poder(padre: &mut ChildSpawnerCommands, arte: &Arte, carta: &Falacia, i: f32) {
    padre
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(7),
                padding: UiRect::all(px(11)),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(16)),
                ..en(620.0 + i * 210.0, 220.0, 200.0, 370.0)
            },
            BackgroundColor(NOCHE),
            BorderColor::all(ORO),
            sombra(),
            entra(CARTAS + i * 0.3, 0.5, Como::Voltea),
        ))
        .with_children(|cara| {
            cara.spawn((
                Node {
                    width: px(124),
                    height: px(124),
                    flex_shrink: 0.0,
                    border: UiRect::all(px(3)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BorderColor::all(ORO),
                ImageNode::new(arte.carta(&carta.id)),
            ));
            for (texto, letra, cuerpo, color) in [
                (&carta.nombre, Letra::Titulo, 17.0, ORO),
                (&carta.poder.texto, Letra::Normal, 21.0, HUESO),
                (
                    &carta.criatura,
                    Letra::Cursiva,
                    17.0,
                    HUESO.with_alpha(0.75),
                ),
            ] {
                cara.spawn((
                    arte.texto(texto, letra, cuerpo, color),
                    TextLayout::justify(Justify::Center),
                ));
            }
        });
}

/// La barra de abajo, que tapa el corte del dibujo y ocupa todo el ancho de la ventana.
fn pie(padre: &mut ChildSpawnerCommands, arte: &Arte, saludo: &str) {
    padre.spawn((
        Node {
            border: UiRect::top(px(5)),
            ..en(-2000.0, 604.0, 5280.0, 1500.0)
        },
        BackgroundColor(TINTA),
        BorderColor::all(ORO),
    ));
    padre
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(6),
                ..en(40.0, 609.0, 900.0, 111.0)
            },
            entra(SALUDO - 0.3, 0.4, Como::Desliza(-80.0, 0.0)),
        ))
        .with_children(|textos| {
            Dicho {
                texto: saludo,
                letra: Letra::Cursiva,
                cuerpo: 26.0,
                color: HUESO,
                ..default()
            }
            .pintar(textos, arte);
            textos.spawn(arte.texto(
                "Señala la trampa de cada frase, o déjala pasar si tiene razón. Si le cortas antes de que termine, acertar lo enfada el doble, pero fallar te cuesta dos vidas.",
                Letra::Normal,
                20.0,
                ORO,
            ));
        });
    padre
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                ..en(940.0, 609.0, 300.0, 111.0)
            },
            entra(FINAL - 0.4, 0.4, Como::Desliza(0.0, 60.0)),
        ))
        .with_children(|hueco| {
            hueco.spawn((
                BotonEmpezar,
                InteractionDisabled,
                boton_dorado(arte, "¡Que empiece!", Accion::Seguir),
            ));
        });
}

/// Un clic, un toque o una tecla llevan al final. Una vez allí, la tecla empieza la partida.
fn avanzar(
    tiempo: Res<Time>,
    raton: Res<ButtonInput<MouseButton>>,
    dedos: Res<Touches>,
    teclas: Res<ButtonInput<KeyCode>>,
    mut momento: ResMut<Momento>,
    mut discurso: ResMut<Discurso>,
    mut acciones: MessageWriter<Accion>,
) {
    let tecla = teclas.any_just_pressed([KeyCode::Enter, KeyCode::Space]);
    if momento.0 >= FINAL {
        if tecla {
            acciones.write(Accion::Seguir);
        }
        return;
    }
    if tecla || raton.just_pressed(MouseButton::Left) || dedos.any_just_pressed() {
        momento.0 = FINAL;
        discurso.arrancar();
    } else {
        // Un tirón al cargar no debe comerse la entrada.
        momento.0 += tiempo.delta_secs().min(0.05);
    }
}

fn frenando(parte: f32) -> f32 {
    1.0 - (1.0 - parte).powi(3)
}

fn entrar(
    momento: Res<Momento>,
    mut elementos: Query<(&Entra, &mut UiTransform, &mut Visibility)>,
) {
    for (entra, mut forma, mut visible) in &mut elementos {
        let parte = ((momento.0 - entra.cuando) / entra.dura).clamp(0.0, 1.0);
        visible.set_if_neq(if parte > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let falta = 1.0 - frenando(parte);
        let nueva = match entra.como {
            Como::Golpe => UiTransform {
                scale: Vec2::splat(1.0 + 3.0 * (1.0 - parte * parte)),
                ..default()
            },
            Como::Desliza(x, y) => UiTransform::from_translation(Val2::px(x * falta, y * falta)),
            Como::Voltea => UiTransform {
                translation: Val2::px(0.0, 90.0 * falta),
                scale: Vec2::new(frenando(parte), 1.0),
                ..default()
            },
        };
        forma.set_if_neq(nueva);
    }
}

fn iluminar(
    momento: Res<Momento>,
    tiempo: Res<Time>,
    mut penumbra: Single<&mut BackgroundColor, (With<Penumbra>, Without<Fogonazo>)>,
    mut fogonazo: Single<&mut BackgroundColor, With<Fogonazo>>,
    mut rayos: Single<(&mut ImageNode, &mut UiTransform), With<Rayos>>,
    mut retrato: Single<&mut ImageNode, (With<Retrato>, Without<Rayos>)>,
    mut tablero: Single<&mut UiTransform, (With<Tiembla>, Without<Rayos>)>,
) {
    let desde = momento.0 - REVELACION;
    let revelado = desde >= 0.0;
    // Un único fogonazo que se apaga poco a poco, sin parpadeos.
    let luz = if revelado {
        (1.0 - desde / 0.6).max(0.0)
    } else {
        0.0
    };
    fogonazo.0 = HUESO.with_alpha(0.85 * luz * luz);
    penumbra.0 = TINTA.with_alpha(if revelado { 0.62 } else { 0.94 });
    retrato.color = if revelado { Color::WHITE } else { Color::BLACK };
    rayos.0.color = Color::WHITE.with_alpha(if revelado { 0.75 } else { 0.0 });
    rayos.1.rotation = Rot2::radians(tiempo.elapsed_secs() * 0.12);

    let golpe = [REVELACION, IMPACTO]
        .map(|cuando| momento.0 - cuando)
        .into_iter()
        .filter(|desde| *desde >= 0.0)
        .map(|desde| (1.0 - desde / 0.45).max(0.0))
        .fold(0.0, f32::max);
    let ahora = tiempo.elapsed_secs();
    tablero.translation = Val2::px(
        (ahora * 71.0).sin() * 13.0 * golpe,
        (ahora * 83.0).sin() * 9.0 * golpe,
    );
}

fn mover_chispas(
    momento: Res<Momento>,
    tiempo: Res<Time>,
    mut chispas: Query<(&Chispa, &mut Node, &mut BackgroundColor)>,
) {
    if momento.0 < REVELACION {
        return;
    }
    for (chispa, mut nodo, mut color) in &mut chispas {
        let subida = (tiempo.elapsed_secs() * chispa.ritmo + chispa.desfase).fract();
        nodo.left = px(chispa.x + (subida * 9.0 + chispa.desfase * 6.0).sin() * 18.0);
        nodo.top = px(600.0 - subida * 600.0);
        color.0 = ORO.with_alpha((subida * std::f32::consts::PI).sin() * 0.9);
    }
}

fn abrir_boton(
    mut commands: Commands,
    momento: Res<Momento>,
    boton: Query<Entity, (With<BotonEmpezar>, With<InteractionDisabled>)>,
) {
    if momento.0 >= FINAL {
        for boton in &boton {
            commands.entity(boton).remove::<InteractionDisabled>();
        }
    }
}
