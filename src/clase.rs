use std::time::{Duration, SystemTime};

use crate::estado_clase::EstadoClase;

#[derive(Debug, PartialEq)]
pub enum ErrorMargen {
    AvisoTardio,
}

pub struct Clase {
    pub(crate) dni_alumno: String,
    estado: EstadoClase,
}

impl Clase {
    pub(crate) fn new(dni_alumno: String) -> Self {
        Clase {
            dni_alumno,
            estado: EstadoClase::Activa,
        }
    }

    pub(crate) fn cancelar(
        &mut self,
        aviso: SystemTime,
        inicio: SystemTime,
    ) -> Result<Duration, ErrorMargen> {
        let instante_aviso = match self.estado {
            EstadoClase::Activa => aviso,
            EstadoClase::Cancelada { instante_aviso } => instante_aviso,
        };
        self.estado = EstadoClase::Cancelada { instante_aviso };
        match inicio.duration_since(instante_aviso) {
            Ok(margen) if !margen.is_zero() => Ok(margen),
            _ => Err(ErrorMargen::AvisoTardio),
        }
    }
}
