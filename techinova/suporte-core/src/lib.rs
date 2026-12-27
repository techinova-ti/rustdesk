//! TechInova - Suporte Remoto (r6 em diante): copia para C:\Suporte, atalho e atualizacao assinada.
pub mod atualizar;
pub mod ficha;
pub mod registro;
pub mod instalar;
pub mod versao;
#[cfg(windows)]
pub mod atalho;
pub use versao::Versao;

pub const PASTA_PADRAO: &str = r"C:\Suporte";
pub const NOME_ATALHO: &str = "TechInova - Suporte Remoto";

/// Versao gravada na compilacao (variavel VERSION do fluxo, ex.: 1.5.3-r6). Sem ela: 0.0.0-r0.
pub fn versao_compilada() -> Versao {
    option_env!("VERSION").and_then(Versao::ler).unwrap_or(Versao(0, 0, 0, 0))
}

/// Primeira execucao (chamada pelo pacote do exe): copia para C:\Suporte e cria os atalhos, uma vez cada.
/// Uma parte que falha nao impede as outras. Os erros vao para %APPDATA%\TechInova\suporte-remoto.log.
#[cfg(windows)]
pub fn primeira_execucao() -> Result<(), String> {
    use std::path::Path;
    let appdata = std::env::var_os("APPDATA").ok_or("sem APPDATA")?;
    let dados = Path::new(&appdata).join("TechInova");
    let propria = versao_compilada();
    if propria == Versao(0, 0, 0, 0) {
        return Err("versao desconhecida; nada feito".into());
    }
    let mut erros: Vec<String> = Vec::new();
    let pasta = Path::new(PASTA_PADRAO);
    let copia = std::env::current_exe().and_then(|origem| instalar::instalar_em_pasta(&origem, pasta, propria));
    if let Err(e) = copia {
        erros.push(format!("pasta: {e}"));
    }
    let alvo = pasta.join(instalar::NOME_EXE);
    if alvo.exists() {
        erros.extend(atalho::criar_atalhos(&alvo, &dados));
    }
    if erros.is_empty() {
        return Ok(());
    }
    let texto = erros.join("; ");
    registro::anotar(&dados.join("suporte-remoto.log"), &format!("{propria} primeira abertura: {texto}"));
    Err(texto)
}
