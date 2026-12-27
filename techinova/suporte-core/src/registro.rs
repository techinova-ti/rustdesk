//! Log simples do que acontece antes de o app abrir (o log do RustDesk so existe dentro do app).
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const LIMITE: u64 = 128 * 1024;

/// "2026-12-27 23:41:01Z" a partir dos segundos desde 1970 (UTC).
pub fn data_hora(seg: u64) -> String {
    let (dias, resto) = ((seg / 86400) as i64, seg % 86400);
    // calendario civil a partir do numero de dias (algoritmo de Howard Hinnant)
    let z = dias + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!("{a:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z", resto / 3600, resto % 3600 / 60, resto % 60)
}

/// Acrescenta uma linha. Passou do limite: recomeca o arquivo. Falha de log nunca atrapalha o app.
pub fn anotar(arquivo: &Path, texto: &str) {
    if let Some(p) = arquivo.parent() {
        let _ = fs::create_dir_all(p);
    }
    let grande = fs::metadata(arquivo).map_or(false, |m| m.len() > LIMITE);
    let mut op = fs::OpenOptions::new();
    if grande {
        op.write(true).truncate(true);
    } else {
        op.append(true).create(true);
    }
    let seg = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut a) = op.open(arquivo) {
        let _ = writeln!(a, "{} {}", data_hora(seg), texto.replace(['\r', '\n'], " "));
    }
}
