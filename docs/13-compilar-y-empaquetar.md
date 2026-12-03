# 13. Compilar y empaquetar

Los comandos para compilar apifast y armar sus paquetes a mano: `.rpm`, `.deb` y AppImage en Linux, y la aplicación en Windows y macOS. Todo queda en `target/packages`. Los paquetes de una versión los arma también el CI y los publica en su release de GitHub (ver [Versiones y actualizaciones](#versiones-y-actualizaciones)).

Todos los comandos se ejecutan desde la raíz del repositorio. Los de Linux están probados en Fedora 45 y en un contenedor de Ubuntu 22.04. Los de compilar en Windows se han ejecutado en Windows 11; su instalador está sin probar. Los de macOS no se han ejecutado en un Mac. El CI compila y prueba el código en los dos, y el workflow `.github/workflows/packages.yml` arma sus paquetes.

## Qué se compila

| Binario | Qué es |
|---|---|
| `apifast-gui` | La interfaz de escritorio |
| `apifast` | La línea de comandos (`apifast send`, `apifast run`, `apifast git`…) |

Las features de Cargo `grpc` y `git` vienen activas por defecto. Para dejar alguna fuera:

```sh
cargo build --release --locked -p apifast-cli -p apifast-gui --no-default-features --features grpc   # sin git
cargo build --release --locked -p apifast-cli -p apifast-gui --no-default-features                   # sin gRPC ni git
```

## Requisitos comunes

- **Rust con rustup.** La versión está fijada en `rust-toolchain.toml` (1.99.1). Se instala sola con:

  ```sh
  rustup toolchain install
  ```

- **Un compilador de C.** QuickJS, el motor de los scripts, se compila desde C.
- **`git`**, solo para las pruebas: crean repositorios con él. La aplicación no lo necesita.

## Linux

### Dependencias del sistema

Fedora:

```sh
sudo dnf install gcc binutils curl desktop-file-utils appstream
```

Ubuntu o Debian:

```sh
sudo apt install build-essential pkg-config binutils curl desktop-file-utils appstream
```

`desktop-file-utils` y `appstream` sirven para validar la entrada de menú y el metainfo. `curl` lo usa la herramienta del AppImage, y `objdump` (de `binutils`) la comprobación de glibc.

### Compilar

```sh
cargo build --release --locked -p apifast-cli -p apifast-gui
target/release/apifast --version
target/release/apifast-gui
```

### Instalar en la propia máquina, sin root

Compila e instala en `~/.local`: los binarios en `~/.local/bin`, y la entrada de menú, el metainfo y el icono en `~/.local/share`.

```sh
packaging/linux/install-local.sh
packaging/linux/install-local.sh --uninstall
PREFIX=/opt/apifast packaging/linux/install-local.sh   # en otro sitio
```

`~/.local/bin` tiene que estar en el `PATH` para lanzar `apifast` y `apifast-gui` desde una terminal.

### `.rpm` y `.deb`

Las herramientas, una vez:

```sh
cargo install --locked cargo-deb@3.8.0 cargo-generate-rpm@0.21.1
```

Validar la entrada de menú y el metainfo:

```sh
desktop-file-validate packaging/linux/com.tryxtek.apifast.desktop
appstreamcli validate --no-net packaging/linux/com.tryxtek.apifast.metainfo.xml
```

Armar los dos paquetes:

```sh
packaging/linux/build.sh
```

Esto deja `target/packages/apifast-<versión>-1.x86_64.rpm` y `target/packages/apifast_<versión>-1_amd64.deb`. Cada uno lleva `apifast-gui` y `apifast` en `/usr/bin`, la entrada de menú, el metainfo, el icono y las licencias.

Ver qué contienen:

```sh
rpm -qpi target/packages/apifast-*.rpm                 # metadatos
rpm -qpl target/packages/apifast-*.rpm                 # archivos
rpm -qp --requires target/packages/apifast-*.rpm       # dependencias
dpkg-deb --info target/packages/apifast_*.deb          # en Debian/Ubuntu
dpkg-deb --contents target/packages/apifast_*.deb
```

Instalar y desinstalar:

```sh
sudo dnf install ./target/packages/apifast-*.x86_64.rpm   # Fedora
sudo dnf reinstall ./target/packages/apifast-*.x86_64.rpm # Fedora, el mismo número de versión recompilado
sudo dnf remove apifast
sudo apt install ./target/packages/apifast_*_amd64.deb    # Ubuntu/Debian
sudo apt remove apifast
```

`dnf install` no reemplaza un paquete instalado con el mismo número de versión: para eso está `dnf reinstall`. Una versión nueva (`tools/release.sh`, en [Versiones y actualizaciones](#versiones-y-actualizaciones)) se instala con `dnf upgrade`.

Instalado, la interfaz aparece en el menú de aplicaciones como apifast y se abre también con `apifast-gui`; la CLI es `apifast` (`apifast --version` dice la versión y el commit).

### Paquetes que sirvan en otros sistemas: compilar en Ubuntu 22.04

Un binario necesita la glibc del sistema donde se compiló. Si se compila en Fedora 45 (glibc 2.44), no arranca en Ubuntu 22.04 (glibc 2.35). Para que los paquetes sirvan en cualquier sistema con glibc 2.35 o más nueva, se compilan en Ubuntu 22.04. Es lo que hace el workflow `.github/workflows/packages.yml`, y también se puede hacer en local con un contenedor.

Comprobar qué glibc piden los binarios:

```sh
packaging/linux/check-glibc.sh 2.35    # falla si alguno pide una más nueva
```

Con podman (o docker), en un contenedor de Ubuntu 22.04. El código se copia dentro del contenedor, así sus binarios no se mezclan con los de `target/`:

```sh
mkdir -p /tmp/apifast-out
tar --exclude=./target --exclude=./.git -cf /tmp/apifast-src.tar .
cat > /tmp/apifast-build.sh <<'EOF'
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends file ca-certificates curl build-essential pkg-config binutils desktop-file-utils appstream
curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal --default-toolchain none
. "$HOME/.cargo/env"
mkdir -p /work && cd /work && tar -xf /in/src.tar
rustup toolchain install
cargo install --locked cargo-deb@3.8.0 cargo-generate-rpm@0.21.1
packaging/linux/build.sh
export APPIMAGE_EXTRACT_AND_RUN=1
eval "$(packaging/linux/appimage/tools.sh)"
export APPIMAGETOOL APPIMAGE_RUNTIME
packaging/linux/appimage/build.sh
packaging/linux/check-glibc.sh 2.35
cp target/packages/* /out/
EOF
podman run --rm \
  -v /tmp/apifast-src.tar:/in/src.tar:ro,Z \
  -v /tmp/apifast-build.sh:/in/build.sh:ro,Z \
  -v /tmp/apifast-out:/out:Z \
  docker.io/library/ubuntu:22.04 sh /in/build.sh
ls -l /tmp/apifast-out
```

Tarda unos 5 minutos la primera vez: descarga la imagen, Rust y las crates.

### AppImage

Las herramientas (`appimagetool` 1.9.1 y el runtime del AppImage 20251108) se descargan con su versión y su SHA-256 fijados en `packaging/linux/appimage/tools.sh`, y no se ejecutan si el hash no coincide:

```sh
eval "$(packaging/linux/appimage/tools.sh)"
export APPIMAGETOOL APPIMAGE_RUNTIME
packaging/linux/appimage/build.sh
```

Esto deja `target/packages/apifast-<versión>-x86_64.AppImage`. Para armar solo el AppDir, sin empaquetarlo:

```sh
packaging/linux/appimage/build.sh --appdir-only   # target/appimage/AppDir
```

Usarlo:

```sh
chmod +x target/packages/apifast-*-x86_64.AppImage
target/packages/apifast-*-x86_64.AppImage                       # la interfaz
ln -s "$PWD"/target/packages/apifast-*-x86_64.AppImage ~/.local/bin/apifast
apifast --version                                                # la CLI, por el enlace
```

En un sistema sin FUSE (contenedores, algunos CI), se ejecuta con `APPIMAGE_EXTRACT_AND_RUN=1`, tanto `appimagetool` como el AppImage resultante.

## Windows

Compilado en Windows 11 con Visual Studio Build Tools 2026. El instalador está sin probar: falta compilarlo con Inno Setup y ejecutarlo. El CI compila y pasa las pruebas en `windows-latest`, y `.github/workflows/packages.yml` arma el `.zip` y el instalador con `packaging\windows\build.ps1`.

### Requisitos

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con la carga de trabajo **"Desarrollo para el escritorio con C++"**: el enlazador MSVC, el compilador de C para QuickJS y el SDK de Windows, cuyo compilador de recursos (`rc.exe`) mete el icono en los `.exe`.
2. [rustup](https://rustup.rs) (`rustup-init.exe`), con la toolchain por defecto `x86_64-pc-windows-msvc`.
3. Git, para clonar el repositorio.
4. [Inno Setup 6](https://jrsoftware.org/isinfo.php), solo para el instalador: `winget install JRSoftware.InnoSetup`.

### Compilar (PowerShell)

```powershell
rustup toolchain install
cargo fetch --locked
cargo build --release --locked -p apifast-cli -p apifast-gui
.\target\release\apifast.exe --version
.\target\release\apifast-gui.exe
```

`cargo fetch` descarga todos los crates de `Cargo.lock`, también los de otros sistemas. Sin él, la primera compilación en una máquina avisa de que la ventana Acerca de no listará las dependencias: su script de compilación las lee con `cargo metadata --offline`, que necesita tenerlos todos.

Los dos `.exe` llevan el icono (`packaging/windows/apifast.ico`) y sus datos de versión: el script de compilación de cada uno los mete con el crate `winresource` (`crates/apifast-cli/build_resources.rs`). Si no encuentra `rc.exe`, avisa y compila sin ellos.

### El `.zip` portable y el instalador

```powershell
packaging\windows\build.ps1            # compila y empaqueta
packaging\windows\build.ps1 -NoBuild   # empaqueta lo que hay en target\release
```

Deja en `target\packages`:

- `apifast-<versión>-windows-x86_64.zip`: los dos ejecutables y las licencias. Se descomprime donde se quiera; para lanzar `apifast` desde cualquier terminal, se añade esa carpeta al `PATH` del usuario.
- `apifast-<versión>-windows-x86_64-setup.exe`: el instalador, hecho con Inno Setup desde `packaging/windows/apifast.iss`. Sin Inno Setup se arma solo el `.zip` y el script termina con error diciendo qué falta.

El instalador:

- Instala para el usuario actual, sin permisos de administrador, en `%LOCALAPPDATA%\Programs\apifast`. Su primer diálogo ofrece instalar para todos los usuarios (en `C:\Program Files\apifast`), y entonces sí los pide.
- Añade apifast al menú Inicio y, si se elige, al escritorio.
- Añade su carpeta al `PATH` (una tarea, marcada por defecto), para lanzar `apifast` desde cualquier terminal que se abra después. Al desinstalar la quita.
- Registra el desinstalador en "Aplicaciones instaladas".
- Está en inglés y en español, según el sistema.

Instalar una versión más nueva encima actualiza la instalada: lo que le dice a Windows que es la misma aplicación es el `AppId` de `apifast.iss`, que no debe cambiar. En silencio, para scripts: `apifast-<versión>-windows-x86_64-setup.exe /VERYSILENT /CURRENTUSER`.

### Pendiente en Windows

- `apifast-gui` compilado en release no abre ventana de consola (`windows_subsystem = "windows"`); en debug sí, para ver lo que escribe. Por eso, en release, `APIFAST_TIMINGS` no muestra nada en Windows.
- Sin firma de código, SmartScreen puede avisar la primera vez que se ejecuta el instalador.

## macOS

Sin probar en un Mac: el CI compila y pasa las pruebas en `macos-latest`, y `.github/workflows/packages.yml` arma la aplicación con `packaging/macos/build.sh`.

### Requisitos

```sh
xcode-select --install                                  # herramientas de línea de comandos de Xcode
curl -sSf https://sh.rustup.rs | sh                     # rustup
rustup toolchain install
```

### Compilar

Para el procesador del Mac donde se compila:

```sh
cargo build --release --locked -p apifast-cli -p apifast-gui
target/release/apifast --version
```

Un binario universal (Apple Silicon e Intel):

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --locked -p apifast-cli -p apifast-gui --target aarch64-apple-darwin
cargo build --release --locked -p apifast-cli -p apifast-gui --target x86_64-apple-darwin
mkdir -p target/universal
for bin in apifast apifast-gui; do
  lipo -create -output target/universal/$bin \
    target/aarch64-apple-darwin/release/$bin target/x86_64-apple-darwin/release/$bin
done
lipo -info target/universal/apifast-gui
```

### Armar `apifast.app`

Con el binario de `target/release` (o, si se hizo, el universal de `target/universal`):

```sh
version=$(cargo metadata --no-deps --format-version 1 \
  | python3 -c "import json,sys; print(next(p['version'] for p in json.load(sys.stdin)['packages'] if p['name']=='apifast-gui'))")
app=target/packages/apifast.app
rm -rf "$app" && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/apifast-gui "$app/Contents/MacOS/"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>com.tryxtek.apifast</string>
  <key>CFBundleName</key><string>apifast</string>
  <key>CFBundleDisplayName</key><string>apifast</string>
  <key>CFBundleExecutable</key><string>apifast-gui</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF
plutil -lint "$app/Contents/Info.plist"
codesign --force --deep --sign - "$app"                 # firma ad hoc, sin cuenta de desarrollador
open "$app"
```

El icono va en `Contents/Resources/apifast.icns`, con `<key>CFBundleIconFile</key><string>apifast</string>` en el `Info.plist`. Se genera desde `packaging/macos/icon-1024.png` (ver [El icono](#el-icono)):

```sh
mkdir apifast.iconset
for size in 16 32 128 256 512; do
  sips -z $size $size packaging/macos/icon-1024.png --out apifast.iconset/icon_${size}x${size}.png
  sips -z $((size*2)) $((size*2)) packaging/macos/icon-1024.png --out apifast.iconset/icon_${size}x${size}@2x.png
done
iconutil -c icns apifast.iconset -o "$app/Contents/Resources/apifast.icns"
```

### La CLI y un `.dmg`

`packaging/macos/build.sh` hace todo lo anterior con el binario universal y deja en `target/packages` `apifast-<versión>-macos-universal.dmg` (la aplicación, con un enlace a `/Applications` para arrastrarla) y `apifast-<versión>-macos-universal.tar.gz` (la CLI y las licencias). A mano:

```sh
sudo cp target/release/apifast /usr/local/bin/          # la CLI en el PATH
hdiutil create -volname apifast -srcfolder target/packages/apifast.app \
  -ov -format UDZO target/packages/apifast-$version-macos.dmg
```

### Pendiente en macOS

- **Sin firma de desarrollador ni notarización**, Gatekeeper bloquea la aplicación al abrirla desde un archivo descargado. Para usarla igual: clic derecho y "Abrir", o `xattr -dr com.apple.quarantine apifast.app`. Firmar y notarizar requiere una cuenta de Apple Developer.
- No tiene icono hasta que exista el definitivo.

## El icono

La fuente es `packaging/linux/icons/hicolor/scalable/apps/com.tryxtek.apifast.svg`. Lo demás se genera desde ella, y queda en git: compilar apifast no necesita estas herramientas.

```sh
sudo dnf install ImageMagick      # magick, con librsvg
packaging/icons.sh
```

Escribe:

- `packaging/linux/icons/hicolor/<n>x<n>/apps/com.tryxtek.apifast.png`, de 16 a 512 px: para los escritorios que no dibujan SVG. Van en los paquetes y en `install-local.sh`. El de 128 px va además dentro de `apifast-gui`, como icono de la ventana (X11, Windows).
- `packaging/windows/apifast.ico`, de 16 a 256 px: va dentro de `apifast-gui.exe` y `apifast.exe`, y es el icono del instalador.
- `packaging/macos/icon-1024.png`, del que sale el `.icns` de macOS.

Los PNG salen iguales byte a byte con el mismo SVG. Después de cambiar el SVG se ejecuta de nuevo y se hace commit de lo que cambie.

El icono del `.exe` en el Explorador de Windows es ese `.ico`, que el script de compilación mete como recurso al compilar en Windows (ver [Windows](#windows)). El instalador lo usa también como icono propio.

## Versiones y actualizaciones

Una versión de apifast es un tag `v<major.minor.patch>` de este repositorio. Al subir el tag, `.github/workflows/packages.yml` arma los paquetes de los tres sistemas y crea el release de GitHub del tag con todos ellos:

| Sistema | Archivos |
|---|---|
| Linux | `.rpm`, `.deb` y AppImage (x86_64, glibc 2.35 o más nueva) |
| Windows | `.zip` portable e instalador `-setup.exe` (x86_64) |
| macOS | `.dmg` con la aplicación y `.tar.gz` con la CLI (universal) |

El workflow falla si el tag no coincide con la versión de `Cargo.toml`. Actualizar es descargar los paquetes del release nuevo, o compilar el tag, e instalarlos encima.

### Hacer una versión nueva

```sh
tools/release.sh 0.2.0
```

Pone la versión en `Cargo.toml` (y en `Cargo.lock`) y una entrada en el metainfo de AppStream, hace el commit `release: v0.2.0` y lo marca con el tag `v0.2.0`. No empuja nada. Como `main` está protegido, en GitHub el commit entra por un PR: se hace el mismo cambio en una rama (`release/v0.2.0`), se fusiona el PR y el tag se pone sobre el commit que queda en `main` (`git tag -s v0.2.0 origin/main && git push origin v0.2.0`). Se niega si la versión no es más nueva que la actual o si hay cambios sin commitear. La versión sube también la de los paquetes: `dnf` y `apt` solo actualizan a un número mayor.

### Qué versión corre

```sh
apifast --version          # apifast 0.2.0 (abc123456): la versión y el commit compilado
```

La interfaz lo muestra al pie de la ventana de ajustes. Compilado fuera de git (desde un tar), el commit dice `unknown`.

### Actualizar lo instalado con `install-local.sh`

```sh
packaging/linux/update.sh --check     # lo instalado y la versión más nueva
packaging/linux/update.sh             # a la versión más nueva
packaging/linux/update.sh v0.1.0      # a una versión dada, más nueva o más vieja
```

Trae los tags del remoto si hay uno, y compila la versión en un worktree de git aparte (`target/update/<tag>`): la copia de trabajo, su rama y sus cambios no se tocan. Después instala con el `install-local.sh` de esa misma versión. Las compilaciones de las actualizaciones comparten `target/update-build`, así cada una reutiliza lo que compiló la anterior. Sin argumentos solo va hacia adelante: si lo instalado ya es la última versión, o una más nueva que el último tag, no hace nada. `PREFIX` dice dónde está instalado (por defecto, `~/.local`).

Volver atrás:

```sh
packaging/linux/install-local.sh --rollback
```

`install-local.sh` guarda los binarios que reemplaza como `apifast.prev` y `apifast-gui.prev`, y `--rollback` los pone de vuelta.

### Actualizar los paquetes y el AppImage

```sh
git checkout v0.2.0 && packaging/linux/build.sh
sudo dnf upgrade ./target/packages/apifast-0.2.0-1.x86_64.rpm      # Fedora
sudo apt install ./target/packages/apifast_0.2.0-1_amd64.deb       # Ubuntu/Debian
sudo dnf downgrade ./apifast-0.1.0-1.x86_64.rpm                    # volver atrás, con el paquete anterior
```

El AppImage se reemplaza por el nuevo. Si se guarda siempre con el mismo nombre (por ejemplo `~/Apps/apifast.AppImage`), el enlace `apifast` de la CLI sigue funcionando.

En Windows y macOS es lo mismo a mano: `git checkout <tag>`, compilar y reemplazar el `.zip` o el `.app`.

### Los datos al actualizar

Las colecciones son carpetas del usuario, y los datos (`~/.local/share/apifast`) y los ajustes (`~/.config/apifast`) están fuera de los binarios: actualizar no los toca. Los formatos toleran versiones distintas: el historial salta las líneas que no entiende, y el escritor de colecciones conserva las claves que no conoce.

Cuando una versión necesite cambiar el formato de algo, lo hace una migración (`apifast-history`, `migrations::MIGRATIONS`, con la versión que la necesita):

- La carpeta de datos guarda en `last-version` la versión más nueva que arrancó.
- Al arrancar una más nueva, la CLI y la interfaz ejecutan una vez las migraciones de las versiones intermedias, en orden, después de copiar lo que tocan a `backups/<de>-<a>/` en la carpeta de datos. Dicen qué hicieron y dónde está la copia.
- Si una migración falla, apifast no arranca, y la marca no cambia: la próxima vez se intenta de nuevo. La copia está en `backups/`.
- Una versión más vieja que la última que arrancó no cambia nada y avisa: lo que solo conoce la más nueva puede perderse.

Todavía no hay ninguna migración.

## Comprobar lo construido

```sh
target/release/apifast --version
target/release/apifast git --help
packaging/linux/check-glibc.sh 2.35      # Linux: la glibc que piden los binarios
ls -l target/packages                    # los paquetes armados
```
