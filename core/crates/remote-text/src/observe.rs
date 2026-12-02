use crate::receipt::{Progress, now};
use std::{
    fmt,
    sync::{Arc, Mutex},
    time::SystemTime,
};
use ureq::{
    Error,
    unversioned::transport::{
        Buffers, ConnectionDetails, Connector, DefaultConnector, NextTimeout, Transport,
    },
};

pub(crate) type Shared = Arc<Mutex<Progress>>;
pub(crate) struct Observer {
    pub progress: Shared,
    pub body_len: usize,
}
impl fmt::Debug for Observer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Observer")
    }
}
impl Connector for Observer {
    type Out = Observed;
    fn connect(
        &self,
        d: &ConnectionDetails<'_>,
        previous: Option<()>,
    ) -> Result<Option<Observed>, Error> {
        Ok(DefaultConnector::new()
            .connect(d, previous)?
            .map(|inner| Observed {
                inner,
                progress: self.progress.clone(),
                body_len: self.body_len,
                header_end: 0,
            }))
    }
}

pub(crate) struct Observed {
    inner: Box<dyn Transport>,
    progress: Shared,
    body_len: usize,
    // Matched prefix of the HTTP/1 header terminator, including across writes.
    header_end: usize,
}
impl fmt::Debug for Observed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ObservedTransport")
    }
}
impl Transport for Observed {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }
    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), Error> {
        let start = (now(), SystemTime::now());
        let bytes = &self.inner.buffers().output()[..amount];
        let mut offset = 0;
        while self.header_end < 4 && offset < bytes.len() {
            let b = bytes[offset];
            if b == b"\r\n\r\n"[self.header_end] {
                self.header_end += 1;
            } else {
                self.header_end = usize::from(b == b'\r');
            }
            offset += 1;
        }
        // ureq sends a known-length slice; the remaining plaintext is application payload.
        let body = bytes[offset..].to_vec();
        if let Err(e) = self.inner.transmit_output(amount, timeout) {
            self.progress.lock().unwrap().uncertain_write |= !body.is_empty();
            return Err(e);
        }
        let mut p = self.progress.lock().unwrap();
        p.send.get_or_insert(start);
        if !body.is_empty() {
            let sent = p.sent.get_or_insert_with(Default::default);
            sent.append(&body);
            sent.complete = sent.bytes.len() == self.body_len;
        }
        Ok(())
    }
    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, Error> {
        let read = self.inner.await_input(timeout)?;
        if read {
            self.progress.lock().unwrap().first.get_or_insert_with(now);
        }
        Ok(read)
    }
    fn is_open(&mut self) -> bool {
        self.inner.is_open()
    }
    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}
