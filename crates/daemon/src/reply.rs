use tokio::sync::oneshot;

/// Reply channel of a control-command variant - the sending half the
/// runtime resolves with the engine operation's result.
///
/// Commands whose variants carry per-variant typed replies use this
/// alias so fields read `Reply<ProcessId>` instead of nested
/// `oneshot::Sender<Result<..>>`. `E` is the domain's engine error -
/// commons supplies no default; domain crates alias their own:
///
/// ```ignore
/// pub type Reply<T, E = EngineError> = smearor_commons_daemon::Reply<T, E>;
/// ```
///
/// For channels with a *uniform* reply type use
/// [`CommandEnvelope`](crate::CommandEnvelope) instead.
pub type Reply<T, E> = oneshot::Sender<Result<T, E>>;

/// The receiving half of a command's [`Reply`] channel - what the
/// command constructors hand back to the caller.
pub type ReplyReceiver<T, E> = oneshot::Receiver<Result<T, E>>;
