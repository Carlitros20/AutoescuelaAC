use crate::codigo_postal::CodigoPostal;
use crate::ubicacion_coche::UbicacionCoche;
use crate::{alumno::Alumno, dni::Dni};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum ErrorCargaAlumnos {
    FilaMalEscrita,
}

pub struct AlumnosRegistrados {
    alumnos: HashMap<Dni, Alumno>,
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

    pub(crate) fn esta_registrado(&self, dni: &Dni) -> bool {
        self.alumnos.contains_key(dni)
    }

    pub(crate) fn alcanzables_desde(
        &self,
        coche: &UbicacionCoche,
        margen: Duration,
    ) -> HashSet<Dni> {
        self.alumnos
            .iter()
            .filter(|(_, alumno)| alumno.es_alcanzable_desde(coche, margen))
            .map(|(dni, _)| dni.clone())
            .collect()
    }
}

fn leer_fila(fila: &str) -> Option<(Dni, Alumno)> {
    let [nombre, dni, codigo_postal] = fila.split(',').collect::<Vec<_>>()[..] else {
        return None;
    };
    let dni = Dni::privatizado(dni).ok()?;
    let codigo_postal = CodigoPostal::new(codigo_postal.to_string()).ok()?;
    Some((dni, Alumno::new(nombre.to_string(), codigo_postal)))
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
            ("Lu*** Sá***,52*****H,18004", "al DNI le falta un asterisco"),
            (
                "Lu*** Sá***,52******H1,18004",
                "el DNI tiene diez caracteres",
            ),
            (
                "Lu*** Sá***,5A******H,18004",
                "el DNI tiene una letra en lugar de una cifra",
            ),
            (
                "Lu*** Sá***,52******h,18004",
                "el DNI tiene la letra en minúscula",
            ),
            ("Lu*** Sá***,12345678Z,18004", "el DNI no está privatizado"),
            (
                "Lu*** Sá***,52******H,1804",
                "el código postal tiene cuatro cifras",
            ),
            (
                "Lu*** Sá***,52******H,180041",
                "el código postal tiene seis cifras",
            ),
            (
                "Lu*** Sá***,52******H,18O04",
                "el código postal lleva una O en vez de un cero",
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
