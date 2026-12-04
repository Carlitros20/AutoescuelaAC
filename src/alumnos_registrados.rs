use crate::codigo_postal::CodigoPostal;
use crate::ubicacion_coche::UbicacionCoche;
use crate::{alumno::Alumno, dni::Dni};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum ErrorCargaAlumnos {
    FilaIncompleta,
    DniMalEscrito,
    CodigoPostalMalEscrito,
}

pub struct AlumnosRegistrados {
    alumnos: HashMap<Dni, Alumno>,
}

impl AlumnosRegistrados {
    pub fn new() -> Self {
        AlumnosRegistrados {
            alumnos: HashMap::new(),
        }
    }

    pub fn desde_csv(contenido: &str) -> Result<Self, ErrorCargaAlumnos> {
        let mut registrados = AlumnosRegistrados::new();
        for fila in contenido.lines().skip(1) {
            let (dni, alumno) = leer_fila(fila)?;
            registrados.alumnos.insert(dni, alumno);
        }
        Ok(registrados)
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

fn leer_fila(fila: &str) -> Result<(Dni, Alumno), ErrorCargaAlumnos> {
    let [nombre, dni, codigo_postal] = fila.split(',').collect::<Vec<_>>()[..] else {
        return Err(ErrorCargaAlumnos::FilaIncompleta);
    };
    if nombre.is_empty() {
        return Err(ErrorCargaAlumnos::FilaIncompleta);
    }
    let dni = Dni::privatizado(dni).map_err(|_| ErrorCargaAlumnos::DniMalEscrito)?;
    let codigo_postal = CodigoPostal::new(codigo_postal.to_string())
        .map_err(|_| ErrorCargaAlumnos::CodigoPostalMalEscrito)?;
    Ok((dni, Alumno::new(nombre.to_string(), codigo_postal)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dni(privatizado: &str) -> Dni {
        Dni::privatizado(privatizado).unwrap()
    }

    const CABECERA: &str = "nombre,dni,codigo_postal\n";

    fn cargar(filas: &str) -> Result<AlumnosRegistrados, ErrorCargaAlumnos> {
        AlumnosRegistrados::desde_csv(&format!("{CABECERA}{filas}"))
    }

    #[test]
    fn cada_alumno_del_csv_queda_registrado_por_su_dni() {
        let alumnos = cargar("Lu*** Sá***,52******H,18004\nMa*** To***,63******E,18005\n")
            .expect("un CSV bien escrito debería cargarse");

        assert!(
            alumnos.esta_registrado(&dni("63******E")),
            "63******E está en el CSV, así que debería estar registrado"
        );
        assert!(
            !alumnos.esta_registrado(&dni("63******H")),
            "63******H no está en el CSV, así que no debería estar registrado"
        );
    }

    #[test]
    fn los_alumnos_del_fichero_de_datos_quedan_registrados() {
        let alumnos = AlumnosRegistrados::desde_csv(include_str!("../datos/alumnos.csv"))
            .expect("datos/alumnos.csv debería cargarse");

        assert!(
            alumnos.esta_registrado(&dni("52******H")),
            "52******H está en datos/alumnos.csv"
        );
    }

    #[test]
    fn una_fila_mal_escrita_da_error() {
        for (fila, error, motivo) in [
            (
                "Lu*** Sá***,52******H",
                ErrorCargaAlumnos::FilaIncompleta,
                "le falta el código postal",
            ),
            (
                ",52******H,18004",
                ErrorCargaAlumnos::FilaIncompleta,
                "le falta el nombre",
            ),
            (
                "Lu*** Sá***,52*******,18004",
                ErrorCargaAlumnos::DniMalEscrito,
                "el DNI no tiene letra",
            ),
            (
                "Lu*** Sá***,52******H,1804",
                ErrorCargaAlumnos::CodigoPostalMalEscrito,
                "el código postal tiene cuatro cifras",
            ),
        ] {
            assert_eq!(
                cargar(&format!("{fila}\n")).err(),
                Some(error),
                "la fila {motivo}"
            );
        }
    }
}
