# smearor-commons-daemon

Shared building blocks for Smearor daemons — the parts of the
daemon+interfaces recipe that are identical in every process
(`process-managerd`, `wallpaperd`, `memod`, `ideasd`, `tangible-objectsd`):
the generic **engine hub** between engine and interfaces, the
**ephemeral auth token**, **systemd `sd_notify`**, **tracing** init and
the **shutdown-signal** wait. `std` core — everything I/O-bound lives
behind feature gates.

## What's inside

- [Runtime Hub](./daemon/runtime-hub.md) — `RuntimeHub`/`RuntimeHandle<E, S, C>`:
  broadcast domain events, watch snapshots, mpsc control commands,
  plus `CommandEnvelope` replies and `send_confirmed` semantics
- [Auth Token](./daemon/auth-token.md) — `AuthToken`: 256-bit
  ephemeral bearer token in the app's XDG runtime dir, redacted
  `Debug`/`Display`, mode `0600`
- [Lifecycle](./daemon/lifecycle.md) — `init_tracing` (env filter:
  flag → `RUST_LOG` → `info`), `wait_for_shutdown_signal`
  (`SIGTERM`/`SIGINT`) and `sd_notify` (`Type=notify`, `WatchdogSec=`)

```mermaid
flowchart LR
    subgraph daemon["your daemon"]
        engine["Engine\n(domain logic)"]
        hub["RuntimeHub\npublish_event\npublish_snapshot\ntry_recv_command"]
        engine --> hub
    end
    hub -- "broadcast E" --> ifaces
    hub -- "watch S" --> ifaces
    ifaces -- "mpsc C" --> hub
    subgraph ifaces["interfaces (RuntimeHandle clones)"]
        graphql["GraphQL"]
        dbus["D-Bus"]
        mcp["MCP"]
        ui["embedded widget"]
    end
```

## Feature gates

| Feature | Unlocks | Pulls |
|---|---|---|
| `tokio` | `RuntimeHub`, `RuntimeHandle`, `RuntimeLoop`, `CommandEnvelope`, `Reply`/`ReplyReceiver`, `Confirmed`, `DispatchError`, `wait_for_shutdown_signal` | `tokio` (sync, rt, time, macros, signal) |
| `tracing-subscriber` | `init_tracing` | `tracing-subscriber` (env-filter) |

## The pieces at a glance

| Type | Role |
|---|---|
| `RuntimeHub<E, S, C>` | engine-side channel ends — `publish_event`, `publish_snapshot`, `try_recv_command` |
| `DaemonSnapshot<T>` / `DaemonSnapshotRevision` | state plus monotonic publication counter — `publish_state` bumps the revision, ungated |
| `RuntimeLoop` | the loop skeleton — domains implement `handle_command`/`drain_engine_events`/`publish_snapshot`/`hub`/`is_shutdown`, get `drain_commands`/`pump`/`run` free |
| `RuntimeHandle<E, S, C>` | cloneable consumer side — `subscribe`, `snapshot`, `watch_snapshot`, `send_command`, `send_confirmed` |
| `CommandEnvelope<C, R>` | command + oneshot ack for uniform reply types |
| `Reply<T, E>` / `ReplyReceiver<T, E>` | typed per-variant reply channels for command enums |
| `Confirmed<E, S>` / `DispatchError<R>` | confirmation result (matching event + post-mutation snapshot) and its failures |
| `AuthToken` | ephemeral 256-bit bearer token — `generate`, `write` (mode `0600`), `read`, `path(&AppDirs)` |
| `DaemonError` | the crate's `thiserror` enum — token I/O and tracing-init failures |
| `sd_notify` | `ready`/`stopping`/`watchdog`/`status` + `watchdog_interval` — `Type=notify`/`WatchdogSec=` support, pure `std`, ungated |

The hub encodes the Smearor daemon architecture once: domain runtimes
instantiate `RuntimeHub<E, S, C>` with their `DomainEvent`/`Snapshot`/
`Command` types and alias the handle (`pub type EngineHandle = RuntimeHandle<…>`),
so every interface — GraphQL, D-Bus, MCP, an embedded widget — sees
identical state and identical events through one channel trio.
