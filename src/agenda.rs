use crate::alumnos_registrados::AlumnosRegistrados;
use crate::clase::{Clase, ErrorMargen};
use crate::codigo_postal::CodigoPostal;
use crate::dni::Dni;
use crate::ubicacion_coche::UbicacionCoche;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, SystemTime};

const DURACION_CLASE: Duration = Duration::from_secs(45 * 60);

#[derive(Debug, PartialEq)]
pub enum ErrorAgregarClase {
    Solapada,
    AlumnoNoRegistrado,
}

#[derive(Debug, PartialEq)]
pub enum ErrorBusquedaSustituto {
    ClaseInexistente,
    Margen(ErrorMargen),
}

impl From<ErrorMargen> for ErrorBusquedaSustituto {
    fn from(error: ErrorMargen) -> Self {
        ErrorBusquedaSustituto::Margen(error)
    }
}

pub struct Agenda {
    clases: BTreeMap<SystemTime, Clase>,
    alumnos: AlumnosRegistrados,
}

impl Agenda {
    pub fn new(alumnos: AlumnosRegistrados) -> Self {
        Agenda {
            clases: BTreeMap::new(),
            alumnos,
        }
    }

    pub fn agregar_clase(
        &mut self,
        inicio: SystemTime,
        dni_alumno: Dni,
    ) -> Result<(), ErrorAgregarClase> {
        if !self.alumnos.esta_registrado(&dni_alumno) {
            return Err(ErrorAgregarClase::AlumnoNoRegistrado);
        }
        let anterior = self.clases.range(..=inicio).next_back();
        if anterior.is_some_and(|(&otra, _)| otra + DURACION_CLASE > inicio) {
            return Err(ErrorAgregarClase::Solapada);
        }
        let siguiente = self.clases.range(inicio..).next();
        if siguiente.is_some_and(|(&otra, _)| inicio + DURACION_CLASE > otra) {
            return Err(ErrorAgregarClase::Solapada);
        }
        self.clases.insert(inicio, Clase::new(dni_alumno));
        Ok(())
    }

    pub fn cancelar_y_buscar_sustituto(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
        codigo_postal_coche: CodigoPostal,
    ) -> Result<HashSet<Dni>, ErrorBusquedaSustituto> {
        let clase = self
            .clases
            .get_mut(&inicio)
            .ok_or(ErrorBusquedaSustituto::ClaseInexistente)?;
        clase.cancelar(aviso);
        let margen = clase.margen(inicio)?;
        let coche = UbicacionCoche::new(codigo_postal_coche, aviso);
        let mut alcanzables = self.alumnos.alcanzables_desde(&coche, margen);
        clase.quitar_su_alumno_de(&mut alcanzables);
        Ok(alcanzables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codigo_postal::CodigoPostal;
    use crate::dni::Dni;
    use std::time::UNIX_EPOCH;

    fn hora(horas: u64, minutos: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(horas * 3600 + minutos * 60)
    }

    fn agregar_clase_a_las(
        agenda: &mut Agenda,
        inicio: SystemTime,
    ) -> Result<(), ErrorAgregarClase> {
        agenda.agregar_clase(inicio, dni("12******Z"))
    }

    fn codigo_postal(codigo: &str) -> CodigoPostal {
        CodigoPostal::new(codigo.to_string()).unwrap()
    }

    fn dni(privatizado: &str) -> Dni {
        Dni::privatizado(privatizado).unwrap()
    }

    fn agenda_con_alumnos_en_18001_18007_y_18008() -> Agenda {
        let alumnos = AlumnosRegistrados::desde_csv(
            "nombre,dni,codigo_postal\n\
             Lu*** Sá***,12******Z,18001\n\
             Ma*** To***,11******A,18007\n\
             El*** Ru***,22******A,18008\n",
        )
        .unwrap();
        Agenda::new(alumnos)
    }

    fn agenda_con_clase_a_las_17() -> Agenda {
        let mut agenda = agenda_con_alumnos_en_18001_18007_y_18008();
        agregar_clase_a_las(&mut agenda, hora(17, 0)).unwrap();
        agenda
    }

    fn sustitutos_con_aviso_a_las_y_coche_en_18007(
        aviso: SystemTime,
    ) -> Result<HashSet<Dni>, ErrorBusquedaSustituto> {
        let mut agenda = agenda_con_clase_a_las_17();
        agenda.cancelar_y_buscar_sustituto(hora(17, 0), aviso, codigo_postal("18007"))
    }

    #[test]
    fn un_aviso_a_la_hora_de_inicio_o_despues_no_deja_margen() {
        for (aviso, motivo) in [
            (hora(17, 0), "a la misma hora en que empieza la clase"),
            (hora(17, 5), "después de que empiece la clase"),
        ] {
            assert_eq!(
                sustitutos_con_aviso_a_las_y_coche_en_18007(aviso),
                Err(ErrorBusquedaSustituto::Margen(ErrorMargen::AvisoTardio)),
                "un aviso {motivo} no debería dejar margen"
            );
        }
    }

    #[test]
    fn una_clase_que_se_pisa_con_otra_da_error() {
        let mut agenda = agenda_con_clase_a_las_17();

        for (inicio, motivo) in [
            (hora(17, 30), "empieza antes de que acabe la de las 17:00"),
            (hora(16, 30), "acaba después de que empiece la de las 17:00"),
            (hora(17, 0), "empieza a la misma hora que la de las 17:00"),
        ] {
            assert_eq!(
                agregar_clase_a_las(&mut agenda, inicio),
                Err(ErrorAgregarClase::Solapada),
                "la clase {motivo}"
            );
        }
        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(hora(17, 30), hora(17, 0), codigo_postal("18007")),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "la clase solapada no debería quedarse en la agenda"
        );
    }

    #[test]
    fn una_clase_que_empieza_o_acaba_justo_cuando_otra_se_puede_agregar() {
        let mut agenda = agenda_con_clase_a_las_17();

        assert_eq!(
            agregar_clase_a_las(&mut agenda, hora(17, 45)),
            Ok(()),
            "la clase de las 17:00 dura 45 minutos y acaba a las 17:45"
        );
        assert_eq!(
            agregar_clase_a_las(&mut agenda, hora(16, 15)),
            Ok(()),
            "una clase a las 16:15 acaba justo a las 17:00"
        );
    }

    #[test]
    fn no_se_puede_agregar_una_clase_de_un_alumno_no_registrado() {
        let mut agenda = agenda_con_alumnos_en_18001_18007_y_18008();

        assert_eq!(
            agenda.agregar_clase(hora(17, 0), dni("99******R")),
            Err(ErrorAgregarClase::AlumnoNoRegistrado),
            "el alumno 99******R no está registrado en la autoescuela"
        );
        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(hora(17, 0), hora(16, 10), codigo_postal("18007")),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "la clase del alumno no registrado no debería quedarse en la agenda"
        );
    }

    #[test]
    fn se_sabe_a_que_alumnos_se_llega_con_el_margen_de_la_clase() {
        assert_eq!(
            sustitutos_con_aviso_a_las_y_coche_en_18007(hora(16, 50)),
            Ok(HashSet::from([dni("11******A"), dni("22******A")])),
            "con 10 minutos se llega a 18007 y a su contiguo 18008, pero no a 18001"
        );
        assert_eq!(
            sustitutos_con_aviso_a_las_y_coche_en_18007(hora(16, 51)),
            Ok(HashSet::from([dni("11******A")])),
            "con 9 minutos no da tiempo a ir al contiguo 18008, solo se llega a 18007"
        );
    }

    #[test]
    fn el_alumno_que_cancela_no_sale_entre_los_sustitutos() {
        let mut agenda = agenda_con_clase_a_las_17();

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(hora(17, 0), hora(16, 10), codigo_postal("18001")),
            Ok(HashSet::new()),
            "el alumno de la clase de las 17:00 está en 18001 como el coche, pero es el que la cancela"
        );
    }

    #[test]
    fn a_una_hora_sin_clase_no_se_busca_sustituto() {
        let mut agenda = agenda_con_clase_a_las_17();

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(hora(18, 0), hora(16, 10), codigo_postal("18007")),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "a las 18:00 no hay ninguna clase cancelada que sustituir"
        );
    }
}
