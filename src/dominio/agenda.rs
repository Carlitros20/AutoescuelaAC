use crate::dominio::clase::Clase;
use crate::dominio::error_agregar_clase::ErrorAgregarClase;
use crate::dominio::error_margen::ErrorMargen;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, SystemTime};

const DURACION_CLASE: Duration = Duration::from_secs(45 * 60);

pub struct Agenda {
    clases: BTreeMap<SystemTime, Clase>,
}

impl Agenda {
    pub(crate) fn new() -> Self {
        Agenda {
            clases: BTreeMap::new(),
        }
    }

    pub fn agregar_clase(
        &mut self,
        inicio: SystemTime,
        numero_alumno: u32,
    ) -> Result<(), ErrorAgregarClase> {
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

    pub fn quitar_alumno_de_la_clase(&self, inicio: SystemTime, alumnos: &mut HashSet<u32>) {
        if let Some(clase) = self.clases.get(&inicio) {
            clase.quitar_su_alumno_de(alumnos);
        }
    }
}
