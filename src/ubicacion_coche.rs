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

    pub(crate) fn tiempo_hasta(&self, destino: &CodigoPostal) -> Option<Duration> {
        self.ubi.tiempo_hasta(destino)
    }
}
