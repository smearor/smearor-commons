use tokio::sync::oneshot;

/// A command plus its one-shot acknowledgement - the unit the command
/// channel carries when the runtime should resolve a reply directly
/// (acceptance, rejection or a result payload).
///
/// Domains whose commands need *different* reply types per variant
/// keep the oneshots inside their command enum instead; the envelope
/// covers the common case of a uniform reply type `R` (typically
/// `Result<T, EngineError>`).
pub struct CommandEnvelope<C, R> {
    /// The command to apply.
    pub command: C,
    /// Resolves once the runtime has applied (or rejected) the command.
    pub ack: oneshot::Sender<R>,
}

impl<C, R> CommandEnvelope<C, R> {
    /// Wraps `command` and returns the receiving half of the ack.
    pub fn new(command: C) -> (Self, oneshot::Receiver<R>) {
        let (ack, receiver) = oneshot::channel();
        (Self { command, ack }, receiver)
    }
}
