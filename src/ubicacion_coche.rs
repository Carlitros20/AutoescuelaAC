use crate::codigo_postal::CodigoPostal;
use std::time::Duration;

pub struct UbicacionCoche {
    ubi: CodigoPostal,
}

impl UbicacionCoche {
    pub(crate) fn new(ubi: CodigoPostal) -> Self {
        UbicacionCoche { ubi }
    }

    pub(crate) fn llega_a_tiempo(&self, destino: &CodigoPostal, margen: Duration) -> bool {
        self.ubi
            .tiempo_hasta(destino)
            .is_some_and(|tiempo| tiempo <= margen)
    }
}
