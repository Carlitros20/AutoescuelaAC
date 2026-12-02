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
    DniRepetido,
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
            if registrados.esta_registrado(&dni) {
                return Err(ErrorCargaAlumnos::DniRepetido);
            }
            registrados.registrar(dni, alumno);
        }
        Ok(registrados)
    }

    pub(crate) fn registrar(&mut self, dni: Dni, alumno: Alumno) {
        self.alumnos.insert(dni, alumno);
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
    use crate::ubicacion_coche::UbicacionCoche;
    use std::time::UNIX_EPOCH;

    fn codigo_postal(codigo: &str) -> CodigoPostal {
        CodigoPostal::new(codigo.to_string()).unwrap()
    }

    fn dni(privatizado: &str) -> Dni {
        Dni::privatizado(privatizado).unwrap()
    }

    fn alumnos_en_18007_18008_y_18009() -> AlumnosRegistrados {
        let mut alumnos = AlumnosRegistrados::new();
        for (privatizado, codigo) in [
            ("11******A", "18007"),
            ("22******A", "18008"),
            ("33******A", "18009"),
        ] {
            alumnos.registrar(
                dni(privatizado),
                Alumno::new("Alumno".to_string(), codigo_postal(codigo)),
            );
        }
        alumnos
    }

    fn alcanzables_con_coche_en_18007_y_margen(minutos: u64) -> HashSet<Dni> {
        let coche = UbicacionCoche::new(codigo_postal("18007"), UNIX_EPOCH);
        alumnos_en_18007_18008_y_18009()
            .alcanzables_desde(&coche, Duration::from_secs(minutos * 60))
    }

    #[test]
    fn con_margen_suficiente_se_llega_al_codigo_del_coche_y_a_los_contiguos() {
        for minutos in [50, 10] {
            assert_eq!(
                alcanzables_con_coche_en_18007_y_margen(minutos),
                HashSet::from([dni("11******A"), dni("22******A")]),
                "con {minutos} minutos se llega a 18007 y a su contiguo 18008, pero no a 18009"
            );
        }
    }

    #[test]
    fn con_menos_de_10_minutos_solo_se_llega_al_codigo_del_coche() {
        assert_eq!(
            alcanzables_con_coche_en_18007_y_margen(9),
            HashSet::from([dni("11******A")]),
            "con 9 minutos no da tiempo a ir a un código postal contiguo"
        );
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
    fn dos_alumnos_con_el_mismo_dni_dan_error() {
        assert_eq!(
            cargar("Lu*** Sá***,52******H,18004\nMa*** To***,52******H,18005\n").err(),
            Some(ErrorCargaAlumnos::DniRepetido),
            "si se registraran los dos, el segundo sustituiría al primero"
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
