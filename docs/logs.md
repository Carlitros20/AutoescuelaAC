# Logs

Se elige por separado dónde se guardan los logs, cómo llegan hasta allí, con qué formato y con qué biblioteca se escriben.

## Servidor

Un servidor se tiene en cuenta si:

1. Permite buscar por los datos de cada mensaje, como la clase o el error, para saber por qué a un profesor no le salió ningún sustituto.
2. Recibe los logs por red, para juntar los de todos los profesores.
3. Es software libre y se puede montar en un contenedor.

Entre los que los cumplen se elige el que menos memoria usa con los mismos logs, para que la autoescuela lo pueda tener en una máquina pequeña.

Se han buscado en el [mapa de la CNCF](https://landscape.cncf.io/) y en [awesome-sysadmin](https://github.com/awesome-foss/awesome-sysadmin), y se ha enviado a cada uno 10.000 mensajes como los de la agenda. VictoriaLogs 1.57.0 usa 37 MiB de memoria, Quickwit 0.9.3 usa 62, Loki 3.6.24 usa 70, Parseable 3.2.10 usa 182, OpenObserve 1.3.0 usa 403 y OpenSearch 3.10.1, con su configuración por defecto, 1546.

Se usa [VictoriaLogs](https://docs.victoriametrics.com/victorialogs/).

## Transporte

Un transporte se tiene en cuenta si envía cada dato del mensaje por separado, para poder buscar por él.

Entre los que lo cumplen se elige el que aceptan más servidores de los que se han tenido en cuenta, para poder cambiar de servidor sin tocar el código.

[OpenTelemetry](https://opentelemetry.io/docs/specs/otlp/) lo aceptan cinco de los seis, todos menos OpenSearch. La API `_bulk` de Elasticsearch la aceptan cuatro: VictoriaLogs, Quickwit, OpenObserve y OpenSearch. Syslog, solo VictoriaLogs.

Se usa OpenTelemetry por HTTP.

## Formato

Un formato se tiene en cuenta si conserva el nombre de cada dato, porque sin él no se puede buscar.

Entre los que lo cumplen se elige el que el servidor entiende sin configurar nada más. Si el transporte ya fija el formato, se usa ese.

OpenTelemetry ya lo fija: cada mensaje lleva su texto, su nivel y sus datos, cada uno con su nombre.

## Biblioteca

Una biblioteca se tiene en cuenta si:

1. El *logger* se puede inyectar: se le pasa a `Agenda` al crearla, y cada test puede darle el suyo.
2. Tiene un driver para el transporte elegido.
3. El driver y el formato se cambian sin tocar `Agenda`.
4. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que necesita menos código propio para enviar los logs al servidor y para comprobarlos en los tests, porque ese código también hay que mantenerlo.

Los cumplen tres de las que hay en [crates.io](https://crates.io/): [logforth](https://docs.rs/logforth), [spdlog-rs](https://docs.rs/spdlog-rs) y [emit](https://docs.rs/emit). Con cada una se ha escrito la misma agenda, se ha enviado un mensaje a VictoriaLogs y se ha comprobado en un test:

- Con logforth basta con darle el nivel y el destino. En los tests se usa el destino en memoria que ya trae OpenTelemetry.
- Con spdlog-rs los tests son iguales, pero hay que darle un formato para que no repita los datos dentro del texto y tratar los errores que puede dar al crear el *logger*.
- Con emit hay que pedirle que envíe los últimos mensajes antes de cerrar y, en los tests, guardar los mensajes con código propio.

Se usa logforth.
