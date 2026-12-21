//! Smoke test against the session bus: calls `org.freedesktop.DBus` methods
//! through the generic `DbusCall` and prints the JSON replies.
//!
//! Run with `cargo run -p smearor-commons-dbus --example call` on a machine with
//! a session bus.

use smearor_commons_dbus::DbusCall;

fn main() {
    zbus::block_on(async {
        let has_owner = DbusCall {
            destination: "org.freedesktop.DBus".to_string(),
            path: "/org/freedesktop/DBus".to_string(),
            interface: "org.freedesktop.DBus".to_string(),
            method: "NameHasOwner".to_string(),
            bus: Default::default(),
            args: vec![serde_json::json!("org.freedesktop.DBus").into()],
        };
        println!("NameHasOwner → {}", has_owner.invoke_json().await?);

        let machine_id = DbusCall {
            destination: "org.freedesktop.DBus".to_string(),
            path: "/org/freedesktop/DBus".to_string(),
            interface: "org.freedesktop.DBus.Peer".to_string(),
            method: "GetMachineId".to_string(),
            bus: Default::default(),
            args: Vec::new(),
        };
        println!("GetMachineId → {}", machine_id.invoke_json().await?);

        let list_names = DbusCall {
            destination: "org.freedesktop.DBus".to_string(),
            path: "/org/freedesktop/DBus".to_string(),
            interface: "org.freedesktop.DBus".to_string(),
            method: "ListNames".to_string(),
            bus: Default::default(),
            args: Vec::new(),
        };
        println!("ListNames → {}", list_names.invoke_json().await?);
        Ok::<(), smearor_commons_dbus::DbusError>(())
    })
    .expect("example should succeed");
}
