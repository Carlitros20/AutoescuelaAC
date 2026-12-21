use crate::codigo_postal::CodigoPostal;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use tracing::{Dispatch, dispatcher, info, warn};

#[derive(Debug, PartialEq)]
pub enum ErrorCargaAlumnos {
    FilaMalEscrita,
}

pub struct AlumnosRegistrados {
    alumnos: HashMap<String, CodigoPostal>,
}

impl AlumnosRegistrados {
    pub fn desde_csv(contenido: &str, registro: &Dispatch) -> Result<Self, ErrorCargaAlumnos> {
        dispatcher::with_default(registro, || {
            let mut alumnos = HashMap::new();
            for (numero, fila) in contenido.lines().enumerate().skip(1) {
                let (dni, codigo_postal) = leer_fila(fila).ok_or_else(|| {
                    warn!(fila = numero + 1, "fila mal escrita en el CSV de alumnos");
                    ErrorCargaAlumnos::FilaMalEscrita
                })?;
                alumnos.insert(dni, codigo_postal);
            }
            info!(alumnos = alumnos.len(), "alumnos cargados");
            Ok(AlumnosRegistrados { alumnos })
        })
    }

    pub(crate) fn esta_registrado(&self, dni: &str) -> bool {
        self.alumnos.contains_key(dni)
    }

    pub(crate) fn alcanzables_desde(
        &self,
        coche: &CodigoPostal,
        margen: Duration,
    ) -> HashSet<String> {
        self.alumnos
            .iter()
            .filter(|(_, codigo_postal)| {
                coche
                    .tiempo_hasta(codigo_postal)
                    .is_some_and(|tiempo| tiempo <= margen)
            })
            .map(|(dni, _)| dni.clone())
            .collect()
    }
}

fn leer_fila(fila: &str) -> Option<(String, CodigoPostal)> {
    let [_nombre, dni, codigo_postal] = fila.split(',').collect::<Vec<_>>()[..] else {
        return None;
    };
    Some((dni.to_string(), CodigoPostal::new(codigo_postal)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registro_capturado::RegistroCapturado;

    const CABECERA: &str = "nombre,dni,codigo_postal\n";
    const NOMBRE_Y_DNI: &str = "Lu*** Sá***,52******H";

    fn cargar(filas: &str) -> Result<AlumnosRegistrados, ErrorCargaAlumnos> {
        AlumnosRegistrados::desde_csv(&format!("{CABECERA}{filas}"), &Dispatch::none())
    }

    #[test]
    fn queda_registrada_la_fila_mal_escrita() {
        let registro = RegistroCapturado::default();

        let _ = AlumnosRegistrados::desde_csv(
            &format!("{CABECERA}{NOMBRE_Y_DNI},18004\n{NOMBRE_Y_DNI},1804\n"),
            &registro.dispatch(),
        );

        assert!(
            registro.texto().contains("WARN") && registro.texto().contains("fila=3"),
            "debería quedar un aviso de la fila 3, la del código postal de cuatro cifras: {}",
            registro.texto()
        );
    }

    #[test]
    fn una_fila_mal_escrita_da_error() {
        for (final_de_fila, motivo) in [
            ("", "le falta el código postal"),
            (",1804", "el código postal tiene cuatro cifras"),
            (",180041", "el código postal tiene seis cifras"),
            (
                ",+8004",
                "el código postal lleva un signo en vez de una cifra",
            ),
        ] {
            assert_eq!(
                cargar(&format!("{NOMBRE_Y_DNI}{final_de_fila}\n")).err(),
                Some(ErrorCargaAlumnos::FilaMalEscrita),
                "la fila {motivo}"
            );
        }
    }
}
