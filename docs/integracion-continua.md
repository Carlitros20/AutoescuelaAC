# Sistemas de integración continua

## Criterios

Un sistema se tiene en cuenta si:

1. Lanza los tests con cada push y publica el resultado en GitHub con la [Checks API](https://docs.github.com/en/rest/checks/runs).
2. Es gratuito para repositorios públicos, sin dar una tarjeta ni poner máquinas propias.
3. Puede pasar los tests dentro de la imagen del proyecto o con la versión de Rust que se le indique.

Entre los que cumplen los tres se elige por el tiempo que pasa desde el push hasta que el resultado está en GitHub, porque hasta entonces no se sabe si el cambio ha roto algo.

Hay dos trabajos: pasar los tests en la imagen del proyecto, que trae la Rust estable, y pasarlos con otras versiones de Rust. Cada uno se ejecuta 10 veces en cada sistema y se queda con el de menor mediana, a la que no le afecta que una ejecución suelta se atasque. Si los dos trabajos los gana el mismo sistema, se queda con el de la imagen, y el de las otras versiones pasa al siguiente.
