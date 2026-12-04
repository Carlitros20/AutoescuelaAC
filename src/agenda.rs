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
    dia: SystemTime,
    clases: BTreeMap<SystemTime, Clase>,
    alumnos: AlumnosRegistrados,
}

impl Agenda {
    pub fn new(dia: SystemTime, alumnos: AlumnosRegistrados) -> Self {
        Agenda {
            dia,
            clases: BTreeMap::new(),
            alumnos,
        }
    }

    pub fn agregar_clase(
        &mut self,
        hora_inicio: Duration,
        dni_alumno: Dni,
    ) -> Result<(), ErrorAgregarClase> {
        let inicio = self.instante(hora_inicio);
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
        hora_inicio: Duration,
        hora_aviso: Duration,
        codigo_postal_coche: CodigoPostal,
    ) -> Result<HashSet<Dni>, ErrorBusquedaSustituto> {
        let inicio = self.instante(hora_inicio);
        let aviso = self.instante(hora_aviso);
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

    fn instante(&self, hora: Duration) -> SystemTime {
        self.dia + hora
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codigo_postal::{CodigoPostal, TIEMPO_A_UN_CONTIGUO};
    use crate::dni::Dni;
    use std::time::UNIX_EPOCH;

    const INICIO_CLASE: Duration = Duration::from_secs(17 * 60 * 60);
    const UN_MINUTO: Duration = Duration::from_secs(60);

    fn agregar_clase_a_las(
        agenda: &mut Agenda,
        hora_inicio: Duration,
    ) -> Result<(), ErrorAgregarClase> {
        agenda.agregar_clase(hora_inicio, dni("12******Z"))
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
        Agenda::new(UNIX_EPOCH, alumnos)
    }

    fn agenda_con_una_clase() -> Agenda {
        let mut agenda = agenda_con_alumnos_en_18001_18007_y_18008();
        agregar_clase_a_las(&mut agenda, INICIO_CLASE).unwrap();
        agenda
    }

    fn sustitutos_con_aviso_a_las_y_coche_en_18007(
        hora_aviso: Duration,
    ) -> Result<HashSet<Dni>, ErrorBusquedaSustituto> {
        let mut agenda = agenda_con_una_clase();
        agenda.cancelar_y_buscar_sustituto(INICIO_CLASE, hora_aviso, codigo_postal("18007"))
    }

    #[test]
    fn un_aviso_a_la_hora_de_inicio_o_despues_no_deja_margen() {
        for (hora_aviso, motivo) in [
            (INICIO_CLASE, "a la misma hora en que empieza la clase"),
            (INICIO_CLASE + UN_MINUTO, "después de que empiece la clase"),
        ] {
            assert_eq!(
                sustitutos_con_aviso_a_las_y_coche_en_18007(hora_aviso),
                Err(ErrorBusquedaSustituto::Margen(ErrorMargen::AvisoTardio)),
                "un aviso {motivo} no debería dejar margen"
            );
        }
    }

    #[test]
    fn una_clase_que_se_pisa_con_otra_da_error() {
        let mut agenda = agenda_con_una_clase();
        let antes_de_que_acabe = INICIO_CLASE + DURACION_CLASE - UN_MINUTO;

        for (hora_inicio, motivo) in [
            (
                antes_de_que_acabe,
                "empieza un minuto antes de que acabe la otra",
            ),
            (
                INICIO_CLASE - DURACION_CLASE + UN_MINUTO,
                "acaba un minuto después de que empiece la otra",
            ),
            (INICIO_CLASE, "empieza a la misma hora que la otra"),
        ] {
            assert_eq!(
                agregar_clase_a_las(&mut agenda, hora_inicio),
                Err(ErrorAgregarClase::Solapada),
                "la clase {motivo}"
            );
        }
        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                antes_de_que_acabe,
                INICIO_CLASE,
                codigo_postal("18007")
            ),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "la clase solapada no debería quedarse en la agenda"
        );
    }

    #[test]
    fn una_clase_que_empieza_o_acaba_justo_cuando_otra_se_puede_agregar() {
        let mut agenda = agenda_con_una_clase();

        assert_eq!(
            agregar_clase_a_las(&mut agenda, INICIO_CLASE + DURACION_CLASE),
            Ok(()),
            "la clase empieza justo cuando acaba la otra"
        );
        assert_eq!(
            agregar_clase_a_las(&mut agenda, INICIO_CLASE - DURACION_CLASE),
            Ok(()),
            "la clase acaba justo cuando empieza la otra"
        );
    }

    #[test]
    fn no_se_puede_agregar_una_clase_de_un_alumno_no_registrado() {
        let mut agenda = agenda_con_alumnos_en_18001_18007_y_18008();

        assert_eq!(
            agenda.agregar_clase(INICIO_CLASE, dni("99******R")),
            Err(ErrorAgregarClase::AlumnoNoRegistrado),
            "el alumno 99******R no está registrado en la autoescuela"
        );
        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                INICIO_CLASE,
                INICIO_CLASE - TIEMPO_A_UN_CONTIGUO,
                codigo_postal("18007")
            ),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "la clase del alumno no registrado no debería quedarse en la agenda"
        );
    }

    #[test]
    fn se_sabe_a_que_alumnos_se_llega_con_el_margen_de_la_clase() {
        let aviso_justo_a_tiempo = INICIO_CLASE - TIEMPO_A_UN_CONTIGUO;

        assert_eq!(
            sustitutos_con_aviso_a_las_y_coche_en_18007(aviso_justo_a_tiempo),
            Ok(HashSet::from([dni("11******A"), dni("22******A")])),
            "con el margen justo para ir a un contiguo se llega a 18007 y a 18008, pero no a 18001"
        );
        assert_eq!(
            sustitutos_con_aviso_a_las_y_coche_en_18007(aviso_justo_a_tiempo + UN_MINUTO),
            Ok(HashSet::from([dni("11******A")])),
            "con un minuto menos no da tiempo a ir al contiguo 18008, solo se llega a 18007"
        );
    }

    #[test]
    fn el_alumno_que_cancela_no_sale_entre_los_sustitutos() {
        let mut agenda = agenda_con_una_clase();

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                INICIO_CLASE,
                INICIO_CLASE - TIEMPO_A_UN_CONTIGUO,
                codigo_postal("18001")
            ),
            Ok(HashSet::new()),
            "el alumno de la clase está en 18001 como el coche, pero es el que la cancela"
        );
    }

    #[test]
    fn a_una_hora_sin_clase_no_se_busca_sustituto() {
        let mut agenda = agenda_con_una_clase();

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                INICIO_CLASE + DURACION_CLASE,
                INICIO_CLASE,
                codigo_postal("18007")
            ),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "cuando acaba la clase no empieza ninguna otra que sustituir"
        );
    }
}
