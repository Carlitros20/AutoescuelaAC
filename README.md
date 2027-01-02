# AutoescuelaAC

## Rol
Soy un profesor de autoescuela.

## Problema

Los alumnos a menudo cancelan las prácticas a última hora, por lo tanto pierdo tiempo y 
dinero si no consigo reasignar esa hora a otro alumno que esté cerca y libre rapidamente.

**Magnitud del problema:** con 25 alumnos en prácticas, 10-12 clases de 45 minutos al día y
una media de 3 cancelaciones de última hora por semana, se pierden unas 2 h 15 min de clase
semanales, entre el 5 % y el 6 % de las clases de la semana,
además del tiempo dedicado a buscar un sustituto.

## Mi relación con el problema
Mi padre es profesor de autoescuela, por lo que he visto esta situación de primera mano:
cuando el alumno no avisa con suficiente antelación, el hueco casi siempre se pierde, con la
pérdida de dinero y de tiempo que eso supone al quedarse sin nada que hacer en esa franja.

## Datos de partida
En un Excel de alumnos se registran: nombre y apellidos, DNI, teléfono y dirección. Esta
última es la que hoy permite, de forma manual, estimar qué alumnos están razonablemente
cerca de la ruta en curso. Aparte, en papel, se anota cuántas clases lleva cada alumno.

## Por qué el método actual falla
- No sé quién está libre sin preguntar uno a uno.
- No se sabe quién está cerca sin repasar direcciones y rutas.
- No hay un registro fiable de prácticas pendientes por alumno.
- Cada consulta lleva minutos, y el margen es de decenas de minutos.

## A quién afecta
- Profesor: hora sin ingreso y tiempo dedicado a gestionarla.
- Autoescuela: vehículo parado en esa franja.
- Alumnos con ganas de más prácticas: no saben que ha surgido un hueco.

## Sobre la lógica de negocio

El sistema no se limita a almacenar y consultar datos:

- **Filtra** la lista de alumnos para quedarse con los que están libres en la franja
  cancelada y todavía necesitan prácticas.
- **Calcula** si cada candidato puede llegar al punto de recogida a tiempo, según su
  dirección y el margen que queda hasta la hora de inicio.
- **Valida** que la reasignación es posible: duración de la franja, que el alumno no tenga
  otra clase a esa hora y que el tipo de práctica encaje.
- **Analiza** a los candidatos restantes para ordenarlos por prioridad (por ejemplo,
  prácticas realizadas).
- **Genera** una propuesta ordenada y la **resume** para el profesor, de modo que pueda
  decidir en segundos a quién ofrecer la hora.

Avisar al alumno es solo el último paso; el valor está en decidir a quién avisar.

## Por qué no basta una aplicación local
El profesor recibe la cancelación y el sustituto debe recibir y confirmar la propuesta desde su propio móvil, 
en un momento distinto y sin estar juntos. Sin un punto de acceso común, 
disponible desde ambos dispositivos en tiempo real, esos dos hechos
no pueden encontrarse a tiempo dentro del margen disponible.

## Estado del proyecto
Está resuelta la lógica de negocio de la primera historia de usuario,
[HU001](https://github.com/Carlitros20/AutoescuelaAC/issues/2): cuando al profesor le
cancelan una clase, la agenda del día calcula a qué alumnos registrados puede recoger antes de
que empiece, según el código postal del alumno con el que está dando clase y el margen que
deja el aviso. Lo hace `Agenda::cancelar_y_buscar_sustituto`, en [src/agenda.rs](src/agenda.rs),
con los alumnos de [datos/alumnos.csv](datos/alumnos.csv).

Esa lógica tiene tests, que se pasan con `make test` o con el entorno de pruebas publicado en
Docker Hub, como se explica a continuación. Queda pendiente
[HU002](https://github.com/Carlitros20/AutoescuelaAC/issues/3), con varias cancelaciones el
mismo día.

## Instalación y comprobación
Hace falta:
- [rustup](https://rustup.rs). El proyecto usa la última versión estable de Rust, como
  indica `rust-toolchain.toml`, y rustup la instala sola la primera vez que se usa.
- make, que en Ubuntu viene con el paquete `build-essential`, el mismo que Rust necesita
  para enlazar.

```sh
git clone https://github.com/Carlitros20/AutoescuelaAC.git
cd AutoescuelaAC
make install
make check
make test
```

- `git clone` descarga el repositorio y `cd` entra en su directorio, desde el que se
  ejecutan las demás órdenes.
- `make install` descarga las dependencias del proyecto.
- `make check` comprueba que los fuentes compilan, sin generar ningún ejecutable.
- `make test` ejecuta los tests.

Por qué se usan Cargo y make: [gestores de dependencias y de tareas](docs/gestores-dependencias-tareas.md).
Con qué se escriben y ejecutan los tests: [herramientas de test](docs/herramientas-test.md).

Los tests también se pueden ejecutar sin instalar nada más que Docker, con el entorno de
pruebas publicado en Docker Hub. Desde el directorio del repositorio:

```sh
docker run -t -v `pwd`:/app/test carlitros20/autoescuelaac
```

La orden descarga la imagen si no está, monta el repositorio en `/app/test` y ejecuta
`make test`. Por qué se ha elegido esa imagen: [imagen base](docs/imagen-base.md).

Con cada push, CircleCI pasa los tests en esa imagen; GitHub Actions, con las versiones beta
y *nightly* de Rust, y Buildkite, con la mínima que pide `Cargo.toml`. Por qué se usan esos
sistemas y esas versiones: [integración continua](docs/integracion-continua.md).

## Logs y configuración

La agenda deja en los logs lo que pasa, como por qué no se pueden cargar los alumnos, por qué no
se busca sustituto o con qué margen y a cuántos alumnos se llega. Cómo se eligen el servidor, el
transporte, el formato y la biblioteca: [logs](docs/logs.md).

Los logs se envían a VictoriaLogs, a la dirección que diga `AUTOESCUELA_LOGS`. Si no está, se
envían a `http://localhost:9428/insert/opentelemetry/v1/logs`. Si el servidor no responde, esos
logs se pierden, pero la búsqueda de sustituto no espera por ellos. Las horas salen en UTC. Para
tener uno en local:

```bash
docker run --rm -p 9428:9428 victoriametrics/victoria-logs:v1.57.0
```

Los alumnos se cargan del fichero que diga `AUTOESCUELA_ALUMNOS`. Si no está, se usa
`datos/alumnos.csv`.

El nivel de los logs (`error`, `warn`, `info` o `debug`) se lee del nodo
`/autoescuela/nivel_logs` de ZooKeeper, si `AUTOESCUELA_ZOOKEEPER` tiene su dirección. Si no
contesta en un segundo o no tiene el nivel, se lee de `AUTOESCUELA_NIVEL_LOGS`, y si tampoco
está, se usa `info`. Cómo se eligen la biblioteca y el servidor:
[configuración](docs/configuracion.md).

## Planificación del proyecto
El proyecto se ha planificado en historias de usuario, milestones y user
journeys, siguiendo el objetivo 1 de la asignatura:
- [User journeys](docs/user-journeys.md)
- [Personas](docs/personas.md)
- [Milestones](docs/milestones.md)
- [Historias de usuario](docs/historias-usuario.md)

## Configuración
La configuración del entorno de desarrollo se detalla en [CONFIGURACION.md](CONFIGURACION.md).


