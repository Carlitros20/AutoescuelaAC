use crate::codigo_postal::CodigoPostal;
use std::time::SystemTime;

pub struct UbicacionCoche {
    ubi: CodigoPostal,
    instante: SystemTime,
}

impl UbicacionCoche {
    pub(crate) fn new(ubi: CodigoPostal, instante: SystemTime) -> Self {
        UbicacionCoche { ubi, instante }
    }
}
