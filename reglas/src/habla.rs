//! Cómo habla un personaje: convierte una frase en pasos, letra a letra, con sus pausas,
//! su entonación y sus titubeos.
//!
//! Aquí no se sabe si la frase tiene trampa, y es a propósito: así la forma de hablar
//! nunca puede delatarla.

use crate::{azar::Azar, combate::Animo};
use serde::Deserialize;

/// La manera de hablar de cada personaje.
#[derive(Clone, Debug, Deserialize)]
pub struct Voz {
    pub letras_por_segundo: f32,
    /// Cuánto alarga los silencios: 1 es lo normal; menos, atropellado; más, solemne.
    pub pausas: f32,
    /// Cuánto varía el ritmo de una letra a otra, de 0 a 1.
    pub variacion: f32,
    /// Probabilidad de atascarse en una frase cuando está sereno.
    pub titubeos: f32,
    /// Lo que suelta mientras busca la palabra.
    pub muletillas: Vec<String>,
    /// Tonos de voz, en hercios. Con varios, cambia de uno a otro en cada oración.
    pub tonos: Vec<f32>,
}

/// El sonido de una letra.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sonido {
    pub letra: char,
    pub tono: f32,
    pub fuerza: f32,
    pub dura: f32,
}

/// Lo que se ve en un instante, y durante cuánto tiempo.
#[derive(Clone, Debug, PartialEq)]
pub struct Paso {
    /// Hasta qué byte del texto se ha dicho.
    pub hasta: usize,
    /// Un tartamudeo o una muletilla, que aparece ahí y luego se borra.
    pub extra: String,
    pub dura: f32,
    pub sonido: Option<Sonido>,
}

/// Cómo cambia el enfado la forma de hablar.
struct Humor {
    velocidad: f32,
    pausas: f32,
    titubeos: f32,
    tono: f32,
}

impl Humor {
    fn de(animo: Animo) -> Self {
        let (velocidad, pausas, titubeos, tono) = match animo {
            Animo::Sereno => (1.0, 1.0, 1.0, 1.0),
            Animo::Picado => (1.25, 0.75, 1.5, 1.07),
            Animo::Furioso => (1.6, 0.45, 2.5, 1.18),
        };
        Self {
            velocidad,
            pausas,
            titubeos,
            tono,
        }
    }
}

/// Palabras ante las que se toma un poco de aire, aunque no haya coma.
const ANTES_DE_RESPIRAR: [&str; 8] = [
    "pero", "porque", "pues", "así", "aunque", "luego", "entonces", "y",
];

fn cierra_oracion(letra: char) -> bool {
    matches!(letra, '.' | '?' | '!' | '…')
}

fn pausa_tras(letra: char) -> f32 {
    match letra {
        ',' => 0.20,
        ';' | ':' => 0.28,
        '.' | '?' | '!' => 0.42,
        '…' => 0.70,
        _ => 0.0,
    }
}

/// Lo que cuesta decir una letra, comparado con una normal.
fn peso(letra: char) -> f32 {
    match letra {
        'á' | 'é' | 'í' | 'ó' | 'ú' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú' => 1.5,
        'a' | 'e' | 'i' | 'o' | 'u' => 1.1,
        letra if letra.is_whitespace() => 0.7,
        letra if letra.is_alphanumeric() => 0.9,
        _ => 0.4,
    }
}

/// Una oración: desde dónde, hasta dónde y cómo acaba.
struct Oracion {
    desde: usize,
    hasta: usize,
    final_: char,
}

fn oraciones(texto: &str) -> Vec<Oracion> {
    let mut lista = Vec::new();
    let mut desde = 0;
    let mut letras = texto.char_indices().peekable();
    while let Some((i, letra)) = letras.next() {
        let acaba = letras.peek().is_none_or(|(_, otra)| otra.is_whitespace());
        let ultima = letras.peek().is_none();
        if ultima || (cierra_oracion(letra) && acaba) {
            lista.push(Oracion {
                desde,
                hasta: i + letra.len_utf8(),
                final_: letra,
            });
            desde = i + letra.len_utf8();
        }
    }
    lista
}

/// Prepara la frase entera.
pub fn decir(texto: &str, voz: &Voz, animo: Animo, azar: &mut Azar) -> Vec<Paso> {
    let humor = Humor::de(animo);
    let base = 1.0 / (voz.letras_por_segundo * humor.velocidad);
    let silencio = voz.pausas * humor.pausas;
    let primera_voz = azar.indice(voz.tonos.len().max(1));
    let atascos = elegir_atascos(texto, voz, animo, humor.titubeos, azar);
    let mut pasos: Vec<Paso> = Vec::new();

    for (n, oracion) in oraciones(texto).into_iter().enumerate() {
        let tono = voz
            .tonos
            .get((primera_voz + n) % voz.tonos.len().max(1))
            .copied()
            .unwrap_or(140.0)
            * humor.tono;
        let largo = (oracion.hasta - oracion.desde) as f32;

        for (i, letra) in texto[oracion.desde..oracion.hasta].char_indices() {
            let inicio = oracion.desde + i;
            let fin = inicio + letra.len_utf8();
            let (altura, fuerza) = entonar(oracion.final_, i as f32 / largo);
            let vaiven = 1.0 + voz.variacion * (azar.indice(201) as f32 / 100.0 - 1.0);
            let dura = base * peso(letra) * vaiven;
            let sonido = |letra: char, dura: f32| {
                letra.is_alphanumeric().then_some(Sonido {
                    letra,
                    tono: tono * altura * (0.97 + 0.06 * vaiven.fract()),
                    fuerza,
                    dura,
                })
            };

            if empieza_palabra(texto, inicio) {
                let palabra: &str = texto[inicio..].split_whitespace().next().unwrap_or("");
                let sin_signos = palabra.trim_matches(|c: char| !c.is_alphanumeric());
                if i > 1 && ANTES_DE_RESPIRAR.contains(&sin_signos) {
                    alargar(&mut pasos, 0.08 * silencio);
                }
                if let Some((_, atasco)) = atascos.iter().find(|(donde, _)| *donde == inicio) {
                    atascarse(&mut pasos, inicio, atasco, base, |letra| {
                        sonido(letra, base)
                    });
                }
            }

            let acaba = texto[fin..].chars().next().is_none_or(char::is_whitespace);
            // Al final del todo no hace falta esperar: ya le toca al jugador.
            let pausa = if acaba && fin < texto.len() {
                pausa_tras(letra) * silencio
            } else {
                0.0
            };
            pasos.push(Paso {
                hasta: fin,
                extra: String::new(),
                dura: dura + pausa,
                sonido: sonido(letra, dura),
            });
        }
    }
    pasos
}

/// Tono y volumen según cómo acaba la oración y por dónde va, de 0 a 1.
fn entonar(final_: char, parte: f32) -> (f32, f32) {
    match final_ {
        // La pregunta sube al final.
        '?' => (1.0 + 0.45 * ((parte - 0.65) / 0.35).max(0.0), 1.0),
        '!' => (1.16 - 0.08 * parte, 1.35),
        // La duda se va apagando.
        '…' => (1.0 - 0.15 * parte, 1.0 - 0.4 * parte),
        _ => (1.05 - 0.14 * parte, 1.0),
    }
}

fn empieza_palabra(texto: &str, inicio: usize) -> bool {
    !texto[inicio..].starts_with(char::is_whitespace)
        && texto[..inicio]
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace)
}

fn alargar(pasos: &mut [Paso], cuanto: f32) {
    if let Some(ultimo) = pasos.last_mut() {
        ultimo.dura += cuanto;
    }
}

enum Atasco {
    /// «Q-q-qué»: repite el arranque de la palabra.
    Tartamudeo(char, usize),
    /// «Esto…»: busca la palabra y luego la encuentra.
    Muletilla(String),
}

fn elegir_atascos(
    texto: &str,
    voz: &Voz,
    animo: Animo,
    factor: f32,
    azar: &mut Azar,
) -> Vec<(usize, Atasco)> {
    let sitios: Vec<(usize, char)> = texto
        .char_indices()
        .filter(|(i, letra)| letra.is_alphabetic() && empieza_palabra(texto, *i))
        .filter(|(i, _)| {
            let palabra = texto[*i..].split_whitespace().next().unwrap_or("");
            palabra.chars().count() >= 4
        })
        .collect();
    let intentos = if animo == Animo::Furioso { 2 } else { 1 };
    let mut atascos: Vec<(usize, Atasco)> = Vec::new();
    for _ in 0..intentos {
        if !azar.ocurre(voz.titubeos * factor) {
            continue;
        }
        let Some(&(donde, letra)) = azar.elige(&sitios) else {
            continue;
        };
        if atascos.iter().any(|(otro, _)| *otro == donde) {
            continue;
        }
        let muletilla = if azar.ocurre(0.4) {
            azar.elige(&voz.muletillas).cloned()
        } else {
            None
        };
        let atasco = match muletilla {
            Some(muletilla) => Atasco::Muletilla(muletilla),
            None => Atasco::Tartamudeo(letra, 1 + azar.indice(2)),
        };
        atascos.push((donde, atasco));
    }
    atascos
}

fn atascarse(
    pasos: &mut Vec<Paso>,
    donde: usize,
    atasco: &Atasco,
    base: f32,
    sonido: impl Fn(char) -> Option<Sonido>,
) {
    let mut paso = |extra: String, dura: f32, sonido: Option<Sonido>| {
        pasos.push(Paso {
            hasta: donde,
            extra,
            dura,
            sonido,
        });
    };
    match atasco {
        Atasco::Tartamudeo(letra, veces) => {
            let mut extra = String::new();
            for _ in 0..*veces {
                extra.push(*letra);
                extra.push('-');
                paso(extra.clone(), base * 3.0, sonido(*letra));
            }
        }
        Atasco::Muletilla(muletilla) => {
            let mut extra = String::new();
            for letra in muletilla.chars() {
                extra.push(letra);
                paso(extra.clone(), base * 1.3, sonido(letra));
            }
            paso(extra.clone(), base * 9.0, None);
            // Se arrepiente y lo borra deprisa.
            while extra.pop().is_some() {
                paso(extra.clone(), base * 0.4, None);
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::datos::Datos;

    fn voz(titubeos: f32) -> Voz {
        Voz {
            letras_por_segundo: 20.0,
            pausas: 1.0,
            variacion: 0.0,
            titubeos,
            muletillas: vec!["esto…".into()],
            tonos: vec![100.0, 200.0],
        }
    }

    fn total(pasos: &[Paso]) -> f32 {
        pasos.iter().map(|paso| paso.dura).sum()
    }

    /// Lo que tarda el paso que acaba en ese trozo del texto.
    fn tras(texto: &str, trozo: &str, voz: &Voz) -> f32 {
        let hasta = texto.find(trozo).unwrap() + trozo.len();
        let pasos = decir(texto, voz, Animo::Sereno, &mut Azar::nuevo(1));
        pasos.iter().find(|paso| paso.hasta == hasta).unwrap().dura
    }

    #[test]
    fn todas_las_frases_se_dicen_enteras_y_en_orden() {
        let datos = Datos::cargar();
        let voz = &datos.enemigos[0].voz;
        for (i, frase) in datos.frases.iter().enumerate() {
            for animo in [Animo::Sereno, Animo::Picado, Animo::Furioso] {
                let mut azar = Azar::nuevo(i as u64);
                let pasos = decir(&frase.texto, voz, animo, &mut azar);
                let ultimo = pasos.last().unwrap();
                assert_eq!(
                    (ultimo.hasta, ultimo.extra.as_str()),
                    (frase.texto.len(), "")
                );
                for par in pasos.windows(2) {
                    assert!(par[0].hasta <= par[1].hasta, "{}", frase.id);
                }
                for paso in &pasos {
                    assert!(paso.dura > 0.0, "{}", frase.id);
                    assert!(frase.texto.is_char_boundary(paso.hasta), "{}", frase.id);
                }
                let segundos = total(&pasos);
                assert!((0.5..13.0).contains(&segundos), "{}: {segundos}", frase.id);
            }
        }
    }

    #[test]
    fn respira_en_los_signos_y_mas_cuanto_mas_fuertes() {
        let texto = "Mira, amigo. Verás… te cuento";
        let voz = voz(0.0);
        let coma = tras(texto, "Mira,", &voz);
        let punto = tras(texto, "amigo.", &voz);
        let suspense = tras(texto, "Verás…", &voz);
        assert!(tras(texto, "Mir", &voz) < coma && coma < punto && punto < suspense);
    }

    #[test]
    fn no_se_para_en_los_puntos_que_van_dentro_de_un_numero() {
        let voz = voz(0.0);
        assert!(tras("Son 1.500 euros", "1.", &voz) < 0.1);
    }

    #[test]
    fn cuanto_mas_enfadado_mas_deprisa() {
        let texto = "Tú deja que le pongan piña a la pizza. Luego será en la paella.";
        let segundos = |animo| total(&decir(texto, &voz(0.0), animo, &mut Azar::nuevo(1)));
        assert!(segundos(Animo::Furioso) < segundos(Animo::Picado));
        assert!(segundos(Animo::Picado) < segundos(Animo::Sereno));
    }

    #[test]
    fn la_pregunta_acaba_mas_aguda_y_la_afirmacion_mas_grave() {
        let tono = |texto: &str| {
            let pasos = decir(texto, &voz(0.0), Animo::Sereno, &mut Azar::nuevo(1));
            let tonos: Vec<f32> = pasos.iter().filter_map(|p| Some(p.sonido?.tono)).collect();
            (tonos[0], *tonos.last().unwrap())
        };
        let (empieza, acaba) = tono("Quieres venir a cenar?");
        assert!(acaba > empieza);
        let (empieza, acaba) = tono("Quiero ir a cenar.");
        assert!(acaba < empieza);
    }

    #[test]
    fn cada_oracion_la_dice_otra_voz() {
        let pasos = decir(
            "Hola. Adiós.",
            &voz(0.0),
            Animo::Sereno,
            &mut Azar::nuevo(1),
        );
        let tonos: Vec<f32> = pasos.iter().filter_map(|p| Some(p.sonido?.tono)).collect();
        let razon = tonos[0].max(*tonos.last().unwrap()) / tonos[0].min(*tonos.last().unwrap());
        assert!(razon > 1.5);
    }

    #[test]
    fn los_titubeos_aparecen_y_se_borran() {
        let texto = "Este jamón es el mejor del mercado.";
        let mut vistos = [false; 2];
        for semilla in 0..40 {
            let pasos = decir(texto, &voz(1.0), Animo::Sereno, &mut Azar::nuevo(semilla));
            assert!(pasos.iter().any(|paso| !paso.extra.is_empty()));
            vistos[0] |= pasos.iter().any(|paso| paso.extra.ends_with('-'));
            vistos[1] |= pasos.iter().any(|paso| paso.extra == "esto…");
            assert_eq!(pasos.last().unwrap().extra, "");
        }
        assert_eq!(vistos, [true; 2]);
        let calmado = decir(texto, &voz(0.0), Animo::Sereno, &mut Azar::nuevo(1));
        assert!(calmado.iter().all(|paso| paso.extra.is_empty()));
    }
}
