use std::{cell::RefCell, collections::HashMap, fs};
use techinova_suporte::{atualizar::*, instalar::*, Versao};

const JSON: &[u8] = include_bytes!("fixtures/versao.json");
const SIG: &[u8] = include_bytes!("fixtures/versao.json.sig");
const PUB: &str = include_str!("fixtures/chave-teste.pub");
const JSON_TESTE: &[u8] = include_bytes!("fixtures/versao-teste.json");
const SIG_TESTE: &[u8] = include_bytes!("fixtures/versao-teste.json.sig");
const FICHA_TESTE: &str = "https://github.com/techinova-ti/rustdesk/releases/download/canal-teste/versao.json";
const FICHA: &str = "https://exemplo.invalid/versao.json";
const EXE_URL: &str =
    "https://github.com/techinova-ti/rustdesk/releases/download/canal-teste/TechInova-Suporte-Remoto.exe";

fn pasta(nome: &str, com_exe: bool) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("tsa-{}-{}", nome, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    if com_exe {
        fs::write(d.join(NOME_EXE), b"R6").unwrap();
        gravar_versao(&d, Versao(1, 5, 3, 6)).unwrap();
    }
    d
}

struct Falso {
    m: HashMap<String, Vec<u8>>,
    pedidos: RefCell<Vec<String>>,
}
impl Falso {
    fn novo(exe: &[u8]) -> Falso {
        let mut m = HashMap::new();
        m.insert(FICHA.to_string(), JSON.to_vec());
        m.insert(format!("{FICHA}.sig"), SIG.to_vec());
        m.insert(EXE_URL.to_string(), exe.to_vec());
        Falso { m, pedidos: RefCell::new(vec![]) }
    }
    fn baixar(&self, url: &str, limite: u64) -> Result<Vec<u8>, String> {
        self.pedidos.borrow_mut().push(url.to_string());
        let v = self.m.get(url).cloned().ok_or("404")?;
        if v.len() as u64 > limite {
            return Err("grande".into());
        }
        Ok(v)
    }
    fn pediu_exe(&self) -> bool {
        self.pedidos.borrow().iter().any(|u| u == EXE_URL)
    }
}
fn sem_novo(p: &std::path::Path) -> bool {
    fs::read_dir(p).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().contains(".novo-"))
}

#[test]
fn atualiza_quando_ha_nova() {
    let p = pasta("a", true);
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::Atualizado(Versao(1, 5, 3, 7)));
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"EXE NOVO DE TESTE");
    assert_eq!(versao_na_pasta(&p), Some(Versao(1, 5, 3, 7)));
    assert!(sem_novo(&p));
}

#[test]
fn sem_pasta_nao_baixa_nada() {
    let p = pasta("b", false);
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::SemPasta);
    assert!(f.pedidos.borrow().is_empty());
}

#[test]
fn mesma_versao_nao_baixa_exe() {
    let p = pasta("c", true);
    gravar_versao(&p, Versao(1, 5, 3, 7)).unwrap();
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::JaAtual(Versao(1, 5, 3, 7)));
    assert!(!f.pediu_exe());
}

#[test]
fn propria_mais_nova_que_a_pasta_conta() {
    let p = pasta("d", true);
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 8), &p).unwrap();
    assert_eq!(r, Atualizacao::JaAtual(Versao(1, 5, 3, 8)));
    assert!(!f.pediu_exe());
}

#[test]
fn exe_adulterado_nao_troca() {
    let p = pasta("e", true);
    let f = Falso::novo(b"EXE NOVO DE TESTX"); // mesmo tamanho, hash diferente
    assert!(atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).is_err());
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"R6");
    assert_eq!(versao_na_pasta(&p), Some(Versao(1, 5, 3, 6)));
    assert!(sem_novo(&p));
}

#[test]
fn exe_truncado_nao_troca() {
    let p = pasta("f", true);
    let f = Falso::novo(b"EXE NOVO");
    assert!(atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).is_err());
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"R6");
    assert!(sem_novo(&p));
}

#[test]
fn assinatura_errada_nao_baixa_exe() {
    let p = pasta("g", true);
    let mut f = Falso::novo(b"EXE NOVO DE TESTE");
    f.m.insert(format!("{FICHA}.sig"), b"AAAA".to_vec());
    assert!(atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).is_err());
    assert!(!f.pediu_exe());
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"R6");
}

#[test]
fn sem_internet_e_erro_sem_mexer() {
    let p = pasta("h", true);
    assert!(atualizar(&|_, _| Err("sem rede".into()), FICHA, PUB, Versao(1, 5, 3, 6), &p).is_err());
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"R6");
}

#[test]
fn ficha_de_teste_no_endereco_de_producao_recusa() {
    let p = pasta("i", true);
    let mut f = Falso::novo(b"EXE NOVO DE TESTE");
    f.m.insert(FICHA.to_string(), JSON_TESTE.to_vec());
    f.m.insert(format!("{FICHA}.sig"), SIG_TESTE.to_vec());
    assert!(atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).is_err());
    assert!(!f.pediu_exe());
}

#[test]
fn canal_de_teste_aceita_ficha_de_teste() {
    let p = pasta("j", true);
    let mut f = Falso::novo(b"EXE NOVO DE TESTE");
    f.m.insert(FICHA_TESTE.to_string(), JSON_TESTE.to_vec());
    f.m.insert(format!("{FICHA_TESTE}.sig"), SIG_TESTE.to_vec());
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA_TESTE, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::Atualizado(Versao(1, 5, 3, 7)));
}

#[test]
fn troca_interrompida_e_recuperada_antes_de_atualizar() {
    // queda de energia entre os dois renames: so sobrou o .antigo
    let p = pasta("k", true);
    fs::rename(p.join(NOME_EXE), p.join("TechInova-Suporte-Remoto.antigo-123")).unwrap();
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::Atualizado(Versao(1, 5, 3, 7)));
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"EXE NOVO DE TESTE");
}

#[test]
fn so_enderecos_do_github() {
    let ok = |h| endereco_permitido("https", Some(h), None);
    assert!(ok("github.com") && ok("release-assets.githubusercontent.com") && ok("objects.githubusercontent.com"));
    for h in ["github.com.exemplo.invalid", "exemplo-github.com", "raw.githubusercontent.com", "GITHUB.com.", ""] {
        assert!(!ok(h), "{h}");
    }
    assert!(!endereco_permitido("http", Some("github.com"), None));
    assert!(!endereco_permitido("https", Some("github.com"), Some(8443)));
    assert!(!endereco_permitido("https", None, None));
}

#[test]
fn falha_tenta_de_novo_em_uma_hora() {
    assert_eq!(espera(&Err("sem rede".into())).as_secs(), 3600);
    assert_eq!(espera(&Ok(Atualizacao::SemPasta)).as_secs(), 24 * 3600);
}

#[test]
fn outra_abertura_atualizou_durante_o_download() {
    let p = pasta("l", true);
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let baixar = |u: &str, l: u64| {
        if u == EXE_URL {
            fs::write(p.join(NOME_EXE), b"DA OUTRA").unwrap();
            gravar_versao(&p, Versao(1, 5, 3, 7)).unwrap();
        }
        f.baixar(u, l)
    };
    let r = atualizar(&baixar, FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::JaAtual(Versao(1, 5, 3, 7)));
    assert_eq!(fs::read(p.join(NOME_EXE)).unwrap(), b"DA OUTRA");
}

#[cfg(windows)]
#[test]
fn sem_permissao_nao_baixa_o_exe() {
    // trava so de leitura = o mesmo erro (acesso negado) de um usuario comum na pasta protegida
    let p = pasta("m", true);
    fs::write(p.join(ARQ_TRAVA), b"").unwrap();
    let mut perm = fs::metadata(p.join(ARQ_TRAVA)).unwrap().permissions();
    perm.set_readonly(true);
    fs::set_permissions(p.join(ARQ_TRAVA), perm).unwrap();
    let f = Falso::novo(b"EXE NOVO DE TESTE");
    let r = atualizar(&|u, l| f.baixar(u, l), FICHA, PUB, Versao(1, 5, 3, 6), &p).unwrap();
    assert_eq!(r, Atualizacao::SemPermissao(Versao(1, 5, 3, 7)));
    assert!(!f.pediu_exe());
}
