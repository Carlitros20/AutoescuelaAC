use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use crate::dni::Dni;
use crate::estado_clase::EstadoClase;

#[derive(Debug, PartialEq)]
pub enum ErrorMargen {
    SinAviso,
    AvisoTardio,
}

#[derive(Debug, PartialEq)]
pub enum ErrorCancelacion {
    YaCancelada,
}

pub struct Clase {
    dni_alumno: Dni,
    estado: EstadoClase,
}

impl Clase {
    pub(crate) fn new(dni_alumno: Dni) -> Self {
        Clase {
            dni_alumno,
            estado: EstadoClase::Activa,
        }
    }

    pub(crate) fn registrar_aviso(&mut self, instante: SystemTime) -> Result<(), ErrorCancelacion> {
        if let EstadoClase::Cancelada { .. } = self.estado {
            return Err(ErrorCancelacion::YaCancelada);
        }
        self.estado = EstadoClase::Cancelada {
            instante_aviso: instante,
        };
        Ok(())
    }

    pub(crate) fn quitar_su_alumno_de(&self, alumnos: &mut HashSet<Dni>) {
        alumnos.remove(&self.dni_alumno);
    }

    pub(crate) fn margen(&self, inicio: SystemTime) -> Result<Duration, ErrorMargen> {
        let EstadoClase::Cancelada { instante_aviso } = self.estado else {
            return Err(ErrorMargen::SinAviso);
        };
        match inicio.duration_since(instante_aviso) {
            Ok(margen) if !margen.is_zero() => Ok(margen),
            _ => Err(ErrorMargen::AvisoTardio),
        }
    }
}
