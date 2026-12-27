use std::{
    fs,
    path::{Path, PathBuf},
};
use windows::core::{Interface, HSTRING};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::core::GUID;
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_ProgramData, FOLDERID_Programs, FOLDERID_PublicDesktop,
    IShellLinkW, IsUserAnAdmin, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
};

/// Pasta conhecida do Windows (segue o redirecionamento, por exemplo da area de trabalho para o OneDrive).
fn pasta_conhecida(id: &GUID) -> Result<PathBuf, String> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).map_err(|e| e.to_string())?;
        let s = p.to_string().map_err(|e| e.to_string());
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(PathBuf::from(s?))
    }
}

/// Um lugar de atalho (area de trabalho ou menu Iniciar), com a pasta do usuario e a de todos.
/// O marcador lembra que o atalho ja foi criado: se o cliente apagar, ele nao volta.
pub struct Lugar {
    pub pasta_usuario: PathBuf,
    pub pasta_todos: PathBuf,
    pub marcador_usuario: PathBuf,
    pub marcador_todos: PathBuf,
}

/// `dados` = %APPDATA%\TechInova. "atalho-criado" e o marcador da r6 para a area de trabalho.
pub fn lugares(dados: &Path) -> Result<[Lugar; 2], String> {
    let todos = pasta_conhecida(&FOLDERID_ProgramData)?.join("TechInova");
    Ok([
        Lugar {
            pasta_usuario: pasta_conhecida(&FOLDERID_Desktop)?,
            pasta_todos: pasta_conhecida(&FOLDERID_PublicDesktop)?,
            marcador_usuario: dados.join("atalho-criado"),
            marcador_todos: todos.join("atalho-criado"),
        },
        Lugar {
            pasta_usuario: pasta_conhecida(&FOLDERID_Programs)?,
            pasta_todos: pasta_conhecida(&FOLDERID_CommonPrograms)?,
            marcador_usuario: dados.join("atalho-menu-iniciar"),
            marcador_todos: todos.join("atalho-menu-iniciar"),
        },
    ])
}

/// Cria os dois atalhos. Aberto como administrador: valem para todos os usuarios. Devolve os erros.
pub fn criar_atalhos(alvo: &Path, dados: &Path) -> Vec<String> {
    let todos = unsafe { IsUserAnAdmin().as_bool() };
    match lugares(dados) {
        Ok(l) => l
            .iter()
            .filter_map(|l| criar_atalho_uma_vez(alvo, crate::NOME_ATALHO, l, todos).err())
            .collect(),
        Err(e) => vec![format!("pastas dos atalhos: {e}")],
    }
}

/// Devolve true se criou o atalho agora.
pub fn criar_atalho_uma_vez(alvo: &Path, nome: &str, l: &Lugar, todos: bool) -> Result<bool, String> {
    let do_usuario = l.pasta_usuario.join(format!("{nome}.lnk"));
    let de_todos = l.pasta_todos.join(format!("{nome}.lnk"));
    if todos {
        if l.marcador_todos.exists() {
            return Ok(false);
        }
        let criou = !de_todos.exists();
        if criou {
            gravar_atalho(alvo, nome, &de_todos)?;
        }
        // o de todos aparece junto com o do usuario: sem isso, ficariam dois iguais para quem instalou
        if do_usuario != de_todos && do_usuario.exists() {
            let _ = fs::remove_file(&do_usuario);
        }
        marcar(&l.marcador_todos)?;
        marcar(&l.marcador_usuario)?;
        return Ok(criou);
    }
    if l.marcador_usuario.exists() {
        return Ok(false);
    }
    let criou = !de_todos.exists() && !do_usuario.exists();
    if criou {
        gravar_atalho(alvo, nome, &do_usuario)?;
    }
    marcar(&l.marcador_usuario)?;
    Ok(criou)
}

fn marcar(marcador: &Path) -> Result<(), String> {
    if let Some(p) = marcador.parent() {
        fs::create_dir_all(p).map_err(|e| format!("marcador: {e}"))?;
    }
    fs::write(marcador, b"").map_err(|e| format!("marcador: {e}"))
}

fn gravar_atalho(alvo: &Path, nome: &str, lnk: &Path) -> Result<(), String> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(alvo.as_os_str()))?;
            if let Some(dir) = alvo.parent() {
                link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
            }
            link.SetIconLocation(&HSTRING::from(alvo.as_os_str()), 0)?;
            link.SetDescription(&HSTRING::from(nome))?;
            let pf: IPersistFile = link.cast()?;
            pf.Save(&HSTRING::from(lnk.as_os_str()), true)?;
            Ok(())
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        r.map_err(|e| format!("atalho {}: {e}", lnk.display()))
    }
}
