# Sistemas de integración continua

## Criterios

Un sistema se tiene en cuenta si:

1. Lanza los tests con cada push y publica el resultado en GitHub con la [Checks API](https://docs.github.com/en/rest/checks/runs).
2. Es gratuito para repositorios públicos, sin dar una tarjeta ni poner máquinas propias.
3. Puede pasar los tests dentro de la imagen del proyecto o con la versión de Rust que se le indique.

Entre los que cumplen los tres se elige por el tiempo que pasa desde el push hasta que el resultado está en GitHub, porque hasta entonces no se sabe si el cambio ha roto algo.

Hay dos trabajos: pasar los tests en la imagen del proyecto, que trae la Rust estable, y pasarlos con otras versiones de Rust. Cada uno se ejecuta 10 veces en cada sistema y se queda con el de menor mediana, a la que no le afecta que una ejecución suelta se atasque. Si los dos trabajos los gana el mismo sistema, se queda con el de la imagen, y el de las otras versiones pasa al siguiente.

## Sistemas encontrados

Se han buscado en la categoría [Continuous integration](https://github.com/marketplace?category=continuous-integration&type=apps) de GitHub Marketplace y en [awesome-ci](https://github.com/ligurio/awesome-ci).

Cumplen los criterios:

- [GitHub Actions](https://docs.github.com/en/actions).
- [CircleCI](https://circleci.com/docs/guides/plans-pricing/credits/), que publica con la Checks API si se [activa su aplicación](https://circleci.com/docs/guides/integration/status-updates/).
- [Buildkite](https://buildkite.com/pricing/), que publica con la Checks API si se [indica en su configuración](https://buildkite.com/docs/pipelines/configure/notify).
- [Codemagic](https://docs.codemagic.io/billing/pricing/), solo para las otras versiones de Rust: las máquinas de su plan gratuito son macOS y no pueden usar la imagen.

Se descartan:

- Por el primer criterio, Semaphore, AppVeyor y Scrutinizer: publican el resultado como *status* y en su documentación no se ha encontrado cómo hacerlo con la Checks API. Se ha visto en commits de proyectos que usan [Semaphore](https://github.com/confluentinc/librdkafka/commit/26b39a8e371301f550625b14a8d9f4f7be4c38f4) y [AppVeyor](https://github.com/hhblaze/DBreeze/commit/9cf5f3aa9cee34edff1664b6f14ff46b6ed04adc), y [en este repositorio](https://github.com/Carlitros20/AutoescuelaAC/commit/ba7aa460826852eb2eb439e2312007bfe41b4227) con Scrutinizer.
- Por el segundo, [Travis CI](https://docs.travis-ci.com/user/billing-faq/), [Bitrise](https://bitrise.io/hobby-plan), [Buddy](https://buddy.works/pricing) y [Google Cloud Build](https://docs.cloud.google.com/free/docs/free-cloud-features) piden un medio de pago; [Azure Pipelines](https://learn.microsoft.com/en-us/azure/devops/pipelines/licensing/concurrent-jobs) necesita una suscripción de Azure; [GitLab CI/CD](https://docs.gitlab.com/ci/ci_cd_for_external_repos/github_integration/) es de pago para un repositorio de GitHub, y [Jenkins](https://www.jenkins.io/doc/book/installing/) o [Woodpecker](https://woodpecker-ci.org/docs/administration/general) necesitan una máquina propia.
- [Cirrus CI](https://cirruslabs.org/) cerró en junio de 2026.

## Medidas

Los cuatro se han configurado en la rama [`medir-ci`](https://github.com/Carlitros20/AutoescuelaAC/tree/medir-ci) y se han medido a la vez con 10 push, uno cada 5 minutos. El trabajo de las otras versiones se midió con la 1.85 y la beta, y su tiempo es el de la última en terminar. Los tiempos los calcula [`tiempos.py`](https://github.com/Carlitros20/AutoescuelaAC/blob/medir-ci/tiempos.py) con los datos que guarda GitHub.

Mediana de los tests en la imagen del proyecto, con el menor y el mayor de los tiempos:

- CircleCI: 19,5 s (de 7 a 23 s)
- Buildkite: 21,5 s (de 15 a 22 s)
- GitHub Actions: 24,5 s (de 20 a 34 s)

Mediana de los tests con otras versiones de Rust:

- CircleCI: 19,5 s (de 16 a 23 s)
- GitHub Actions: 19,5 s (de 18 a 38 s)
- Buildkite: 24 s (de 22 a 32 s)
- Codemagic: 113,5 s (de 83 a 146 s)

## Elección

CircleCI pasa los tests en la imagen del proyecto, porque tiene la menor mediana en ese trabajo. La diferencia con Buildkite es de solo 2 s, que puede ser casualidad. Aun así se elige CircleCI, porque usa la imagen directamente como entorno y Buildkite [no la arranca](https://buildkite.com/docs/agent/buildkite-hosted/linux#running-commands-as-a-non-root-user) porque su usuario no es root: hay que lanzarla con `docker run`.

GitHub Actions los pasa con las versiones de Rust que están por salir. En las otras versiones empata con CircleCI, que ya se queda con la imagen.

Buildkite los pasa con la versión mínima. Es el siguiente más rápido con las otras versiones, y así hay dos sistemas además del que trae GitHub.

## Versiones de Rust

Rust solo [da soporte](https://rust-lang.org/policies/security/) a la última estable, a la beta y a la *nightly*, y no tiene versiones LTS. Los tests se pasan con las tres y con la mínima que necesita el proyecto, cada una en un solo sitio:

- La mínima, en Buildkite, que la lee de `rust-version` en `Cargo.toml`. Es la primera que admite la [edición 2024](https://doc.rust-lang.org/edition-guide/rust-2024/), la que usa el proyecto. Ya no tiene soporte, pero probarla avisa si un cambio usa algo que esa versión no tiene.
- La estable, en la imagen. Es con la que se desarrolla, la que pide `rust-toolchain.toml`. La imagen trae la que hubiera al construirla, así que una estable nueva se empieza a probar cuando se vuelve a publicar la imagen.
- La beta, en GitHub Actions. Es [la que será la siguiente estable](https://doc.rust-lang.org/book/appendix-07-nightly-rust.html), así que avisa antes de que un cambio de Rust rompa algo.
- La *nightly*, en GitHub Actions. Es la versión de desarrollo, que sale cada noche y avisa todavía antes que la beta.
