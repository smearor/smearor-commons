use smearor_commons_dbus::DbusCall;

fn main() {
    zbus::block_on(async {
        let version = DbusCall {
            destination: "io.smearor.HyprlandCtl".to_string(),
            path: "/io/smearor/HyprlandCtl".to_string(),
            interface: "io.smearor.HyprlandCtl1".to_string(),
            method: "Version".to_string(),
            bus: Default::default(),
            args: Vec::new(),
        };
        println!("Version → {}", version.invoke_json().await?);

        let processes = DbusCall {
            destination: "io.smearor.ProcessManager".to_string(),
            path: "/io/smearor/ProcessManager".to_string(),
            interface: "io.smearor.ProcessManager1".to_string(),
            method: "ListProcesses".to_string(),
            bus: Default::default(),
            args: Vec::new(),
        };
        match processes.invoke_json().await {
            Ok(v) => println!("ListProcesses → {v:.200}"),
            Err(e) => println!("ListProcesses error → {e}"),
        }
        Ok::<(), smearor_commons_dbus::DbusError>(())
    })
    .expect("probe should succeed");
}
