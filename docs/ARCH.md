# Nexora no Arch Linux e derivados

A partir da **v7.0.4**, cada release publica pacotes nativos para:

| Formato | Arquivo | Como instalar |
| --- | --- | --- |
| **Arch Linux / derivados (nativo)** | `nexora-<versão>-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./nexora-<versão>-1-x86_64.pkg.tar.zst` |
| **AppImage (distros com FUSE 2)** | `Nexora_<versão>-x86_64.AppImage` | `chmod +x ./Nexora_<versão>-x86_64.AppImage && ./Nexora_<versão>-x86_64.AppImage` |
| Debian / Ubuntu / Mint | `Nexora_<versão>_amd64.deb` | `sudo apt install ./Nexora_<versão>_amd64.deb` |
| Fedora / RHEL / openSUSE | `Nexora-<versão>-1.x86_64.rpm` | `sudo dnf install ./Nexora-<versão>-1.x86_64.rpm` |

O `.pkg.tar.zst` é gerado pelo `makepkg` em container `archlinux:base-devel` a
partir do mesmo binário compilado para a release, com metadados e dependências
do pacman. Derivados (Manjaro, EndeavourOS, CachyOS, ArcoLinux, Garuda etc.)
usam o mesmo formato.

## Instalação rápida (Arch)

```bash
# 1. Baixe o .pkg.tar.zst e o SHA256SUMS-linux.txt da release mais recente:
#    https://github.com/seerjo0/nexora/releases/latest

# 2. Confira o checksum (opcional, mas recomendado):
sha256sum -c --ignore-missing SHA256SUMS-linux.txt

# 3. Instale (o pacman instala as dependências automaticamente):
sudo pacman -U ./nexora-7.0.8-1-x86_64.pkg.tar.zst
```

Dependências de runtime declaradas no pacote: `webkit2gtk-4.1`, `gtk3`,
`libayatana-appindicator` e `gst-plugins-good` (elemento `autoaudiosink`, exigido
pelo WebKitGTK para áudio/vídeo nos serviços). Não é necessário `.deb`, `debtap`
nem conversão manual.

## AppImage

O `.AppImage` é gerado a partir do mesmo `.deb` oficial (AppDir com `AppRun`,
`.desktop` e ícone) e não exige instalação nem `sudo`. Ainda precisa das bibliotecas
de runtime do sistema (`webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator`,
`gst-plugins-good`) e de FUSE 2 para execução direta; sem FUSE, use
`--appimage-extract` e rode `./squashfs-root/AppRun`.

## Compilar/empacotar com PKGBUILD (ou publicar no AUR)

Há um modelo em [`packaging/arch/PKGBUILD`](../packaging/arch/PKGBUILD) que baixa
o `.deb` oficial da release e gera o pacote nativo via `makepkg`:

```bash
cp packaging/arch/PKGBUILD /tmp/nexora-aur/
cd /tmp/nexora-aur
# Substitua 'SKIP' pelo SHA-256 do .deb em SHA256SUMS-linux.txt (exigido no AUR)
makepkg -si
```

## Colar imagem de fora para dentro da conversa

No Linux, o WebKitGTK mais antigo que 2.54.1 omite a imagem do `clipboardData`
no evento `paste`. O Nexora lê o PNG diretamente do clipboard GTK (com suporte a
`image/png`, arquivo de imagem copiado via `text/uri-list` e `<img src="data:">`
em HTML) e reenvia a imagem ao editor do serviço. Válido para WhatsApp, Telegram
e Discord; o Instagram não recebe nenhum script injetado.

Se ainda houver falha, os diagnósticos ficam em
`~/.config/com.nexora.app/logs/nexora.log` (linhas `linux_paste:` e
`clipboard_image:`). Informe distro, sessão (X11/Wayland), versão de
`webkit2gtk-4.1` e o trecho do log ao abrir um issue.
