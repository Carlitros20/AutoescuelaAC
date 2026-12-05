use crate::codigo_postal::CodigoPostal;
use std::time::{Duration, SystemTime};

pub struct UbicacionCoche {
    ubi: CodigoPostal,
    instante: SystemTime,
}

impl UbicacionCoche {
    pub(crate) fn new(ubi: CodigoPostal, instante: SystemTime) -> Self {
        UbicacionCoche { ubi, instante }
    }

    pub(crate) fn llega_a_tiempo(&self, destino: &CodigoPostal, margen: Duration) -> bool {
        self.ubi
            .tiempo_hasta(destino)
            .is_some_and(|tiempo| tiempo <= margen)
    }
}
