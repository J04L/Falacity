//! El modo «Sácalos de quicio»: el enemigo suelta frases, el jugador señala las falacias
//! y, con cada acierto, el enemigo está más cerca de marcharse dando un portazo.

use crate::{
    azar::Azar,
    datos::{Ajustes, Datos, Efecto, Enemigo, Frase},
};

/// Lo que contesta el jugador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Respuesta {
    /// Señala una falacia, por la familia y, si la hay, la variante.
    Acusar {
        familia: String,
        variante: Option<String>,
    },
    DejarPasar,
}

impl Respuesta {
    pub fn familia(id: impl Into<String>) -> Self {
        Self::Acusar {
            familia: id.into(),
            variante: None,
        }
    }
}

/// Qué ha pasado al contestar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resultado {
    /// Ha señalado la falacia.
    Acierto,
    /// Ha dejado pasar un argumento válido, que es lo correcto.
    BienPasada,
    /// Ha acusado sin razón o se ha equivocado de falacia.
    Fallo { vidas_perdidas: u8 },
    /// Ha dejado pasar una falacia y el enemigo se crece.
    SeCrece,
    /// Se ha equivocado, pero el golpe se lo lleva el señuelo.
    Senuelo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    EnJuego,
    /// El enemigo se ha ido furioso.
    Ganado,
    /// El que ha perdido los papeles es el jugador.
    Perdido,
}

/// Lo que se le nota al enemigo. Es la única pista de cuánto le queda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animo {
    Sereno,
    Picado,
    Furioso,
}

/// Lo que se ve al usar una carta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Suceso {
    Preparado,
    QuedanDos,
    Chivatazo(Respuesta),
    Calmado,
    /// El gallo ha cantado: `true` si el enfado ha subido.
    Gallo(bool),
    Recuperada(usize),
}

#[derive(Clone, Debug)]
pub struct CartaEnMano {
    pub id: String,
    pub efecto: Efecto,
    pub usada: bool,
}

/// La frase que hay sobre la mesa y lo que se puede contestar.
#[derive(Clone, Debug)]
pub struct Turno {
    pub frase: Frase,
    /// Falacias que se ofrecen, en el orden en que se ven.
    pub opciones: Vec<Respuesta>,
    pub se_puede_pasar: bool,
    pub segundos: f32,
    pub chivatazo: Option<Respuesta>,
    /// Ya se ha contestado y falta pasar a la siguiente.
    pub contestado: bool,
}

impl Turno {
    pub fn correcta(&self) -> Respuesta {
        match &self.frase.familia {
            Some(familia) => Respuesta::Acusar {
                familia: familia.clone(),
                variante: self.frase.variante.clone(),
            },
            None => Respuesta::DejarPasar,
        }
    }

    /// Si se acierta la falacia con esa respuesta, aunque no se clave la variante.
    pub fn acierta(&self, respuesta: &Respuesta) -> bool {
        match respuesta {
            Respuesta::Acusar { familia, .. } => self.frase.familia.as_ref() == Some(familia),
            Respuesta::DejarPasar => self.frase.familia.is_none(),
        }
    }

    pub fn se_ofrece(&self, respuesta: &Respuesta) -> bool {
        match respuesta {
            Respuesta::DejarPasar => self.se_puede_pasar,
            acusar => self.opciones.contains(acusar),
        }
    }

    fn ofrecidas(&self) -> Vec<Respuesta> {
        let mut todas = self.opciones.clone();
        if self.se_puede_pasar {
            todas.push(Respuesta::DejarPasar);
        }
        todas
    }
}

/// Un montón de frases que se baraja de nuevo al acabarse.
#[derive(Clone, Debug)]
struct Monton {
    todas: Vec<Frase>,
    quedan: Vec<usize>,
}

impl Monton {
    fn nuevo(todas: Vec<Frase>) -> Self {
        Self {
            todas,
            quedan: Vec::new(),
        }
    }

    /// Saca una frase y, si puede, evita la familia de la anterior.
    fn sacar(&mut self, azar: &mut Azar, anterior: Option<&Frase>) -> Option<Frase> {
        if self.quedan.is_empty() {
            self.quedan = (0..self.todas.len()).collect();
            azar.baraja(&mut self.quedan);
        }
        let repetida = |frase: &Frase| {
            anterior.is_some_and(|otra| {
                otra.id == frase.id || (otra.familia.is_some() && otra.familia == frase.familia)
            })
        };
        let sitio = self
            .quedan
            .iter()
            .rposition(|&i| !repetida(&self.todas[i]))
            .or(self.quedan.len().checked_sub(1))?;
        Some(self.todas[self.quedan.remove(sitio)].clone())
    }
}

pub struct Combate {
    ajustes: Ajustes,
    familias: Vec<String>,
    azar: Azar,
    con_falacia: Monton,
    validas: Monton,
    validas_seguidas: u8,

    aguante: u8,
    enfado: u8,
    vidas: u8,
    turno: Turno,
    mano: Vec<CartaEnMano>,

    senuelo: bool,
    /// Aciertos seguidos desde que se usó la pendiente resbaladiza.
    avalancha: Option<u8>,
    golpe_bajo: bool,
    doble_o_nada: bool,
    frases_con_multitud: u8,
    ultima_usada: Option<usize>,
}

impl Combate {
    pub fn nuevo(datos: &Datos, enemigo: &Enemigo, mano: &[String], mut azar: Azar) -> Self {
        let ajustes = datos.ajustes.clone();
        let suyas = datos.frases.iter().filter(|f| f.enemigo == enemigo.id);
        let (con_falacia, validas): (Vec<Frase>, Vec<Frase>) =
            suyas.cloned().partition(|frase| frase.familia.is_some());
        let mut combate = Self {
            familias: datos.familias.iter().map(|f| f.id().to_owned()).collect(),
            con_falacia: Monton::nuevo(con_falacia),
            validas: Monton::nuevo(validas),
            validas_seguidas: 0,
            aguante: sortear_aguante(&ajustes, enemigo.aguante, &mut azar),
            enfado: 0,
            vidas: ajustes.vidas,
            turno: Turno {
                frase: Frase {
                    id: String::new(),
                    enemigo: enemigo.id.clone(),
                    contexto: None,
                    texto: String::new(),
                    familia: None,
                    variante: None,
                    fragmento: String::new(),
                    pista: String::new(),
                    tienta: Vec::new(),
                    evitar: Vec::new(),
                },
                opciones: Vec::new(),
                se_puede_pasar: true,
                segundos: 0.0,
                chivatazo: None,
                contestado: true,
            },
            mano: mano
                .iter()
                .filter_map(|id| datos.carta(id))
                .map(|carta| CartaEnMano {
                    id: carta.id.clone(),
                    efecto: carta.poder.efecto,
                    usada: false,
                })
                .collect(),
            senuelo: false,
            avalancha: None,
            golpe_bajo: false,
            doble_o_nada: false,
            frases_con_multitud: 0,
            ultima_usada: None,
            ajustes,
            azar,
        };
        combate.repartir_frase();
        combate
    }

    pub fn turno(&self) -> &Turno {
        &self.turno
    }

    pub fn vidas(&self) -> u8 {
        self.vidas
    }

    pub fn mano(&self) -> &[CartaEnMano] {
        &self.mano
    }

    pub fn estado(&self) -> Estado {
        if self.vidas == 0 {
            Estado::Perdido
        } else if self.enfado >= self.aguante {
            Estado::Ganado
        } else {
            Estado::EnJuego
        }
    }

    pub fn animo(&self) -> Animo {
        match f32::from(self.enfado) / f32::from(self.aguante) {
            0.0 => Animo::Sereno,
            parte if parte < 0.5 => Animo::Picado,
            _ => Animo::Furioso,
        }
    }

    /// Cuánto más deprisa de lo normal habla el enemigo por culpa de los poderes.
    pub fn prisa(&self) -> f32 {
        if self.golpe_bajo {
            1.0 / self.ajustes.ad_hominem_velocidad
        } else {
            1.0
        }
    }

    /// Los poderes que siguen activos, para enseñarlos en pantalla.
    pub fn activos(&self) -> Vec<Efecto> {
        [
            (self.senuelo, Efecto::Senuelo),
            (self.avalancha.is_some(), Efecto::Avalancha),
            (self.golpe_bajo, Efecto::GolpeBajo),
            (self.doble_o_nada, Efecto::DobleONada),
            (self.frases_con_multitud > 0, Efecto::Multitud),
        ]
        .into_iter()
        .filter_map(|(activo, efecto)| activo.then_some(efecto))
        .collect()
    }

    /// Contesta a la frase. Quedarse sin tiempo equivale a `DejarPasar`.
    /// `interrumpe` indica que el enemigo aún no había terminado de hablar: acusarle así
    /// da más si se acierta y cuesta más si se falla. Dejar pasar no es interrumpir.
    /// Devuelve `None` si no toca contestar o esa respuesta no se ofrece.
    pub fn responder(&mut self, respuesta: &Respuesta, interrumpe: bool) -> Option<Resultado> {
        if !self.turno.se_ofrece(respuesta) {
            return None;
        }
        self.resolver(respuesta, interrumpe)
    }

    /// Se acabó el tiempo: cuenta como dejarla pasar, aunque la opción no se viera.
    pub fn sin_tiempo(&mut self) -> Option<Resultado> {
        self.resolver(&Respuesta::DejarPasar, false)
    }

    fn resolver(&mut self, respuesta: &Respuesta, interrumpe: bool) -> Option<Resultado> {
        if self.turno.contestado || self.estado() != Estado::EnJuego {
            return None;
        }
        self.turno.contestado = true;

        let acierta = self.turno.acierta(respuesta);
        let resultado = match respuesta {
            Respuesta::DejarPasar if acierta => Resultado::BienPasada,
            Respuesta::Acusar { .. } if acierta => {
                let veces = if interrumpe {
                    self.ajustes.interrumpir_acierto
                } else {
                    1
                };
                self.sube_enfado(self.valor_del_acierto(respuesta) * veces);
                self.doble_o_nada = false;
                if let Some(racha) = &mut self.avalancha {
                    *racha = racha.saturating_add(1);
                }
                Resultado::Acierto
            }
            _ if self.senuelo => {
                self.senuelo = false;
                Resultado::Senuelo
            }
            Respuesta::DejarPasar => {
                self.romper_avalancha();
                self.baja_enfado(1);
                Resultado::SeCrece
            }
            Respuesta::Acusar { .. } => {
                let mut golpe = if self.doble_o_nada { 2 } else { 1 };
                if interrumpe {
                    golpe *= self.ajustes.interrumpir_fallo;
                }
                let vidas_perdidas = golpe.min(self.vidas);
                self.vidas -= vidas_perdidas;
                self.doble_o_nada = false;
                self.romper_avalancha();
                Resultado::Fallo { vidas_perdidas }
            }
        };
        self.frases_con_multitud = self.frases_con_multitud.saturating_sub(1);
        Some(resultado)
    }

    /// Pasa a la frase siguiente, si ya se ha contestado la actual y la partida sigue.
    pub fn siguiente(&mut self) -> bool {
        let toca = self.turno.contestado && self.estado() == Estado::EnJuego;
        if toca {
            self.repartir_frase();
        }
        toca
    }

    pub fn se_puede_usar(&self, carta: usize) -> bool {
        let Some(en_mano) = self.mano.get(carta) else {
            return false;
        };
        if en_mano.usada || self.turno.contestado || self.estado() != Estado::EnJuego {
            return false;
        }
        match en_mano.efecto {
            Efecto::Brebaje => self.vidas < self.ajustes.vidas,
            Efecto::VueltaAEmpezar => self.ultima_usada.is_some(),
            Efecto::DosPuertas => self.turno.ofrecidas().len() > 2,
            _ => true,
        }
    }

    pub fn usar_carta(&mut self, carta: usize) -> Option<Suceso> {
        if !self.se_puede_usar(carta) {
            return None;
        }
        self.mano[carta].usada = true;
        let efecto = self.mano[carta].efecto;
        let suceso = match efecto {
            Efecto::Senuelo => {
                self.senuelo = true;
                Suceso::Preparado
            }
            Efecto::Avalancha => {
                self.avalancha = Some(1);
                Suceso::Preparado
            }
            Efecto::GolpeBajo => {
                // Recuperarla y repetirla baja otra vez el aguante, pero no quita más tiempo.
                if !self.golpe_bajo {
                    self.turno.segundos *= self.ajustes.ad_hominem_velocidad;
                }
                self.golpe_bajo = true;
                self.aguante = self.aguante.saturating_sub(1).max(1);
                Suceso::Preparado
            }
            Efecto::DosPuertas => {
                self.dejar_dos_respuestas();
                Suceso::QuedanDos
            }
            Efecto::Chivatazo => {
                let respuesta = self.preguntar_a_un_dios();
                self.turno.chivatazo = Some(respuesta.clone());
                Suceso::Chivatazo(respuesta)
            }
            Efecto::DobleONada => {
                self.doble_o_nada = true;
                Suceso::Preparado
            }
            Efecto::Multitud => {
                self.frases_con_multitud = self.ajustes.mayoria_frases;
                Suceso::Preparado
            }
            Efecto::Brebaje => {
                self.vidas += 1;
                self.baja_enfado(1);
                Suceso::Calmado
            }
            Efecto::CantoDelGallo => {
                let sube = self
                    .azar
                    .ocurre(self.ajustes.falsa_causa_probabilidad_de_subir);
                if sube {
                    self.sube_enfado(2);
                } else {
                    self.baja_enfado(1);
                }
                Suceso::Gallo(sube)
            }
            Efecto::VueltaAEmpezar => {
                let recuperada = self.ultima_usada.take()?;
                self.mano[recuperada].usada = false;
                Suceso::Recuperada(recuperada)
            }
        };
        if efecto != Efecto::VueltaAEmpezar {
            self.ultima_usada = Some(carta);
        }
        Some(suceso)
    }

    /// 1 por la familia o 2 si además se clava la variante, más lo que sumen los poderes.
    fn valor_del_acierto(&self, respuesta: &Respuesta) -> u8 {
        let clava_la_variante =
            self.turno.frase.variante.is_some() && *respuesta == self.turno.correcta();
        let base = if clava_la_variante { 2 } else { 1 };
        let valor = base + self.avalancha.unwrap_or(0);
        if self.doble_o_nada { valor * 2 } else { valor }
    }

    fn sube_enfado(&mut self, cuanto: u8) {
        self.enfado = self.enfado.saturating_add(cuanto);
    }

    fn baja_enfado(&mut self, cuanto: u8) {
        if self.frases_con_multitud == 0 {
            self.enfado = self.enfado.saturating_sub(cuanto);
        }
    }

    fn romper_avalancha(&mut self) {
        if self.avalancha.take().is_some() {
            self.baja_enfado(u8::MAX);
        }
    }

    fn dejar_dos_respuestas(&mut self) {
        let correcta = self.turno.ofrecidas().into_iter();
        let (buenas, mut malas): (Vec<_>, Vec<_>) =
            correcta.partition(|respuesta| self.turno.acierta(respuesta));
        self.azar.baraja(&mut malas);
        let quedan = [buenas.first(), malas.first()];
        let sigue = |respuesta: &Respuesta| quedan.contains(&Some(respuesta));
        self.turno.opciones.retain(|opcion| sigue(opcion));
        self.turno.se_puede_pasar = sigue(&Respuesta::DejarPasar);
        if self.turno.chivatazo.as_ref().is_some_and(|c| !sigue(c)) {
            self.turno.chivatazo = None;
        }
    }

    fn preguntar_a_un_dios(&mut self) -> Respuesta {
        let (buenas, malas): (Vec<_>, Vec<_>) = self
            .turno
            .ofrecidas()
            .into_iter()
            .partition(|respuesta| self.turno.acierta(respuesta));
        let acierta = self
            .azar
            .ocurre(self.ajustes.autoridad_probabilidad_de_acertar);
        let lista = if acierta { buenas } else { malas };
        self.azar
            .elige(&lista)
            .cloned()
            .unwrap_or_else(|| self.turno.correcta())
    }

    fn repartir_frase(&mut self) {
        // Nunca tres argumentos válidos seguidos: el jugador ha venido a cazar.
        let toca_valida =
            self.validas_seguidas < 2 && self.azar.ocurre(self.ajustes.probabilidad_frase_valida);
        self.validas_seguidas = if toca_valida {
            self.validas_seguidas + 1
        } else {
            0
        };
        let monton = if toca_valida {
            &mut self.validas
        } else {
            &mut self.con_falacia
        };
        let Some(frase) = monton.sacar(&mut self.azar, Some(&self.turno.frase)) else {
            return;
        };

        self.turno = Turno {
            opciones: self.elegir_opciones(&frase),
            frase,
            se_puede_pasar: true,
            segundos: self.ajustes.segundos_para_contestar / self.prisa(),
            chivatazo: None,
            contestado: false,
        };
    }

    fn elegir_opciones(&mut self, frase: &Frase) -> Vec<Respuesta> {
        let mut elegidas: Vec<String> =
            frase.familia.iter().chain(&frase.tienta).cloned().collect();
        let mut resto: Vec<String> = self
            .familias
            .iter()
            .filter(|id| !elegidas.contains(id) && !frase.evitar.contains(id))
            .cloned()
            .collect();
        self.azar.baraja(&mut resto);
        elegidas.extend(resto);
        elegidas.truncate(self.ajustes.opciones);
        self.azar.baraja(&mut elegidas);
        elegidas.into_iter().map(Respuesta::familia).collect()
    }
}

fn sortear_aguante(ajustes: &Ajustes, (desde, hasta): (u8, u8), azar: &mut Azar) -> u8 {
    let dentro: Vec<u8> = (desde..=hasta).collect();
    let fuera: Vec<u8> = (ajustes.aguante_minimo..=ajustes.aguante_maximo)
        .filter(|aguante| !dentro.contains(aguante))
        .collect();
    let sorpresa = !fuera.is_empty() && azar.ocurre(ajustes.probabilidad_fuera_de_rango);
    let entre = if sorpresa { fuera } else { dentro };
    azar.elige(&entre).copied().unwrap_or(desde)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Un combate con las cartas indicadas y aguante de sobra para mirar los números.
    fn combate(cartas: &[&str]) -> Combate {
        let datos = Datos::cargar();
        let mano: Vec<String> = cartas.iter().map(|id| (*id).to_owned()).collect();
        let mut combate = Combate::nuevo(&datos, &datos.enemigos[0], &mano, Azar::nuevo(7));
        combate.aguante = 100;
        combate
    }

    fn poner(combate: &mut Combate, con_falacia: bool) {
        while combate.turno.frase.familia.is_some() != con_falacia || combate.turno.contestado {
            combate.turno.contestado = true;
            combate.repartir_frase();
        }
    }

    fn acertar(combate: &mut Combate) {
        poner(combate, true);
        let correcta = combate.turno.correcta();
        assert_eq!(
            combate.responder(&correcta, false),
            Some(Resultado::Acierto)
        );
    }

    fn fallar(combate: &mut Combate) -> Option<Resultado> {
        poner(combate, true);
        let mala = combate
            .turno
            .opciones
            .iter()
            .find(|o| !combate.turno.acierta(o));
        let mala = mala.unwrap().clone();
        combate.responder(&mala, false)
    }

    fn usar(combate: &mut Combate, carta: usize) -> Suceso {
        poner(combate, true);
        combate.usar_carta(carta).unwrap()
    }

    #[test]
    fn acertar_enfada_y_dejar_pasar_una_falacia_calma() {
        let mut c = combate(&[]);
        acertar(&mut c);
        acertar(&mut c);
        assert_eq!((c.enfado, c.vidas), (2, 3));
        poner(&mut c, true);
        assert_eq!(c.sin_tiempo(), Some(Resultado::SeCrece));
        assert_eq!((c.enfado, c.vidas), (1, 3));
    }

    #[test]
    fn interrumpir_dobla_lo_que_se_gana_y_lo_que_se_pierde() {
        let mut c = combate(&[]);
        poner(&mut c, true);
        let correcta = c.turno.correcta();
        assert_eq!(c.responder(&correcta, true), Some(Resultado::Acierto));
        assert_eq!((c.enfado, c.vidas), (2, 3));

        poner(&mut c, false);
        let acusacion = c.turno.opciones[0].clone();
        let resultado = c.responder(&acusacion, true);
        assert_eq!(resultado, Some(Resultado::Fallo { vidas_perdidas: 2 }));
        assert_eq!((c.enfado, c.vidas), (2, 1));
    }

    #[test]
    fn dejar_pasar_antes_de_tiempo_no_es_interrumpir() {
        let mut c = combate(&[]);
        acertar(&mut c);
        acertar(&mut c);
        poner(&mut c, true);
        let resultado = c.responder(&Respuesta::DejarPasar, true);
        assert_eq!(resultado, Some(Resultado::SeCrece));
        assert_eq!((c.enfado, c.vidas), (1, 3));
    }

    #[test]
    fn el_enfado_no_baja_de_cero() {
        let mut c = combate(&[]);
        poner(&mut c, true);
        c.sin_tiempo();
        assert_eq!(c.enfado, 0);
    }

    #[test]
    fn dejar_pasar_un_argumento_valido_no_cuesta_nada() {
        let mut c = combate(&[]);
        acertar(&mut c);
        poner(&mut c, false);
        assert_eq!(
            c.responder(&Respuesta::DejarPasar, false),
            Some(Resultado::BienPasada)
        );
        assert_eq!((c.enfado, c.vidas), (1, 3));
    }

    #[test]
    fn acusar_sin_razon_o_equivocarse_cuesta_una_vida() {
        let mut c = combate(&[]);
        assert_eq!(fallar(&mut c), Some(Resultado::Fallo { vidas_perdidas: 1 }));
        poner(&mut c, false);
        let acusacion = c.turno.opciones[0].clone();
        assert_eq!(
            c.responder(&acusacion, false),
            Some(Resultado::Fallo { vidas_perdidas: 1 })
        );
        assert_eq!(c.vidas, 1);
        assert_eq!(c.estado(), Estado::EnJuego);
        fallar(&mut c);
        assert_eq!(c.estado(), Estado::Perdido);
        assert!(!c.siguiente());
    }

    #[test]
    fn se_gana_al_llegar_a_su_aguante() {
        let mut c = combate(&[]);
        c.aguante = 2;
        acertar(&mut c);
        assert_eq!((c.estado(), c.animo()), (Estado::EnJuego, Animo::Furioso));
        acertar(&mut c);
        assert_eq!(c.estado(), Estado::Ganado);
        assert!(!c.siguiente());
    }

    #[test]
    fn no_se_contesta_dos_veces_a_la_misma_frase() {
        let mut c = combate(&[]);
        acertar(&mut c);
        assert_eq!(c.sin_tiempo(), None);
        assert!(c.siguiente());
        assert!(!c.siguiente());
    }

    #[test]
    fn clavar_la_variante_enfada_el_doble_y_fallarla_no_penaliza() {
        for (variante, esperado) in [(Some("v"), 2), (Some("otra"), 1), (None, 1)] {
            let mut c = combate(&[]);
            poner(&mut c, true);
            c.turno.frase.variante = Some("v".into());
            let respuesta = Respuesta::Acusar {
                familia: c.turno.frase.familia.clone().unwrap(),
                variante: variante.map(str::to_owned),
            };
            c.turno.opciones.push(respuesta.clone());
            assert_eq!(c.responder(&respuesta, false), Some(Resultado::Acierto));
            assert_eq!(c.enfado, esperado);
        }
    }

    #[test]
    fn se_ofrecen_cuatro_falacias_con_la_correcta_y_sin_las_dudosas() {
        let mut c = combate(&[]);
        for _ in 0..500 {
            let turno = &c.turno;
            assert_eq!(turno.opciones.len(), 4);
            for (i, opcion) in turno.opciones.iter().enumerate() {
                assert!(!turno.opciones[..i].contains(opcion));
            }
            assert!(turno.se_ofrece(&turno.correcta()));
            for dudosa in &turno.frase.evitar {
                assert!(!turno.opciones.contains(&Respuesta::familia(dudosa)));
            }
            for tienta in &turno.frase.tienta {
                assert!(turno.opciones.contains(&Respuesta::familia(tienta)));
            }
            let anterior = turno.frase.clone();
            c.turno.contestado = true;
            c.siguiente();
            assert_ne!(c.turno.frase.id, anterior.id);
        }
    }

    #[test]
    fn el_aguante_sale_del_rango_una_de_cada_cinco_veces() {
        let ajustes = Datos::cargar().ajustes;
        let mut azar = Azar::nuevo(1);
        let mut sorpresas = 0;
        for _ in 0..10_000 {
            let aguante = sortear_aguante(&ajustes, (4, 6), &mut azar);
            assert!((1..=6).contains(&aguante));
            sorpresas += u32::from(aguante < 4);
        }
        assert!((1_800..2_200).contains(&sorpresas), "{sorpresas}");
    }

    #[test]
    fn cada_carta_se_usa_una_sola_vez_y_solo_antes_de_contestar() {
        let mut c = combate(&["hombre_de_paja", "apelacion_mayoria"]);
        usar(&mut c, 0);
        assert_eq!(c.usar_carta(0), None);
        acertar(&mut c);
        assert_eq!(c.usar_carta(1), None);
        assert_eq!(c.usar_carta(9), None);
    }

    #[test]
    fn el_senuelo_se_lleva_un_solo_golpe() {
        let mut c = combate(&["hombre_de_paja"]);
        usar(&mut c, 0);
        assert_eq!(fallar(&mut c), Some(Resultado::Senuelo));
        assert_eq!(c.vidas, 3);
        assert_eq!(fallar(&mut c), Some(Resultado::Fallo { vidas_perdidas: 1 }));
    }

    #[test]
    fn la_pendiente_crece_con_cada_acierto_y_se_derrumba_al_fallar() {
        let mut c = combate(&["pendiente_resbaladiza"]);
        usar(&mut c, 0);
        acertar(&mut c);
        assert_eq!(c.enfado, 2);
        acertar(&mut c);
        assert_eq!(c.enfado, 5);
        fallar(&mut c);
        assert_eq!(c.enfado, 0);
        acertar(&mut c);
        assert_eq!(c.enfado, 1);
    }

    #[test]
    fn el_ad_hominem_baja_el_aguante_y_el_tiempo() {
        let mut c = combate(&["ad_hominem"]);
        poner(&mut c, true);
        let antes = c.turno.segundos;
        c.usar_carta(0);
        assert_eq!(c.aguante, 99);
        assert!(c.turno.segundos < antes);
        poner(&mut c, true);
        assert!(c.turno.segundos < antes);
    }

    #[test]
    fn la_falsa_dicotomia_deja_dos_respuestas_y_una_es_buena() {
        for con_falacia in [true, false] {
            for semilla in 0..100 {
                let mut c = combate(&["falsa_dicotomia"]);
                c.azar = Azar::nuevo(semilla);
                poner(&mut c, con_falacia);
                assert_eq!(c.usar_carta(0), Some(Suceso::QuedanDos));
                let ofrecidas = c.turno.ofrecidas();
                assert_eq!(ofrecidas.len(), 2);
                assert_eq!(ofrecidas.iter().filter(|r| c.turno.acierta(r)).count(), 1);
            }
        }
    }

    #[test]
    fn sin_tiempo_tambien_vale_cuando_no_se_puede_pasar() {
        let mut c = combate(&[]);
        poner(&mut c, true);
        c.turno.se_puede_pasar = false;
        assert_eq!(c.responder(&Respuesta::DejarPasar, false), None);
        assert_eq!(c.sin_tiempo(), Some(Resultado::SeCrece));
    }

    #[test]
    fn el_dios_suele_acertar_pero_no_siempre() {
        let mut c = combate(&[]);
        poner(&mut c, true);
        let aciertos = (0..1_000)
            .filter(|_| {
                let respuesta = c.preguntar_a_un_dios();
                assert!(c.turno.se_ofrece(&respuesta));
                c.turno.acierta(&respuesta)
            })
            .count();
        assert!((700..800).contains(&aciertos), "{aciertos}");
    }

    #[test]
    fn la_generalizacion_dobla_el_acierto_o_el_golpe() {
        let mut c = combate(&["generalizacion_apresurada"]);
        usar(&mut c, 0);
        acertar(&mut c);
        acertar(&mut c);
        assert_eq!(c.enfado, 3);

        let mut c = combate(&["generalizacion_apresurada"]);
        usar(&mut c, 0);
        assert_eq!(fallar(&mut c), Some(Resultado::Fallo { vidas_perdidas: 2 }));
        assert_eq!(fallar(&mut c), Some(Resultado::Fallo { vidas_perdidas: 1 }));
    }

    #[test]
    fn la_multitud_mantiene_el_enfado_tres_frases() {
        let mut c = combate(&["apelacion_mayoria"]);
        c.enfado = 5;
        usar(&mut c, 0);
        for esperado in [5, 5, 5, 4] {
            poner(&mut c, true);
            c.sin_tiempo();
            assert_eq!(c.enfado, esperado);
        }
    }

    #[test]
    fn el_brebaje_cura_calma_y_no_se_desperdicia() {
        let mut c = combate(&["apelacion_naturaleza"]);
        assert!(!c.se_puede_usar(0));
        acertar(&mut c);
        fallar(&mut c);
        assert_eq!(usar(&mut c, 0), Suceso::Calmado);
        assert_eq!((c.enfado, c.vidas), (0, 3));
    }

    #[test]
    fn el_gallo_sube_dos_o_baja_uno() {
        let mut vistos = [false; 2];
        for semilla in 0..20 {
            let mut c = combate(&["falsa_causa"]);
            c.azar = Azar::nuevo(semilla);
            c.enfado = 5;
            let Suceso::Gallo(sube) = usar(&mut c, 0) else {
                panic!("tenía que cantar el gallo");
            };
            assert_eq!(c.enfado, if sube { 7 } else { 4 });
            vistos[usize::from(sube)] = true;
        }
        assert_eq!(vistos, [true; 2]);
    }

    #[test]
    fn el_circular_devuelve_el_ultimo_poder() {
        let mut c = combate(&["razonamiento_circular", "hombre_de_paja"]);
        poner(&mut c, true);
        assert!(!c.se_puede_usar(0));
        usar(&mut c, 1);
        assert_eq!(usar(&mut c, 0), Suceso::Recuperada(1));
        assert!(c.se_puede_usar(1));
        assert!(!c.se_puede_usar(0));
    }

    /// Quien lo acierta todo gana siempre, y quien contesta al azar suele perder.
    #[test]
    fn las_partidas_acaban_y_saber_ayuda() {
        let datos = Datos::cargar();
        let mut azar = Azar::nuevo(3);
        let mut victorias = [0; 2];
        for semilla in 0..300 {
            for (i, sabe) in [true, false].into_iter().enumerate() {
                let mut c = Combate::nuevo(&datos, &datos.enemigos[0], &[], Azar::nuevo(semilla));
                let mut frases = 0;
                while c.estado() == Estado::EnJuego {
                    let respuesta = if sabe {
                        c.turno.correcta()
                    } else {
                        azar.elige(&c.turno.ofrecidas()).unwrap().clone()
                    };
                    c.responder(&respuesta, false).unwrap();
                    c.siguiente();
                    frases += 1;
                    assert!(frases < 1_000);
                }
                victorias[i] += u32::from(c.estado() == Estado::Ganado);
            }
        }
        assert_eq!(victorias[0], 300);
        assert!(victorias[1] < 60, "{}", victorias[1]);
    }
}
