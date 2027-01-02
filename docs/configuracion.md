# Configuración

Se elige por separado la biblioteca que junta los valores y el servidor del que los leen todas las copias de la aplicación. De la línea de órdenes no se lee nada, porque todavía no hay un programa que lanzar.

## Biblioteca

Una biblioteca se tiene en cuenta si:

1. Junta los valores de varios sitios con un orden de prioridad: el servidor, el entorno y un valor por defecto.
2. Admite sitios nuevos sin cambiar el código que usa los valores. Así puede leer del servidor y, cuando haya un programa, de la línea de órdenes.
3. Un test puede darle sus propios valores, sin cambiar las variables de entorno.
4. Está mantenida: ha publicado una versión en el último año. Si está abandonada, sus fallos se quedan sin arreglar y habría que cambiarla por otra.

Entre las que los cumplen se elige la que necesita menos código propio para leer del servidor, porque ese código también hay que mantenerlo.

## Servidor

Un servidor se tiene en cuenta si:

1. Se puede leer un valor con su API REST, para que lo haga la biblioteca de configuración sin un cliente distinto para cada servidor.
2. Es software libre y se puede montar en un contenedor.

Entre los que los cumplen se elige el que menos memoria usa, porque compartiría una máquina pequeña con el [servidor de logs](logs.md).
