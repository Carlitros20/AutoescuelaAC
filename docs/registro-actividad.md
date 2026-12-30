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

- [slog](https://docs.rs/slog), que escribe en la terminal con [slog-term](https://docs.rs/slog-term).
- [logkit](https://docs.rs/logkit).

Se descartan por el primer criterio:

- [log](https://docs.rs/log) y las que escriben a través de él: env_logger, fern, log4rs, simplelog, flexi_logger, structured-logger, captains-log, simple-log, femme, pretty_env_logger y loggerv. Sus macros aceptan un registro concreto, pero solo escriben si el mensaje llega al [nivel global](https://docs.rs/log/latest/log/fn.max_level.html), que es el mismo para todos los tests.
- [paris](https://docs.rs/paris), porque no tiene niveles.
- [tracing](https://docs.rs/tracing). Cada sitio del código que escribe un mensaje [guarda](https://docs.rs/tracing-core/latest/tracing_core/callsite/index.html#performing-static-filtering), para todo el programa, si le interesa a algún registro de los que están activos. Si un test con un registro que no escribe nada pasa el primero por un mensaje, puede quedar marcado como que no interesa, y los tests que se pasan a la vez se quedan sin él. Con tracing ya añadido al proyecto, los tests fallaron 46 de 200 veces.

## Medidas

Se ha añadido cada biblioteca con `cargo add` a una copia del proyecto, se ha construido la imagen y se ha ejecutado con `docker run --rm -v "$PWD:/app/test:ro"`, alternando las cuatro variantes en cada vuelta. Tiempo de pasar los tests, con la mediana y el menor y el mayor:

- Sin ninguna: 1,0 s (de 1,0 a 1,6 s).
- tracing: 4,2 s (de 4,0 a 4,3 s), con 22 *crates* en `Cargo.lock`.
- slog: 4,2 s (de 3,9 a 4,5 s), con 55 *crates*.
- logkit: 7,8 s (de 7,3 a 8,0 s), con 82 *crates*.

tracing se midió antes de ver que no cumple el primer criterio.

## Elección

Se elige slog, que tarda casi la mitad que logkit.
