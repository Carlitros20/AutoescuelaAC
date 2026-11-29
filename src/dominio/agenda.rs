use crate::dominio::alumnos_registrados::AlumnosRegistrados;
use crate::dominio::clase::Clase;
use crate::dominio::codigos_postales::CodigosPostales;
use crate::dominio::error_agregar_clase::ErrorAgregarClase;
use crate::dominio::error_busqueda_sustituto::ErrorBusquedaSustituto;
use crate::dominio::error_margen::ErrorMargen;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, SystemTime};

const DURACION_CLASE: Duration = Duration::from_secs(45 * 60);

pub struct Agenda {
    clases: BTreeMap<SystemTime, Clase>,
    codigo_postal_coche: Option<String>,
    alumnos: AlumnosRegistrados,
    codigos: CodigosPostales,
}

impl Agenda {
    pub fn new(alumnos: AlumnosRegistrados, codigos: CodigosPostales) -> Self {
        Agenda {
            clases: BTreeMap::new(),
            codigo_postal_coche: None,
            alumnos,
            codigos,
        }
    }

    pub fn agregar_clase(
        &mut self,
        inicio: SystemTime,
        numero_alumno: u32,
    ) -> Result<(), ErrorAgregarClase> {
        if !self.alumnos.esta_registrado(numero_alumno) {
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
        self.clases.insert(inicio, Clase::new(numero_alumno));
        Ok(())
    }

    pub fn registrar_aviso(
        &mut self,
        inicio: SystemTime,
        aviso: SystemTime,
    ) -> Result<(), ErrorMargen> {
        let clase = self
            .clases
            .get_mut(&inicio)
            .ok_or(ErrorMargen::ClaseInexistente)?;
        clase.registrar_aviso(aviso);
        Ok(())
    }

    pub fn margen(&self, inicio: SystemTime) -> Result<Duration, ErrorMargen> {
        self.clases
            .get(&inicio)
            .ok_or(ErrorMargen::ClaseInexistente)?
            .margen(inicio)
    }

    pub fn registrar_ubicacion_coche(&mut self, codigo_postal: String) {
        self.codigo_postal_coche = Some(codigo_postal);
    }

    pub fn alumnos_alcanzables(
        &self,
        inicio: SystemTime,
    ) -> Result<HashSet<u32>, ErrorBusquedaSustituto> {
        let clase = self
            .clases
            .get(&inicio)
            .ok_or(ErrorMargen::ClaseInexistente)?;
        let margen = clase.margen(inicio)?;
        let codigo_postal_coche = self
            .codigo_postal_coche
            .as_ref()
            .ok_or(ErrorBusquedaSustituto::SinUbicacionCoche)?;
        let mut alcanzables =
            self.alumnos
                .alcanzables(&self.codigos, codigo_postal_coche, margen)?;
        clase.quitar_su_alumno_de(&mut alcanzables);
        Ok(alcanzables)
    }
}
