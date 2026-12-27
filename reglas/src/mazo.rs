//! El mazo: hasta 10 cartas, una por familia, de las que tocan 3 al azar.

use crate::{azar::Azar, datos::Datos};

/// Las cartas elegidas, por su identificador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mazo(Vec<String>);

impl Mazo {
    /// En la primera versión todas las cartas base vienen desbloqueadas.
    pub fn inicial(datos: &Datos) -> Self {
        Self(
            datos
                .familias
                .iter()
                .take(datos.ajustes.mazo_maximo)
                .map(|familia| familia.id().to_owned())
                .collect(),
        )
    }

    pub fn cartas(&self) -> &[String] {
        &self.0
    }

    pub fn contiene(&self, carta: &str) -> bool {
        self.0.iter().any(|otra| otra == carta)
    }

    /// Mete la carta, o la saca si ya estaba. Al meterla ocupa el sitio de otra de su
    /// familia. Devuelve `false` si no cabe o no existe.
    pub fn alternar(&mut self, carta: &str, datos: &Datos) -> bool {
        if self.contiene(carta) {
            self.0.retain(|otra| otra != carta);
            return true;
        }
        let Some(familia) = datos.familia_de_carta(carta) else {
            return false;
        };
        let de_la_familia = |id: &String| familia.versiones().any(|version| &version.id == id);
        if let Some(sitio) = self.0.iter().position(de_la_familia) {
            carta.clone_into(&mut self.0[sitio]);
            return true;
        }
        if self.0.len() >= datos.ajustes.mazo_maximo {
            return false;
        }
        self.0.push(carta.to_owned());
        true
    }

    pub fn se_puede_jugar(&self, datos: &Datos) -> bool {
        (datos.ajustes.mazo_minimo..=datos.ajustes.mazo_maximo).contains(&self.0.len())
    }

    pub fn repartir(&self, datos: &Datos, azar: &mut Azar) -> Vec<String> {
        let mut cartas = self.0.clone();
        azar.baraja(&mut cartas);
        cartas.truncate(datos.ajustes.cartas_por_partida);
        cartas
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con_variante() -> Datos {
        let mut datos = Datos::cargar();
        let mut variante = datos.familias[0].base.clone();
        variante.id = "hombre_debil".into();
        datos.familias[0].variantes.push(variante);
        datos
    }

    #[test]
    fn solo_cabe_una_carta_por_familia() {
        let datos = con_variante();
        let mut mazo = Mazo::inicial(&datos);
        let cuantas = mazo.cartas().len();
        assert!(mazo.alternar("hombre_debil", &datos));
        assert!(mazo.contiene("hombre_debil"));
        assert!(!mazo.contiene("hombre_de_paja"));
        assert_eq!(mazo.cartas().len(), cuantas);
    }

    #[test]
    fn el_mazo_tiene_minimo_y_maximo() {
        let mut datos = Datos::cargar();
        let mut mazo = Mazo::inicial(&datos);
        assert_eq!(mazo.cartas().len(), 10);
        for carta in Mazo::inicial(&datos).cartas()[..4].iter() {
            assert!(mazo.alternar(carta, &datos));
        }
        assert!(mazo.se_puede_jugar(&datos));
        datos.ajustes.mazo_maximo = 6;
        assert!(!mazo.alternar("hombre_de_paja", &datos));
        let otra = mazo.cartas()[0].clone();
        mazo.alternar(&otra, &datos);
        assert!(!mazo.se_puede_jugar(&datos));
    }

    #[test]
    fn se_reparten_tres_cartas_distintas_del_mazo() {
        let datos = Datos::cargar();
        let mazo = Mazo::inicial(&datos);
        for semilla in 0..50 {
            let mano = mazo.repartir(&datos, &mut Azar::nuevo(semilla));
            assert_eq!(mano.len(), 3);
            assert!(mano.iter().all(|carta| mazo.contiene(carta)));
            assert!(mano[0] != mano[1] && mano[1] != mano[2] && mano[0] != mano[2]);
        }
    }
}
