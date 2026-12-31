use config::{Config, ConfigError, Environment};
use logforth::append::{Append, Stdout};
use logforth::filter::LevelFilter;
use logforth::record::Level;
use logforth::{Logger, warn};
use std::path::{Path, PathBuf};
use std::time::Duration;

const PREFIJO: &str = "AUTOESCUELA";
const ALUMNOS: &str = "alumnos";
pub(crate) const ALUMNOS_POR_DEFECTO: &str = "datos/alumnos.csv";
const NIVEL_REGISTRO: &str = "nivel_registro";
const NIVEL_POR_DEFECTO: Level = Level::Info;
const DIRECCION_ZOOKEEPER: &str = "zookeeper";
const NODO_NIVEL_REGISTRO: &str = "/autoescuela/nivel_registro";
const ESPERA_MAXIMA: Duration = Duration::from_secs(1);

pub struct Configuracion {
    alumnos: PathBuf,
    nivel_registro: String,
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
            .set_default(NIVEL_REGISTRO, NIVEL_POR_DEFECTO.name())?
            .add_source(entorno);
        let direccion = valores.build_cloned()?.get_string(DIRECCION_ZOOKEEPER).ok();
        let del_servidor = direccion
            .as_deref()
            .and_then(|direccion| servidor(direccion, NODO_NIVEL_REGISTRO));
        let sin_servidor = direccion.is_some() && del_servidor.is_none();
        let valores = valores
            .set_override_option(NIVEL_REGISTRO, del_servidor)?
            .build()?;
        Ok(Configuracion {
            alumnos: valores.get_string(ALUMNOS)?.into(),
            nivel_registro: valores.get_string(NIVEL_REGISTRO)?,
            sin_servidor,
        })
    }

    pub fn alumnos(&self) -> &Path {
        &self.alumnos
    }

    pub fn registro(&self) -> Logger {
        self.registro_en(Stdout::new())
    }

    fn registro_en(&self, salida: impl Append) -> Logger {
        let nivel = self.nivel_registro.parse::<Level>().ok();
        let registro = logforth::builder()
            .filter(LevelFilter::MoreSevereEqual(
                nivel.unwrap_or(NIVEL_POR_DEFECTO),
            ))
            .append(salida)
            .build();
        if self.sin_servidor {
            warn!(
                &registro,
                ["nodo" = NODO_NIVEL_REGISTRO],
                "ZooKeeper no da el nivel de registro, se usa el del entorno"
            );
        }
        if nivel.is_none() {
            warn!(
                &registro,
                ["valor" = self.nivel_registro],
                "nivel de registro no válido, se usa el de por defecto"
            );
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
    use logforth::{debug, error, info};

    const SERVIDOR: (&str, &str) = ("AUTOESCUELA_ZOOKEEPER", "127.0.0.1:2181");

    fn nivel(valor: &str) -> (&str, &str) {
        ("AUTOESCUELA_NIVEL_REGISTRO", valor)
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

    fn mensajes_con(
        variables: &[(&str, &str)],
        servidor: fn(&str, &str) -> Option<String>,
    ) -> String {
        let capturado = RegistroCapturado::default();
        let registro = configuracion_con(variables, servidor).registro_en(capturado.clone());
        error!(&registro, "un fallo");
        info!(&registro, "lo normal");
        debug!(&registro, "el detalle");
        capturado.texto()
    }

    #[test]
    fn la_ruta_de_los_alumnos_se_puede_cambiar_en_el_entorno() {
        for (variables, ruta) in [
            (vec![], ALUMNOS_POR_DEFECTO),
            (
                vec![("AUTOESCUELA_ALUMNOS", "/otra/lista.csv")],
                "/otra/lista.csv",
            ),
        ] {
            assert_eq!(
                configuracion_con(&variables, |_, _| None).alumnos(),
                Path::new(ruta),
                "con las variables {variables:?}"
            );
        }
    }

    #[test]
    fn sin_la_variable_se_registra_desde_info() {
        let mensajes = mensajes_con(&[], |_, _| None);

        assert!(
            mensajes.contains("lo normal") && !mensajes.contains("el detalle"),
            "sin configurar el nivel no debería registrarse el detalle: {mensajes}"
        );
        assert!(
            !mensajes.contains("WARN"),
            "no configurar nada no es un problema del que avisar: {mensajes}"
        );
    }

    #[test]
    fn en_debug_se_registra_tambien_el_detalle() {
        let mensajes = mensajes_con(&[nivel("debug")], |_, _| None);

        assert!(
            mensajes.contains("el detalle"),
            "en debug debería registrarse el detalle: {mensajes}"
        );
    }

    #[test]
    fn en_error_solo_se_registran_los_fallos() {
        let mensajes = mensajes_con(&[nivel("error")], |_, _| None);

        assert!(
            mensajes.contains("un fallo") && !mensajes.contains("lo normal"),
            "en error solo deberían registrarse los fallos: {mensajes}"
        );
    }

    #[test]
    fn un_nivel_no_valido_se_avisa_y_se_registra_desde_info() {
        let mensajes = mensajes_con(&[nivel("detallado")], |_, _| None);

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
        let mensajes = mensajes_con(&[SERVIDOR, nivel("error")], |_, _| {
            Some("debug".to_string())
        });

        assert!(
            mensajes.contains("el detalle"),
            "debería usar el nivel debug de ZooKeeper y no el error del entorno: {mensajes}"
        );
    }

    #[test]
    fn si_zookeeper_no_da_el_nivel_se_avisa_y_se_usa_el_del_entorno() {
        let mensajes = mensajes_con(&[SERVIDOR, nivel("debug")], |_, _| None);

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
            Configuracion::desde_entorno().unwrap().nivel_registro,
            std::env::var("AUTOESCUELA_NIVEL_REGISTRO")
                .unwrap_or(NIVEL_POR_DEFECTO.name().to_string()),
            "la configuración debería leer el nivel del entorno del proceso"
        );
    }
}
