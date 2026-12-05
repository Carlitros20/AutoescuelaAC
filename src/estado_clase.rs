use std::time::SystemTime;

pub enum EstadoClase {
    Activa,
    Cancelada { instante_aviso: SystemTime },
}
