use crate::codigo_postal::CodigoPostal;
use std::time::Duration;

pub struct Alumno {
    direccion: CodigoPostal,
}

impl Alumno {
    pub(crate) fn new(direccion: CodigoPostal) -> Self {
        Alumno { direccion }
    }

    pub(crate) fn es_alcanzable_desde(&self, alumno_en_curso: &Alumno, margen: Duration) -> bool {
        alumno_en_curso
            .direccion
            .tiempo_hasta(&self.direccion)
            .is_some_and(|tiempo| tiempo <= margen)
    }
}
