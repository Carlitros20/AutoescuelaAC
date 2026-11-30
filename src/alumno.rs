use crate::codigo_postal::CodigoPostal;
use crate::ubicacion_coche::UbicacionCoche;
use std::time::Duration;

pub struct Alumno {
    nombre: String,
    direccion: CodigoPostal,
}

impl Alumno {
    pub(crate) fn new(nombre: String, direccion: CodigoPostal) -> Self {
        Alumno { nombre, direccion }
    }

    pub(crate) fn es_alcanzable_desde(&self, coche: &UbicacionCoche, margen: Duration) -> bool {
        coche
            .tiempo_hasta(&self.direccion)
            .is_some_and(|tiempo| tiempo <= margen)
    }
}
