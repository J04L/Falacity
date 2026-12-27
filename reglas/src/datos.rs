//! Lo que se lee de `reglas/datos`: falacias, enemigos, frases y números del juego.

use crate::habla::Voz;
use serde::Deserialize;

/// Qué hace el poder de una carta en «Sácalos de quicio».
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Efecto {
    /// El próximo fallo no tiene consecuencias.
    Senuelo,
    /// Cada acierto seguido enfada más, pero un fallo borra el enfado.
    Avalancha,
    /// Baja el aguante, pero queda menos tiempo para contestar.
    GolpeBajo,
    /// Deja dos respuestas, y una es la correcta.
    DosPuertas,
    /// Señala una respuesta, que suele ser la correcta.
    Chivatazo,
    /// El próximo acierto vale doble y el próximo fallo cuesta dos vidas.
    DobleONada,
    /// El enfado no baja durante unas frases.
    Multitud,
    /// Devuelve una vida y baja un poco el enfado.
    Brebaje,
    /// El enfado sube 2 o baja 1, al azar.
    CantoDelGallo,
    /// Recupera el último poder usado.
    VueltaAEmpezar,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Poder {
    pub efecto: Efecto,
    pub texto: String,
}

/// Una falacia concreta y su carta: la base de una familia o una de sus variantes.
#[derive(Clone, Debug, Deserialize)]
pub struct Falacia {
    pub id: String,
    pub nombre: String,
    pub que_hace: String,
    pub ejemplo: String,
    /// De dónde sale la definición.
    pub fuente: String,
    pub criatura: String,
    pub poder: Poder,
}

/// Una falacia con todas sus versiones. Su identificador es el de la carta base.
#[derive(Clone, Debug, Deserialize)]
pub struct Familia {
    pub base: Falacia,
    #[serde(default)]
    pub variantes: Vec<Falacia>,
}

impl Familia {
    pub fn id(&self) -> &str {
        &self.base.id
    }

    pub fn versiones(&self) -> impl Iterator<Item = &Falacia> {
        std::iter::once(&self.base).chain(&self.variantes)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Enemigo {
    pub id: String,
    pub nombre: String,
    pub papel: String,
    /// Lo que se lee antes de su nombre, en la presentación.
    pub anuncio: String,
    /// Su título de leyenda, que va detrás del papel.
    pub titulo: String,
    /// Entre qué valores suele estar su aguante, ambos incluidos.
    pub aguante: (u8, u8),
    pub voz: Voz,
    pub saludo: String,
    pub molesto: Vec<String>,
    pub furioso: Vec<String>,
    pub interrumpido: Vec<String>,
    pub burlas: Vec<String>,
    pub crecidas: Vec<String>,
    pub razonables: Vec<String>,
    pub despedidas: Vec<String>,
    pub victorias: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Frase {
    pub id: String,
    pub enemigo: String,
    #[serde(default)]
    pub contexto: Option<String>,
    pub texto: String,
    /// La falacia que contiene, o nada si es un argumento válido.
    #[serde(default)]
    pub familia: Option<String>,
    #[serde(default)]
    pub variante: Option<String>,
    #[serde(default)]
    pub fragmento: String,
    pub pista: String,
    #[serde(default)]
    pub tienta: Vec<String>,
    #[serde(default)]
    pub evitar: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ajustes {
    pub vidas: u8,
    pub opciones: usize,
    pub segundos_para_contestar: f32,
    pub interrumpir_acierto: u8,
    pub interrumpir_fallo: u8,
    pub aguante_minimo: u8,
    pub aguante_maximo: u8,
    pub probabilidad_fuera_de_rango: f32,
    pub probabilidad_frase_valida: f32,
    pub mazo_minimo: usize,
    pub mazo_maximo: usize,
    pub cartas_por_partida: usize,
    pub ad_hominem_velocidad: f32,
    pub autoridad_probabilidad_de_acertar: f32,
    pub mayoria_frases: u8,
    pub falsa_causa_probabilidad_de_subir: f32,
}

#[derive(Clone, Debug)]
pub struct Datos {
    pub ajustes: Ajustes,
    pub familias: Vec<Familia>,
    pub enemigos: Vec<Enemigo>,
    pub frases: Vec<Frase>,
}

impl Datos {
    /// Lee los datos, que van incluidos en el propio programa. Las pruebas comprueban
    /// que son correctos, así que un error aquí es un fallo de programación.
    pub fn cargar() -> Self {
        fn leer<T: serde::de::DeserializeOwned>(archivo: &str, texto: &str) -> T {
            ron::Options::default()
                .from_str(texto)
                .unwrap_or_else(|error| panic!("{archivo}: {error}"))
        }
        Self {
            ajustes: leer("ajustes.ron", include_str!("../datos/ajustes.ron")),
            familias: leer("falacias.ron", include_str!("../datos/falacias.ron")),
            enemigos: leer("enemigos.ron", include_str!("../datos/enemigos.ron")),
            frases: leer("frases.ron", include_str!("../datos/frases.ron")),
        }
    }

    pub fn familia(&self, id: &str) -> Option<&Familia> {
        self.familias.iter().find(|familia| familia.id() == id)
    }

    /// La familia a la que pertenece una carta, sea la base o una variante.
    pub fn familia_de_carta(&self, carta: &str) -> Option<&Familia> {
        self.familias
            .iter()
            .find(|familia| familia.versiones().any(|version| version.id == carta))
    }

    pub fn carta(&self, id: &str) -> Option<&Falacia> {
        self.familias
            .iter()
            .flat_map(Familia::versiones)
            .find(|carta| carta.id == id)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn hay_diez_cartas_base_con_poderes_distintos() {
        let datos = Datos::cargar();
        assert!(datos.familias.len() >= 10);
        let mut vistos = Vec::new();
        for familia in &datos.familias {
            assert!(!vistos.contains(&familia.base.poder.efecto));
            vistos.push(familia.base.poder.efecto);
        }
    }

    #[test]
    fn los_identificadores_no_se_repiten() {
        let datos = Datos::cargar();
        let cartas = datos.familias.iter().flat_map(Familia::versiones);
        let ids: Vec<&str> = cartas.map(|carta| carta.id.as_str()).collect();
        assert_eq!(ids.len(), ids.iter().collect::<HashSet<_>>().len());
        let ids: Vec<&str> = datos.frases.iter().map(|frase| frase.id.as_str()).collect();
        assert_eq!(ids.len(), ids.iter().collect::<HashSet<_>>().len());
    }

    #[test]
    fn las_frases_son_coherentes() {
        let datos = Datos::cargar();
        for frase in &datos.frases {
            let id = &frase.id;
            assert!(datos.enemigos.iter().any(|e| e.id == frase.enemigo), "{id}");
            assert!(!frase.pista.is_empty(), "{id}");
            for otra in frase.tienta.iter().chain(&frase.evitar) {
                assert!(datos.familia(otra).is_some(), "{id}: no existe {otra}");
                assert_ne!(Some(otra), frase.familia.as_ref(), "{id}");
            }
            assert!(
                frase.tienta.iter().all(|t| !frase.evitar.contains(t)),
                "{id}"
            );
            let Some(familia) = &frase.familia else {
                assert!(
                    frase.variante.is_none() && frase.fragmento.is_empty(),
                    "{id}"
                );
                continue;
            };
            let familia = datos.familia(familia).expect(id);
            assert!(!frase.fragmento.is_empty(), "{id}");
            assert!(frase.texto.contains(&frase.fragmento), "{id}: fragmento");
            if let Some(variante) = &frase.variante {
                assert!(familia.variantes.iter().any(|v| &v.id == variante), "{id}");
            }
            // Un hombre de paja no se puede reconocer sin saber qué se dijo antes.
            if familia.id() == "hombre_de_paja" {
                assert!(frase.contexto.is_some(), "{id}: falta el contexto");
            }
        }
    }

    #[test]
    fn cada_frase_tiene_bastantes_opciones() {
        let datos = Datos::cargar();
        for frase in &datos.frases {
            let posibles = datos.familias.len() - frase.evitar.len();
            assert!(posibles >= datos.ajustes.opciones, "{}", frase.id);
            assert!(frase.tienta.len() < datos.ajustes.opciones, "{}", frase.id);
        }
    }

    #[test]
    fn cada_enemigo_tiene_frases_de_todo_tipo() {
        let datos = Datos::cargar();
        for enemigo in &datos.enemigos {
            let suyas = || datos.frases.iter().filter(|f| f.enemigo == enemigo.id);
            for familia in &datos.familias {
                assert!(
                    suyas().any(|f| f.familia.as_deref() == Some(familia.id())),
                    "{} no usa {}",
                    enemigo.id,
                    familia.id()
                );
            }
            assert!(suyas().filter(|f| f.familia.is_none()).count() >= 2);
            assert!(enemigo.aguante.0 <= enemigo.aguante.1);
            for textos in [
                &enemigo.molesto,
                &enemigo.furioso,
                &enemigo.interrumpido,
                &enemigo.burlas,
                &enemigo.crecidas,
                &enemigo.razonables,
                &enemigo.despedidas,
                &enemigo.victorias,
            ] {
                assert!(!textos.is_empty(), "{}", enemigo.id);
            }
        }
    }

    #[test]
    fn los_datos_admiten_variantes() {
        let familia: Familia = ron::from_str(
            r#"(
                base: (id: "a", nombre: "A", que_hace: "", ejemplo: "", fuente: "",
                       criatura: "", poder: (efecto: Senuelo, texto: "")),
                variantes: [(id: "a2", nombre: "A2", que_hace: "", ejemplo: "", fuente: "",
                       criatura: "", poder: (efecto: Brebaje, texto: ""))],
            )"#,
        )
        .unwrap();
        assert_eq!(familia.versiones().count(), 2);
    }
}
