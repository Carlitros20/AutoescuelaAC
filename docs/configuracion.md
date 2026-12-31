# Configuración

Se configuran la ruta del fichero de alumnos, porque cada autoescuela tiene el suyo, y el nivel del [registro de actividad](registro-actividad.md), para poder ver más o menos detalle sin cambiar el código.

## Búsqueda

Además de la biblioteca estándar, se buscan en crates.io, en la categoría [Configuration](https://crates.io/categories/config) y con las palabras clave [configuration](https://crates.io/keywords/configuration), [env](https://crates.io/keywords/env) y [environment](https://crates.io/keywords/environment). Como salen miles, solo se miran las que tienen más de 100.000 descargas en los últimos 90 días (búsqueda del 31 de diciembre de 2026) y dicen servir para configurar una aplicación.

## Criterios

Una biblioteca se tiene en cuenta si:

1. Junta la configuración de varios sitios, con un orden de prioridad: el servidor de configuración, el entorno y un valor por defecto.
2. Se puede inyectar: un test puede darle sus propios valores, sin cambiar las variables de entorno.
3. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que menos tiempo añade a pasar los tests en la imagen del proyecto, medido igual que con el registro de actividad. Si el menor y el mayor tiempo de dos se solapan, se elige la que añade menos *crates* a `Cargo.lock`.

## Bibliotecas encontradas

Cumplen los criterios:

- [config](https://docs.rs/config).
- [figment](https://docs.rs/figment).
- [figment2](https://docs.rs/figment2), una copia de figment que mantienen otras personas.
- [confique](https://docs.rs/confique).

No los cumplen:

- La biblioteca estándar, por el primero: [`std::env::var`](https://doc.rust-lang.org/std/env/fn.var.html) solo lee las variables de entorno.
- [envy](https://docs.rs/envy), por el primero y el tercero: también lee solo el entorno, y no publica una versión desde 2021.
- [envconfig](https://docs.rs/envconfig) y [conf](https://docs.rs/conf), por el tercero: sus últimas versiones son del 10 y del 17 de diciembre de 2025.

## Medidas

Tiempo de pasar los tests en la imagen, con la mediana y el menor y el mayor, medido igual que con el registro de actividad. A config y confique se les han quitado los formatos de fichero, que no se usan:

- Sin ninguna: 0,9 s (de 0,8 a 1,1 s).
- config: 2,6 s (de 2,5 a 2,8 s), con 10 *crates* en `Cargo.lock`.
- figment: 3,0 s (de 2,9 a 3,6 s), con 12 *crates*.
- figment2: 3,0 s (de 2,9 a 3,2 s), con 12 *crates*.
- confique: 3,9 s (de 3,8 a 4,4 s), con 10 *crates*.

## Elección

Se elige config, que es la que menos tarda y no se solapa con las demás.

## Servidor de configuración

Con varias copias de la aplicación, el nivel se guarda en un servidor de configuración, para cambiarlo en un solo sitio. Su dirección se lee del entorno, y si no contesta, el nivel se lee del entorno como hasta ahora.

### Búsqueda

Se parte de los servidores que nombra el [tema de microservicios](https://github.com/JJ/IV/blob/master/documentos/temas/Microservicios.md#configuración-externa) de la asignatura: etcd, ZooKeeper y Consul. Sus clientes se buscan en crates.io por el nombre de cada uno.

### Criterios

Un cliente se tiene en cuenta si:

1. Puede leer un valor con un tiempo máximo de espera. Si el servidor no contesta, la aplicación tiene que seguir con el nivel del entorno sin quedarse parada, y en CircleCI no hay servidor.
2. Compila con la estable, la beta y la *nightly*.

Entre los que los cumplen se elige el que menos tiempo añade a pasar los tests en la imagen, medido igual que con el registro de actividad, y con él su servidor. Si el menor y el mayor tiempo de dos se solapan, se elige el que añade menos *crates*.

### Clientes encontrados

Cumplen los criterios zookeeper-client, zookeeper-async y tokio-zookeeper, los tres de ZooKeeper. Son asíncronos, así que se usan con [tokio](https://docs.rs/tokio) y su [`timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html): contra una dirección que no contesta, los tres dejan de esperar al segundo.

Se descartan por el segundo criterio:

- [etcd-client](https://docs.rs/etcd-client) y [etcd-rs](https://docs.rs/etcd-rs), de etcd, porque necesitan [`protoc`](https://docs.rs/prost-build/latest/prost_build/#sourcing-protoc) para compilar, y no está en la imagen.
- [rs-consul](https://docs.rs/rs-consul), de Consul, porque compila código en ensamblador y la imagen no tiene ensamblador. [consulrs](https://docs.rs/consulrs), [consul](https://docs.rs/consul) y [consul-rs](https://docs.rs/consul-rs) necesitan OpenSSL, que tampoco está.
- [zookeeper](https://docs.rs/zookeeper), que no compila con la beta ni con la *nightly*.

### Medidas

Tiempo de pasar los tests en la imagen, con la mediana y el menor y el mayor, medido igual que con el registro de actividad:

- Sin ninguno: 4,4 s (de 4,0 a 5,2 s).
- tokio-zookeeper: 8,7 s (de 7,5 a 9,5 s), con 79 *crates* en `Cargo.lock`.
- zookeeper-async: 10,9 s (de 9,6 a 15,4 s), con 94 *crates*.
- zookeeper-client: 12,5 s (de 11,5 a 18,6 s), con 138 *crates*.

### Elección

Se elige ZooKeeper con tokio-zookeeper, que es el que menos tarda y no se solapa con los demás.
