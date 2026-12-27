# Falacias

Web app que enseña falacias lógicas jugando. Es un juego, no un curso: nada de lecciones, exámenes ni tono académico. Si una pantalla parece material de clase, está mal planteada.

Todo el código lo escribe la IA. Joel dirige el proyecto: háblale en español, de forma clara y sin dar por sabidos Rust ni Bevy.

## Decidido

- **Rust compilado a WebAssembly**, no una web convencional. Es una elección deliberada: se acepta una carga más lenta y perder las opciones nativas del navegador. No propongas volver a HTML/JS ni a un framework web.
- **Bevy** como motor, fijado en la versión 0.20.1.
- La interfaz se hace con Bevy dentro del canvas. El HTML y el JS se limitan a lo imprescindible para arrancar el juego.
- **Pensado principalmente para ordenador:** diseña primero para pantalla horizontal y ratón. El móvil es secundario.
- **Varios modos de juego.** El duelo de debate no es la estructura de todo, y no debe parecerse a Pokémon:
  1. Enfadar a uno o varios enemigos identificando sus falacias, hasta que se van diciendo algo ofensivo. El jugador no sabe cuánto aguanta cada uno, y ese aguante no siempre encaja con su papel.
  2. Enfrentarse a una falacia en persona, que se esconde en varias frases, para sellarla en una carta.
  3. Subrayar las falacias de un texto más largo con el ratón o con el dedo. Cuanto más precisa la selección, más puntos.
  4. Al revés: el jugador dice las falacias eligiendo entre opciones, sin texto libre.
- **Enemigos:** criaturas mitológicas, animales o lo que sea, con aspecto épico y un papel moderno (político, cuñado, gamer, cotilla, musculitos).
- **Personajes del jugador:** aspecto glorioso, como los dioses del Olimpo, sin que tengan que ser esos dioses.
- **Las falacias son criaturas en cartas**, también de aspecto glorioso. Magic: The Gathering es solo una referencia de estilo: no copies sus cartas, marcos, símbolos ni personajes.
- **Cada carta da un poder ligado a su falacia**, con un efecto distinto en cada modo de juego.
- **Se contemplan las versiones de una misma falacia** (por ejemplo, weak man, hollow man e iron man para el hombre de paja). El modelo de datos debe admitirlas desde el principio, aunque llegan después de la primera versión.
- **Mazo:** máximo 10 cartas y solo una por familia, sea la base o una variante. En cada partida tocan 3 al azar.
- **Se puede perder en todos los modos**, siempre con humor y sin perder cartas:
  1. Enfadar enemigos: 3 vidas; se pierde una al acusar sin razón o equivocarse de falacia.
  2. Sellar: cada fallo rompe un sello; si no queda ninguno, la falacia se escapa.
  3. Subrayar: hay tiempo límite y hacen falta al menos 60 puntos de 100.
  4. Al revés: 3 vidas; se pierde una cada vez que pillan al jugador.
- **Presentación del nivel:** antes de cada partida se presenta al oponente de forma épica y el jugador lee sin prisa las 3 cartas que le han tocado. Empieza cuando quiere.
- **Los enemigos hablan letra por letra**, como en Animal Crossing: respetan los signos de puntuación, cada uno tiene su manera de hablar y, cuanto más enfadados están, más deprisa hablan. No hay límite de tiempo para leer: el tiempo para contestar empieza cuando terminan.
- **Se les puede interrumpir:** las opciones están a la vista desde que empiezan a hablar. Acertar antes de que terminen los enfada más, pero fallar cuesta más de lo que se gana.
- **Primera versión:** al menos 10 cartas base, sin variantes: hombre de paja, pendiente resbaladiza, ad hominem, falsa dicotomía, apelación a la autoridad, generalización apresurada, apelación a la mayoría, apelación a la naturaleza, falsa causa y razonamiento circular.

Las reglas detalladas están en el [documento de diseño](https://claude.ai/artifact/8iU6p8WEVDWSTyxgD5cYnk). Léelo antes de programar un modo. Lo que ahí figura como propuesta aún no está decidido.

## Sin decidir

No des nada de esto por hecho. Si una tarea depende de ello, pregunta a Joel.

- Resto del alcance de la primera versión (modos, enemigos) y orden de los modos
- Si las 3 cartas que tocan son solo poderes o también limitan las respuestas
- Resto de reglas y números de cada modo
- Efecto concreto de cada carta en cada modo, y herramientas que no son cartas
- Cómo se organizan y puntúan las variantes
- Cómo reacciona la máquina en el modo al revés
- Cómo se hacen las ilustraciones

Para programar, usa como punto de partida estos valores, fáciles de cambiar: cuatro falacias posibles por frase más la opción de dejarla pasar, interrumpir enfada el doble si se acierta y cuesta dos vidas si se falla, 2 sellos iniciales y 7 para atrapar la falacia, y un mínimo de 6 cartas en el mazo.

Cuando algo se decida, pásalo a "Decidido" en el mismo cambio.

## Bevy: lo que más falla

Bevy cambia su API cada pocos meses y lo que recuerdas probablemente sea de una versión anterior.

- Antes de usar una API de la que no estés seguro, compruébala en los ejemplos de la versión fijada: https://github.com/bevyengine/bevy/tree/v0.20.1/examples (no uses la rama `main`), o en el código descargado en `~/.cargo/registry/src/`.
- Si algo no compila, busca la API actual en esas fuentes. No pruebes variantes a ciegas ni bajes la versión de Bevy.
- Mensajes en cola: `#[derive(Message)]` con `MessageWriter` y `MessageReader`. Los `Event` se lanzan con `commands.trigger` y se reciben en observadores con `On<E>`.
- Botones: `bevy::ui_widgets::Button`, que emite `Activate`. No trae estilo propio.
- Antes de añadir un plugin de terceros, comprueba que sea compatible con Bevy 0.20.

## WebAssembly

- El objetivo es `wasm32-unknown-unknown` con WebGL2. No actives `webgpu`: sustituye a WebGL2 y deja fuera a los navegadores sin WebGPU.
- Todo corre en un solo hilo: nada de `std::thread` ni de operaciones que bloqueen.
- No hay sistema de archivos: carga los recursos con `AssetServer`.
- El audio no puede sonar hasta que el usuario interactúe con la página.
- Evita que haya que escribir texto: el teclado del móvil puede no abrirse dentro del canvas.
- Activa solo las features de Bevy que se usen (`default-features = false`), porque el tamaño afecta a la carga.

## Comandos

Requiere Rust 1.97.1 o posterior y [Trunk](https://github.com/trunk-rs/trunk).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

trunk serve              # desarrollo, con recarga automática
trunk build --release    # versión para publicar, en dist/
cargo test -p reglas     # las reglas y los datos, en segundos
cargo clippy --workspace --target wasm32-unknown-unknown -- -D warnings
cargo fmt --all
node arte/generar.cjs    # vuelve a dibujar el arte provisional
```

## Cómo está organizado

- `reglas/`: las reglas del juego, sin Bevy, con sus pruebas.
- `reglas/datos/`: falacias, enemigos, frases y números del juego, en archivos RON. Cada archivo explica sus campos. Las pruebas comprueban que son coherentes.
- `src/`: las pantallas. `discurso.rs` enseña lo que se está diciendo y `voz.rs` lo hace sonar. `partida.rs` une las acciones del jugador con las reglas; `estilo.rs` tiene los colores, las letras y los botones comunes.
- `assets/`: letras e imágenes. El arte es provisional y sale de `arte/generar.cjs`.

Las pantallas se diseñan para 1280 × 720 y se escalan solas. Al compilar para desarrollo, la consola del navegador muestra la respuesta correcta de cada frase, para poder probar partidas enteras.

## Forma de trabajar

- Separa las reglas del juego del código de Bevy para poder probarlas con `cargo test` sin abrir una ventana.
- Guarda las falacias y los textos como datos, no dentro del código.
- Da un cambio por terminado cuando pasen los tests y clippy y lo hayas visto funcionar en un navegador. Compilar no basta. Si no has podido probarlo, dilo.
- Cada falacia necesita una definición correcta y un ejemplo que no pueda confundirse con otra. Aquí el humor no justifica un error. Contrasta las definiciones de las variantes con fuentes fiables, no las escribas de memoria: se confunden con facilidad.

## Versiones

- Sube `Cargo.lock` al repositorio y fija Bevy con `=0.20.1`.
- Una revisión periódica busca desfases. Actualizar Bevy es una tarea aparte: no la mezcles con otros cambios y sigue la guía de migración oficial.
- Al cambiar de versión, actualiza también este archivo.
