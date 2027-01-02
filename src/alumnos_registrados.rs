use crate::codigo_postal::CodigoPostal;
use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum ErrorCargaAlumnos {
    FicheroIlegible(ErrorKind),
    FilaMalEscrita(usize),
}

pub struct AlumnosRegistrados {
    alumnos: HashMap<String, CodigoPostal>,
}

impl AlumnosRegistrados {
    pub fn desde_fichero(ruta: &Path) -> Result<Self, ErrorCargaAlumnos> {
        let contenido = std::fs::read_to_string(ruta)
            .map_err(|error| ErrorCargaAlumnos::FicheroIlegible(error.kind()))?;
        Self::desde_csv(&contenido)
    }

    fn desde_csv(contenido: &str) -> Result<Self, ErrorCargaAlumnos> {
        let mut alumnos = HashMap::new();
        for (numero, fila) in contenido.lines().enumerate().skip(1) {
            let (dni, codigo_postal) =
                leer_fila(fila).ok_or(ErrorCargaAlumnos::FilaMalEscrita(numero + 1))?;
            alumnos.insert(dni, codigo_postal);
        }
        Ok(AlumnosRegistrados { alumnos })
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

    const CABECERA: &str = "nombre,dni,codigo_postal\n";
    const NOMBRE_Y_DNI: &str = "Lu*** Sá***,52******H";

    fn cargar(filas: &str) -> Result<AlumnosRegistrados, ErrorCargaAlumnos> {
        AlumnosRegistrados::desde_csv(&format!("{CABECERA}{filas}"))
    }

    #[test]
    fn una_fila_mal_escrita_da_error_con_su_numero() {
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
                cargar(&format!(
                    "{NOMBRE_Y_DNI},18004\n{NOMBRE_Y_DNI}{final_de_fila}\n"
                ))
                .err(),
                Some(ErrorCargaAlumnos::FilaMalEscrita(3)),
                "la fila {motivo}"
            );
        }
    }
}
