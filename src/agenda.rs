use crate::alumnos_registrados::{AlumnosRegistrados, ErrorCargaAlumnos};
use crate::clase::Clase;
use crate::codigo_postal::CodigoPostal;
use humantime::format_rfc3339_seconds;
use logforth::kv::{debug, display};
use logforth::{Logger, info, warn};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime};

const DURACION_CLASE: Duration = Duration::from_secs(45 * 60);

#[derive(Debug, PartialEq)]
pub enum ErrorCrearAgenda {
    AlumnosNoCargados(ErrorCargaAlumnos),
    Solapada,
    AlumnoNoRegistrado,
}

#[derive(Debug, PartialEq)]
pub enum ErrorBusquedaSustituto {
    ClaseInexistente,
    AvisoTardio,
    SinUbicacionCoche,
}

pub struct Agenda {
    clases: BTreeMap<SystemTime, Clase>,
    alumnos: AlumnosRegistrados,
    ubicacion_coche: Option<CodigoPostal>,
    logger: Logger,
}

impl Agenda {
    pub fn new(
        ruta_alumnos: &Path,
        clases: &[(SystemTime, &str)],
        logger: Logger,
    ) -> Result<Self, ErrorCrearAgenda> {
        let alumnos = AlumnosRegistrados::desde_fichero(ruta_alumnos).map_err(|error| {
            warn!(
                &logger,
                [
                    "error" = debug(&error),
                    "ruta" = display(ruta_alumnos.display())
                ],
                "no se pueden cargar los alumnos"
            );
            ErrorCrearAgenda::AlumnosNoCargados(error)
        })?;
        let mut agenda = Agenda {
            clases: BTreeMap::new(),
            alumnos,
            ubicacion_coche: None,
            logger,
        };
        for &(inicio, dni_alumno) in clases {
            agenda.agendar(inicio, dni_alumno).inspect_err(|error| {
                warn!(
                    &agenda.logger,
                    [
                        "error" = debug(error),
                        "inicio" = display(format_rfc3339_seconds(inicio)),
                        "dni_alumno" = dni_alumno
                    ],
                    "no se puede agendar la clase"
                )
            })?;
        }
        info!(&agenda.logger, ["clases" = clases.len()], "agenda creada");
        Ok(agenda)
    }

    pub fn ubicar_coche(&mut self, codigo_postal: CodigoPostal) {
        self.ubicacion_coche = Some(codigo_postal);
    }

    fn agendar(&mut self, inicio: SystemTime, dni_alumno: &str) -> Result<(), ErrorCrearAgenda> {
        if !self.alumnos.esta_registrado(dni_alumno) {
            return Err(ErrorCrearAgenda::AlumnoNoRegistrado);
        }
        let anterior = self.clases.range(..=inicio).next_back();
        if anterior.is_some_and(|(&otra, _)| otra + DURACION_CLASE > inicio) {
            return Err(ErrorCrearAgenda::Solapada);
        }
        let siguiente = self.clases.range(inicio..).next();
        if siguiente.is_some_and(|(&otra, _)| inicio + DURACION_CLASE > otra) {
            return Err(ErrorCrearAgenda::Solapada);
        }
        self.clases
            .insert(inicio, Clase::new(dni_alumno.to_string()));
        Ok(())
    }

    pub fn cancelar_y_buscar_sustituto(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
    ) -> Result<HashSet<String>, ErrorBusquedaSustituto> {
        self.buscar_sustituto(inicio, aviso).inspect_err(|error| {
            warn!(
                &self.logger,
                [
                    "error" = debug(error),
                    "inicio" = display(format_rfc3339_seconds(inicio)),
                    "aviso" = display(format_rfc3339_seconds(aviso))
                ],
                "no se puede buscar sustituto"
            )
        })
    }

    fn buscar_sustituto(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
    ) -> Result<HashSet<String>, ErrorBusquedaSustituto> {
        let clase = self
            .clases
            .get_mut(&inicio)
            .ok_or(ErrorBusquedaSustituto::ClaseInexistente)?;
        let margen = clase
            .cancelar(aviso, inicio)
            .ok_or(ErrorBusquedaSustituto::AvisoTardio)?;
        let coche = self
            .ubicacion_coche
            .as_ref()
            .ok_or(ErrorBusquedaSustituto::SinUbicacionCoche)?;
        let mut alcanzables = self.alumnos.alcanzables_desde(coche, margen);
        alcanzables.remove(&clase.dni_alumno);
        info!(
            &self.logger,
            [
                "margen_minutos" = margen.as_secs() / 60,
                "alcanzables" = alcanzables.len()
            ],
            "sustitutos encontrados"
        );
        Ok(alcanzables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codigo_postal::TIEMPO_A_UN_CONTIGUO;
    use crate::configuracion::{ALUMNOS_POR_DEFECTO, crear_logger};
    use logforth::append::opentelemetry::opentelemetry::logs::AnyValue;
    use logforth::record::Level;
    use opentelemetry_sdk::logs::{InMemoryLogExporter, SdkLoggerProvider};
    use std::io::ErrorKind;
    use std::time::UNIX_EPOCH;

    const INICIO_CLASE: Duration = Duration::from_secs(17 * 60 * 60);
    const UN_MINUTO: Duration = Duration::from_secs(60);
    const ALUMNO_DE_LA_CLASE: &str = "75******N";
    const NO_REGISTRADO: &str = "99******R";
    const CODIGO_POSTAL_DEL_COCHE: &str = "18006";
    const EN_18006: [&str; 1] = ["59******E"];
    const EN_18005_Y_18007_SALVO_QUIEN_CANCELA: [&str; 5] = [
        "63******E",
        "49******D",
        "71******K",
        "22******W",
        "25******H",
    ];

    fn a_las(hora: Duration) -> SystemTime {
        UNIX_EPOCH + hora
    }

    fn alumnos(dnis: &[&str]) -> HashSet<String> {
        dnis.iter().map(|dni| dni.to_string()).collect()
    }

    struct LogsEnMemoria {
        mensajes: InMemoryLogExporter,
        destino: SdkLoggerProvider,
    }

    impl LogsEnMemoria {
        fn new() -> Self {
            let mensajes = InMemoryLogExporter::default();
            let destino = SdkLoggerProvider::builder()
                .with_simple_exporter(mensajes.clone())
                .build();
            LogsEnMemoria { mensajes, destino }
        }

        fn logger(&self) -> Logger {
            crear_logger(Level::Info, self.destino.clone())
        }

        fn ultimo(&self, dato: &str) -> Option<AnyValue> {
            let mensajes = self.mensajes.get_emitted_logs().unwrap();
            let mut datos = mensajes.last()?.record.attributes_iter();
            datos
                .find(|(nombre, _)| nombre.as_str() == dato)
                .map(|(_, valor)| valor.clone())
        }
    }

    fn agenda_con(
        clases: &[(SystemTime, &str)],
        logs: &LogsEnMemoria,
    ) -> Result<Agenda, ErrorCrearAgenda> {
        Agenda::new(Path::new(ALUMNOS_POR_DEFECTO), clases, logs.logger())
    }

    fn agenda_con_una_clase(logs: &LogsEnMemoria) -> Agenda {
        agenda_con(&[(a_las(INICIO_CLASE), ALUMNO_DE_LA_CLASE)], logs).unwrap()
    }

    fn agenda_con_el_coche_ubicado(logs: &LogsEnMemoria) -> Agenda {
        let mut agenda = agenda_con_una_clase(logs);
        agenda.ubicar_coche(CodigoPostal::new(CODIGO_POSTAL_DEL_COCHE).unwrap());
        agenda
    }

    fn sustitutos_con_aviso_a_las(
        hora_aviso: Duration,
        logs: &LogsEnMemoria,
    ) -> Result<HashSet<String>, ErrorBusquedaSustituto> {
        let mut agenda = agenda_con_el_coche_ubicado(logs);
        agenda.cancelar_y_buscar_sustituto(a_las(INICIO_CLASE), a_las(hora_aviso))
    }

    #[test]
    fn un_fichero_que_no_existe_da_error() {
        let logs = LogsEnMemoria::new();

        assert_eq!(
            Agenda::new(Path::new("no_existe.csv"), &[], logs.logger()).err(),
            Some(ErrorCrearAgenda::AlumnosNoCargados(
                ErrorCargaAlumnos::FicheroIlegible(ErrorKind::NotFound)
            )),
            "sin el fichero no hay alumnos que cargar"
        );
        assert_eq!(
            logs.ultimo("ruta"),
            Some("no_existe.csv".into()),
            "debería quedar en los logs la ruta que no se ha podido leer"
        );
    }

    #[test]
    fn un_aviso_a_la_hora_de_inicio_o_despues_no_deja_margen() {
        for (hora_aviso, motivo) in [
            (INICIO_CLASE, "a la misma hora en que empieza la clase"),
            (INICIO_CLASE + UN_MINUTO, "después de que empiece la clase"),
        ] {
            let logs = LogsEnMemoria::new();
            assert_eq!(
                sustitutos_con_aviso_a_las(hora_aviso, &logs),
                Err(ErrorBusquedaSustituto::AvisoTardio),
                "un aviso {motivo} no debería dejar margen"
            );
            assert_eq!(
                logs.ultimo("error"),
                Some("AvisoTardio".into()),
                "debería quedar en los logs que se avisó {motivo}"
            );
        }
    }

    #[test]
    fn solo_se_agendan_las_clases_que_no_se_pisan_con_otra() {
        use ErrorCrearAgenda::Solapada;

        for (hora_inicio, error, motivo) in [
            (
                INICIO_CLASE + DURACION_CLASE - UN_MINUTO,
                Some(Solapada),
                "empieza antes de que acabe la otra",
            ),
            (
                INICIO_CLASE - DURACION_CLASE + UN_MINUTO,
                Some(Solapada),
                "acaba después de que empiece la otra",
            ),
            (INICIO_CLASE, Some(Solapada), "empieza a la vez que la otra"),
            (
                INICIO_CLASE + DURACION_CLASE,
                None,
                "empieza justo cuando acaba la otra",
            ),
            (
                INICIO_CLASE - DURACION_CLASE,
                None,
                "acaba justo cuando empieza la otra",
            ),
        ] {
            let logs = LogsEnMemoria::new();
            let clases = [INICIO_CLASE, hora_inicio].map(|hora| (a_las(hora), ALUMNO_DE_LA_CLASE));
            let en_los_logs = error.as_ref().map(|_| "Solapada".into());
            assert_eq!(agenda_con(&clases, &logs).err(), error, "la clase {motivo}");
            assert_eq!(
                logs.ultimo("error"),
                en_los_logs,
                "en los logs solo debería haber un error si se pisan, y la clase {motivo}"
            );
        }
    }

    #[test]
    fn no_se_puede_agendar_una_clase_de_un_alumno_no_registrado() {
        let logs = LogsEnMemoria::new();

        assert_eq!(
            agenda_con(&[(a_las(INICIO_CLASE), NO_REGISTRADO)], &logs).err(),
            Some(ErrorCrearAgenda::AlumnoNoRegistrado),
            "el alumno {NO_REGISTRADO} no está registrado en la autoescuela"
        );
        assert_eq!(
            logs.ultimo("dni_alumno"),
            Some(NO_REGISTRADO.into()),
            "debería quedar en los logs qué alumno no está registrado"
        );
    }

    #[test]
    fn se_sabe_a_que_alumnos_se_llega_con_el_margen_de_la_clase() {
        let aviso_justo_a_tiempo = INICIO_CLASE - TIEMPO_A_UN_CONTIGUO;
        let en_18006 = alumnos(&EN_18006);
        let logs = LogsEnMemoria::new();

        assert_eq!(
            sustitutos_con_aviso_a_las(aviso_justo_a_tiempo, &logs),
            Ok(&en_18006 | &alumnos(&EN_18005_Y_18007_SALVO_QUIEN_CANCELA)),
            "con el margen justo para ir a un contiguo se llega a 18006 y a sus contiguos 18005 y 18007, pero no a 18004, y no sale {ALUMNO_DE_LA_CLASE}, que es quien cancela"
        );
        assert_eq!(
            (logs.ultimo("margen_minutos"), logs.ultimo("alcanzables")),
            (Some(10.into()), Some(6.into())),
            "debería quedar en los logs con qué margen y a cuántos alumnos se llega"
        );
        assert_eq!(
            sustitutos_con_aviso_a_las(aviso_justo_a_tiempo + UN_MINUTO, &logs),
            Ok(en_18006),
            "con un minuto menos no da tiempo a ir a ningún contiguo, solo se llega a 18006"
        );
    }

    #[test]
    fn el_margen_se_cuenta_desde_el_primer_aviso_de_cancelacion() {
        let mut agenda = agenda_con_el_coche_ubicado(&LogsEnMemoria::new());
        let con_el_primer_aviso = agenda.cancelar_y_buscar_sustituto(
            a_las(INICIO_CLASE),
            a_las(INICIO_CLASE - TIEMPO_A_UN_CONTIGUO),
        );

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(a_las(INICIO_CLASE), a_las(INICIO_CLASE)),
            con_el_primer_aviso,
            "un segundo aviso a la hora de inicio no debería quitar el margen que dejó el primero"
        );
    }

    #[test]
    fn sin_saber_donde_esta_el_coche_no_se_busca_sustituto() {
        let logs = LogsEnMemoria::new();
        let mut agenda = agenda_con_una_clase(&logs);

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                a_las(INICIO_CLASE),
                a_las(INICIO_CLASE - TIEMPO_A_UN_CONTIGUO),
            ),
            Err(ErrorBusquedaSustituto::SinUbicacionCoche),
            "sin la ubicación del coche no se sabe desde dónde ir a por el sustituto"
        );
        assert_eq!(
            logs.ultimo("error"),
            Some("SinUbicacionCoche".into()),
            "debería quedar en los logs que no se sabe dónde está el coche"
        );
        assert_eq!(
            logs.ultimo("inicio"),
            Some("1970-01-01T17:00:00Z".into()),
            "debería quedar en los logs a qué hora era la clase, para poder buscarla"
        );
    }
}
