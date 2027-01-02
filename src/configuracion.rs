use config::{Config, ConfigError, Environment};
use logforth::append::opentelemetry::OpenTelemetryLog;
use logforth::append::opentelemetry::opentelemetry::InstrumentationScope;
use logforth::filter::LevelFilter;
use logforth::record::Level;
use logforth::{Logger, warn};
use opentelemetry_otlp::{ExporterBuildError, LogExporter, WithExportConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SERVICIO: &str = "autoescuela";
const PREFIJO: &str = "AUTOESCUELA";
const ALUMNOS: &str = "alumnos";
pub(crate) const ALUMNOS_POR_DEFECTO: &str = "datos/alumnos.csv";
const NIVEL_LOGS: &str = "nivel_logs";
const NIVEL_POR_DEFECTO: Level = Level::Info;
const SERVIDOR_LOGS: &str = "logs";
const SERVIDOR_LOGS_POR_DEFECTO: &str = "http://localhost:9428/insert/opentelemetry/v1/logs";
const DIRECCION_ZOOKEEPER: &str = "zookeeper";
const NODO_NIVEL_LOGS: &str = "/autoescuela/nivel_logs";
const SIN_NIVEL_EN_ZOOKEEPER: &str = "ZooKeeper no da el nivel de los logs, se usa el del entorno";
const NIVEL_NO_VALIDO: &str = "nivel de los logs no válido, se usa el de por defecto";
const ESPERA_MAXIMA: Duration = Duration::from_secs(1);

pub struct Configuracion {
    alumnos: PathBuf,
    servidor_logs: String,
    nivel_logs: String,
    sin_servidor: bool,
}

impl Configuracion {
    pub fn desde_entorno() -> Result<Self, ConfigError> {
        Self::leer(Environment::with_prefix(PREFIJO), leer_de_zookeeper)
    }

    fn leer(
        entorno: Environment,
        servidor: fn(&str, &str) -> Option<String>,
    ) -> Result<Self, ConfigError> {
        let valores = Config::builder()
            .set_default(ALUMNOS, ALUMNOS_POR_DEFECTO)?
            .set_default(SERVIDOR_LOGS, SERVIDOR_LOGS_POR_DEFECTO)?
            .set_default(NIVEL_LOGS, NIVEL_POR_DEFECTO.name())?
            .add_source(entorno);
        let direccion = valores.build_cloned()?.get_string(DIRECCION_ZOOKEEPER).ok();
        let del_servidor = direccion
            .as_deref()
            .and_then(|direccion| servidor(direccion, NODO_NIVEL_LOGS));
        let sin_servidor = direccion.is_some() && del_servidor.is_none();
        let valores = valores
            .set_override_option(NIVEL_LOGS, del_servidor)?
            .build()?;
        Ok(Configuracion {
            alumnos: valores.get_string(ALUMNOS)?.into(),
            servidor_logs: valores.get_string(SERVIDOR_LOGS)?,
            nivel_logs: valores.get_string(NIVEL_LOGS)?,
            sin_servidor,
        })
    }

    pub fn alumnos(&self) -> &Path {
        &self.alumnos
    }

    pub fn logger(&self) -> Result<Logger, ExporterBuildError> {
        let envio = LogExporter::builder()
            .with_http()
            .with_endpoint(&self.servidor_logs)
            .with_timeout(ESPERA_MAXIMA)
            .build()?;
        Ok(self.logger_hacia(
            SdkLoggerProvider::builder()
                .with_resource(Resource::builder().with_service_name(SERVICIO).build())
                .with_batch_exporter(envio)
                .build(),
        ))
    }

    fn logger_hacia(&self, destino: SdkLoggerProvider) -> Logger {
        let nivel = self.nivel_logs.parse::<Level>().ok();
        let logger = crear_logger(nivel.unwrap_or(NIVEL_POR_DEFECTO), destino);
        if self.sin_servidor {
            warn!(
                &logger,
                ["nodo" = NODO_NIVEL_LOGS],
                "{SIN_NIVEL_EN_ZOOKEEPER}"
            );
        }
        if nivel.is_none() {
            warn!(&logger, ["valor" = self.nivel_logs], "{NIVEL_NO_VALIDO}");
        }
        logger
    }
}

pub(crate) fn crear_logger(nivel: Level, destino: SdkLoggerProvider) -> Logger {
    let alcance = InstrumentationScope::builder(SERVICIO).build();
    logforth::builder()
        .filter(LevelFilter::MoreSevereEqual(nivel))
        .append(OpenTelemetryLog::new(alcance, destino))
        .build()
}

fn leer_de_zookeeper(direccion: &str, nodo: &str) -> Option<String> {
    let lectura = async {
        let zookeeper = zookeeper_client::Client::connect(direccion).await.ok()?;
        let (datos, _) = zookeeper.get_data(nodo).await.ok()?;
        String::from_utf8(datos).ok()
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?
        .block_on(async { tokio::time::timeout(ESPERA_MAXIMA, lectura).await })
        .ok()?
}

#[cfg(test)]
mod tests {
    use super::*;
    use logforth::append::opentelemetry::opentelemetry::logs::AnyValue;
    use logforth::{debug, error, info};
    use opentelemetry_sdk::logs::InMemoryLogExporter;

    const SERVIDOR: (&str, &str) = ("AUTOESCUELA_ZOOKEEPER", "127.0.0.1:2181");

    fn nivel(valor: &str) -> (&str, &str) {
        ("AUTOESCUELA_NIVEL_LOGS", valor)
    }

    fn configuracion_con(
        variables: &[(&str, &str)],
        servidor: fn(&str, &str) -> Option<String>,
    ) -> Configuracion {
        let variables = variables
            .iter()
            .map(|(nombre, valor)| (nombre.to_string(), valor.to_string()))
            .collect();
        let entorno = Environment::with_prefix(PREFIJO).source(Some(variables));
        Configuracion::leer(entorno, servidor).unwrap()
    }

    fn textos_con(
        variables: &[(&str, &str)],
        servidor: fn(&str, &str) -> Option<String>,
    ) -> Vec<String> {
        let logs = InMemoryLogExporter::default();
        let destino = SdkLoggerProvider::builder().with_simple_exporter(logs.clone());
        let logger = configuracion_con(variables, servidor).logger_hacia(destino.build());
        error!(&logger, "un fallo");
        info!(&logger, "lo normal");
        debug!(&logger, "el detalle");
        let mensajes = logs.get_emitted_logs().unwrap();
        mensajes
            .iter()
            .map(|mensaje| match mensaje.record.body() {
                Some(AnyValue::String(texto)) => texto.to_string(),
                otro => panic!("un mensaje sin texto: {otro:?}"),
            })
            .collect()
    }

    #[test]
    fn los_alumnos_y_el_servidor_de_logs_se_pueden_cambiar_en_el_entorno() {
        for (variables, ruta, hay_logger) in [
            (vec![], ALUMNOS_POR_DEFECTO, true),
            (
                vec![
                    ("AUTOESCUELA_ALUMNOS", "/otra/lista.csv"),
                    ("AUTOESCUELA_LOGS", "no es una dirección"),
                ],
                "/otra/lista.csv",
                false,
            ),
        ] {
            let configuracion = configuracion_con(&variables, |_, _| None);

            assert_eq!(
                configuracion.alumnos(),
                Path::new(ruta),
                "con las variables {variables:?}"
            );
            assert_eq!(
                configuracion.logger().is_ok(),
                hay_logger,
                "solo debería fallar si la dirección del servidor no es válida: {variables:?}"
            );
        }
    }

    #[test]
    fn sin_la_variable_se_envian_los_logs_desde_info() {
        assert_eq!(
            textos_con(&[], |_, _| None),
            ["un fallo", "lo normal"],
            "sin configurar el nivel no debería enviarse el detalle ni ningún aviso"
        );
    }

    #[test]
    fn en_debug_se_envia_tambien_el_detalle() {
        assert_eq!(
            textos_con(&[nivel("debug")], |_, _| None),
            ["un fallo", "lo normal", "el detalle"],
            "en debug debería enviarse el detalle"
        );
    }

    #[test]
    fn en_error_solo_se_envian_los_fallos() {
        assert_eq!(
            textos_con(&[nivel("error")], |_, _| None),
            ["un fallo"],
            "en error solo deberían enviarse los fallos"
        );
    }

    #[test]
    fn un_nivel_no_valido_se_avisa_y_se_envian_los_logs_desde_info() {
        assert_eq!(
            textos_con(&[nivel("detallado")], |_, _| None),
            [NIVEL_NO_VALIDO, "un fallo", "lo normal"],
            "debería avisar de que «detallado» no es un nivel y usar info"
        );
    }

    #[test]
    fn el_nivel_de_zookeeper_va_antes_que_el_del_entorno() {
        assert_eq!(
            textos_con(&[SERVIDOR, nivel("error")], |_, _| Some(
                "debug".to_string()
            )),
            ["un fallo", "lo normal", "el detalle"],
            "debería usar el nivel debug de ZooKeeper y no el error del entorno"
        );
    }

    #[test]
    fn si_zookeeper_no_da_el_nivel_se_avisa_y_se_usa_el_del_entorno() {
        assert_eq!(
            textos_con(&[SERVIDOR, nivel("debug")], |_, _| None),
            [
                SIN_NIVEL_EN_ZOOKEEPER,
                "un fallo",
                "lo normal",
                "el detalle"
            ],
            "debería avisar de que ZooKeeper no da el nivel y usar el debug del entorno"
        );
    }

    #[test]
    fn un_zookeeper_que_no_contesta_no_hace_esperar_mas_del_maximo() {
        let inicio = std::time::Instant::now();

        let nivel = leer_de_zookeeper("10.255.255.1:2181", NODO_NIVEL_LOGS);

        assert_eq!(
            nivel, None,
            "un servidor que no contesta no da ningún nivel"
        );
        assert!(
            inicio.elapsed() < ESPERA_MAXIMA + Duration::from_millis(500),
            "debería dejar de esperar al cabo de {ESPERA_MAXIMA:?}, y ha tardado {:?}",
            inicio.elapsed()
        );
    }

    #[test]
    fn desde_el_entorno_se_lee_la_variable_del_proceso() {
        assert_eq!(
            Configuracion::desde_entorno().unwrap().nivel_logs,
            std::env::var("AUTOESCUELA_NIVEL_LOGS").unwrap_or(NIVEL_POR_DEFECTO.name().to_string()),
            "la configuración debería leer el nivel del entorno del proceso"
        );
    }
}
