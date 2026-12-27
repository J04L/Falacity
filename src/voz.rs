//! El balbuceo de los personajes. No hay grabaciones: cada letra se sintetiza al vuelo con
//! el audio del navegador. Las vocales suenan a vocal y las consonantes son golpes cortos,
//! así que se intuye que habla sin que se entienda.
//!
//! Se usa el audio del navegador y no el de Bevy porque este comparte el único hilo con el
//! juego, y el sonido se cortaría.

#[cfg(not(target_arch = "wasm32"))]
mod estudio {
    use reglas::habla::Sonido;

    pub fn preparar() {}
    pub fn sonar(_: Sonido, _: f32) {}
}

#[cfg(target_arch = "wasm32")]
mod estudio {
    use reglas::habla::Sonido;
    use std::cell::RefCell;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::{
        AudioBuffer, AudioContext, AudioContextState, AudioNode, BiquadFilterType, GainNode,
        OscillatorType,
    };

    struct Estudio {
        contexto: AudioContext,
        salida: GainNode,
        soplido: AudioBuffer,
    }

    thread_local! {
        static ESTUDIO: RefCell<Option<Estudio>> = const { RefCell::new(None) };
    }

    /// Cómo suena cada tipo de letra.
    enum Timbre {
        /// Las dos resonancias de la boca que distinguen una vocal de otra, en hercios.
        Vocal(f32, f32),
        /// Consonantes con voz, como la m o la l: un zumbido apagado.
        Zumbido,
        /// Las que se soplan, como la s o la f, según lo agudas que sean.
        Soplido(f32),
        /// Las que cierran la boca, como la p o la t.
        Golpe,
    }

    fn timbre(letra: char) -> Timbre {
        match letra.to_lowercase().next().unwrap_or(letra) {
            'a' | 'á' => Timbre::Vocal(800.0, 1250.0),
            'e' | 'é' => Timbre::Vocal(480.0, 1900.0),
            'i' | 'í' | 'y' => Timbre::Vocal(310.0, 2300.0),
            'o' | 'ó' => Timbre::Vocal(500.0, 920.0),
            'u' | 'ú' | 'ü' => Timbre::Vocal(330.0, 760.0),
            's' | 'z' | 'x' => Timbre::Soplido(5200.0),
            'f' | 'j' | 'c' | 'g' | 'h' => Timbre::Soplido(2300.0),
            'p' | 't' | 'k' | 'q' => Timbre::Golpe,
            _ => Timbre::Zumbido,
        }
    }

    /// Si el navegador no deja sonar, el juego sigue en silencio.
    pub fn preparar() {
        if let Ok(estudio) = montar() {
            ESTUDIO.with(|sitio| *sitio.borrow_mut() = Some(estudio));
        }
    }

    fn montar() -> Result<Estudio, JsValue> {
        let contexto = AudioContext::new()?;
        let salida = contexto.create_gain()?;
        salida.gain().set_value(1.8);
        salida.connect_with_audio_node(&contexto.destination())?;

        // Un cuarto de segundo de ruido, para las consonantes sopladas.
        let muestras = (contexto.sample_rate() * 0.25) as u32;
        let soplido = contexto.create_buffer(1, muestras, contexto.sample_rate())?;
        let mut azar = reglas::azar::Azar::nuevo(1);
        let ruido: Vec<f32> = (0..muestras)
            .map(|_| azar.indice(2001) as f32 / 1000.0 - 1.0)
            .collect();
        soplido.copy_to_channel(&ruido, 0)?;

        // Los navegadores no dejan sonar nada hasta el primer clic, toque o tecla.
        let ventana = web_sys::window().ok_or(JsValue::NULL)?;
        for gesto in ["pointerdown", "touchend", "keydown"] {
            let contexto = contexto.clone();
            let despertar = Closure::<dyn FnMut()>::new(move || {
                if contexto.state() == AudioContextState::Suspended {
                    let _ = contexto.resume();
                }
            });
            // En la fase de captura, porque el juego no deja pasar los eventos del lienzo.
            ventana.add_event_listener_with_callback_and_bool(
                gesto,
                despertar.as_ref().unchecked_ref(),
                true,
            )?;
            despertar.forget();
        }
        Ok(Estudio {
            contexto,
            salida,
            soplido,
        })
    }

    pub fn sonar(sonido: Sonido, prisa: f32) {
        ESTUDIO.with(|sitio| {
            if let Some(estudio) = &*sitio.borrow()
                && estudio.contexto.state() == AudioContextState::Running
            {
                // Una sílaba que no suena no merece parar el juego.
                let _ = estudio.sonar(sonido, prisa);
            }
        });
    }

    impl Estudio {
        fn sonar(&self, sonido: Sonido, prisa: f32) -> Result<(), JsValue> {
            let largo = (sonido.dura / prisa * 1.5).clamp(0.05, 0.13);
            match timbre(sonido.letra) {
                Timbre::Vocal(grave, agudo) => {
                    let volumen = 0.55 * sonido.fuerza;
                    let grave =
                        self.filtro(BiquadFilterType::Bandpass, grave, 5.0, volumen, largo)?;
                    let agudo =
                        self.filtro(BiquadFilterType::Bandpass, agudo, 7.0, volumen * 0.6, largo)?;
                    self.cuerdas(sonido.tono, largo, &[&grave, &agudo])
                }
                Timbre::Zumbido => {
                    let volumen = 0.16 * sonido.fuerza;
                    let filtro =
                        self.filtro(BiquadFilterType::Lowpass, 480.0, 1.0, volumen, largo)?;
                    self.cuerdas(sonido.tono * 0.95, largo, &[&filtro])
                }
                Timbre::Soplido(altura) => self.aire(altura, 0.07 * sonido.fuerza, largo * 0.8),
                Timbre::Golpe => self.aire(1400.0, 0.12 * sonido.fuerza, 0.025),
            }
        }

        /// Un pelín en el futuro: programado para ya mismo, el principio se perdería.
        fn ahora(&self) -> f64 {
            self.contexto.current_time() + 0.02
        }

        /// Un filtro con su volumen, que entra suave y se apaga, ya conectado a la salida.
        fn filtro(
            &self,
            tipo: BiquadFilterType,
            altura: f32,
            q: f32,
            volumen: f32,
            largo: f32,
        ) -> Result<AudioNode, JsValue> {
            let filtro = self.contexto.create_biquad_filter()?;
            filtro.set_type(tipo);
            filtro.frequency().set_value(altura);
            filtro.q().set_value(q);

            let ahora = self.ahora();
            let sobre = self.contexto.create_gain()?;
            let ganancia = sobre.gain();
            ganancia.set_value_at_time(0.0, ahora)?;
            ganancia.linear_ramp_to_value_at_time(volumen, ahora + 0.008)?;
            ganancia.linear_ramp_to_value_at_time(0.0, ahora + f64::from(largo))?;

            filtro.connect_with_audio_node(&sobre)?;
            sobre.connect_with_audio_node(&self.salida)?;
            Ok(filtro.into())
        }

        fn cuerdas(&self, tono: f32, largo: f32, filtros: &[&AudioNode]) -> Result<(), JsValue> {
            let ahora = self.ahora();
            let cuerdas = self.contexto.create_oscillator()?;
            cuerdas.set_type(OscillatorType::Sawtooth);
            cuerdas.frequency().set_value(tono);
            for filtro in filtros {
                cuerdas.connect_with_audio_node(filtro)?;
            }
            cuerdas.start_with_when(ahora)?;
            cuerdas.stop_with_when(ahora + f64::from(largo) + 0.01)
        }

        fn aire(&self, altura: f32, volumen: f32, largo: f32) -> Result<(), JsValue> {
            let filtro = self.filtro(BiquadFilterType::Bandpass, altura, 1.2, volumen, largo)?;
            let aire = self.contexto.create_buffer_source()?;
            aire.set_buffer(Some(&self.soplido));
            aire.connect_with_audio_node(&filtro)?;
            // Se para solo al acabarse el ruido.
            aire.start_with_when(self.ahora())
        }
    }
}

pub use estudio::{preparar, sonar};
