# Runtime Hub

The channel trio every Smearor daemon-runtime speaks:

- `broadcast<E>` — domain events to all subscribers; lagging
  receivers drop the oldest events (`Lagged`), a full channel never
  blocks the engine
- `watch<S>` — the latest snapshot for query-style requests
- `mpsc<C>` — control commands back to the engine loop, drained once
  per iteration

![The RuntimeHub channel trio](img/runtime-hub.svg)

## `RuntimeHub` — the engine side

```rust
use smearor_commons_daemon::RuntimeHub;

let (mut hub, handle) = RuntimeHub::<DomainEvent, MySnapshot, MyCommand>::new(MySnapshot::default());

// in the engine loop:
while let Ok(command) = hub.try_recv_command() { /* apply to engine */ }
hub.publish_event(DomainEvent::SomethingHappened);
hub.publish_snapshot(engine.snapshot());
```

`RuntimeHub::new` uses `DEFAULT_EVENT_CHANNEL_CAPACITY` (256) and
`DEFAULT_COMMAND_CHANNEL_CAPACITY` (64); `with_capacities` overrides
both. `publish_event` returns the receiver count — `0` just means
nobody subscribes yet, never an error.

## `RuntimeHandle` — the consumer side

```rust
let mut events = handle.subscribe();          // broadcast::Receiver<DomainEvent>
let snap = handle.snapshot();                 // latest snapshot (S: Clone)
let mut watch = handle.watch_snapshot();      // watch::Receiver<S>
handle.send_command(MyCommand::DoIt).await?;  // async, Box<SendError<C>>
handle.try_send_command(MyCommand::DoIt)?;    // non-blocking, Box<TrySendError<C>>
```

Domain runtimes alias it rather than wrap it:

```rust
pub type EngineHandle = RuntimeHandle<DomainEvent, EngineSnapshot, ControlCommand>;
```

Domains with extra channels (e.g. an `item_end` notifier) wrap the
handle in a struct and delegate.

## `DaemonSnapshot<T>` — state plus revision

Domains that want a staleness counter on their snapshots — the
common case — publish `DaemonSnapshot<T>` instead of a bare `S`:

```rust
pub type EngineSnapshot = DaemonSnapshot<Vec<ProcessInfo>>; // state + revision
```

For `DaemonSnapshot` domains the hub offers the matching constructor -
`new_with_state` seeds the watch with the initial state at revision
`ZERO` (`with_state_capacities` for explicit capacities):

```rust
let (mut hub, handle) = RuntimeHub::<DomainEvent, EngineSnapshot, ControlCommand>::new_with_state(Vec::new());
```

`DaemonSnapshot<T>` is `{ state: T, revision: DaemonSnapshotRevision }`,
serde-capable and ungated (model crates can use it too).
`DaemonSnapshotRevision` is the `u64` newtype — `ZERO`, saturating
`next()`, `raw()`/`new(u64)`, `Display`, plus the usual feature-gated
interface bindings (`async-graphql` scalar, `schemars`, `zbus`/
`zvariant::Type`). The counter is hub-managed:
`RuntimeHub<E, DaemonSnapshot<T>, C>::publish_state(state)` reads the
current revision, bumps it and publishes — the runtime holds no
revision field at all:

```rust
fn publish_snapshot(&mut self) {
    // ... diff, emit transition events ...
    self.hub.publish_state(processes); // revision bumps itself
}
```

Domains without a counter (`WallpaperSnapshot`, detection frames)
keep `S = MySnapshot` and call `publish_snapshot` directly — both
shapes coexist on the same trio.

## `send_confirmed` — honest mutation semantics

Fire-and-forget is wrong for interface mutations: the caller wants to
know the command *landed*. `send_confirmed` sends the command and
waits for the first broadcast event accepted by `matches`, then for
the snapshot flip that follows it:

```rust
use smearor_commons_daemon::{Confirmed, DispatchError};

let confirmed: Confirmed<DomainEvent, EngineSnapshot> = handle
    .send_confirmed(ControlCommand::stop(id), |event| matches!(event, DomainEvent::Stopped(d) if d.id == id))
    .await?;
confirmed.snapshot; // guaranteed post-mutation state
```

The subscription and watch clone are taken *before* the send, so the
confirming event cannot be missed; `Lagged` is skipped (the matcher
only cares about its event). `*_within` variants take an explicit
window; the default is `CONFIRM_TIMEOUT` (5 s).

## `CommandEnvelope` — acknowledged commands

For domains whose commands share one reply type, the channel can
carry `CommandEnvelope<C, R>` — command plus `oneshot` ack the
runtime resolves after applying:

```rust
// channel: mpsc<CommandEnvelope<MyCommand, Result<(), EngineError>>>
let confirmed = handle
    .send_confirmed_acked(command, |event| matches!(event, DomainEvent::Applied))
    .await?; // DispatchError::Rejected on engine rejection
```

`send_confirmed_acked` awaits the ack *and* the confirming event, so
a rejection surfaces immediately instead of burning the timeout.
Commands needing different reply types per variant keep their own
oneshot fields instead of the envelope — spelled through `Reply<T, E>`/
`ReplyReceiver<T, E>`, the `oneshot::Sender/Receiver<Result<T, E>>`
aliases, usually behind a domain default:

Engines whose commands can apply *silently* (an unchanged toggle, a
no-op setter) would burn the confirm window on the missing event —
`send_acked` drops the event requirement: the ack alone is the
confirmation, the first matching broadcast event rides along as
`Option`:

```rust
let confirmed: Confirmed<Option<DomainEvent>, Snapshot> = handle
    .send_acked(command, |event| matches!(event, DomainEvent::Applied))
    .await?; // event: None when the command emitted nothing
```


```rust
pub type Reply<T, E = EngineError> = smearor_commons_daemon::Reply<T, E>;
// enum field: reply: Reply<ProcessId>
```

## `RuntimeLoop` — the loop skeleton

The steps every iteration takes are identical across daemons; only the
bodies differ. `RuntimeLoop` is the template-method trait: implement
the five required methods, get `drain_commands`, `pump` and `run` free.

```rust
impl RuntimeLoop for EngineRuntime {
    type Event = DomainEvent;
    type Snapshot = EngineSnapshot;
    type Command = ControlCommand;

    fn hub(&mut self) -> &mut RuntimeHub<Self::Event, Self::Snapshot, Self::Command> { &mut self.hub }
    fn is_shutdown(&self) -> bool { self.shutdown }
    fn handle_command(&mut self, command: ControlCommand) { /* match + engine calls + reply sends */ }
    fn drain_engine_events(&mut self) { /* engine events -> DomainEvent -> publish_event */ }
    fn publish_snapshot(&mut self) { /* rebuild + diff + publish_snapshot */ }
}
```

```text
pump() = drain_commands() -> drain_engine_events() -> publish_snapshot()
run(i) = loop { pump(); if is_shutdown() break; sleep(i) }
```

`run` is the sync polling loop — daemons spawn it on a dedicated
thread, embedded consumers interleave `pump` in their own event loop.
Runtimes with an async loop implement the same trait and override
`run`; `pump` still pins the step order.

## `DispatchError`

| Variant | Meaning |
|---|---|
| `ChannelClosed` | command channel closed — runtime not running |
| `Rejected(R)` | engine applied the command but rejected it (acked path only) |
| `EventClosed` | event broadcast ended before confirmation |
| `Timeout(Duration)` | no confirming event inside the window — likely silently rejected |

`R` defaults to `Infallible` — on plain command channels `Rejected`
is uninhabited.
