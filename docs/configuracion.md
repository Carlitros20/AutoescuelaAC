# Configuración

Lo que se configura es el nivel del [registro de actividad](registro-actividad.md), para poder ver más o menos detalle sin cambiar el código.

## Búsqueda

Además de la biblioteca estándar, se buscan en crates.io, en la categoría [Configuration](https://crates.io/categories/config) y con las palabras clave [env](https://crates.io/keywords/env) y [environment](https://crates.io/keywords/environment). Solo se tienen en cuenta las que leen la configuración de las variables de entorno.

## Criterios

Una biblioteca se tiene en cuenta si:

1. Un test le puede dar las variables sin cambiar las del proceso. Cambiarlas [no es seguro](https://doc.rust-lang.org/std/env/fn.set_var.html#safety) si otro hilo las está leyendo, y `cargo test` pasa los tests a la vez en el mismo proceso.
2. Compila con la estable, la beta y la *nightly*, que son las versiones de Rust con las que se pasan los tests.

Entre las que los cumplen se elige la que menos tiempo añade a pasar los tests en la imagen del proyecto, medido igual que con el registro de actividad. La biblioteca estándar no añade nada. Si el menor y el mayor tiempo de dos se solapan, se elige la que añade menos *crates* a `Cargo.lock`.
