# Configuración

Lo que se configura es el nivel del [registro de actividad](registro-actividad.md), para poder ver más o menos detalle sin cambiar el código.

## Búsqueda

Además de la biblioteca estándar, se buscan en crates.io, en la categoría [Configuration](https://crates.io/categories/config) y con las palabras clave [env](https://crates.io/keywords/env) y [environment](https://crates.io/keywords/environment). Solo se tienen en cuenta las que leen la configuración de las variables de entorno.

## Criterios

Una biblioteca se tiene en cuenta si:

1. Un test le puede dar las variables sin cambiar las del proceso. Cambiarlas [no es seguro](https://doc.rust-lang.org/std/env/fn.set_var.html#safety) si otro hilo las está leyendo, y `cargo test` pasa los tests a la vez en el mismo proceso.
2. Compila con la estable, la beta y la *nightly*, que son las versiones de Rust con las que se pasan los tests.

Entre las que los cumplen se elige la que menos tiempo añade a pasar los tests en la imagen del proyecto, medido igual que con el registro de actividad. La biblioteca estándar no añade nada. Si el menor y el mayor tiempo de dos se solapan, se elige la que añade menos *crates* a `Cargo.lock`.

## Bibliotecas encontradas

Cumplen los criterios:

- La biblioteca estándar, con [`std::env::var`](https://doc.rust-lang.org/std/env/fn.var.html). Es una función, así que se le puede pasar a la configuración, y un test le pasa otra que da sus propias variables.
- [config](https://docs.rs/config), con [`Environment::source`](https://docs.rs/config/latest/config/struct.Environment.html#method.source).
- [envy](https://docs.rs/envy), con [`from_iter`](https://docs.rs/envy/latest/envy/fn.from_iter.html).
- [envconfig](https://docs.rs/envconfig), con [`init_from_hashmap`](https://docs.rs/envconfig/latest/envconfig/trait.Envconfig.html#tymethod.init_from_hashmap).
- [conf](https://docs.rs/conf), con [`ConfBuilder::env`](https://docs.rs/conf/latest/conf/struct.ConfBuilder.html#method.env).

Se descartan por el primer criterio [figment](https://docs.rs/figment), [twelf](https://docs.rs/twelf) y [environs](https://docs.rs/environs): solo leen las variables del proceso, y para probarlas hay que cambiarlas.

## Elección

Se elige la biblioteca estándar. No añade nada que compilar, así que ninguna de las demás puede tardar menos, y si alguna empatara, añade menos *crates*. Por eso no hace falta medirlas.

## Servidor de configuración

Con varias copias de la aplicación, el nivel se guarda en un servidor de configuración, para cambiarlo en un solo sitio. Su dirección se lee del entorno, y si no contesta, el nivel se lee del entorno como hasta ahora.

### Búsqueda

Se parte de los servidores que nombra el [tema de microservicios](https://github.com/JJ/IV/blob/master/documentos/temas/Microservicios.md#configuración-externa) de la asignatura: etcd, ZooKeeper y Consul. Sus clientes se buscan en crates.io por el nombre de cada uno.

### Criterios

Un cliente se tiene en cuenta si:

1. Puede leer un valor con un tiempo máximo de espera. Si el servidor no contesta, la aplicación tiene que seguir con el nivel del entorno sin quedarse parada, y en CircleCI no hay servidor.
2. Compila con la estable, la beta y la *nightly*.

Entre los que los cumplen se elige el que menos tiempo añade a pasar los tests en la imagen, medido igual que con el registro de actividad, y con él su servidor. Si el menor y el mayor tiempo de dos se solapan, se elige el que añade menos *crates*.
