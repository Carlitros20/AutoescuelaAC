# Configuración

Se elige por separado la biblioteca que junta los valores y el servidor del que los leen todas las copias de la aplicación. De la línea de órdenes no se lee nada, porque todavía no hay un programa que lanzar.

## Biblioteca

Una biblioteca se tiene en cuenta si:

1. Junta los valores de varios sitios con un orden de prioridad: el servidor, el entorno y un valor por defecto.
2. Admite sitios nuevos sin cambiar el código que usa los valores. Así puede leer del servidor y, cuando haya un programa, de la línea de órdenes.
3. Un test puede darle sus propios valores, sin cambiar las variables de entorno.
4. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que necesita menos código propio para leer del servidor, porque ese código también hay que mantenerlo.

## Servidor de configuración

Con varias copias de la aplicación, el nivel se guarda en un servidor de configuración, para cambiarlo en un solo sitio. Su dirección se lee del entorno, y si no contesta, el nivel se lee del entorno como hasta ahora.

### Búsqueda

Se parte de los servidores que nombra el [tema de microservicios](https://github.com/JJ/IV/blob/master/documentos/temas/Microservicios.md#configuración-externa) de la asignatura: etcd, ZooKeeper y Consul. Sus clientes se buscan en crates.io por el nombre de cada uno.

### Criterios

Un cliente se tiene en cuenta si:

1. Puede leer un valor con un tiempo máximo de espera. Si el servidor no contesta, la aplicación tiene que seguir con el nivel del entorno sin quedarse parada, y en CircleCI no hay servidor.
2. Está mantenido: ha publicado una versión en el último año, como se pide a las bibliotecas de configuración.
3. Compila en la imagen del proyecto sin instalar nada más. Si no, la imagen tendría que crecer solo para leer un valor.

Si los cumple más de uno, se elige el que menos tiempo añade a pasar los tests en la imagen.

### Clientes encontrados

Solo cumple los tres [zookeeper-client](https://docs.rs/zookeeper-client), de ZooKeeper. Es asíncrono, así que se usa con [tokio](https://docs.rs/tokio), que pone el tiempo máximo de espera.

No cumplen el segundo:

- De ZooKeeper, [tokio-zookeeper](https://docs.rs/tokio-zookeeper) y [zookeeper-async](https://docs.rs/zookeeper-async), que no publican una versión desde 2024, y [zookeeper](https://docs.rs/zookeeper), desde 2023.
- De etcd, [etcd-rs](https://docs.rs/etcd-rs), desde 2023.
- De Consul, [consulrs](https://docs.rs/consulrs), [consul](https://docs.rs/consul) y [consul-rs](https://docs.rs/consul-rs), desde 2021.

No cumplen el tercero:

- De etcd, [etcd-client](https://docs.rs/etcd-client), porque necesita `protoc` para compilar y no está en la imagen.
- De Consul, [rs-consul](https://docs.rs/rs-consul), porque necesita un ensamblador y tampoco está.

### Elección

Se elige ZooKeeper con zookeeper-client, que es el único que cumple los criterios.
