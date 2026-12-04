#[cfg(windows)]
mod imp {
    use crate::{renovar, rutas};
    use serde_json::json;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const NOMBRE: &str = "LUSE\\Auto-inicio";

    fn schtasks(args: &[&str]) -> bool {
        Command::new("schtasks")
            .args(args)
            .creation_flags(0x0800_0000)
            .output()
            .is_ok_and(|s| s.status.success())
    }

    fn escapar(texto: &str) -> String {
        texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    pub fn armar(proximo: Option<f64>) {
        let registro = rutas::cache().join("tarea.json");
        let previo = rutas::leer(&registro).and_then(|v| v["proximo"].as_f64());
        if previo == proximo {
            return;
        }
        let Some(inicio) = proximo.and_then(renovar::fecha) else {
            schtasks(&["/Delete", "/TN", NOMBRE, "/F"]);
            let _ = rutas::guardar(&registro, &json!({"proximo": null}));
            return;
        };
        let Ok(exe) = std::env::current_exe() else { return };
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>LUSE auto-inicio</Description></RegistrationInfo>
  <Triggers><TimeTrigger><StartBoundary>{}</StartBoundary><Enabled>true</Enabled></TimeTrigger></Triggers>
  <Principals><Principal id="Author"><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <WakeToRun>true</WakeToRun>
    <ExecutionTimeLimit>PT10M</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>{}</Command><Arguments>--renovar</Arguments></Exec></Actions>
</Task>
"#,
            inicio.format("%Y-%m-%dT%H:%M:%S"),
            escapar(&exe.to_string_lossy())
        );
        let archivo = rutas::cache().join("tarea.xml");
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
        let ruta = archivo.to_string_lossy().into_owned();
        if std::fs::write(&archivo, bytes).is_ok() && schtasks(&["/Create", "/TN", NOMBRE, "/XML", ruta.as_str(), "/F"])
        {
            let _ = rutas::guardar(&registro, &json!({"proximo": proximo}));
        }
        let _ = std::fs::remove_file(archivo);
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn armar(_proximo: Option<f64>) {}
}

pub use imp::armar;
