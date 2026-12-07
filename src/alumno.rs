use crate::codigo_postal::CodigoPostal;
use crate::ubicacion_coche::UbicacionCoche;
use std::time::Duration;

pub struct Alumno {
    direccion: CodigoPostal,
}

impl Alumno {
    pub(crate) fn new(direccion: CodigoPostal) -> Self {
        Alumno { direccion }
    }

    pub(crate) fn es_alcanzable_desde(&self, coche: &UbicacionCoche, margen: Duration) -> bool {
        coche.llega_a_tiempo(&self.direccion, margen)
    }
}
