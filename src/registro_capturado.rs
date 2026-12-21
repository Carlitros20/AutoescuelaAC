use std::io::{Result, Write};
use std::sync::{Arc, Mutex};
use tracing::{Dispatch, Level};

#[derive(Clone, Default)]
pub(crate) struct RegistroCapturado {
    texto: Arc<Mutex<Vec<u8>>>,
}

impl RegistroCapturado {
    pub(crate) fn dispatch(&self) -> Dispatch {
        let escritor = self.clone();
        Dispatch::new(
            tracing_subscriber::fmt()
                .with_max_level(Level::INFO)
                .with_ansi(false)
                .with_writer(move || escritor.clone())
                .finish(),
        )
    }

    pub(crate) fn texto(&self) -> String {
        String::from_utf8_lossy(&self.texto.lock().unwrap()).into_owned()
    }
}

impl Write for RegistroCapturado {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.texto.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
