use crate::ubicacion_coche::UbicacionCoche;
use crate::{alumno::Alumno, dni::Dni};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub struct AlumnosRegistrados {
    alumnos: HashMap<Dni, Alumno>,
}

impl AlumnosRegistrados {
    pub fn new() -> Self {
        AlumnosRegistrados {
            alumnos: HashMap::new(),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codigo_postal::CodigoPostal;
    use crate::ubicacion_coche::UbicacionCoche;
    use std::time::UNIX_EPOCH;

    fn codigo_postal(codigo: &str) -> CodigoPostal {
        CodigoPostal::new(codigo.to_string()).unwrap()
    }

    fn alumnos_en_18007_18008_y_18009() -> AlumnosRegistrados {
        let mut alumnos = AlumnosRegistrados::new();
        for (numero, codigo) in [
            (11111111, "18007"),
            (22222222, "18008"),
            (33333333, "18009"),
        ] {
            alumnos.registrar(
                Dni::new(numero, 'A'),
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
                HashSet::from([Dni::new(11111111, 'A'), Dni::new(22222222, 'A')]),
                "con {minutos} minutos se llega a 18007 y a su contiguo 18008, pero no a 18009"
            );
        }
    }

    #[test]
    fn con_menos_de_10_minutos_solo_se_llega_al_codigo_del_coche() {
        assert_eq!(
            alcanzables_con_coche_en_18007_y_margen(9),
            HashSet::from([Dni::new(11111111, 'A')]),
            "con 9 minutos no da tiempo a ir a un código postal contiguo"
        );
    }
}
