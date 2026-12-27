//! Números al azar (SplitMix64). Con la misma semilla sale siempre la misma partida,
//! y así las pruebas se pueden repetir.

#[derive(Clone, Debug)]
pub struct Azar(u64);

impl Azar {
    pub fn nuevo(semilla: u64) -> Self {
        Self(semilla)
    }

    fn siguiente(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Un número entre 0 y `limite - 1`. `limite` tiene que ser mayor que 0.
    pub fn indice(&mut self, limite: usize) -> usize {
        ((u128::from(self.siguiente()) * limite as u128) >> 64) as usize
    }

    /// `true` con la probabilidad indicada, de 0 a 1.
    pub fn ocurre(&mut self, probabilidad: f32) -> bool {
        let tirada = (self.siguiente() >> 40) as f32 / (1u32 << 24) as f32;
        tirada < probabilidad
    }

    pub fn elige<'a, T>(&mut self, lista: &'a [T]) -> Option<&'a T> {
        if lista.is_empty() {
            return None;
        }
        lista.get(self.indice(lista.len()))
    }

    pub fn baraja<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            lista.swap(i, self.indice(i + 1));
        }
    }
}
