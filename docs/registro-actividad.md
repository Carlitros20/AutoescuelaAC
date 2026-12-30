# Registro de actividad

## Búsqueda

Se buscan en crates.io, en la categoría [Debugging](https://crates.io/categories/development-tools::debugging) y con las palabras clave [logging](https://crates.io/keywords/logging) y [logger](https://crates.io/keywords/logger). Como salen miles, solo se miran las que tienen más de 100.000 descargas en los últimos 90 días (búsqueda del 30 de diciembre de 2026) y dicen servir para registrar la actividad de una aplicación.

## Criterios

Una biblioteca se tiene en cuenta si:

1. El registro se puede inyectar: se le pasa a `Agenda` y a `AlumnosRegistrados` al crearlos, y cada test puede darles el suyo.
2. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que menos tiempo añade a pasar los tests en la imagen del proyecto. La imagen solo descarga las dependencias, así que CircleCI las compila en cada push, y ese tiempo se suma a lo que se tarda en saber si un cambio ha roto algo. Cada una se mide con lo que necesita para escribir los mensajes en la terminal.

Se ejecuta 10 veces la imagen con cada biblioteca y 10 sin ninguna. Si el menor y el mayor tiempo de dos bibliotecas se solapan, se considera un empate, y se elige la que añade menos *crates* a `Cargo.lock`, porque son menos dependencias que mantener.

## Bibliotecas encontradas

Cumplen los criterios:

- [log](https://docs.rs/log) con [env_logger](https://docs.rs/env_logger), que escribe sus mensajes en la terminal.
- [log](https://docs.rs/log) con [flexi_logger](https://docs.rs/flexi_logger), que los escribe en la terminal o en ficheros.
- [logforth](https://docs.rs/logforth).
- [spdlog-rs](https://docs.rs/spdlog-rs).

No los cumplen:

- [tracing](https://docs.rs/tracing), por el primero: los tests que se pasan a la vez se quitan mensajes unos a otros. Con tracing ya añadido al proyecto, fallaron 46 de 200 veces.
- [slog](https://docs.rs/slog), por el segundo: para escribir en la terminal usa [slog-term](https://docs.rs/slog-term), que no publica una versión desde agosto de 2025.

## Medidas

Se ha añadido cada biblioteca con `cargo add` a una copia del proyecto sin registro, solo con lo que necesita para escribir en la terminal (env_logger y flexi_logger, sin sus opciones por defecto). Se ha construido la imagen y se ha ejecutado con `docker run --rm -v "$PWD:/app/test:ro"`, alternando las cinco variantes en cada vuelta. Tiempo de pasar los tests, con la mediana y el menor y el mayor:

- Sin ninguna: 1,1 s (de 1,0 a 1,1 s).
- env_logger: 1,4 s (de 1,3 a 1,5 s), con 8 *crates* en `Cargo.lock`.
- logforth: 1,4 s (de 1,4 a 1,7 s), con 2 *crates*.
- flexi_logger: 4,6 s (de 4,3 a 5,2 s), con 18 *crates*.
- spdlog-rs: 5,9 s (de 5,2 a 6,2 s), con 62 *crates*.

## Elección

env_logger y logforth empatan, porque sus tiempos se solapan. Se elige logforth, que añade 2 *crates* y env_logger, 8.
