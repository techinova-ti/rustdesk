use std::fs;
use techinova_suporte::registro::{anotar, data_hora};

#[test]
fn data_certa() {
    assert_eq!(data_hora(0), "1970-01-01 00:00:00Z");
    assert_eq!(data_hora(951_782_400), "2000-02-29 00:00:00Z");
    assert_eq!(data_hora(1_798_415_999), "2026-12-27 23:59:59Z");
}

#[test]
fn acrescenta_cria_a_pasta_e_limita_o_tamanho() {
    let d = std::env::temp_dir().join(format!("tst-registro-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    let a = d.join("sub").join("x.log");
    anotar(&a, "um\r\ndois");
    anotar(&a, "tres");
    let s = fs::read_to_string(&a).unwrap();
    assert_eq!(s.lines().count(), 2);
    assert!(s.contains("um  dois") && s.ends_with("tres\n"));
    fs::write(&a, vec![b'x'; 200 * 1024]).unwrap();
    anotar(&a, "recomecou");
    assert!(fs::metadata(&a).unwrap().len() < 100);
}
