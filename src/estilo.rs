//! El aspecto común: colores, letras, imágenes, botones y el ajuste a la ventana.

use crate::{Accion, Contenido, Pantalla};
use bevy::{
    asset::UntypedAssetId,
    picking::hover::Hovered,
    platform::collections::HashMap,
    prelude::*,
    text::LineHeight,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button},
    window::PrimaryWindow,
};
use reglas::datos::Falacia;

pub const TINTA: Color = Color::srgb(0.10, 0.06, 0.15);
pub const NOCHE: Color = Color::srgb(0.17, 0.10, 0.27);
pub const HUESO: Color = Color::srgb(0.97, 0.93, 0.84);
pub const ORO: Color = Color::srgb(0.94, 0.74, 0.33);
pub const ROJO: Color = Color::srgb(0.86, 0.23, 0.27);
pub const VERDE: Color = Color::srgb(0.30, 0.72, 0.52);

/// Todas las pantallas se diseñan para este tamaño y se escalan a la ventana.
pub const ANCHO: f32 = 1280.0;
pub const ALTO: f32 = 720.0;

#[derive(Clone, Copy)]
pub enum Letra {
    Titulo,
    Normal,
    Fuerte,
    Cursiva,
}

/// Letras e imágenes, cargadas al empezar para que nada aparezca a medias.
#[derive(Resource)]
pub struct Arte {
    letras: [Handle<Font>; 4],
    escena: Handle<Image>,
    pub rayos: Handle<Image>,
    pub voz: Handle<Image>,
    pub voz_muda: Handle<Image>,
    pub vida: Handle<Image>,
    pub vida_rota: Handle<Image>,
    cartas: HashMap<String, Handle<Image>>,
    enemigos: HashMap<(String, Gesto), Handle<Image>>,
}

/// Las caras de un enemigo. Cada una es una imagen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesto {
    Sereno,
    Picado,
    Furioso,
    Triunfal,
}

impl Gesto {
    const TODOS: [(Self, &str); 4] = [
        (Self::Sereno, "sereno"),
        (Self::Picado, "picado"),
        (Self::Furioso, "furioso"),
        (Self::Triunfal, "triunfal"),
    ];
}

impl Arte {
    pub fn letra(&self, letra: Letra, cuerpo: f32) -> TextFont {
        TextFont {
            font: self.letras[letra as usize].clone().into(),
            font_size: FontSize::Px(cuerpo),
            ..default()
        }
    }

    pub fn texto(
        &self,
        texto: &str,
        letra: Letra,
        cuerpo: f32,
        color: Color,
    ) -> impl Bundle + use<> {
        (
            Text::new(texto.to_owned()),
            self.letra(letra, cuerpo),
            TextColor(color),
            LineHeight::RelativeToFont(1.12),
            Pickable::IGNORE,
        )
    }

    pub fn carta(&self, id: &str) -> Handle<Image> {
        self.cartas.get(id).cloned().unwrap_or_default()
    }

    pub fn enemigo(&self, id: &str, gesto: Gesto) -> Handle<Image> {
        self.enemigos
            .get(&(id.to_owned(), gesto))
            .cloned()
            .unwrap_or_default()
    }

    fn sin_cargar(&self) -> impl Iterator<Item = UntypedAssetId> {
        let letras = self.letras.iter().map(|letra| letra.id().untyped());
        let sueltas = [
            &self.escena,
            &self.rayos,
            &self.voz,
            &self.voz_muda,
            &self.vida,
            &self.vida_rota,
        ];
        letras.chain(
            sueltas
                .into_iter()
                .chain(self.cartas.values())
                .chain(self.enemigos.values())
                .map(|imagen| imagen.id().untyped()),
        )
    }
}

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(NOCHE))
        .add_systems(Startup, preparar)
        .add_systems(Update, esperar_carga.run_if(in_state(Pantalla::Carga)))
        .add_systems(Update, (ajustar_a_la_ventana, colorear_botones))
        .add_observer(pulsar);
}

#[derive(Component)]
struct Escena;

#[derive(Component)]
struct AvisoGirar;

fn preparar(mut commands: Commands, servidor: Res<AssetServer>, contenido: Res<Contenido>) {
    let arte = Arte {
        letras: [
            servidor.load("fuentes/Cinzel-Bold.ttf"),
            servidor.load("fuentes/AlegreyaSans-Medium.ttf"),
            servidor.load("fuentes/AlegreyaSans-ExtraBold.ttf"),
            servidor.load("fuentes/AlegreyaSans-MediumItalic.ttf"),
        ],
        escena: servidor.load("escena.png"),
        rayos: servidor.load("rayos.png"),
        voz: servidor.load("iconos/voz.png"),
        voz_muda: servidor.load("iconos/voz_muda.png"),
        vida: servidor.load("iconos/vida.png"),
        vida_rota: servidor.load("iconos/vida_rota.png"),
        cartas: contenido
            .familias
            .iter()
            .flat_map(|familia| familia.versiones())
            .map(|carta| {
                let imagen = servidor.load(format!("cartas/{}.png", carta.id));
                (carta.id.clone(), imagen)
            })
            .collect(),
        enemigos: contenido
            .enemigos
            .iter()
            .flat_map(|enemigo| Gesto::TODOS.map(|gesto| (enemigo.id.clone(), gesto)))
            .map(|(id, (gesto, nombre))| {
                let imagen = servidor.load(format!("enemigos/{id}_{nombre}.png"));
                ((id, gesto), imagen)
            })
            .collect(),
    };

    commands.spawn((Camera2d, Msaa::Off));
    commands.spawn((
        Escena,
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        ImageNode::new(arte.escena.clone()).with_mode(NodeImageMode::Stretch),
        GlobalZIndex(-1),
        Pickable::IGNORE,
    ));
    commands.spawn((
        AvisoGirar,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            padding: UiRect::all(px(40)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        BackgroundColor(NOCHE),
        GlobalZIndex(10),
        children![(
            arte.texto(
                "Tres cabezas no caben en vertical. Gira la pantalla o ensancha la ventana.",
                Letra::Fuerte,
                38.0,
                ORO,
            ),
            TextLayout::justify(Justify::Center),
        )],
    ));
    commands.insert_resource(arte);
}

fn esperar_carga(
    arte: Res<Arte>,
    servidor: Res<AssetServer>,
    mut siguiente: ResMut<NextState<Pantalla>>,
) {
    // Si algo no carga, se sigue igualmente: es mejor un hueco que una pantalla en blanco.
    let listo = arte.sin_cargar().all(|id| {
        servidor.is_loaded(id)
            || servidor
                .get_load_state(id)
                .is_some_and(|estado| estado.is_failed())
    });
    if listo {
        siguiente.set(Pantalla::Titulo);
    }
}

fn ajustar_a_la_ventana(
    ventana: Single<&Window, With<PrimaryWindow>>,
    mut escala: ResMut<UiScale>,
    mut escena: Single<&mut Node, (With<Escena>, Without<AvisoGirar>)>,
    mut aviso: Single<&mut Node, With<AvisoGirar>>,
    mut anterior: Local<Vec2>,
) {
    let tamano = ventana.size();
    if tamano == *anterior || tamano.min_element() <= 0.0 {
        return;
    }
    *anterior = tamano;

    let vertical = tamano.x < tamano.y;
    escala.0 = if vertical {
        tamano.x / 600.0
    } else {
        (tamano.x / ANCHO).min(tamano.y / ALTO)
    };
    aviso.display = if vertical {
        Display::Flex
    } else {
        Display::None
    };

    // El fondo cubre toda la ventana. Si es muy ancha, se estira a lo ancho en vez de
    // recortarse, para que el friso y la mesa sigan detrás del marcador y las cartas.
    let visible = tamano / escala.0;
    let fondo = Vec2::new(visible.x.max(visible.y * ANCHO / ALTO), visible.y);
    escena.width = px(fondo.x);
    escena.height = px(fondo.y);
    escena.left = px((visible.x - fondo.x) / 2.0);
    escena.top = px((visible.y - fondo.y) / 2.0);
}

/// La raíz de una pantalla: un tablero de 1280 × 720 centrado, que se borra al salir de ella.
pub fn tablero(pantalla: Pantalla) -> impl Bundle {
    (
        DespawnOnExit(pantalla),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}

pub fn lienzo() -> Node {
    Node {
        width: px(ANCHO),
        height: px(ALTO),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Un nodo colocado en un punto fijo del tablero.
pub fn en(x: f32, y: f32, ancho: f32, alto: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(ancho),
        height: px(alto),
        ..default()
    }
}

pub fn sombra() -> BoxShadow {
    BoxShadow::new(Color::BLACK.with_alpha(0.45), px(0), px(6), px(0), px(14))
}

/// Los colores de un botón en reposo. Al pasar por encima o pulsarlo se aclara.
#[derive(Component, Clone, Copy)]
pub struct Tinte {
    pub fondo: Color,
    pub borde: Color,
}

pub fn boton(accion: Accion, nodo: Node, tinte: Tinte) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        accion,
        nodo,
        tinte,
        BackgroundColor(tinte.fondo),
        BorderColor::all(tinte.borde),
        UiTransform::default(),
        sombra(),
    )
}

/// El botón dorado, para la acción principal de cada pantalla.
pub fn boton_dorado(arte: &Arte, texto: &str, accion: Accion) -> impl Bundle + use<> {
    let nodo = Node {
        padding: UiRect::axes(px(34), px(12)),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::all(px(14)),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tinte = Tinte {
        fondo: ORO,
        borde: HUESO,
    };
    (
        boton(accion, nodo, tinte),
        children![arte.texto(texto, Letra::Fuerte, 28.0, TINTA)],
    )
}

/// El dibujo, el nombre y el poder de una carta.
pub fn cara_de_carta(
    padre: &mut ChildSpawnerCommands,
    arte: &Arte,
    carta: &Falacia,
    lado: f32,
    nota: Option<&str>,
    apagada: bool,
) {
    let alfa = if apagada { 0.35 } else { 1.0 };
    padre.spawn((
        Node {
            width: px(lado),
            height: px(lado),
            flex_shrink: 0.0,
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BorderColor::all(ORO.with_alpha(alfa)),
        ImageNode::new(arte.carta(&carta.id)).with_color(Color::WHITE.with_alpha(alfa)),
        Pickable::IGNORE,
    ));
    padre
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|textos| {
            let nombre = ORO.with_alpha(alfa.max(0.5));
            textos.spawn(arte.texto(&carta.nombre, Letra::Titulo, 17.0, nombre));
            let poder = HUESO.with_alpha(alfa.max(0.5));
            textos.spawn(arte.texto(&carta.poder.texto, Letra::Normal, 18.0, poder));
            if let Some(nota) = nota {
                textos.spawn(arte.texto(nota, Letra::Fuerte, 17.0, ORO));
            }
        });
}

fn pulsar(
    activado: On<Activate>,
    botones: Query<&Accion, Without<InteractionDisabled>>,
    mut acciones: MessageWriter<Accion>,
) {
    if let Ok(accion) = botones.get(activado.entity) {
        acciones.write(accion.clone());
    }
}

fn colorear_botones(
    mut botones: Query<(
        &Tinte,
        &Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &mut BackgroundColor,
        &mut UiTransform,
    )>,
) {
    for (tinte, encima, pulsado, apagado, mut fondo, mut forma) in &mut botones {
        let (luz, escala) = match (apagado, pulsado, encima.get()) {
            (true, ..) => (0.0, 1.0),
            (_, true, _) => (0.05, 0.97),
            (_, _, true) => (0.14, 1.015),
            _ => (0.0, 1.0),
        };
        fondo.set_if_neq(BackgroundColor(tinte.fondo.mix(&HUESO, luz)));
        if forma.scale.x != escala {
            forma.scale = Vec2::splat(escala);
        }
    }
}
