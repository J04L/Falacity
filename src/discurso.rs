//! Lo que se está diciendo ahora mismo: avanza letra a letra, suena y se enseña en pantalla.
//! Solo habla uno a la vez, así que empezar un discurso corta el anterior.

use crate::{Accion, Pantalla, estilo::*, voz};
use bevy::{prelude::*, ui::UiSystems, ui_widgets::Button};
use reglas::{
    azar::Azar,
    combate::Animo,
    datos::Enemigo,
    habla::{Paso, decir},
};
use std::ops::Range;

#[derive(Resource)]
pub struct Discurso {
    pasos: Vec<Paso>,
    siguiente: usize,
    /// Lo que falta para el paso siguiente, en segundos.
    falta: f32,
    /// Por cuánto se acelera, por culpa de los poderes.
    pub prisa: f32,
    /// Hasta qué byte del texto se ha dicho.
    pub dicho: usize,
    extra: String,
    /// Cuánto tiemblan las palabras, en píxeles.
    temblor: f32,
    /// De 0 a 1: se dispara con cada sílaba, para mover al personaje.
    pub boca: f32,
}

impl Default for Discurso {
    fn default() -> Self {
        Self {
            pasos: Vec::new(),
            siguiente: 0,
            falta: 0.0,
            prisa: 1.0,
            dicho: 0,
            extra: String::new(),
            temblor: 0.0,
            boca: 0.0,
        }
    }
}

impl Discurso {
    /// Empieza a hablar tras `espera` segundos.
    pub fn empezar(
        &mut self,
        texto: &str,
        quien: &Enemigo,
        animo: Animo,
        espera: f32,
        azar: &mut Azar,
    ) {
        *self = Self {
            pasos: decir(texto, &quien.voz, animo, azar),
            falta: espera,
            temblor: match animo {
                Animo::Sereno => 0.0,
                Animo::Picado => 0.6,
                Animo::Furioso => 1.8,
            },
            ..default()
        };
    }

    pub fn terminado(&self) -> bool {
        self.siguiente >= self.pasos.len()
    }

    /// Enseña de golpe todo lo que queda.
    pub fn terminar(&mut self) {
        self.siguiente = self.pasos.len();
        self.dicho = self.pasos.last().map_or(0, |paso| paso.hasta);
        self.extra.clear();
    }

    /// Se salta la espera inicial.
    pub fn arrancar(&mut self) {
        if self.siguiente == 0 {
            self.falta = 0.0;
        }
    }
}

#[derive(Resource, Default)]
struct Silencio(bool);

/// Una palabra de un texto hablado. Su hijo es el trozo que aún no se ha dicho: es
/// invisible, pero ocupa su sitio para que las líneas no bailen.
#[derive(Component)]
struct Palabra {
    texto: String,
    desde: usize,
}

/// Marca las palabras que se están diciendo ahora.
#[derive(Component)]
struct EnDirecto;

#[derive(Component)]
struct IconoVoz;

pub fn plugin(app: &mut App) {
    app.init_resource::<Discurso>()
        .init_resource::<Silencio>()
        .add_systems(Startup, voz::preparar)
        .add_systems(PreUpdate, avanzar)
        .add_systems(Update, (silenciar, pintar_icono).chain())
        .add_systems(PostUpdate, mostrar.before(UiSystems::Prepare));
}

fn avanzar(tiempo: Res<Time>, silencio: Res<Silencio>, mut discurso: ResMut<Discurso>) {
    let discurso = &mut *discurso;
    // Tras un tirón o una pestaña en segundo plano, no suelta la frase de golpe.
    let delta = tiempo.delta_secs().min(0.05);
    discurso.boca = (discurso.boca - delta * 9.0).max(0.0);
    if discurso.terminado() {
        return;
    }
    discurso.falta -= delta * discurso.prisa;
    while discurso.falta <= 0.0
        && let Some(paso) = discurso.pasos.get(discurso.siguiente)
    {
        discurso.dicho = paso.hasta;
        discurso.extra.clone_from(&paso.extra);
        discurso.falta += paso.dura;
        discurso.siguiente += 1;
        if let Some(sonido) = paso.sonido {
            discurso.boca = 1.0;
            if !silencio.0 {
                voz::sonar(sonido, discurso.prisa);
            }
        }
    }
}

/// Un texto dicho por un personaje, palabra a palabra.
pub struct Dicho<'a> {
    pub texto: &'a str,
    pub letra: Letra,
    pub cuerpo: f32,
    pub color: Color,
    /// Si lo está diciendo ahora, o es algo ya dicho.
    pub en_directo: bool,
    /// Bytes que se marcan en rojo.
    pub marca: Option<Range<usize>>,
    /// A partir de aquí no le dejaron seguir, y se ve apagado.
    pub cortado: Option<usize>,
}

impl Default for Dicho<'_> {
    fn default() -> Self {
        Self {
            texto: "",
            letra: Letra::Normal,
            cuerpo: 28.0,
            color: TINTA,
            en_directo: true,
            marca: None,
            cortado: None,
        }
    }
}

impl Dicho<'_> {
    pub fn pintar(self, padre: &mut ChildSpawnerCommands, arte: &Arte) {
        let mut caja = padre.spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 1.0,
                column_gap: px(self.cuerpo * 0.2),
                row_gap: px(self.cuerpo * 0.08),
                ..default()
            },
            Pickable::IGNORE,
        ));
        caja.with_children(|caja| {
            for palabra in self.texto.split_whitespace() {
                // Las dos son trozos del mismo texto, así que la resta da su posición.
                let desde = palabra.as_ptr() as usize - self.texto.as_ptr() as usize;
                let hasta = desde + palabra.len();
                let marcada = self
                    .marca
                    .as_ref()
                    .is_some_and(|marca| desde < marca.end && hasta > marca.start);
                let color = if marcada { ROJO } else { self.color };
                let apagada = self.cortado.is_some_and(|corte| desde >= corte);
                let color = color.with_alpha(if apagada { 0.62 } else { 1.0 });
                let (visible, oculto) = if self.en_directo {
                    ("", palabra)
                } else {
                    (palabra, "")
                };
                let mut nodo = caja.spawn((
                    Palabra {
                        texto: palabra.to_owned(),
                        desde,
                    },
                    arte.texto(visible, self.letra, self.cuerpo, color),
                    TextLayout::no_wrap(),
                    UiTransform::default(),
                ));
                nodo.with_child((
                    TextSpan::new(oculto),
                    arte.letra(self.letra, self.cuerpo),
                    TextColor(Color::NONE),
                ));
                if self.en_directo {
                    nodo.insert(EnDirecto);
                }
            }
        });
    }
}

fn mostrar(
    tiempo: Res<Time>,
    discurso: Res<Discurso>,
    mut palabras: Query<(&Palabra, &mut Text, &mut UiTransform, &Children), With<EnDirecto>>,
    mut ocultos: Query<&mut TextSpan>,
) {
    let ahora = tiempo.elapsed_secs();
    for (palabra, mut texto, mut forma, hijos) in &mut palabras {
        let dichos = discurso.dicho.saturating_sub(palabra.desde);
        let (dicho, falta) = palabra
            .texto
            .split_at_checked(dichos.min(palabra.texto.len()))
            .unwrap_or((&palabra.texto, ""));
        let mut visible = dicho.to_owned();
        if palabra.desde == discurso.dicho {
            visible.insert_str(0, &discurso.extra);
        }
        if texto.0 != visible {
            texto.0 = visible;
            for hijo in hijos {
                if let Ok(mut oculto) = ocultos.get_mut(*hijo) {
                    falta.clone_into(&mut oculto.0);
                }
            }
        }
        if discurso.temblor > 0.0 {
            // Cada palabra tiembla a su aire.
            let fase = palabra.desde as f32 * 1.7;
            forma.translation = Val2::px(
                (ahora * 47.0 + fase).sin() * discurso.temblor * 0.6,
                (ahora * 39.0 + fase * 2.3).sin() * discurso.temblor,
            );
        }
    }
}

/// El botón para quitar o poner la voz.
pub fn boton_voz(padre: &mut ChildSpawnerCommands, x: f32, y: f32) {
    padre
        .spawn((
            Button,
            Accion::Silenciar,
            Node {
                padding: UiRect::all(px(5)),
                ..en(x, y, 44.0, 44.0)
            },
        ))
        .with_child((
            IconoVoz,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            ImageNode::default(),
        ));
}

fn silenciar(
    mut acciones: MessageReader<Accion>,
    teclas: Res<ButtonInput<KeyCode>>,
    pantalla: Res<State<Pantalla>>,
    mut silencio: ResMut<Silencio>,
) {
    let boton = acciones.read().any(|accion| *accion == Accion::Silenciar);
    let tecla = teclas.just_pressed(KeyCode::KeyM) && *pantalla.get() != Pantalla::Carga;
    if boton || tecla {
        silencio.0 = !silencio.0;
    }
}

fn pintar_icono(
    arte: Res<Arte>,
    silencio: Res<Silencio>,
    mut iconos: Query<&mut ImageNode, With<IconoVoz>>,
) {
    let imagen = if silencio.0 {
        &arte.voz_muda
    } else {
        &arte.voz
    };
    for mut icono in &mut iconos {
        if icono.image != *imagen {
            icono.image = imagen.clone();
        }
    }
}
