# Registro de actividad

## Búsqueda

Se buscan en crates.io, en la categoría [Debugging](https://crates.io/categories/development-tools::debugging) y con las palabras clave [logging](https://crates.io/keywords/logging) y [logger](https://crates.io/keywords/logger). Solo se tienen en cuenta las que registran la actividad de una aplicación, no las de métricas, sistemas embebidos o el navegador.

## Criterios

Una biblioteca se tiene en cuenta si:

1. El registro, con su nivel, es un valor que se le pasa a `Agenda` y a `AlumnosRegistrados`, sin nada global. `cargo test` pasa los tests a la vez en el mismo proceso, y cada uno tiene que poder darles el suyo.
2. Compila con la estable, la beta y la *nightly*, que son las versiones de Rust con las que se pasan los tests.

Entre las que los cumplen se elige la que menos tiempo añade a pasar los tests en la imagen del proyecto. La imagen solo descarga las dependencias, así que CircleCI las compila en cada push, y ese tiempo se suma a lo que se tarda en saber si un cambio ha roto algo. Cada una se mide con lo que necesita para escribir los mensajes en la terminal.

Se ejecuta 10 veces la imagen con cada biblioteca y 10 sin ninguna. Si el menor y el mayor tiempo de dos bibliotecas se solapan, se considera un empate, y se elige la que añade menos *crates* a `Cargo.lock`, porque son menos dependencias que mantener.
