use crate::CommandEnvelope;
use crate::Confirmed;
use crate::DispatchError;
use std::convert::Infallible;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::watch;
use tokio::time::timeout;

/// Default window for [`RuntimeHandle::send_confirmed`] - the engine
/// must publish a matching event within this time.
pub const CONFIRM_TIMEOUT: Duration = Duration::from_secs(5);

/// Cloneable consumer-side handle to a running engine - everything an
/// interface needs without engine access.
///
/// `E` is the domain event type, `S` the published snapshot, `C` the
/// control command. Paired with [`crate::RuntimeHub`]; interface
/// servers hold clones and the engine loop holds the hub.
#[derive(Clone)]
pub struct RuntimeHandle<E, S, C> {
    /// Broadcast sender for subscribing to the domain event stream.
    events: broadcast::Sender<E>,
    /// Watch receiver for the latest snapshot (`snapshot()`,
    /// `watch_snapshot()`).
    snapshot: watch::Receiver<S>,
    /// Sending half of the control channel - interface commands reach
    /// the engine loop through it.
    commands: mpsc::Sender<C>,
}

impl<E, S, C> RuntimeHandle<E, S, C> {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::RuntimeHub::with_capacities`], which pairs the halves.
    pub(crate) fn new(events: broadcast::Sender<E>, snapshot: watch::Receiver<S>, commands: mpsc::Sender<C>) -> Self {
        Self { events, snapshot, commands }
    }

    /// Subscribes to the domain event stream.
    ///
    /// Each call returns an independent receiver; lagging receivers
    /// drop the oldest events.
    pub fn subscribe(&self) -> broadcast::Receiver<E> {
        self.events.subscribe()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> S
    where
        S: Clone,
    {
        self.snapshot.borrow().clone()
    }

    /// Watches the snapshot for change notifications.
    pub fn watch_snapshot(&self) -> watch::Receiver<S> {
        self.snapshot.clone()
    }

    /// Sends a control command to the runtime's engine loop; the
    /// error is boxed because `SendError<C>` carries the rejected
    /// command back (large for enum commands).
    pub async fn send_command(&self, command: C) -> Result<(), Box<SendError<C>>> {
        self.commands.send(command).await.map_err(Box::new)
    }

    /// Non-blocking variant of [`Self::send_command`]; the error is
    /// boxed because `TrySendError<C>` is large.
    pub fn try_send_command(&self, command: C) -> Result<(), Box<TrySendError<C>>> {
        self.commands.try_send(command).map_err(Box::new)
    }
}

impl<E: Clone, S: Clone, C> RuntimeHandle<E, S, C> {
    /// Sends `command` and waits for the first broadcast event accepted
    /// by `matches`, then for the snapshot flip that follows it -
    /// honest confirmation semantics for interface mutations instead
    /// of fire-and-forget.
    ///
    /// The subscription and watch clone are taken *before* the send,
    /// so the confirming event and the resulting snapshot update can
    /// not be missed. `Lagged` on the broadcast is skipped silently -
    /// the matcher only cares about the confirming event. Runs within
    /// [`CONFIRM_TIMEOUT`].
    pub async fn send_confirmed(&self, command: C, matches: impl Fn(&E) -> bool) -> Result<Confirmed<E, S>, DispatchError<Infallible>> {
        self.send_confirmed_within(command, matches, CONFIRM_TIMEOUT).await
    }

    /// [`Self::send_confirmed`] with an explicit confirm window.
    pub async fn send_confirmed_within(
        &self,
        command: C,
        matches: impl Fn(&E) -> bool,
        confirm_timeout: Duration,
    ) -> Result<Confirmed<E, S>, DispatchError<Infallible>> {
        let mut events = self.subscribe();
        let mut snapshots = self.watch_snapshot();
        self.send_command(command).await.map_err(|_| DispatchError::ChannelClosed)?;
        let event = await_confirming_event(&mut events, &matches, confirm_timeout).await?;
        let _ = timeout(confirm_timeout, snapshots.changed()).await;
        Ok(Confirmed {
            event,
            snapshot: snapshots.borrow_and_update().clone(),
        })
    }
}

impl<E: Clone, S: Clone, C, R> RuntimeHandle<E, S, CommandEnvelope<C, Result<(), R>>> {
    /// [`RuntimeHandle::send_confirmed`] for command channels carrying
    /// [`CommandEnvelope`]s: additionally awaits the command's ack, so
    /// an engine rejection surfaces as [`DispatchError::Rejected`]
    /// instead of a confirm timeout.
    pub async fn send_confirmed_acked(&self, command: C, matches: impl Fn(&E) -> bool) -> Result<Confirmed<E, S>, DispatchError<R>> {
        self.send_confirmed_acked_within(command, matches, CONFIRM_TIMEOUT).await
    }

    /// [`Self::send_confirmed_acked`] with an explicit confirm window.
    pub async fn send_confirmed_acked_within(
        &self,
        command: C,
        matches: impl Fn(&E) -> bool,
        confirm_timeout: Duration,
    ) -> Result<Confirmed<E, S>, DispatchError<R>> {
        let mut events = self.subscribe();
        let mut snapshots = self.watch_snapshot();
        let (envelope, ack) = CommandEnvelope::new(command);
        self.send_command(envelope).await.map_err(|_| DispatchError::ChannelClosed)?;
        match timeout(confirm_timeout, ack).await {
            Err(_) => return Err(DispatchError::Timeout(confirm_timeout)),
            Ok(Err(_)) => return Err(DispatchError::EventClosed),
            Ok(Ok(Err(rejection))) => return Err(DispatchError::Rejected(rejection)),
            Ok(Ok(Ok(()))) => {}
        }
        let event = await_confirming_event(&mut events, &matches, confirm_timeout).await?;
        let _ = timeout(confirm_timeout, snapshots.changed()).await;
        Ok(Confirmed {
            event,
            snapshot: snapshots.borrow_and_update().clone(),
        })
    }
}

/// Waits for the first broadcast event accepted by `matches`; `Lagged`
/// is skipped, `Closed` becomes [`DispatchError::EventClosed`].
async fn await_confirming_event<E: Clone, R>(
    events: &mut broadcast::Receiver<E>,
    matches: &impl Fn(&E) -> bool,
    confirm_timeout: Duration,
) -> Result<E, DispatchError<R>> {
    match timeout(confirm_timeout, async {
        loop {
            match events.recv().await {
                Ok(event) if matches(&event) => return Some(event),
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
    .await
    {
        Err(_) => Err(DispatchError::Timeout(confirm_timeout)),
        Ok(None) => Err(DispatchError::EventClosed),
        Ok(Some(event)) => Ok(event),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuntimeHub;

    #[tokio::test]
    async fn sends_command_and_reads_snapshot() {
        let (mut hub, handle) = RuntimeHub::<String, u32, String>::new(0);
        handle.send_command("cmd".to_string()).await.expect("send");
        assert_eq!(hub.try_recv_command().ok().as_deref(), Some("cmd"));
        hub.publish_snapshot(42);
        assert_eq!(handle.snapshot(), 42);
    }

    #[tokio::test]
    async fn send_confirmed_returns_event_and_post_mutation_snapshot() {
        let (mut hub, handle) = RuntimeHub::<&'static str, u32, &'static str>::new(0);
        let engine = tokio::spawn(async move {
            while hub.try_recv_command().is_err() {
                tokio::task::yield_now().await;
            }
            hub.publish_event("Applied");
            hub.publish_snapshot(7);
        });
        let confirmed = handle.send_confirmed("apply", |event| *event == "Applied").await.expect("confirmed");
        assert_eq!(confirmed.event, "Applied");
        assert_eq!(confirmed.snapshot, 7);
        engine.await.expect("engine task");
    }

    #[tokio::test]
    async fn send_confirmed_times_out_without_matching_event() {
        let (_hub, handle) = RuntimeHub::<&'static str, u32, &'static str>::new(0);
        let result = handle
            .send_confirmed_within("apply", |event| *event == "Other", Duration::from_millis(50))
            .await;
        assert!(matches!(result, Err(DispatchError::Timeout(_))));
    }
}
