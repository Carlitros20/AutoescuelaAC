# Imagen base del entorno de pruebas

## Criterios de búsqueda

Se busca en Docker Hub, que es el registro del que se descargan las imágenes por defecto. Se consideran dos tipos de imagen:

- Las que ya traen Rust: se busca «rust» y solo se tienen en cuenta las *Docker Official Images* y las de *Verified Publisher*, porque se sabe quién las mantiene.
- Las de un sistema operativo sobre el que se instala Rust: las *Docker Official Images* de distribuciones Linux.

Solo se tienen en cuenta las que hayan publicado una versión en el último año.

## Criterios de aceptación

Una imagen se acepta si cumple todos:

1. Permite ejecutar los tests con la versión de Rust fijada en `rust-toolchain.toml`, ya sea porque la trae o porque se puede instalar.
2. Se puede instalar en ella `make`, el gestor de tareas, porque los tests se lanzan con `make test`.
3. Se usa la última versión publicada de la imagen que permita usar esa versión de Rust.
4. Ejecuta los tests con un usuario sin privilegios y con los fuentes en un directorio sin permiso de escritura.

Entre las aceptadas se elige la de menor **coste de uso**: el tamaño de la imagen con todo instalado, que es lo que se descarga cada vez que se usa, y el tiempo que tarda en ejecutar los tests, que incluye compilar porque lo compilado no se guarda junto a los fuentes.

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
