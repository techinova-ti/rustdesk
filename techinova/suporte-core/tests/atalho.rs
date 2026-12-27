#![cfg(windows)]
use std::{fs, path::{Path, PathBuf}};
use techinova_suporte::atalho::{criar_atalho_uma_vez, lugares, Lugar};

const NOME: &str = "TechInova - Suporte Remoto";

struct Cena { alvo: PathBuf, l: Lugar }
impl Cena {
    fn nova(nome: &str) -> Cena {
        let d = std::env::temp_dir().join(format!("tst-atalho-{}-{}", nome, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for p in ["usuario", "todos"] { fs::create_dir_all(d.join(p)).unwrap(); }
        let alvo = d.join("TechInova-Suporte-Remoto.exe");
        fs::write(&alvo, b"x").unwrap();
        let l = Lugar {
            pasta_usuario: d.join("usuario"),
            pasta_todos: d.join("todos"),
            marcador_usuario: d.join("m-usuario").join("atalho"),
            marcador_todos: d.join("m-todos").join("atalho"),
        };
        Cena { alvo, l }
    }
    fn criar(&self, todos: bool) -> bool { criar_atalho_uma_vez(&self.alvo, NOME, &self.l, todos).unwrap() }
    fn lnk(&self, pasta: &Path) -> PathBuf { pasta.join(format!("{NOME}.lnk")) }
    fn usuario(&self) -> PathBuf { self.lnk(&self.l.pasta_usuario) }
    fn todos(&self) -> PathBuf { self.lnk(&self.l.pasta_todos) }
}

#[test]
fn usuario_cria_uma_vez_e_respeita_apagado() {
    let c = Cena::nova("a");
    assert!(c.criar(false));
    assert!(c.usuario().exists() && !c.todos().exists());
    fs::remove_file(c.usuario()).unwrap(); // cliente apagou
    assert!(!c.criar(false));
    assert!(!c.usuario().exists()); // nao volta
}

#[test]
fn administrador_cria_para_todos_e_so_um() {
    let c = Cena::nova("b");
    assert!(c.criar(false)); // ja tinha o proprio
    assert!(c.criar(true));
    assert!(c.todos().exists() && !c.usuario().exists());
    assert!(!c.criar(false)); // abertura normal depois: nao recria o proprio
    assert!(!c.usuario().exists());
    fs::remove_file(c.todos()).unwrap();
    assert!(!c.criar(true)); // apagado de proposito: nao volta
    assert!(!c.todos().exists());
}

#[test]
fn outro_usuario_nao_duplica_o_de_todos() {
    let mut c = Cena::nova("c");
    assert!(c.criar(true));
    c.l.marcador_usuario = c.l.marcador_usuario.with_file_name("outro-usuario");
    assert!(!c.criar(false));
    assert!(!c.usuario().exists());
    assert!(c.l.marcador_usuario.exists());
}

#[test]
fn falha_ao_criar_nao_marca() {
    let c = Cena::nova("d");
    fs::remove_dir_all(&c.l.pasta_usuario).unwrap();
    assert!(criar_atalho_uma_vez(&c.alvo, NOME, &c.l, false).is_err());
    assert!(!c.l.marcador_usuario.exists()); // tenta de novo na proxima abertura
}

#[test]
fn lugares_reais_existem_e_mantem_o_marcador_da_r6() {
    // So confere as pastas do Windows (nao cria nada nelas).
    let l = lugares(Path::new(r"C:\x\TechInova")).unwrap();
    for i in &l {
        assert!(i.pasta_usuario.is_absolute() && i.pasta_todos.is_dir());
        assert_ne!(i.pasta_usuario, i.pasta_todos);
    }
    assert_eq!(l[0].marcador_usuario, Path::new(r"C:\x\TechInova\atalho-criado"));
    assert_ne!(l[0].marcador_usuario, l[1].marcador_usuario);
}
