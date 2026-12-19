use std::io;
use std::path::Path;

pub fn servicio(dir: &Path, con_variable: bool) -> String {
    use sha2::{Digest, Sha256};
    let mut nombre = String::from("Claude Code-credentials");
    if con_variable {
        let hash = Sha256::digest(dir.to_string_lossy().as_bytes());
        nombre.push('-');
        nombre.extend(hash.iter().take(4).map(|b| format!("{b:02x}")));
    }
    nombre
}

fn poner(servicio: &str, datos: Option<&[u8]>, cuenta: Option<String>) -> io::Result<()> {
    match datos {
        Some(datos) => imp::escribir(servicio, datos, cuenta),
        None => imp::borrar(servicio),
    }
}

pub fn intercambiar(a: &str, b: &str) -> io::Result<()> {
    let va = imp::leer(a)?;
    let vb = imp::leer(b)?;
    if va.is_none() && vb.is_none() {
        return Ok(());
    }
    let (ca, cb) = (imp::cuenta(a), imp::cuenta(b));
    let restaurar_a = || {
        let _ = poner(a, va.as_deref(), ca.clone());
    };
    poner(a, vb.as_deref(), cb).inspect_err(|_| restaurar_a())?;
    poner(b, va.as_deref(), ca.clone()).inspect_err(|_| restaurar_a())
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn fecha(texto: &str) -> Option<f64> {
    let digitos = texto.get(..14)?;
    chrono::NaiveDateTime::parse_from_str(digitos, "%Y%m%d%H%M%S").ok().map(|t| t.and_utc().timestamp() as f64)
}

pub use imp::{borrar, leer, modificado};

#[cfg(target_os = "macos")]
mod imp {
    use std::io::{self, Write};
    use std::process::{Command, Stdio};

    const SECURITY: &str = "/usr/bin/security";
    const NO_ENCONTRADO: i32 = 44;
    const LINEA_MAXIMA: usize = 4000;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn de_hex(texto: &str) -> Option<Vec<u8>> {
        if !texto.len().is_multiple_of(2) || !texto.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        (0..texto.len()).step_by(2).map(|i| u8::from_str_radix(&texto[i..i + 2], 16).ok()).collect()
    }

    fn security(args: &[&str]) -> io::Result<Option<String>> {
        let salida = Command::new(SECURITY).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output()?;
        match salida.status.code() {
            Some(0) => Ok(Some(String::from_utf8_lossy(&salida.stdout).into_owned())),
            Some(NO_ENCONTRADO) => Ok(None),
            _ => Err(io::Error::other("el Llavero no respondió")),
        }
    }

    pub fn leer(servicio: &str) -> io::Result<Option<Vec<u8>>> {
        let Some(texto) = security(&["find-generic-password", "-s", servicio, "-w"])? else { return Ok(None) };
        let texto = texto.strip_suffix('\n').unwrap_or(&texto);
        if texto.is_empty() {
            return Ok(None);
        }
        Ok(Some(if texto.starts_with('{') { texto.as_bytes().to_vec() } else { de_hex(texto).unwrap_or_else(|| texto.as_bytes().to_vec()) }))
    }

    fn atributos(servicio: &str) -> Option<String> {
        security(&["find-generic-password", "-s", servicio]).ok().flatten()
    }

    pub fn cuenta(servicio: &str) -> Option<String> {
        atributos(servicio)?
            .lines()
            .find_map(|l| l.trim().strip_prefix("\"acct\"<blob>=\"").and_then(|r| r.strip_suffix('"')).map(str::to_string))
    }

    pub fn modificado(servicio: &str) -> Option<f64> {
        let linea = atributos(servicio)?.lines().find(|l| l.trim().starts_with("\"mdat\"<timedate>="))?.to_string();
        super::fecha(linea.split('"').nth(3)?)
    }

    pub fn escribir(servicio: &str, datos: &[u8], preferida: Option<String>) -> io::Result<()> {
        let cuenta = cuenta(servicio)
            .or(preferida)
            .or_else(|| std::env::var("USER").ok().filter(|u| !u.is_empty()))
            .unwrap_or_else(|| "claude-code-user".into())
            .replace('"', "");
        let datos_hex = hex(datos);
        let orden = format!("add-generic-password -U -a \"{cuenta}\" -s \"{servicio}\" -X \"{datos_hex}\"\n");
        if orden.len() <= LINEA_MAXIMA {
            let mut hijo = Command::new(SECURITY).arg("-i").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
            hijo.stdin.take().ok_or_else(|| io::Error::other("security sin entrada"))?.write_all(orden.as_bytes())?;
            hijo.wait()?;
        } else {
            Command::new(SECURITY)
                .args(["add-generic-password", "-U", "-a", &cuenta, "-s", servicio, "-X", &datos_hex])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()?;
        }
        if leer(servicio)?.as_deref() == Some(datos) {
            Ok(())
        } else {
            Err(io::Error::other("el Llavero no guardó la sesión"))
        }
    }

    pub fn borrar(servicio: &str) -> io::Result<()> {
        let _ = security(&["delete-generic-password", "-s", servicio]);
        if leer(servicio)?.is_none() {
            Ok(())
        } else {
            Err(io::Error::other("el Llavero no borró la sesión"))
        }
    }

    #[cfg(test)]
    mod pruebas {
        #[test]
        fn decodifica_hex() {
            assert_eq!(super::de_hex("7b7d").as_deref(), Some(&b"{}"[..]));
            assert_eq!(super::de_hex("7b7"), None);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use std::io;

    pub fn leer(_servicio: &str) -> io::Result<Option<Vec<u8>>> {
        Ok(None)
    }

    pub fn cuenta(_servicio: &str) -> Option<String> {
        None
    }

    pub fn modificado(_servicio: &str) -> Option<f64> {
        None
    }

    pub fn escribir(_servicio: &str, _datos: &[u8], _preferida: Option<String>) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn borrar(_servicio: &str) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombra_el_servicio_como_claude_code() {
        assert_eq!(servicio(Path::new("/Users/ana/.claude"), false), "Claude Code-credentials");
        assert_eq!(servicio(Path::new("/Users/ana/.claude-2"), true), "Claude Code-credentials-c9e12cde");
    }

    #[test]
    fn lee_la_fecha_del_llavero() {
        assert_eq!(fecha("20261219183045Z\\000"), Some(1_797_705_045.0));
        assert_eq!(fecha("x"), None);
    }
}
