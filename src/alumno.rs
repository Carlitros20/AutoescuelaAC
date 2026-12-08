use crate::codigo_postal::CodigoPostal;
use std::time::Duration;

pub struct Alumno {
    direccion: CodigoPostal,
}

impl Alumno {
    pub(crate) fn new(direccion: CodigoPostal) -> Self {
        Alumno { direccion }
    }

    pub(crate) fn es_alcanzable_desde(&self, coche: &CodigoPostal, margen: Duration) -> bool {
        coche
            .tiempo_hasta(&self.direccion)
            .is_some_and(|tiempo| tiempo <= margen)
    }
}
