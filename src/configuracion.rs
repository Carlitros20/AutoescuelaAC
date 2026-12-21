use slog::{Drain, Level, Logger, o, warn};
use std::fmt::Debug;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::str::FromStr;

const NIVEL_REGISTRO: &str = "AUTOESCUELA_NIVEL_REGISTRO";
const NIVEL_POR_DEFECTO: Level = Level::Info;

pub struct Configuracion {
    variable: fn(&str) -> Option<String>,
}

impl Configuracion {
    pub fn desde_entorno() -> Self {
        Configuracion {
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
        let valor = (self.variable)(NIVEL_REGISTRO);
        let nivel = valor
            .as_deref()
            .map_or(Ok(NIVEL_POR_DEFECTO), Level::from_str);
        let registro = Logger::root(
            salida
                .filter_level(nivel.unwrap_or(NIVEL_POR_DEFECTO))
                .fuse(),
            o!(),
        );
        if nivel.is_err() {
            warn!(registro, "nivel de registro no válido, se usa el de por defecto";
                "variable" => NIVEL_REGISTRO, "valor" => valor);
        }
        registro
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registro_capturado::RegistroCapturado;
    use slog::{debug, error, info};

    fn mensajes_con(variable: fn(&str) -> Option<String>) -> String {
        let capturado = RegistroCapturado::default();
        let registro = Configuracion { variable }.registro_en(capturado.clone());
        error!(registro, "un fallo");
        info!(registro, "lo normal");
        debug!(registro, "el detalle");
        capturado.texto()
    }

    #[test]
    fn sin_la_variable_se_registra_desde_info() {
        let mensajes = mensajes_con(|_| None);

        assert!(
            mensajes.contains("lo normal") && !mensajes.contains("el detalle"),
            "sin configurar el nivel no debería registrarse el detalle: {mensajes}"
        );
    }

    #[test]
    fn en_debug_se_registra_tambien_el_detalle() {
        let mensajes =
            mensajes_con(|nombre| (nombre == NIVEL_REGISTRO).then(|| "debug".to_string()));

        assert!(
            mensajes.contains("el detalle"),
            "en debug debería registrarse el detalle: {mensajes}"
        );
    }

    #[test]
    fn en_error_solo_se_registran_los_fallos() {
        let mensajes =
            mensajes_con(|nombre| (nombre == NIVEL_REGISTRO).then(|| "error".to_string()));

        assert!(
            mensajes.contains("un fallo") && !mensajes.contains("lo normal"),
            "en error solo deberían registrarse los fallos: {mensajes}"
        );
    }

    #[test]
    fn un_nivel_no_valido_se_avisa_y_se_registra_desde_info() {
        let mensajes =
            mensajes_con(|nombre| (nombre == NIVEL_REGISTRO).then(|| "detallado".to_string()));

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
    fn desde_el_entorno_se_lee_la_variable_del_proceso() {
        assert_eq!(
            (Configuracion::desde_entorno().variable)(NIVEL_REGISTRO),
            std::env::var(NIVEL_REGISTRO).ok(),
            "la configuración debería leer {NIVEL_REGISTRO} del entorno del proceso"
        );
    }
}
