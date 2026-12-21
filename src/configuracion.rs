use slog::{Drain, Level, Logger, o, warn};
use std::fmt::Debug;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::str::FromStr;
use std::time::Duration;

const NIVEL_REGISTRO: &str = "AUTOESCUELA_NIVEL_REGISTRO";
const NIVEL_POR_DEFECTO: Level = Level::Info;
const DIRECCION_ZOOKEEPER: &str = "AUTOESCUELA_ZOOKEEPER";
const NODO_NIVEL_REGISTRO: &str = "/autoescuela/nivel_registro";
const ESPERA_MAXIMA: Duration = Duration::from_secs(1);

pub struct Configuracion {
    servidor: fn(&str) -> Option<String>,
    variable: fn(&str) -> Option<String>,
}

impl Configuracion {
    pub fn desde_entorno() -> Self {
        Configuracion {
            servidor: |nodo| leer_de_zookeeper(&std::env::var(DIRECCION_ZOOKEEPER).ok()?, nodo),
            variable: |nombre| std::env::var(nombre).ok(),
        }
    }

    pub fn registro(&self) -> Logger {
        let terminal = slog_term::PlainSyncDecorator::new(std::io::stdout());
        self.registro_en(slog_term::FullFormat::new(terminal).build())
    }

    fn registro_en<D>(&self, salida: D) -> Logger
    where
        D: Drain + Send + Sync + UnwindSafe + RefUnwindSafe + 'static,
        D::Err: Debug,
    {
        let del_servidor = (self.servidor)(NODO_NIVEL_REGISTRO);
        let sin_servidor = del_servidor.is_none() && (self.variable)(DIRECCION_ZOOKEEPER).is_some();
        let valor = del_servidor.or_else(|| (self.variable)(NIVEL_REGISTRO));
        let nivel = valor
            .as_deref()
            .map_or(Ok(NIVEL_POR_DEFECTO), Level::from_str);
        let registro = Logger::root(
            salida
                .filter_level(nivel.unwrap_or(NIVEL_POR_DEFECTO))
                .fuse(),
            o!(),
        );
        if sin_servidor {
            warn!(registro, "ZooKeeper no da el nivel de registro, se usa el del entorno";
                "nodo" => NODO_NIVEL_REGISTRO);
        }
        if nivel.is_err() {
            warn!(registro, "nivel de registro no válido, se usa el de por defecto";
                "valor" => valor);
        }
        registro
    }
}

fn leer_de_zookeeper(direccion: &str, nodo: &str) -> Option<String> {
    let direccion = direccion.parse().ok()?;
    let lectura = async {
        let (zookeeper, _) = tokio_zookeeper::ZooKeeper::connect(&direccion).await.ok()?;
        let (datos, _) = zookeeper.get_data(nodo).await.ok()??;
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
    use crate::registro_capturado::RegistroCapturado;
    use slog::{debug, error, info};

    fn mensajes_con(
        servidor: fn(&str) -> Option<String>,
        variable: fn(&str) -> Option<String>,
    ) -> String {
        let capturado = RegistroCapturado::default();
        let registro = Configuracion { servidor, variable }.registro_en(capturado.clone());
        error!(registro, "un fallo");
        info!(registro, "lo normal");
        debug!(registro, "el detalle");
        capturado.texto()
    }

    #[test]
    fn sin_la_variable_se_registra_desde_info() {
        let mensajes = mensajes_con(|_| None, |_| None);

        assert!(
            mensajes.contains("lo normal") && !mensajes.contains("el detalle"),
            "sin configurar el nivel no debería registrarse el detalle: {mensajes}"
        );
    }

    #[test]
    fn en_debug_se_registra_tambien_el_detalle() {
        let mensajes = mensajes_con(
            |_| None,
            |nombre| (nombre == NIVEL_REGISTRO).then(|| "debug".to_string()),
        );

        assert!(
            mensajes.contains("el detalle"),
            "en debug debería registrarse el detalle: {mensajes}"
        );
    }

    #[test]
    fn en_error_solo_se_registran_los_fallos() {
        let mensajes = mensajes_con(
            |_| None,
            |nombre| (nombre == NIVEL_REGISTRO).then(|| "error".to_string()),
        );

        assert!(
            mensajes.contains("un fallo") && !mensajes.contains("lo normal"),
            "en error solo deberían registrarse los fallos: {mensajes}"
        );
    }

    #[test]
    fn un_nivel_no_valido_se_avisa_y_se_registra_desde_info() {
        let mensajes = mensajes_con(
            |_| None,
            |nombre| (nombre == NIVEL_REGISTRO).then(|| "detallado".to_string()),
        );

        assert!(
            mensajes.contains("WARN") && mensajes.contains("valor=detallado"),
            "debería avisar de que «detallado» no es un nivel: {mensajes}"
        );
        assert!(
            mensajes.contains("lo normal") && !mensajes.contains("el detalle"),
            "con un nivel no válido debería registrar desde info: {mensajes}"
        );
    }

    #[test]
    fn el_nivel_de_zookeeper_va_antes_que_el_del_entorno() {
        let mensajes = mensajes_con(
            |_| Some("debug".to_string()),
            |nombre| (nombre == NIVEL_REGISTRO).then(|| "error".to_string()),
        );

        assert!(
            mensajes.contains("el detalle"),
            "debería usar el nivel debug de ZooKeeper y no el error del entorno: {mensajes}"
        );
    }

    #[test]
    fn si_zookeeper_no_da_el_nivel_se_avisa_y_se_usa_el_del_entorno() {
        let mensajes = mensajes_con(
            |_| None,
            |nombre| match nombre {
                DIRECCION_ZOOKEEPER => Some("127.0.0.1:2181".to_string()),
                NIVEL_REGISTRO => Some("debug".to_string()),
                _ => None,
            },
        );

        assert!(
            mensajes.contains("WARN") && mensajes.contains("ZooKeeper"),
            "debería avisar de que ZooKeeper no da el nivel: {mensajes}"
        );
        assert!(
            mensajes.contains("el detalle"),
            "debería usar el nivel debug del entorno: {mensajes}"
        );
    }

    #[test]
    fn un_zookeeper_que_no_contesta_no_hace_esperar_mas_del_maximo() {
        let inicio = std::time::Instant::now();

        let nivel = leer_de_zookeeper("10.255.255.1:2181", NODO_NIVEL_REGISTRO);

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
            (Configuracion::desde_entorno().variable)(NIVEL_REGISTRO),
            std::env::var(NIVEL_REGISTRO).ok(),
            "la configuración debería leer {NIVEL_REGISTRO} del entorno del proceso"
        );
    }
}
