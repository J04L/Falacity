# Falacias

Un juego de navegador en el que cazas falacias a personajes gloriosos y ridículos hasta que se marchan furiosos.

Esta primera versión tiene un modo, «Sácalos de quicio», un enemigo (la hidra cuñado) y 10 cartas. El arte es provisional.

## Jugar en tu ordenador

Hace falta [Rust](https://rustup.rs) y [Trunk](https://github.com/trunk-rs/trunk).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --open
```

La primera compilación tarda unos minutos. Se juega con el ratón o con el dedo. Con el teclado, los números del 1 al 4 eligen una falacia, el espacio deja pasar la frase e Intro muestra lo que falta por decir. La M silencia las voces.

## Cambiar el juego sin programar

Las frases, las falacias, los enemigos y los números (vidas, tiempo, probabilidades) están en [`reglas/datos`](reglas/datos).

Las letras Cinzel y Alegreya Sans se usan con licencia SIL Open Font.
