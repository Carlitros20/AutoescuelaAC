use crate::alumnos_registrados::AlumnosRegistrados;
use crate::clase::{Clase, ErrorMargen};
use crate::codigo_postal::CodigoPostal;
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
    SinUbicacionCoche,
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
    ubicacion_coche: Option<CodigoPostal>,
}

impl Agenda {
    pub fn new(alumnos: AlumnosRegistrados) -> Self {
        Agenda {
            clases: BTreeMap::new(),
            alumnos,
            ubicacion_coche: None,
        }
    }

    pub fn ubicar_coche(&mut self, codigo_postal: CodigoPostal) {
        self.ubicacion_coche = Some(codigo_postal);
    }

    pub fn agregar_clase(
        &mut self,
        inicio: SystemTime,
        dni_alumno: &str,
    ) -> Result<(), ErrorAgregarClase> {
        if !self.alumnos.esta_registrado(dni_alumno) {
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
        self.clases
            .insert(inicio, Clase::new(dni_alumno.to_string()));
        Ok(())
    }

    pub fn cancelar_y_buscar_sustituto(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
    ) -> Result<HashSet<String>, ErrorBusquedaSustituto> {
        let clase = self
            .clases
            .get_mut(&inicio)
            .ok_or(ErrorBusquedaSustituto::ClaseInexistente)?;
        let margen = clase.cancelar(aviso, inicio)?;
        let coche = self
            .ubicacion_coche
            .as_ref()
            .ok_or(ErrorBusquedaSustituto::SinUbicacionCoche)?;
        let mut alcanzables = self.alumnos.alcanzables_desde(coche, margen);
        alcanzables.remove(&clase.dni_alumno);
        Ok(alcanzables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codigo_postal::TIEMPO_A_UN_CONTIGUO;
    use std::time::UNIX_EPOCH;

    const INICIO_CLASE: Duration = Duration::from_secs(17 * 60 * 60);
    const UN_MINUTO: Duration = Duration::from_secs(60);
    const ALUMNO_DE_LA_CLASE: &str = "75******N";
    const NO_REGISTRADO: &str = "99******R";
    const CODIGO_POSTAL_DEL_COCHE: &str = "18006";
    const EN_18006: [&str; 1] = ["59******E"];
    const EN_18005_Y_18007_SALVO_QUIEN_CANCELA: [&str; 5] = [
        "63******E",
        "49******D",
        "71******K",
        "22******W",
        "25******H",
    ];

    fn a_las(hora: Duration) -> SystemTime {
        UNIX_EPOCH + hora
    }

    fn alumnos(dnis: &[&str]) -> HashSet<String> {
        dnis.iter().map(|dni| dni.to_string()).collect()
    }

    fn agenda_con_alumnos() -> Agenda {
        let alumnos = AlumnosRegistrados::desde_csv(include_str!("../datos/alumnos.csv")).unwrap();
        Agenda::new(alumnos)
    }

    fn agenda_con_una_clase() -> Agenda {
        let mut agenda = agenda_con_alumnos();
        agenda
            .agregar_clase(a_las(INICIO_CLASE), ALUMNO_DE_LA_CLASE)
            .unwrap();
        agenda
    }

    fn agenda_con_el_coche_ubicado() -> Agenda {
        let mut agenda = agenda_con_una_clase();
        agenda.ubicar_coche(CodigoPostal::new(CODIGO_POSTAL_DEL_COCHE).unwrap());
        agenda
    }

    fn sustitutos_con_aviso_a_las(
        hora_aviso: Duration,
    ) -> Result<HashSet<String>, ErrorBusquedaSustituto> {
        let mut agenda = agenda_con_el_coche_ubicado();
        agenda.cancelar_y_buscar_sustituto(a_las(INICIO_CLASE), a_las(hora_aviso))
    }

    #[test]
    fn un_aviso_a_la_hora_de_inicio_o_despues_no_deja_margen() {
        for (hora_aviso, motivo) in [
            (INICIO_CLASE, "a la misma hora en que empieza la clase"),
            (INICIO_CLASE + UN_MINUTO, "después de que empiece la clase"),
        ] {
            assert_eq!(
                sustitutos_con_aviso_a_las(hora_aviso),
                Err(ErrorBusquedaSustituto::Margen(ErrorMargen::AvisoTardio)),
                "un aviso {motivo} no debería dejar margen"
            );
        }
    }

    #[test]
    fn solo_se_agregan_las_clases_que_no_se_pisan_con_otra() {
        use ErrorAgregarClase::Solapada;
        let mut agenda = agenda_con_una_clase();

        for (hora_inicio, resultado, motivo) in [
            (
                INICIO_CLASE + DURACION_CLASE - UN_MINUTO,
                Err(Solapada),
                "empieza antes de que acabe la otra",
            ),
            (
                INICIO_CLASE - DURACION_CLASE + UN_MINUTO,
                Err(Solapada),
                "acaba después de que empiece la otra",
            ),
            (INICIO_CLASE, Err(Solapada), "empieza a la vez que la otra"),
            (
                INICIO_CLASE + DURACION_CLASE,
                Ok(()),
                "empieza justo cuando acaba la otra",
            ),
            (
                INICIO_CLASE - DURACION_CLASE,
                Ok(()),
                "acaba justo cuando empieza la otra",
            ),
        ] {
            assert_eq!(
                agenda.agregar_clase(a_las(hora_inicio), ALUMNO_DE_LA_CLASE),
                resultado,
                "la clase {motivo}"
            );
        }
    }

    #[test]
    fn no_se_puede_agregar_una_clase_de_un_alumno_no_registrado() {
        let mut agenda = agenda_con_alumnos();

        assert_eq!(
            agenda.agregar_clase(a_las(INICIO_CLASE), NO_REGISTRADO),
            Err(ErrorAgregarClase::AlumnoNoRegistrado),
            "el alumno {NO_REGISTRADO} no está registrado en la autoescuela"
        );
        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                a_las(INICIO_CLASE),
                a_las(INICIO_CLASE - TIEMPO_A_UN_CONTIGUO),
            ),
            Err(ErrorBusquedaSustituto::ClaseInexistente),
            "la clase del alumno no registrado no debería quedarse en la agenda"
        );
    }

    #[test]
    fn se_sabe_a_que_alumnos_se_llega_con_el_margen_de_la_clase() {
        let aviso_justo_a_tiempo = INICIO_CLASE - TIEMPO_A_UN_CONTIGUO;
        let en_18006 = alumnos(&EN_18006);

        assert_eq!(
            sustitutos_con_aviso_a_las(aviso_justo_a_tiempo),
            Ok(&en_18006 | &alumnos(&EN_18005_Y_18007_SALVO_QUIEN_CANCELA)),
            "con el margen justo para ir a un contiguo se llega a 18006 y a sus contiguos 18005 y 18007, pero no a 18004, y no sale {ALUMNO_DE_LA_CLASE}, que es quien cancela"
        );
        assert_eq!(
            sustitutos_con_aviso_a_las(aviso_justo_a_tiempo + UN_MINUTO),
            Ok(en_18006),
            "con un minuto menos no da tiempo a ir a ningún contiguo, solo se llega a 18006"
        );
    }

    #[test]
    fn el_margen_se_cuenta_desde_el_primer_aviso_de_cancelacion() {
        let mut agenda = agenda_con_el_coche_ubicado();
        let con_el_primer_aviso = agenda.cancelar_y_buscar_sustituto(
            a_las(INICIO_CLASE),
            a_las(INICIO_CLASE - TIEMPO_A_UN_CONTIGUO),
        );

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(a_las(INICIO_CLASE), a_las(INICIO_CLASE)),
            con_el_primer_aviso,
            "un segundo aviso a la hora de inicio no debería quitar el margen que dejó el primero"
        );
    }

    #[test]
    fn sin_saber_donde_esta_el_coche_no_se_busca_sustituto() {
        let mut agenda = agenda_con_una_clase();

        assert_eq!(
            agenda.cancelar_y_buscar_sustituto(
                a_las(INICIO_CLASE),
                a_las(INICIO_CLASE - TIEMPO_A_UN_CONTIGUO),
            ),
            Err(ErrorBusquedaSustituto::SinUbicacionCoche),
            "sin la ubicación del coche no se sabe desde dónde ir a por el sustituto"
        );
    }
}
