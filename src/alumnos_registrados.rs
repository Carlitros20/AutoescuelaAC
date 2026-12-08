use crate::alumno::Alumno;
use crate::codigo_postal::CodigoPostal;
use crate::ubicacion_coche::UbicacionCoche;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum ErrorCargaAlumnos {
    FilaMalEscrita,
}

pub struct AlumnosRegistrados {
    alumnos: HashMap<String, Alumno>,
}

impl AlumnosRegistrados {
    pub fn desde_csv(contenido: &str) -> Result<Self, ErrorCargaAlumnos> {
        let mut alumnos = HashMap::new();
        for fila in contenido.lines().skip(1) {
            let (dni, alumno) = leer_fila(fila).ok_or(ErrorCargaAlumnos::FilaMalEscrita)?;
            alumnos.insert(dni, alumno);
        }
        Ok(AlumnosRegistrados { alumnos })
    }

    pub(crate) fn esta_registrado(&self, dni: &str) -> bool {
        self.alumnos.contains_key(dni)
    }

    pub(crate) fn alcanzables_desde(
        &self,
        coche: &UbicacionCoche,
        margen: Duration,
    ) -> HashSet<String> {
        self.alumnos
            .iter()
            .filter(|(_, alumno)| alumno.es_alcanzable_desde(coche, margen))
            .map(|(dni, _)| dni.clone())
            .collect()
    }
}

fn leer_fila(fila: &str) -> Option<(String, Alumno)> {
    let [_nombre, dni, codigo_postal] = fila.split(',').collect::<Vec<_>>()[..] else {
        return None;
    };
    let codigo_postal = CodigoPostal::new(codigo_postal)?;
    Some((dni.to_string(), Alumno::new(codigo_postal)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CABECERA: &str = "nombre,dni,codigo_postal\n";

    fn cargar(filas: &str) -> Result<AlumnosRegistrados, ErrorCargaAlumnos> {
        AlumnosRegistrados::desde_csv(&format!("{CABECERA}{filas}"))
    }

    #[test]
    fn una_fila_mal_escrita_da_error() {
        for (fila, motivo) in [
            ("Lu*** Sá***,52******H", "le falta el código postal"),
            (
                "Lu*** Sá***,52******H,1804",
                "el código postal tiene cuatro cifras",
            ),
            (
                "Lu*** Sá***,52******H,180041",
                "el código postal tiene seis cifras",
            ),
            (
                "Lu*** Sá***,52******H,+8004",
                "el código postal lleva un signo en vez de una cifra",
            ),
        ] {
            assert_eq!(
                cargar(&format!("{fila}\n")).err(),
                Some(ErrorCargaAlumnos::FilaMalEscrita),
                "la fila {motivo}"
            );
        }
    }
}
