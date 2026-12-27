//! Une las acciones del jugador con las reglas del combate. Aquí no se pinta nada.

use crate::{Accion, Contenido, MiMazo, Pantalla, estilo::Gesto};
use bevy::prelude::*;
use reglas::{
    azar::Azar,
    combate::{Animo, Combate, Estado, Respuesta, Resultado, Suceso},
    datos::Enemigo,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Fase {
    /// El enemigo se presenta y el jugador mira sus cartas, sin reloj.
    Saludo,
    Turno,
    /// Se ve qué ha pasado con la frase, sin reloj.
    Reaccion(Resultado),
}

#[derive(Resource)]
pub struct Partida {
    pub combate: Combate,
    pub enemigo: Enemigo,
    pub fase: Fase,
    /// Lo que suelta el enemigo tras la respuesta, o al acabar.
    pub replica: String,
    /// Lo que ha hecho la última carta.
    pub aviso: Option<String>,
    /// Cuántas veces se ha llevado un golpe, para sacudir el dibujo.
    pub golpes: u32,
    azar: Azar,
}

impl Partida {
    fn nueva(contenido: &Contenido, mazo: &MiMazo) -> Option<Self> {
        let mut azar = Azar::nuevo(semilla());
        let enemigo = azar.elige(&contenido.enemigos)?.clone();
        let mano = mazo.repartir(contenido, &mut azar);
        let combate = Combate::nuevo(contenido, &enemigo, &mano, azar.clone());
        Some(Self {
            replica: enemigo.saludo.clone(),
            combate,
            enemigo,
            fase: Fase::Saludo,
            aviso: None,
            golpes: 0,
            azar: Azar::nuevo(semilla()),
        })
    }

    pub fn gesto(&self) -> Gesto {
        if self.combate.estado() == Estado::Perdido {
            return Gesto::Triunfal;
        }
        match (&self.fase, self.combate.animo()) {
            (Fase::Reaccion(Resultado::Fallo { .. } | Resultado::SeCrece), _) => Gesto::Triunfal,
            (_, Animo::Sereno) => Gesto::Sereno,
            (_, Animo::Picado) => Gesto::Picado,
            (_, Animo::Furioso) => Gesto::Furioso,
        }
    }

    fn reaccionar(&mut self, resultado: Resultado) {
        let enemigo = &self.enemigo;
        let textos = match resultado {
            Resultado::Acierto if self.combate.animo() == Animo::Furioso => &enemigo.furioso,
            Resultado::Acierto => &enemigo.molesto,
            Resultado::BienPasada => &enemigo.razonables,
            Resultado::SeCrece => &enemigo.crecidas,
            Resultado::Fallo { .. } | Resultado::Senuelo => &enemigo.burlas,
        };
        self.replica = self.azar.elige(textos).cloned().unwrap_or_default();
        if resultado == Resultado::Acierto {
            self.golpes += 1;
        }
        self.aviso = None;
        self.fase = Fase::Reaccion(resultado);
    }

    fn despedirse(&mut self) {
        let textos = match self.combate.estado() {
            Estado::Ganado => &self.enemigo.despedidas,
            _ => &self.enemigo.victorias,
        };
        self.replica = self.azar.elige(textos).cloned().unwrap_or_default();
    }
}

/// El tiempo que queda para contestar. Va aparte porque cambia en cada fotograma.
#[derive(Resource, Default)]
pub struct Reloj {
    pub total: f32,
    pub queda: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Reloj>().add_systems(
        Update,
        (
            empezar.run_if(not(in_state(Pantalla::Combate))),
            (teclado, jugar, correr_reloj)
                .chain()
                .run_if(in_state(Pantalla::Combate)),
        ),
    );
}

fn semilla() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |desde| desde.as_nanos() as u64)
}

fn empezar(
    mut commands: Commands,
    mut acciones: MessageReader<Accion>,
    contenido: Res<Contenido>,
    mazo: Res<MiMazo>,
    mut siguiente: ResMut<NextState<Pantalla>>,
) {
    if acciones.read().any(|accion| *accion == Accion::Jugar)
        && mazo.se_puede_jugar(&contenido)
        && let Some(partida) = Partida::nueva(&contenido, &mazo)
    {
        commands.insert_resource(partida);
        siguiente.set(Pantalla::Combate);
    }
}

fn teclado(
    teclas: Res<ButtonInput<KeyCode>>,
    partida: Res<Partida>,
    mut acciones: MessageWriter<Accion>,
) {
    if partida.fase != Fase::Turno {
        if teclas.any_just_pressed([KeyCode::Enter, KeyCode::Space]) {
            acciones.write(Accion::Seguir);
        }
        return;
    }
    let numeros = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    let opciones = &partida.combate.turno().opciones;
    for (tecla, opcion) in numeros.into_iter().zip(opciones) {
        if teclas.just_pressed(tecla) {
            acciones.write(Accion::Responder(opcion.clone()));
        }
    }
    if teclas.just_pressed(KeyCode::Space) {
        acciones.write(Accion::Responder(Respuesta::DejarPasar));
    }
}

fn jugar(
    mut acciones: MessageReader<Accion>,
    contenido: Res<Contenido>,
    mut partida: ResMut<Partida>,
    mut reloj: ResMut<Reloj>,
    mut siguiente: ResMut<NextState<Pantalla>>,
) {
    for accion in acciones.read() {
        match accion {
            Accion::Seguir if partida.fase != Fase::Turno => {
                if partida.fase != Fase::Saludo && !partida.combate.siguiente() {
                    partida.despedirse();
                    siguiente.set(Pantalla::Fin);
                    continue;
                }
                partida.fase = Fase::Turno;
                let turno = partida.combate.turno();
                *reloj = Reloj {
                    total: turno.segundos,
                    queda: turno.segundos,
                };
                // Solo al desarrollar, para poder probar partidas enteras de forma automática.
                if cfg!(debug_assertions) {
                    info!(
                        "Frase {}: correcta {:?}, opciones {:?}",
                        turno.frase.id,
                        turno.correcta(),
                        turno.opciones
                    );
                }
            }
            Accion::Responder(respuesta) if partida.fase == Fase::Turno => {
                if let Some(resultado) = partida.combate.responder(respuesta) {
                    partida.reaccionar(resultado);
                }
            }
            Accion::UsarCarta(carta) if partida.fase == Fase::Turno => {
                let Some(suceso) = partida.combate.usar_carta(*carta) else {
                    continue;
                };
                partida.aviso = Some(contar(&suceso, &partida, *carta, &contenido));
                if suceso == Suceso::Gallo(true) {
                    partida.golpes += 1;
                }
                // Una carta puede dejar menos tiempo para la frase actual.
                let total = partida.combate.turno().segundos;
                if total != reloj.total {
                    reloj.queda *= total / reloj.total;
                    reloj.total = total;
                }
                if partida.combate.estado() == Estado::Ganado {
                    partida.despedirse();
                    siguiente.set(Pantalla::Fin);
                }
            }
            _ => {}
        }
    }
}

fn contar(suceso: &Suceso, partida: &Partida, carta: usize, contenido: &Contenido) -> String {
    let nombre = |id: &str| contenido.carta(id).map_or("", |c| &c.nombre).to_owned();
    match suceso {
        Suceso::Preparado => {
            let id = &partida.combate.mano()[carta].id;
            format!("{}: en marcha", nombre(id))
        }
        Suceso::QuedanDos => "Quedan dos respuestas. Una es la buena.".into(),
        Suceso::Chivatazo(Respuesta::DejarPasar) => "Un dios dice que lo dejes pasar.".into(),
        Suceso::Chivatazo(Respuesta::Acusar { familia, .. }) => {
            format!("Un dios dice: «{}».", nombre(familia))
        }
        Suceso::Calmado => "Recuperas una vida. Él también respira.".into(),
        Suceso::Gallo(true) => "¡Quiquiriquí! Te culpan a ti y se enfada más.".into(),
        Suceso::Gallo(false) => "¡Quiquiriquí! Le hace gracia y se calma.".into(),
        Suceso::Recuperada(otra) => {
            let id = &partida.combate.mano()[*otra].id;
            format!("Vuelve a tu mano: {}", nombre(id))
        }
    }
}

fn correr_reloj(tiempo: Res<Time>, mut reloj: ResMut<Reloj>, mut partida: ResMut<Partida>) {
    if partida.fase != Fase::Turno {
        return;
    }
    reloj.queda -= tiempo.delta_secs();
    if reloj.queda <= 0.0
        && let Some(resultado) = partida.combate.sin_tiempo()
    {
        partida.reaccionar(resultado);
    }
}
