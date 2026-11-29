use crate::dominio::agenda::Agenda;
use crate::dominio::alumnos_registrados::AlumnosRegistrados;
use crate::dominio::codigos_postales::CodigosPostales;
use crate::dominio::error_agregar_clase::ErrorAgregarClase;
use crate::dominio::error_busqueda_sustituto::ErrorBusquedaSustituto;
use crate::dominio::error_carga_csv::ErrorCargaCsv;
use crate::dominio::error_margen::ErrorMargen;
use std::collections::HashSet;
use std::time::SystemTime;

pub struct AutoescuelaAC {
    agenda: Agenda,
    alumnos: AlumnosRegistrados,
    codigos: CodigosPostales,
    codigo_postal_coche: Option<String>,
}

impl AutoescuelaAC {
    pub fn new(alumnos_csv: &str, contiguos_csv: &str) -> Result<Self, ErrorCargaCsv> {
        Ok(AutoescuelaAC {
            agenda: Agenda::new(),
            alumnos: AlumnosRegistrados::desde_csv(alumnos_csv)?,
            codigos: CodigosPostales::desde_csv(contiguos_csv)?,
            codigo_postal_coche: None,
        })
    }

    pub fn agregar_clase(
        &mut self,
        inicio: SystemTime,
        numero_alumno: u32,
    ) -> Result<(), ErrorAgregarClase> {
        if !self.alumnos.esta_registrado(numero_alumno) {
            return Err(ErrorAgregarClase::AlumnoNoRegistrado);
        }
        self.agenda.agregar_clase(inicio, numero_alumno)
    }

    pub fn registrar_aviso(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
    ) -> Result<(), ErrorMargen> {
        self.agenda.registrar_aviso(inicio, aviso)
    }

    pub fn registrar_ubicacion_coche(&mut self, codigo_postal: String) {
        self.codigo_postal_coche = Some(codigo_postal);
    }

    pub fn alumnos_alcanzables(
        &self,
        inicio: SystemTime,
    ) -> Result<HashSet<u32>, ErrorBusquedaSustituto> {
        let margen = self.agenda.margen(inicio)?;
        let codigo_postal_coche = self
            .codigo_postal_coche
            .as_ref()
            .ok_or(ErrorBusquedaSustituto::SinUbicacionCoche)?;
        let mut alcanzables =
            self.alumnos
                .alcanzables(&self.codigos, codigo_postal_coche, margen)?;
        self.agenda
            .quitar_alumno_de_la_clase(inicio, &mut alcanzables);
        Ok(alcanzables)
    }
}
