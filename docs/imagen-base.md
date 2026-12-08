# Imagen base del entorno de pruebas

## Criterios de búsqueda

Se busca en Docker Hub, que es el registro del que se descargan las imágenes por defecto. Se consideran dos tipos de imagen:

- Las que ya traen Rust: se busca «rust» y solo se tienen en cuenta las *Docker Official Images* y las de *Verified Publisher*, porque se sabe quién las mantiene.
- Las de un sistema operativo sobre el que se instala Rust: las *Docker Official Images* de distribuciones Linux.

Solo se tienen en cuenta las que hayan publicado una versión en el último año.

## Criterios de aceptación

Una imagen se acepta si cumple todos:

1. Permite ejecutar los tests con la última versión estable de Rust, la que pide `rust-toolchain.toml`, ya sea porque la trae o porque se puede instalar.
2. Se puede instalar en ella `make`, el gestor de tareas, porque los tests se lanzan con `make test`.
3. Tiene una etiqueta sin número de versión que apunta a la última publicada, para que la imagen se actualice sin tener que cambiar el `Dockerfile`.
4. Ejecuta los tests con un usuario sin privilegios y con los fuentes en un directorio sin permiso de escritura.

Entre las aceptadas se elige la de menor **coste de uso**, que es el tamaño de la imagen con todo instalado: es lo que se descarga cada vez que se usa y no cambia de una medida a otra. El tiempo de descarga y el de los tests también se miden, pero no ordenan las imágenes, porque dependen de la red y de la máquina en el momento de medir: la descarga se mide para ver si sigue al tamaño, y los tests se ejecutan para comprobar el criterio 4 en cada candidata.

## Imágenes encontradas

Búsqueda hecha el 2026-12-07.

### Con Rust

Al buscar «rust», cumplen los criterios de búsqueda:

- `rust`, la *Docker Official Image*, en sus variantes con Debian (`trixie` y `bookworm`, normales y `slim`) y con Alpine.
- `cimg/rust`, de CircleCI (*Verified Publisher*).
- `ubuntu/rust`, de Canonical (*Verified Publisher*).
- `cleanstart/rust`, de CleanStart (*Verified Publisher*).

Se descartan `circleci/rust` y `okteto/rust`, que no publican desde 2021 y 2020.

### Distribuciones Linux

Cumplen los criterios de búsqueda las *Docker Official Images* de `debian`, `ubuntu`, `alpine`, `fedora`, `archlinux`, `almalinux`, `rockylinux`, `oraclelinux`, `amazonlinux`, `photon`, `mageia` y `alt`.

Se descartan `clearlinux`, `centos`, `sl`, `clefos` y `opensuse`, que Docker Hub marca como obsoletas.

## Criterios 1 a 3

Se han comprobado abriendo un shell en la última versión de cada imagen.

- `ubuntu/rust` no se acepta: trae Rust 1.93.1, que no es la estable, y no tiene gestor de paquetes para instalarla ni para instalar `make`.
- `cleanstart/rust` trae la estable, 1.100.1, pero solo tiene gestor de paquetes (`apk`) para instalar `make` en la variante `latest-dev`, que es la que se acepta.
- De `rust` se aceptan `latest` y `slim`, sobre la última Debian, y `alpine`, sobre la última Alpine. Las de `bookworm` fijan una Debian anterior, la 12.
- `cimg/rust` y `oraclelinux` no se aceptan: todas sus etiquetas llevan número de versión.
- Las demás distribuciones tienen etiqueta `latest`, y en su repositorio están `make`, `gcc` y `curl` para descargar `rustup`, con el que se instala la estable. De `gcc` no se usa el compilador de C: Rust enlaza con `rust-lld`, que viene con Rust, y usa el programa `gcc` solo para llamarlo con los ficheros de arranque (`crtbegin.o` y `crtend.o`) y la biblioteca `libgcc`, que son de `gcc`. En `photon` se ha comprobado que los tests pasan sin `ld` ni `as`, que no están instalados, y borrando `cc1`, `cc1plus` y `lto1`, unos 111 MB; pero vienen en el mismo paquete que el programa `gcc`, así que hay que instalarlo entero.

Las que se aceptan aquí se construyen para comprobar el criterio 4 y medir su coste de uso.

## Criterio 4 y coste de uso

Cada candidata se ha construido en su commit con un `Dockerfile` que instala `make`, el enlazador y Rust con el usuario sin privilegios, y lanza `make test`. Se han medido en GitHub Actions con el [workflow de medición](https://github.com/Carlitros20/AutoescuelaAC/blob/medir-imagenes/.github/workflows/medir.yml), que construye cada candidata y la sube a Docker Hub, y en otra máquina sin nada descargado da su tamaño comprimido según Docker Hub, que es lo que se descarga, la descarga tres veces y ejecuta los tests tres veces con `docker run -u 1001` y los fuentes en solo lectura. Los resultados son de [esta ejecución](https://github.com/Carlitros20/AutoescuelaAC/actions/runs/47868702204), del 2026-12-07.

Todas pasan el criterio 4. Los tiempos están en segundos; la primera ejecución de los tests es siempre más lenta porque la máquina no tiene nada en caché.

- `photon` ([f8ca968](https://github.com/Carlitros20/AutoescuelaAC/commit/f8ca968)): 340,2 MB. Descarga en 9,8, 4,8 y 5,9; tests en 6,3, 0,75 y 0,78. No trae `/opt`, y `gcc` no instala las bibliotecas de glibc, así que se instala `glibc-devel`. Tampoco trae `useradd`: se midió instalando `shadow` para tenerlo, y en la imagen final el usuario se crea escribiendo sus líneas en `/etc/passwd` y `/etc/group`, lo que la deja unos 6 MB más pequeña.
- `ubuntu` ([bd83944](https://github.com/Carlitros20/AutoescuelaAC/commit/bd83944)): 355,6 MB. Descarga en 7,4, 6,8 y 5,9; tests en 5,7, 0,78 y 0,76. Trae el usuario `ubuntu` con UID 1000 en los grupos `sudo` y `adm`, que se borra.
- `rockylinux` ([fdf6188](https://github.com/Carlitros20/AutoescuelaAC/commit/fdf6188)): 355,7 MB. Descarga en 6,8, 6,4 y 5,7; tests en 6,2, 0,77 y 0,79.
- `alpine` ([4d4c3a3](https://github.com/Carlitros20/AutoescuelaAC/commit/4d4c3a3)): 356,2 MB. Descarga en 22,8, 22,5 y 10,0; tests en 3,8, 1,47 y 1,48, más lentos porque Rust compila para musl.
- `almalinux` ([32b069f](https://github.com/Carlitros20/AutoescuelaAC/commit/32b069f)): 364,9 MB. Descarga en 7,0, 5,8 y 5,2; tests en 6,8, 0,72 y 0,71.
- `debian` ([26fd0a5](https://github.com/Carlitros20/AutoescuelaAC/commit/26fd0a5)): 368,0 MB. Descarga en 20,6, 6,6 y 6,4; tests en 3,2, 0,90 y 0,90.
- `fedora` ([b16bd5b](https://github.com/Carlitros20/AutoescuelaAC/commit/b16bd5b)): 368,0 MB. Descarga en 8,5, 5,3 y 5,3; tests en 4,5, 0,55 y 0,55.
- `amazonlinux` ([3fa4180](https://github.com/Carlitros20/AutoescuelaAC/commit/3fa4180)): 371,1 MB. Descarga en 13,9, 18,2 y 17,1; tests en 6,2, 0,80 y 0,79.
- `cleanstart/rust:latest-dev` ([2e35056](https://github.com/Carlitros20/AutoescuelaAC/commit/2e35056)): 431,7 MB. Descarga en 16,6, 8,0 y 6,9; tests en 5,6, 0,81 y 0,81. Trae Rust como paquete del sistema, sin `rustup`, así que no lee `rust-toolchain.toml`.
- `mageia` ([f0e512a](https://github.com/Carlitros20/AutoescuelaAC/commit/f0e512a)): 432,7 MB. Descarga en 9,3, 7,5 y 7,3; tests en 3,6, 0,73 y 0,73.
- `archlinux` ([277dd06](https://github.com/Carlitros20/AutoescuelaAC/commit/277dd06)): 467,0 MB. Descarga en 8,9, 8,6 y 8,8; tests en 4,1, 0,83 y 0,83. Instalar paquetes obliga a actualizar todo el sistema.
- `alt` ([58bcb66](https://github.com/Carlitros20/AutoescuelaAC/commit/58bcb66)): 518,9 MB. Descarga en 10,9, 10,5 y 8,6; tests en 4,3, 0,86 y 0,85.
- `rust:slim` ([c0842bf](https://github.com/Carlitros20/AutoescuelaAC/commit/c0842bf)): 545,3 MB. Descarga en 9,9, 9,6 y 9,6; tests en 4,2, 0,80 y 0,80.
- `rust:alpine` ([9d27d23](https://github.com/Carlitros20/AutoescuelaAC/commit/9d27d23)): 621,1 MB. Descarga en 14,6, 11,5 y 10,2; tests en 9,6, 1,34 y 1,50.
- `rust:latest` ([a2179b9](https://github.com/Carlitros20/AutoescuelaAC/commit/a2179b9)): 825,7 MB. Descarga en 15,9, 16,0 y 17,1; tests en 9,0, 0,78 y 0,81.

Las tres de `rust` traen la estable instalada con el nombre de su versión, y `rustup` no deja registrarla como `stable`, así que hay que instalarla otra vez y llevan Rust dos veces.

## Elección

Se elige `photon:latest`, la que menos ocupa: 340,2 MB, unos 15 MB menos que `ubuntu`, `rockylinux` y `alpine`, las siguientes.

El tiempo de descarga no sirve para ordenarlas: cambia más de una descarga a otra de la misma imagen que entre imágenes de tamaño parecido, como `alpine`, que tarda 22,8 s y 10,0 s, o `debian`, 20,6 s y 6,4 s. El tamaño no cambia y es lo que se descarga cada vez que se usa la imagen. Los tests, a partir de la segunda ejecución, tardan en `photon` lo mismo que en casi todas, entre 0,7 y 0,9 s; solo `fedora` baja a 0,55 s, 0,2 s menos a cambio de 28 MB más.

Las capturas son de la ejecución y de las medidas de las tres que menos ocupan, por si los registros de GitHub Actions dejan de estar disponibles:

![Ejecución del workflow de medición, con todos los trabajos completados](../img/imagen-base-ejecucion.png)
![Tamaño y descargas de photon](../img/imagen-base-photon.png)
![Tamaño y descargas de ubuntu](../img/imagen-base-ubuntu.png)
![Tamaño y descargas de rockylinux](../img/imagen-base-rockylinux.png)
