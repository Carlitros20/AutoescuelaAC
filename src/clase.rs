use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use crate::dni::Dni;
use crate::estado_clase::EstadoClase;

#[derive(Debug, PartialEq)]
pub enum ErrorMargen {
    SinAviso,
    AvisoTardio,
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

    pub(crate) fn cancelar(&mut self, instante: SystemTime) {
        if let EstadoClase::Activa = self.estado {
            self.estado = EstadoClase::Cancelada {
                instante_aviso: instante,
            };
        }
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
