# Logs

Se elige por separado dónde se guardan los logs, cómo llegan hasta allí, con qué formato y con qué biblioteca se escriben.

## Servidor

Un servidor se tiene en cuenta si:

1. Permite buscar por los datos de cada mensaje, como la clase o el error, para saber por qué a un profesor no le salió ningún sustituto.
2. Recibe los logs por red, para juntar los de todos los profesores.
3. Es software libre y se puede montar en un contenedor.

Entre los que los cumplen se elige el que menos memoria usa con los mismos logs, para que la autoescuela lo pueda tener en una máquina pequeña.

## Transporte

Un transporte se tiene en cuenta si envía cada dato del mensaje por separado, para poder buscar por él.

Entre los que lo cumplen se elige el que aceptan más servidores de los que se han tenido en cuenta, para poder cambiar de servidor sin tocar el código.

## Formato

Un formato se tiene en cuenta si conserva el nombre de cada dato, porque sin él no se puede buscar.

Entre los que lo cumplen se elige el que el servidor entiende sin configurar nada más. Si el transporte ya fija el formato, se usa ese.

## Biblioteca

Una biblioteca se tiene en cuenta si:

1. El *logger* se puede inyectar: se le pasa a `Agenda` al crearla, y cada test puede darle el suyo.
2. Tiene un driver para el transporte elegido.
3. El driver y el formato se cambian sin tocar `Agenda`.
4. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que necesita menos código propio para enviar los logs al servidor y para comprobarlos en los tests, porque ese código también hay que mantenerlo.
