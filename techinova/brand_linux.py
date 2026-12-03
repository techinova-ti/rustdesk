#!/usr/bin/env python3
"""TechInova - Suporte Remoto: ajustes de marca so do Linux (AppImage). Roda DEPOIS do techinova/brand.py.

O brand.py ja troca nome, servidor, chave, cores, textos e os icones PNG (que o AppImage usa).
Aqui ficam so os arquivos que existem apenas no empacotamento Linux:
  - icone vetorial (res/scalable.svg), que o RustDesk oficial manda para o tema de icones;
  - nome e versao no AppImage (receita do appimage-builder) e no atalho .desktop.
No Linux so distribuimos o AppImage (roda sem instalar, como o .exe). O .deb NAO e distribuido:
com o nome "TechInova - Suporte Remoto" (com espacos) o servico systemd do .deb nao casaria com o nome do app.
"""
import base64, os, pathlib, sys

APP = "TechInova - Suporte Remoto"
ICONES = pathlib.Path("techinova/icons")
VERSAO = os.environ.get("VERSION", "")
if not VERSAO:
    sys.exit("ERRO: VERSION nao definida")


def troca(arquivo, antigo, novo):
    p = pathlib.Path(arquivo)
    s = p.read_text(encoding="utf-8")
    if antigo not in s:
        sys.exit(f"ERRO: trecho nao encontrado em {arquivo}: {antigo[:70]!r}")
    p.write_text(s.replace(antigo, novo, 1), encoding="utf-8")
    print(f"ok  {arquivo}: {antigo[:50]!r}")


# 1) icone vetorial: o mesmo PNG 256 embutido num SVG (igual ao flutter/assets/icon.svg do brand.py)
png = base64.b64encode((ICONES / "256.png").read_bytes()).decode()
pathlib.Path("res/scalable.svg").write_text(
    f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="256" height="256" viewBox="0 0 256 256">'
    f'<image width="256" height="256" xlink:href="data:image/png;base64,{png}"/></svg>\n', encoding="utf-8")
print("ok  icone res/scalable.svg")

# 2) atalho .desktop (vai dentro do pacote que gera o AppImage)
troca("res/rustdesk.desktop", "Name=RustDesk\n", f"Name={APP}\n")
troca("res/rustdesk.desktop", "GenericName=Remote Desktop\n", "GenericName=Suporte Remoto\n")
troca("res/rustdesk.desktop", "Comment=Remote Desktop\n", "Comment=Suporte remoto da TechInova\n")

# 3) AppImage: nome que aparece no menu/atalho e versao da TechInova
receita = "appimage/AppImageBuilder-x86_64.yml"
troca(receita, "    name: rustdesk\n", f"    name: {APP}\n")
troca(receita, "    version: 1.5.3\n", f"    version: {VERSAO}\n")

# 4) faixa do Wayland na tela inicial: em portugues em qualquer idioma do sistema, em linguagem de cliente,
#    sem o botao "Help" que levava a documentacao em ingles do RustDesk.
#    "Aviso" nao existe nas tabelas de traducao, entao aparece como esta; o texto mora no en.rs,
#    que e o reserva de todos os idiomas.
FAIXA = ("Este computador usa Wayland. O acesso remoto funciona com alguém na frente do computador "
         "para aceitar a conexão e o compartilhamento da tela.")
troca("src/lang/en.rs",
      '        ("wayland_experiment_tip", ',
      f'        ("techinova_wayland_tip", "{FAIXA}"),\n        ("wayland_experiment_tip", ')
troca("flutter/lib/desktop/pages/desktop_home_page.dart",
      '''        LinuxCards.add(buildInstallCard(
            "Warning", "wayland_experiment_tip", "", () async {},
            marginTop: LinuxCards.isEmpty ? 20.0 : 5.0,
            help: 'Help',
            link: 'https://rustdesk.com/docs/en/client/linux/#x11-required'));
''',
      '''        LinuxCards.add(buildInstallCard(
            "Aviso", "techinova_wayland_tip", "", () async {},
            marginTop: LinuxCards.isEmpty ? 20.0 : 5.0));
''')
